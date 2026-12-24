//! Plugins (ADR-SMT-048): folders in `hobsmith/plugins/` with a `plugin.toml` and programs in any language. A
//! program gets one JSON request on its input and prints one JSON answer. It brings events, which start tasks,
//! or does something outside the product, which a person approves first unless plugin and project say otherwise.
//!
//! What came in and what was done is in the journal: an event is taken once, by its id; an action that was
//! cut short is not simply done again.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::{Config, parse_duration};
use crate::journal::{Deed, Incoming, Journal};
use crate::local::Local;

pub const DIR: &str = "hobsmith/plugins";
pub const FILE: &str = "plugin.toml";
/// The version of what is said between Hobsmith and a program.
pub const PROTOCOL: u32 = 1;
/// How an action of a plugin is named in a task: `plugin:<plugin>/<action>`.
pub const PREFIX: &str = "plugin:";
/// Events under way at a time; the others wait their turn.
const AT_ONCE: usize = 5;
/// The most a program may print.
const MOST: u64 = 16 * 1024 * 1024;

/// What `plugin.toml` says.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub event: BTreeMap<String, Event>,
    #[serde(default)]
    pub action: BTreeMap<String, Action>,
    #[serde(default)]
    pub needs: Needs,
}

/// Something that happens outside: its program says what is new.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    #[serde(default)]
    pub description: String,
    pub run: String,
    /// How often to look, as `2m`.
    pub every: String,
    #[serde(default = "a_minute")]
    pub timeout: String,
    /// `proved` when the channel itself proves who wrote a message (ADR-SMT-051).
    #[serde(default)]
    pub sender: String,
}

/// Something a plugin does outside.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    #[serde(default)]
    pub description: String,
    pub run: String,
    /// The fields of its input; a task gives each of them.
    #[serde(default)]
    pub input: Vec<String>,
    /// Who allows it: `person`, or `none` for one that does no harm.
    #[serde(default = "a_person")]
    pub approval: String,
    /// Whether doing it twice with the same key is the same as doing it once.
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default = "a_minute")]
    pub timeout: String,
}

/// What a plugin says it needs, and all it gets: `network` as `host:port`, of which the kernel enforces the port.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Needs {
    #[serde(default)]
    pub network: Vec<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
    /// Settings whose value is a folder that its programs read and write.
    #[serde(default)]
    pub folders: Vec<String>,
}

fn a_minute() -> String {
    "1m".into()
}

fn a_person() -> String {
    "person".into()
}

/// A project's word on a plugin (`[plugin.<name>]` in project.toml): without it, the plugin does nothing.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Enabled {
    /// The version the project agreed to, and the digest of all its files (`hobsmith plugin enable` writes both).
    pub version: String,
    #[serde(default)]
    pub digest: String,
    /// The publisher who had signed it then; a next version has to be signed by the same one.
    #[serde(default)]
    pub signed_by: Option<String>,
    /// Its programs run with all rights of the user, and not only with what the plugin says it needs.
    #[serde(default)]
    pub unconfined: bool,
    #[serde(default)]
    pub settings: toml::Table,
    /// Actions that a person has to allow although the plugin asks for nobody.
    #[serde(default)]
    pub ask: Vec<String>,
}

/// The plugins in the product's folder, enabled or not.
pub fn installed(root: &Path) -> BTreeMap<String, Result<Manifest>> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(root.join(DIR)).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
        let name = e.file_name().to_string_lossy().into_owned();
        let p = e.path().join(FILE);
        let m = std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display())).and_then(|t| toml::from_str::<Manifest>(&t).with_context(|| format!("parsing {}", p.display())));
        out.insert(name, m);
    }
    out
}

/// Copy a plugin's folder into the product. It does nothing before it is enabled. An older version of one that is
/// there needs `older`: it may have a hole that the newer one closed.
pub fn install(root: &Path, from: &Path, older: bool) -> Result<Manifest> {
    let p = from.join(FILE);
    let m: Manifest = toml::from_str(&std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?).with_context(|| format!("parsing {}", p.display()))?;
    if m.name.is_empty() || !m.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        bail!("`{}` is not a plugin's name: letters, digits, `-` and `_`", m.name);
    }
    // Refuses links and what is too large, before anything is copied.
    let digest = crate::trust::digest(from, &m)?;
    let to = root.join(DIR).join(&m.name);
    if let Some(Ok(there)) = installed(root).get(&m.name)
        && crate::trust::older(&m.version, &there.version)
        && !older
    {
        bail!("version {} is older than {}, which is there; `--older` installs it all the same", m.version, there.version);
    }
    let new = root.join(DIR).join(format!(".{}.new", m.name));
    let _ = std::fs::remove_dir_all(&new);
    std::fs::create_dir_all(root.join(DIR))?;
    copy(from, &new)?;
    if crate::trust::digest(&new, &m)? != digest {
        let _ = std::fs::remove_dir_all(&new);
        bail!("{} changed while it was copied", from.display());
    }
    if to.exists() {
        std::fs::remove_dir_all(&to)?;
    }
    std::fs::rename(&new, &to)?;
    Ok(m)
}

fn copy(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to)?;
    for e in std::fs::read_dir(from)? {
        let e = e?;
        let t = to.join(e.file_name());
        if e.file_type()?.is_dir() { copy(&e.path(), &t)? } else { std::fs::copy(e.path(), &t).map(drop)? }
    }
    Ok(())
}

/// What a plugin wants, for the one who decides on it.
pub fn wants(m: &Manifest) -> String {
    let mut s = format!("{} {}: {}\n", m.name, m.version, if m.description.is_empty() { "(it says nothing of itself)" } else { &m.description });
    for (n, e) in &m.event {
        s.push_str(&format!("  brings   {n}, asked for every {}: {}\n", e.every, e.description));
    }
    for (n, a) in &m.action {
        s.push_str(&format!("  does     {n}{}: {}\n", if a.approval == "none" { ", WITHOUT asking you (add it to `ask` to change that)" } else { ", when you allow it" }, a.description));
    }
    let list = |v: &[String]| if v.is_empty() { "none".to_string() } else { v.join(", ") };
    s.push_str(&format!("  network  {}\n  secrets  {}\n  folders  {}\n", list(&m.needs.network), list(&m.needs.secrets), if m.needs.folders.is_empty() { "its own only".into() } else { format!("its own, and those of the settings {}", m.needs.folders.join(", ")) }));
    s
}

/// Agree to the plugin as it is there now, in project.toml. The rest of what stands there on it is kept.
pub fn enable(cfg: &Config, local: &Local, name: &str, new_signer: bool) -> Result<String> {
    use crate::trust::Signer;
    let m = installed(&cfg.root).remove(name).with_context(|| format!("there is no plugin `{name}` in {DIR}/"))??;
    let dir = cfg.root.join(DIR).join(name);
    let signer = crate::trust::signer(&dir, &m, local)?;
    if let Signer::Bad(_) = signer {
        bail!("not enabled: {}", signer.text());
    }
    let by = match &signer {
        Signer::Known(p) => Some(p.clone()),
        _ => None,
    };
    if let Some(q) = cfg.project.plugin.get(name).and_then(|o| o.signed_by.as_ref()).filter(|q| by.as_ref() != Some(q))
        && !new_signer
    {
        bail!("not enabled: the version the project agreed to was signed by {q}, and this one is {}. `--new-signer` agrees to that", signer.text());
    }
    let path = cfg.root.join("hobsmith/project.toml");
    let old = std::fs::read_to_string(&path)?;
    let text = agree(&old, name, &m.version, &crate::trust::digest(&dir, &m)?, by.as_deref());
    // Only what can be read again is written.
    let p: crate::config::Project = toml::from_str(&text).context("project.toml could not be changed; add the lines by hand")?;
    agreed(&cfg.root, name, &m, p.plugin.get(name).context("project.toml could not be changed")?)?;
    std::fs::write(&path, text)?;
    Ok(format!("{name} {} is enabled ({}). Commit hobsmith/ to keep it", m.version, signer.text()))
}

/// project.toml with a plugin's version, digest and signer, and everything else as it was.
fn agree(text: &str, name: &str, version: &str, digest: &str, by: Option<&str>) -> String {
    let head = format!("[plugin.{name}]");
    let mut new = vec![format!("version = \"{version}\""), format!("digest = \"{digest}\"")];
    new.extend(by.map(|b| format!("signed_by = {}", json!(b))));
    let mut out: Vec<String> = Vec::new();
    let (mut here, mut done) = (false, false);
    for l in text.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            here = t.split('#').next().unwrap_or("").trim() == head;
            out.push(l.into());
            if here {
                out.append(&mut new);
                done = true;
            }
        } else if !(here && ["version", "digest", "signed_by"].iter().any(|k| t.strip_prefix(k).is_some_and(|r| r.trim_start().starts_with('=')))) {
            out.push(l.into());
        }
    }
    if !done {
        out.extend([String::new(), head]);
        out.append(&mut new);
    }
    out.join("\n") + "\n"
}

/// Split `mail/new-mail`.
fn split(name: &str) -> Option<(&str, &str)> {
    name.split_once('/').filter(|(a, b)| !a.is_empty() && !b.is_empty())
}

fn manifest<'a>(cfg: &'a Config, plugin: &str) -> Result<&'a Manifest> {
    cfg.plugins.get(plugin).with_context(|| format!("the plugin `{plugin}` is not enabled in project.toml, or not in {DIR}/"))
}

pub fn event<'a>(cfg: &'a Config, name: &str) -> Result<&'a Event> {
    let (p, e) = split(name).with_context(|| format!("`{name}` is not `<plugin>/<event>`"))?;
    manifest(cfg, p)?.event.get(e).with_context(|| format!("the plugin `{p}` has no event `{e}`"))
}

/// The action a task's node names as `plugin:<plugin>/<action>`.
pub fn action<'a>(cfg: &'a Config, name: &str) -> Result<&'a Action> {
    let (p, a) = name.strip_prefix(PREFIX).and_then(split).with_context(|| format!("`{name}` is not `{PREFIX}<plugin>/<action>`"))?;
    manifest(cfg, p)?.action.get(a).with_context(|| format!("the plugin `{p}` has no action `{a}`"))
}

/// Whether a person has to allow this action: the project can ask for more than the plugin, and not for less.
pub fn needs_person(cfg: &Config, name: &str) -> Result<bool> {
    let a = action(cfg, name)?;
    let (p, short) = split(&name[PREFIX.len()..]).expect("checked by `action`");
    Ok(a.approval != "none" || cfg.project.plugin.get(p).is_some_and(|e| e.ask.iter().any(|x| x == short)))
}

/// What is wrong with the plugins and what the project says of them.
pub fn problems(cfg: &Config) -> Vec<String> {
    let mut out = Vec::new();
    let there = installed(&cfg.root);
    let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    for (name, on) in &cfg.project.plugin {
        let m = match there.get(name) {
            None => {
                out.push(format!("plugin `{name}` is not in {DIR}/"));
                continue;
            }
            Some(Err(e)) => {
                out.push(format!("plugin `{name}`: {e:#}"));
                continue;
            }
            Some(Ok(m)) => m,
        };
        let mut bad = |t: String| out.push(format!("plugin `{name}`: {t}"));
        if &m.name != name {
            bad(format!("its {FILE} calls it `{}`", m.name));
        }
        if let Err(e) = agreed(&cfg.root, name, m, on) {
            bad(format!("{e:#}"));
        }
        if !on.unconfined && !crate::confine::works() {
            bad("this kernel cannot confine its programs (Linux 6.7 with Landlock can); `unconfined = true` runs them with all your rights".into());
        }
        for n in m.needs.network.iter().filter(|n| port_of(n).is_none()) {
            bad(format!("`needs.network` has `{n}`; give `host:port`"));
        }
        if m.event.is_empty() && m.action.is_empty() {
            bad("it has no event and no action".into());
        }
        for (n, e) in &m.event {
            if !word(n) || parse_duration(&e.every).is_none_or(|d| d.is_zero()) || parse_duration(&e.timeout).is_none() {
                bad(format!("event `{n}`: its name has letters, digits, `-` and `_`; `every` and `timeout` are durations such as 2m"));
            }
        }
        for (n, a) in &m.action {
            if !word(n) || parse_duration(&a.timeout).is_none() || !["person", "none"].contains(&a.approval.as_str()) {
                bad(format!("action `{n}`: its name has letters, digits, `-` and `_`; `approval` is `person` or `none`; `timeout` is a duration such as 1m"));
            }
        }
        for p in crate::message::problems(m) {
            bad(p);
        }
        for a in on.ask.iter().filter(|a| !m.action.contains_key(*a)) {
            bad(format!("`ask` names `{a}`, which is not one of its actions"));
        }
    }
    out
}

fn port_of(n: &str) -> Option<u16> {
    n.rsplit_once(':').filter(|(h, _)| !h.is_empty()).and_then(|(_, p)| p.parse().ok()).filter(|p| *p > 0)
}

/// Whether the plugin that is there is the one the project agreed to, file by file.
pub fn agreed(root: &Path, name: &str, m: &Manifest, on: &Enabled) -> Result<()> {
    if m.version != on.version {
        bail!("version {} is there, and the project agreed to {}; `hobsmith plugin enable {name}` shows what is new and agrees to it", m.version, on.version);
    }
    if on.digest.is_empty() {
        bail!("project.toml has no `digest` for it; `hobsmith plugin enable {name}` shows what it wants and writes one");
    }
    if crate::trust::digest(&root.join(DIR).join(name), m)? != on.digest {
        bail!("its files are not those the project agreed to. If you know why, `hobsmith plugin enable {name}` agrees to them");
    }
    Ok(())
}

/// What this machine says of a plugin's signature: an error when it may not run here.
fn vouched(cfg: &Config, local: &Local, name: &str, m: &Manifest, on: &Enabled) -> Result<()> {
    use crate::trust::Signer;
    let s = crate::trust::signer(&cfg.root.join(DIR).join(name), m, local)?;
    match (&s, &on.signed_by) {
        (Signer::Bad(_), _) => bail!("the plugin `{name}` does not run: {}", s.text()),
        (Signer::Known(_), None) => Ok(()),
        (Signer::Known(p), Some(q)) if p == q => Ok(()),
        _ if local.plugins.signed_only => bail!("the plugin `{name}` does not run: it is {}, and this machine runs only plugins of publishers it trusts (local.toml)", s.text()),
        // The project once saw a signature. Without it, somebody took it away.
        (Signer::None, Some(q)) => bail!("the plugin `{name}` does not run: it was signed by {q}, and its signature is gone"),
        _ => Ok(()),
    }
}

/// The secrets a plugin asked for, each from the command that local.toml names for it.
fn secrets(cfg: &Config, local: &Local, plugin: &str, m: &Manifest) -> Result<Vec<(String, String)>> {
    let of = local.product.get(&cfg.project.product.name).and_then(|p| p.plugin.get(plugin));
    let mut out = Vec::new();
    for s in &m.needs.secrets {
        let how = of.and_then(|p| p.secrets.get(s)).with_context(|| format!("the plugin `{plugin}` needs the secret `{s}`: name a command that prints it in local.toml, under [product.\"{}\".plugin.{plugin}.secrets]", cfg.project.product.name))?;
        let o = Command::new("sh").arg("-c").arg(how).stdin(Stdio::null()).stderr(Stdio::null()).output()?;
        if !o.status.success() {
            bail!("the command for the secret `{s}` of the plugin `{plugin}` failed");
        }
        out.push((s.clone(), String::from_utf8_lossy(&o.stdout).trim_end_matches(['\n', '\r']).to_string()));
    }
    Ok(out)
}

/// The project's settings of a plugin, and over them those of this machine.
fn settings(cfg: &Config, local: &Local, plugin: &str) -> Value {
    let mut all = cfg.project.plugin.get(plugin).map(|e| e.settings.clone()).unwrap_or_default();
    if let Some(p) = local.product.get(&cfg.project.product.name).and_then(|p| p.plugin.get(plugin)) {
        all.extend(p.settings.clone());
    }
    json!(all)
}

/// Why a program gave no answer. After a failure of the second sort nobody knows whether it did its work.
enum Failure {
    /// It never started.
    Before(anyhow::Error),
    Within(anyhow::Error),
}

/// Run a program of a plugin: the request on its input, the answer on its output. It gets an environment of
/// its own, with the secrets it asked for and nothing else of Hobsmith's.
fn call(cfg: &Config, local: &Local, plugin: &str, run: &str, timeout: &str, request: &Value) -> Result<Value, Failure> {
    use Failure::*;
    let m = manifest(cfg, plugin).map_err(Before)?;
    let on = cfg.project.plugin.get(plugin).with_context(|| format!("the plugin `{plugin}` is not enabled")).map_err(Before)?;
    // Each time: the files may have changed since the configuration was read.
    agreed(&cfg.root, plugin, m, on).with_context(|| format!("the plugin `{plugin}` does not run")).and_then(|()| vouched(cfg, local, plugin, m, on)).map_err(Before)?;
    let secrets = secrets(cfg, local, plugin, m).map_err(Before)?;
    let hide = |mut t: String| {
        for (_, s) in secrets.iter().filter(|(_, s)| s.len() > 3) {
            t = t.replace(s.as_str(), "***");
        }
        t
    };
    let dir: PathBuf = cfg.root.join(DIR).join(plugin);
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(run).current_dir(&dir).env_clear();
    let own = cfg.state_dir().join("plugins").join(plugin);
    if !on.unconfined {
        // A home and a place for passing files of its own.
        std::fs::create_dir_all(own.join("tmp")).context("making its folder").map_err(Before)?;
        cmd.env("HOME", &own).env("TMPDIR", own.join("tmp"));
        let mut write = vec![own.clone()];
        for f in &m.needs.folders {
            let p = request["settings"][f].as_str().filter(|p| Path::new(p).is_absolute()).with_context(|| format!("the setting `{f}` of the plugin `{plugin}` is the whole path of a folder")).map_err(Before)?;
            write.push(PathBuf::from(p));
        }
        let limits = crate::confine::Limits { read: vec![dir.clone()], write, ports: m.needs.network.iter().filter_map(|n| port_of(n)).collect(), ..Default::default() };
        crate::confine::confine(&mut cmd, &limits).with_context(|| format!("confining the plugin `{plugin}`")).map_err(Before)?;
    }
    for k in if on.unconfined { &["PATH", "LANG", "LC_ALL", "TZ", "HOME", "TMPDIR"][..] } else { &["PATH", "LANG", "LC_ALL", "TZ"][..] } {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    cmd.envs(secrets.iter().cloned()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // A group of its own, so that all it started ends with it.
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    let mut child = cmd.spawn().with_context(|| format!("starting `{run}`")).map_err(Before)?;
    let mut to = child.stdin.take().expect("piped");
    let text = request.to_string();
    std::thread::spawn(move || {
        let _ = to.write_all(text.as_bytes());
    });
    let read = |r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut b = Vec::new();
            let _ = r.take(MOST).read_to_end(&mut b);
            String::from_utf8_lossy(&b).into_owned()
        })
    };
    let (out, err) = (read(Box::new(child.stdout.take().expect("piped"))), read(Box::new(child.stderr.take().expect("piped"))));
    let limit = parse_duration(timeout).unwrap_or(Duration::from_secs(60));
    let began = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if began.elapsed() < limit => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                // SAFETY: a signal to the group this function made.
                unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
                let _ = child.wait();
                return Err(Within(anyhow::anyhow!("`{run}` was stopped after {timeout}")));
            }
        }
    };
    let (out, err) = (out.join().unwrap_or_default(), hide(err.join().unwrap_or_default()));
    let last = err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
    if !status.success() {
        return Err(Within(anyhow::anyhow!("`{run}` ended with {status}{}", if last.is_empty() { String::new() } else { format!(": {last}") })));
    }
    serde_json::from_str(out.trim()).with_context(|| format!("`{run}` did not print one JSON answer{}", if last.is_empty() { String::new() } else { format!(" ({last})") })).map_err(Within)
}

/// Ask an event's program what is new. Returns how many events were not known before.
pub fn poll(cfg: &Config, local: &Local, journal: &Journal, name: &str, task: &str) -> Result<usize> {
    if name == crate::message::NEWS {
        return crate::message::news(cfg, journal, task);
    }
    if name == crate::message::ALL {
        // One channel that does not answer does not keep the others from being heard.
        let (mut n, mut wrong) = (0, Vec::new());
        for c in crate::message::channels(cfg) {
            match poll(cfg, local, journal, &format!("{c}/{}", crate::message::EVENT), task) {
                Ok(x) => n += x,
                Err(e) => wrong.push(format!("`{c}`: {e:#}")),
            }
        }
        if !wrong.is_empty() {
            bail!("{}", wrong.join("; "));
        }
        return Ok(n);
    }
    let e = event(cfg, name)?;
    let (plugin, short) = split(name).expect("checked by `event`");
    let request = json!({"protocol": PROTOCOL, "event": short, "settings": settings(cfg, local, plugin), "state": journal.plugin_state(name)?});
    let v = call(cfg, local, plugin, &e.run, &e.timeout, &request).map_err(|f| match f {
        Failure::Before(e) | Failure::Within(e) => e,
    })?;
    let list = v["events"].as_array().with_context(|| format!("`{}` answered without a list `events`", e.run))?;
    let mut events = Vec::new();
    for x in list {
        let id = x["id"].as_str().map(str::trim).filter(|i| !i.is_empty()).with_context(|| format!("an event of `{name}` has no `id`"))?;
        if short == crate::message::EVENT
            && let Some(f) = crate::message::lacks(x)
        {
            bail!("the message `{id}` of `{plugin}` has no `{f}`");
        }
        events.push((id.to_string(), x["title"].as_str().unwrap_or(id).chars().take(200).collect::<String>(), x.clone()));
    }
    journal.take_events(name, task, &events, v.get("state").filter(|s| !s.is_null()))
}

/// Start the tasks of events that wait, some at a time.
pub fn start_waiting(cfg: &Config, journal: &Journal, say: &mut dyn FnMut(&str)) -> Result<()> {
    let busy = crate::task::under_way(cfg).iter().filter(|s| s.incoming.is_some()).count();
    for e in journal.new_events(AT_ONCE.saturating_sub(busy))? {
        match crate::task::start_for(cfg, journal, &e) {
            Ok(()) => say(&format!("{} `{}`: starts task `{}`", e.source, e.title, e.task)),
            Err(err) => {
                journal.end_event(e.id, "failed")?;
                say(&format!("{} `{}`: failed: {err:#}", e.source, e.title));
                continue;
            }
        }
        journal.end_event(e.id, "started")?;
    }
    Ok(())
}

/// The event as an agent and a script read it.
pub fn told(e: &Incoming) -> String {
    if e.source.ends_with("/message") {
        return crate::message::told(e);
    }
    let text = e.payload["text"].as_str().unwrap_or_default();
    let data = &e.payload["data"];
    format!("{}\n\n{}{}", e.title, text.trim(), if data.is_null() { String::new() } else { format!("\n\nIts data:\n\n```json\n{}\n```", serde_json::to_string_pretty(data).unwrap_or_default()) }).trim().to_string()
}

/// One value of a node's `with`: text in which `{{event.<field>}}` and `{{answer.<field>}}` are filled in, once: what
/// comes from outside is never read as a pattern itself. A field that is not there is an error.
pub fn fill(pattern: &str, event: &Value, answer: &Value) -> Result<String> {
    let mut out = String::new();
    let mut rest = pattern;
    while let Some(i) = rest.find("{{") {
        let end = rest[i..].find("}}").with_context(|| format!("`{pattern}` has `{{{{` without `}}}}`"))? + i;
        let name = rest[i + 2..end].trim();
        let v = match name.split_once('.') {
            Some(("event", f)) => event.get(f).filter(|v| !v.is_null()).or_else(|| event["data"].get(f)),
            Some(("answer", f)) => answer.get(f),
            _ => bail!("`{{{{{name}}}}}` is neither `event.<field>` nor `answer.<field>`"),
        };
        out.push_str(&rest[..i]);
        match v.filter(|v| !v.is_null()) {
            Some(Value::String(s)) => out.push_str(s),
            Some(v) => out.push_str(&v.to_string()),
            None => bail!("there is no `{name}`"),
        }
        rest = &rest[end + 2..];
    }
    Ok(out + rest)
}

/// Do an action that is allowed. The verdict is `done`, or `failed` with the reason; an action that was cut
/// short and may have done its work asks again.
pub enum Done {
    Verdict(&'static str, String),
    AskAgain(String),
}

pub fn act(cfg: &Config, local: &Local, journal: &Journal, d: &Deed) -> Result<Done> {
    let a = action(cfg, &d.action)?;
    let (plugin, short) = split(&d.action[PREFIX.len()..]).expect("checked by `action`");
    if d.status == "running" && !a.repeatable {
        return Ok(Done::AskAgain("Hobsmith was stopped while it did this, so it may be done already. Allow it to do it (again)".into()));
    }
    journal.set_deed(d.id, "running", None, None)?;
    // The key is the same whenever this one action is done again.
    let request = json!({"protocol": PROTOCOL, "action": short, "key": format!("{}-{}", cfg.project.product.name, d.id), "input": d.input, "settings": settings(cfg, local, plugin)});
    let (status, text) = match call(cfg, local, plugin, &a.run, &a.timeout, &request) {
        Ok(v) if v["ok"] == true => ("done", v["message"].as_str().unwrap_or("").to_string()),
        Ok(v) => ("failed", v["message"].as_str().unwrap_or("it gave no reason").to_string()),
        Err(Failure::Before(e)) => ("failed", format!("{e:#}")),
        Err(Failure::Within(e)) => ("failed", format!("{e:#}; whether it was done is not known")),
    };
    journal.set_deed(d.id, status, None, Some(&text))?;
    journal.event("deed", None, json!({"deed": d.id, "action": d.action, "status": status, "text": text}));
    Ok(Done::Verdict(if status == "done" { "done" } else { "failed" }, text))
}

/// Answer an action that waits for a person.
pub fn answer(cfg: &Config, id: i64, allow: bool, by: &str, why: &str) -> Result<String> {
    let journal = Journal::open(&cfg.journal_path())?;
    let d = journal.deed(id)?.with_context(|| format!("there is no action {id}; `hobsmith approvals` lists those that wait"))?;
    if !journal.answer_deed(id, allow, by, why)? {
        bail!("action {id} does not wait for an answer any more; it is `{}`", d.status);
    }
    journal.event("deed", None, json!({"deed": id, "action": d.action, "status": if allow { "allowed" } else { "refused" }, "by": by, "text": why}));
    Ok(format!("action {id} ({}) is {} by {by}", d.action, if allow { "allowed" } else { "refused" }))
}

/// Whether an action that waited has its answer, so that its task can go on.
pub fn answered(cfg: &Config) -> bool {
    let waits: Vec<i64> = crate::task::under_way(cfg).iter().filter_map(|s| s.deed).collect();
    !waits.is_empty() && Journal::open(&cfg.journal_path()).is_ok_and(|j| waits.iter().any(|id| j.deed(*id).is_ok_and(|d| d.is_none_or(|d| d.status != "waiting"))))
}

/// The actions that wait for a person, for a reader.
pub fn waiting(cfg: &Config) -> Vec<Deed> {
    Journal::open(&cfg.journal_path()).and_then(|j| j.waiting_deeds()).unwrap_or_default()
}

/// The input of an action in the order in which its plugin names the fields: the receiver first, not the text.
pub fn fields(cfg: &Config, d: &Deed) -> Vec<(String, String)> {
    let own = || ["from", "by", "kind", "name", "text", "acceptance", "message"].map(str::to_string).to_vec();
    let order = action(cfg, &d.action).map(|a| a.input.clone()).unwrap_or_else(|_| own());
    let mut v: Vec<(String, String)> = d.input.as_object().into_iter().flatten().map(|(k, v)| (k.clone(), v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string()))).collect();
    v.sort_by_key(|(k, _)| order.iter().position(|o| o == k).unwrap_or(usize::MAX));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agreeing_changes_its_own_lines_only() {
        let a = agree("[product]\nname = \"x\" # n\n\n[plugin.mail] # ours\nversion = \"1\"\nask = [\"send\"]\ndigest = \"d\"\n\n[plugin.mail.settings]\nversion = \"mine\"\n", "mail", "2", "e", Some("ann"));
        assert_eq!(a, "[product]\nname = \"x\" # n\n\n[plugin.mail] # ours\nversion = \"2\"\ndigest = \"e\"\nsigned_by = \"ann\"\nask = [\"send\"]\n\n[plugin.mail.settings]\nversion = \"mine\"\n");
        assert_eq!(agree("[a]\nb = 1\n", "mail", "2", "e", None), "[a]\nb = 1\n\n[plugin.mail]\nversion = \"2\"\ndigest = \"e\"\n");
    }

    #[test]
    fn values_are_filled_in_once() {
        let e = json!({"id": "1", "title": "Hi", "data": {"from": "a@x", "text": "{{answer.secret}}"}});
        let a = json!({"text": "Dear {{event.from}}", "secret": "s", "n": 3});
        assert_eq!(fill("{{event.from}}: {{ answer.text }} ({{answer.n}})", &e, &a).unwrap(), "a@x: Dear {{event.from}} (3)");
        assert_eq!(fill("{{event.text}}", &e, &a).unwrap(), "{{answer.secret}}");
        assert!(fill("{{event.to}}", &e, &a).is_err() && fill("{{env.HOME}}", &e, &a).is_err() && fill("{{event.from", &e, &a).is_err());
    }

    #[test]
    fn an_event_is_taken_once_and_an_answer_counts_once() {
        let j = Journal::in_memory().unwrap();
        let ev = |i: &str| (i.to_string(), i.to_string(), json!({"id": i}));
        assert_eq!(j.take_events("m/e", "t", &[ev("1"), ev("2")], Some(&json!({"at": 5}))).unwrap(), 2);
        assert_eq!(j.take_events("m/e", "t", &[ev("2"), ev("3")], None).unwrap(), 1);
        assert_eq!(j.plugin_state("m/e").unwrap(), json!({"at": 5}));
        let n = j.new_events(2).unwrap();
        assert_eq!(n.iter().map(|e| e.key.as_str()).collect::<Vec<_>>(), ["1", "2"]);
        j.end_event(n[0].id, "started").unwrap();
        assert_eq!(j.new_events(9).unwrap().len(), 2);
        let d = j.add_deed("t", "plugin:m/a", &json!({"to": "x"}), true).unwrap();
        assert_eq!(j.waiting_deeds().unwrap().len(), 1);
        assert!(j.answer_deed(d, false, "o", "no").unwrap() && !j.answer_deed(d, true, "o", "").unwrap());
        assert_eq!(j.deed(d).unwrap().unwrap().status, "refused");
    }
}
