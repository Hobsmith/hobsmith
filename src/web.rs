//! `hobsmith web` (ADR-SMT-040): a page to follow the work and decide, for a phone or a browser. It listens
//! on this machine only. Everything but the empty page needs the token, and what the owner decides goes the
//! way of the commands, through the inbox (ADR-SMT-034).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::os::unix::fs::OpenOptionsExt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

use crate::config::Config;
use crate::control::{self, Decision, Mode};
use crate::workspace::git;

const PAGE: &str = include_str!("../defaults/web/index.html");
const SCRIPT: &str = include_str!("../defaults/web/app.js");
const STYLE: &str = include_str!("../defaults/web/app.css");
const HOB: &str = include_str!("../defaults/web/hob.svg");

/// The header that carries the token. A page of another site cannot set it without asking, and is not
/// answered when it asks.
const TOKEN: &str = "x-hobsmith-token";
const MAX_BODY: usize = 64 * 1024;
const MAX_DIFF: usize = 200 * 1024;

struct Request {
    method: String,
    path: String,
    host: String,
    origin: String,
    token: String,
    /// Tailscale marks what came from the public internet, through its Funnel.
    funnel: bool,
    body: Vec<u8>,
}

fn read_request(stream: &TcpStream) -> Result<Request> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    // No head is this long; more is not read.
    let mut r = BufReader::new(stream.try_clone()?.take(16 * 1024 + MAX_BODY as u64));
    let mut line = String::new();
    r.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let mut req = Request { method: parts.next().unwrap_or_default().into(), path: parts.next().unwrap_or("/").split('?').next().unwrap_or("/").into(), host: String::new(), origin: String::new(), token: String::new(), funnel: false, body: vec![] };
    let mut length = 0;
    loop {
        let mut h = String::new();
        if r.read_line(&mut h)? == 0 || h.trim().is_empty() {
            break;
        }
        let Some((k, v)) = h.split_once(':') else { continue };
        let v = v.trim().to_string();
        match k.trim().to_ascii_lowercase().as_str() {
            "host" => req.host = v,
            "origin" => req.origin = v,
            TOKEN => req.token = v,
            "tailscale-funnel-request" => req.funnel = true,
            "content-length" => length = v.parse().context("a bad length")?,
            _ => {}
        }
    }
    ensure!(length <= MAX_BODY, "too long");
    req.body = vec![0; length];
    r.read_exact(&mut req.body)?;
    Ok(req)
}

fn respond(mut s: &TcpStream, status: &str, kind: &str, body: &[u8]) -> Result<()> {
    write!(
        s,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\
         Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    s.write_all(body)?;
    Ok(())
}

fn answer(s: &TcpStream, status: &str, v: &Value) -> Result<()> {
    respond(s, status, "application/json", v.to_string().as_bytes())
}

/// Whether a `Host` header names this server: the address it listens on, or `localhost` for a
/// loopback address, with the same port.
fn host_allowed(host: &str, addr: &std::net::SocketAddr) -> bool {
    let port = addr.port().to_string();
    let Some((name, p)) = host.rsplit_once(':') else { return false };
    if p != port {
        return false;
    }
    let name = name.trim_start_matches('[').trim_end_matches(']');
    name == addr.ip().to_string() || (addr.ip().is_loopback() && name == "localhost")
}

/// Whether a request is for this server, and from its own page if from a page at all. `name` is the one
/// other name it answers to: that of a proxy on this machine which takes HTTPS for it (Tailscale).
fn for_us(host: &str, origin: &str, addr: &SocketAddr, name: Option<&str>) -> bool {
    let from = |site: String| origin.is_empty() || origin.eq_ignore_ascii_case(&site);
    if host_allowed(host, addr) {
        return from(format!("http://{host}"));
    }
    name.is_some_and(|n| host.strip_suffix(":443").unwrap_or(host).eq_ignore_ascii_case(n) && from(format!("https://{n}")))
}

/// Whether a text is the full name of a machine, such as `box.tail1234.ts.net`.
fn is_name(s: &str) -> bool {
    s.contains('.') && s.len() < 254 && s.parse::<std::net::IpAddr>().is_err() && s.split('.').all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
}

/// The product's token: made once, readable by its owner only.
pub fn token(cfg: &Config, new: bool) -> Result<String> {
    let p = cfg.state_dir().join("web-token");
    if !new
        && let Ok(t) = std::fs::read_to_string(&p)
        && t.trim().len() == 64
    {
        return Ok(t.trim().to_string());
    }
    std::fs::create_dir_all(cfg.state_dir())?;
    let mut b = [0u8; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut b)?;
    let t: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let _ = std::fs::remove_file(&p);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&p)?.write_all(t.as_bytes())?;
    Ok(t)
}

/// Compare in a time that does not tell how much was right.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// The slow part of the state, kept until the product changes: what waits for the owner and what is next.
#[derive(Default)]
struct Cache {
    world: String,
    slow: Value,
}

fn slow(cfg: &Config) -> Value {
    let all = crate::gaps::elements(&cfg.model_dir());
    let name = |id: &str| all.iter().find(|e| e.id == id).and_then(|e| e.front["name"].as_str()).unwrap_or_default().to_string();
    let mut questions = Vec::new();
    // On a finished item as well: a question outlives the work that met it.
    for e in &all {
        for q in e.front["questions"].as_array().into_iter().flatten().filter(|q| q["status"] == "open") {
            questions.push(json!({"item": e.id, "name": e.front["name"], "id": q["id"], "text": q["text"], "recommended": q["recommended"], "finished": e.front["status"] == "done"}));
        }
    }
    let branches = git(&cfg.root, &["for-each-ref", "--no-merged", "HEAD", "--format=%(refname:short)", "refs/heads/hobsmith/"]).unwrap_or_default();
    let held: Vec<Value> = branches
        .lines()
        .filter_map(|b| {
            let item = b.strip_prefix("hobsmith/")?;
            let e = all.iter().find(|e| e.id == item).filter(|e| e.front["status"] != "done")?;
            let message = git(&cfg.root, &["log", "-1", "--format=%b", b]).ok()?;
            let stat = git(&cfg.root, &["diff", "--shortstat", &format!("{b}^"), b]).unwrap_or_default();
            Some(json!({"item": item, "name": e.front["name"], "message": message.trim(), "stat": stat.trim()}))
        })
        .collect();
    let next: Vec<Value> = crate::model::ModelClient::start(&cfg.model_dir())
        .and_then(|mut c| crate::drive::actions(cfg, &mut c))
        .unwrap_or_default()
        .into_iter()
        .filter_map(|a| match a {
            crate::decide::Action::Drive { item, name, kind, priority } => Some(json!({"item": item, "name": name, "kind": kind, "priority": priority})),
            crate::decide::Action::Plan { item, name, .. } => Some(json!({"item": item, "name": name, "kind": "planning"})),
            _ => None,
        })
        .collect();
    let kept: Vec<Value> = crate::walk::Walk::kept(cfg).iter().map(|w| json!({"item": w.item, "name": name(&w.item)})).collect();
    let names: serde_json::Map<String, Value> = all.iter().filter(|e| e.front["type"] == "PlanningItem").map(|e| (e.id.clone(), e.front["name"].clone())).collect();
    let done: Vec<&str> = all.iter().filter(|e| e.front["status"] == "done").map(|e| e.id.as_str()).collect();
    json!({"health": crate::results::health(cfg), "questions": questions, "held": held, "next": next, "kept": kept, "names": names, "done": done})
}

fn state(cfg: &Config, cache: &Mutex<Cache>) -> Result<Value> {
    let world = crate::drive::world(cfg);
    let mut slow_part = {
        let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
        if c.world != world {
            *c = Cache { slow: slow(cfg), world };
        }
        c.slow.clone()
    };
    let f = crate::watch::fold(cfg)?;
    let beat: Value = std::fs::read(crate::lock::heartbeat_path(cfg)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
    let driver = crate::lock::driver(cfg);
    let now = crate::lock::epoch_now();
    let runs: Vec<Value> = if driver.is_none() { vec![] } else { beat["runs"].as_array().cloned().unwrap_or_default() };
    let names = slow_part["names"].take();
    let running: Vec<Value> = runs
        .iter()
        .map(|r| {
            let id = r["item"].as_str().unwrap_or_default();
            let st = f.items.get(id);
            json!({
                "item": id, "name": names[id], "node": r["node"], "minutes": now.saturating_sub(r["started"].as_u64().unwrap_or(now)) / 60,
                "flow": crate::flow::of(cfg, id).ok().flatten(),
                "last": st.and_then(|s| s.last_agent.clone()), "attempts": st.map(|s| s.attempts.len()),
            })
        })
        .collect();
    // What is running is neither held nor waiting to start.
    let busy = |v: &Value| runs.iter().any(|r| r["item"] == v["item"]);
    for k in ["held", "next", "kept"] {
        if let Some(a) = slow_part[k].as_array_mut() {
            a.retain(|v| !busy(v));
        }
    }
    // Finished: done, or given up; not what paused, waits or goes on.
    let done = slow_part["done"].take();
    let over = |s: &&crate::watch::ItemState| {
        let o = s.outcome.as_ref().and_then(|o| o["outcome"].as_str()).unwrap_or_default();
        done.as_array().is_some_and(|d| d.iter().any(|i| i == s.item.as_str())) || matches!(o, "dropped" | "exhausted" | "error")
    };
    let mut recent: Vec<_> = f.items.values().filter(over).collect();
    recent.sort_by_key(|s| std::cmp::Reverse(s.last_seq));
    let recent: Vec<Value> = recent.iter().take(8).map(|s| json!({"item": s.item, "name": names[&s.item], "outcome": s.outcome.clone().unwrap_or_else(|| json!({"outcome": "passed"}))})).collect();
    if let Some(o) = slow_part.as_object_mut() {
        o.remove("names");
        o.remove("done");
    }
    let waiting = crate::plugin::waiting(cfg);
    let deeds: Vec<Value> = waiting.iter().map(|d| json!({"id": d.id, "action": d.action, "task": d.task, "note": d.note, "input": d.input, "fields": crate::plugin::fields(cfg, d)})).collect();
    // One that waits for a person is shown there, and not as running.
    let tasks: Vec<Value> = crate::task::under_way(cfg).iter().filter(|t| t.deed.is_none_or(|id| !waiting.iter().any(|d| d.id == id))).filter_map(|t| t.calls.last().map(|c| json!({"task": c.task, "node": c.node}))).collect();
    let mode = control::mode(cfg);
    let mut out = json!({"product": cfg.project.product.name, "driver": driver, "mode": mode, "running": running, "recent": recent, "tasks": tasks, "deeds": deeds});
    if let (Some(o), Some(s)) = (out.as_object_mut(), slow_part.as_object()) {
        o.extend(s.clone());
    }
    Ok(out)
}

/// An item's text, and the change of its waiting result.
fn item(cfg: &Config, id: &str) -> Result<Option<Value>> {
    let Some(e) = crate::gaps::elements(&cfg.model_dir()).into_iter().find(|e| e.id == id) else { return Ok(None) };
    let diff = crate::drive::review_pending(&cfg.root, id).and_then(|b| git(&cfg.root, &["diff", "--no-ext-diff", "--no-textconv", &format!("{b}^"), &b]).ok()).map(|mut d| {
        if d.len() > MAX_DIFF {
            let end = (0..=MAX_DIFF).rev().find(|i| d.is_char_boundary(*i)).unwrap_or(0);
            d.truncate(end);
            d.push_str("\n… (cut here; see the branch for the rest)");
        }
        d
    });
    Ok(Some(json!({"item": id, "name": e.front["name"], "status": e.front["status"], "text": e.body.trim(), "diff": diff})))
}

/// The most events of an item that are sent at once: the newest.
const MAX_EVENTS: usize = 3000;

/// What the agents said and did on an item after event `from`, and what came of it. Only what the page shows.
fn log(cfg: &Config, id: &str, from: u64) -> Result<Value> {
    let all = crate::events::of_item(&crate::watch::events_path(cfg), id, from)?;
    let last = all.last().and_then(|e| e["seq"].as_u64()).unwrap_or(from);
    let mut events: Vec<Value> = all
        .into_iter()
        .filter_map(|e| {
            let keep: &[&str] = match e["type"].as_str()? {
                "agent" => &["what", "tool", "target", "status", "summary", "text", "tokens"],
                "attempt_start" => &["model"],
                "attempt_end" => &["exit"],
                "handover" => &["tokens", "text"],
                "check" => &["check", "verdict"],
                "review" => &["verdict", "findings"],
                "item_start" => &["kind"],
                "item_end" => &["outcome", "reason"],
                _ => return None,
            };
            let mut v = json!({"seq": e["seq"], "type": e["type"], "time": e["at"].as_str().map(crate::events::local_time)});
            for k in keep.iter().chain(&["role", "attempt"]).filter(|k| !e[**k].is_null()) {
                v[*k] = e[*k].clone();
            }
            Some(v)
        })
        .collect();
    let cut = events.len().saturating_sub(MAX_EVENTS);
    events.drain(..cut);
    Ok(json!({"events": events, "last": last, "cut": cut}))
}

/// Do what the page asks: a decision, by the owner this server was started for, or a pause.
fn decide(cfg: &Config, by: &str, body: &[u8]) -> Result<control::Reply> {
    let mut v: Value = serde_json::from_slice(body).context("not JSON")?;
    let ok = |text: &str| Ok(control::Reply { ok: true, text: text.into() });
    match v["do"].as_str() {
        Some("pause") => {
            control::set_mode(cfg, Some(Mode::Pause))?;
            return ok("Paused: running items stop after their current step");
        }
        Some("resume") => {
            control::set_mode(cfg, None)?;
            return ok("Resumed");
        }
        Some("allow" | "refuse") => {
            let id = v["deed"].as_i64().context("which action?")?;
            return ok(&crate::plugin::answer(cfg, id, v["do"] == "allow", by, v["text"].as_str().unwrap_or_default().trim())?);
        }
        Some("answer" | "accept" | "send-back" | "priority" | "note") => {}
        other => bail!("`{}` is not something this page may ask for", other.unwrap_or_default()),
    }
    // Who decides is not for the page to say.
    v["by"] = json!(by);
    let d: Decision = serde_json::from_value(v).context("this decision is not whole")?;
    if let Decision::Answer { text, .. } | Decision::SendBack { text, .. } | Decision::Note { text, .. } = &d
        && text.trim().is_empty()
    {
        bail!("say something first");
    }
    control::decide(cfg, &d, Duration::from_secs(60))
}

fn handle(cfg: &Config, stream: TcpStream, addr: &SocketAddr, name: Option<&str>, token: &str, by: &str, cache: &Mutex<Cache>) -> Result<()> {
    let req = read_request(&stream)?;
    // A name of another site's that points here is not answered, nor a page of another site.
    if req.funnel || !for_us(&req.host, &req.origin, addr, name) {
        return respond(&stream, "403 Forbidden", "text/plain", b"this server answers only requests addressed to it\n");
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => return respond(&stream, "200 OK", "text/html; charset=utf-8", PAGE.as_bytes()),
        ("GET", "/app.js") => return respond(&stream, "200 OK", "text/javascript; charset=utf-8", SCRIPT.as_bytes()),
        ("GET", "/app.css") => return respond(&stream, "200 OK", "text/css; charset=utf-8", STYLE.as_bytes()),
        ("GET", "/hob.svg") => return respond(&stream, "200 OK", "image/svg+xml", HOB.as_bytes()),
        _ => {}
    }
    if !same(&req.token, token) {
        std::thread::sleep(Duration::from_millis(300));
        return answer(&stream, "401 Unauthorized", &json!({"error": "the token is missing or wrong"}));
    }
    let failed = |e: anyhow::Error| answer(&stream, "500 Internal Server Error", &json!({"error": format!("{e:#}")}));
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/api/state") => state(cfg, cache).map_or_else(failed, |v| answer(&stream, "200 OK", &v)),
        ("GET", p) if p.starts_with("/api/item/") => match item(cfg, &p[10..]) {
            Ok(Some(v)) => answer(&stream, "200 OK", &v),
            Ok(None) => answer(&stream, "404 Not Found", &json!({"error": "no such item"})),
            Err(e) => failed(e),
        },
        ("GET", p) if p.starts_with("/api/tech/") => match crate::flow::full(cfg, &p[10..]) {
            Ok(Some(v)) => answer(&stream, "200 OK", &v),
            Ok(None) => answer(&stream, "404 Not Found", &json!({"error": "it has not run"})),
            Err(e) => failed(e),
        },
        ("GET", p) if p.starts_with("/api/flow/") => match crate::flow::of(cfg, &p[10..]) {
            Ok(Some(v)) => answer(&stream, "200 OK", &v),
            Ok(None) => answer(&stream, "404 Not Found", &json!({"error": "it has not run"})),
            Err(e) => failed(e),
        },
        ("GET", "/api/road") => match state(cfg, cache) {
            Ok(s) => {
                let ids = |k: &str| s[k].as_array().into_iter().flatten().filter_map(|x| x["item"].as_str().map(str::to_string)).collect::<Vec<_>>();
                answer(&stream, "200 OK", &crate::road::of(cfg, &ids("running"), &ids("next"), &s["tasks"].as_array().into_iter().flatten().filter_map(|t| t["task"].as_str().map(str::to_string)).collect::<Vec<_>>()))
            }
            Err(e) => failed(e),
        },
        // /api/log/<item>/<the last event the page has>
        ("GET", p) if p.starts_with("/api/log/") => match p[9..].split_once('/').and_then(|(id, n)| Some((id, n.parse().ok()?))) {
            Some((id, from)) => log(cfg, id, from).map_or_else(failed, |v| answer(&stream, "200 OK", &v)),
            None => answer(&stream, "404 Not Found", &json!({"error": "not found"})),
        },
        ("POST", "/api/decide") => {
            let r = decide(cfg, by, &req.body).unwrap_or_else(|e| control::Reply { ok: false, text: format!("{e:#}") });
            eprintln!("hobsmith web: {}{}", if r.ok { "" } else { "refused: " }, r.text);
            answer(&stream, if r.ok { "200 OK" } else { "409 Conflict" }, &json!({"ok": r.ok, "text": r.text}))
        }
        _ => answer(&stream, "404 Not Found", &json!({"error": "not found"})),
    }
}

/// The program this process was started from, when another file has taken its place since.
fn replaced() -> Option<std::path::PathBuf> {
    let now = std::fs::read_link("/proc/self/exe").ok()?;
    let path = std::path::PathBuf::from(now.to_str()?.strip_suffix(" (deleted)")?);
    path.is_file().then_some(path)
}

/// Serve the page until stopped. `by` is who decides on it; `name`, a name it also answers to (`for_us`).
pub fn serve(load: impl Fn() -> Result<Config> + Send + Sync + 'static, addr: &str, name: Option<&str>, by: &str, new_token: bool) -> Result<()> {
    let cfg = load()?;
    let addrs: Vec<SocketAddr> = std::net::ToSocketAddrs::to_socket_addrs(addr).with_context(|| format!("`{addr}` is not an address such as 127.0.0.1:7879"))?.collect();
    // The page decides, and speaks plain HTTP: it does not leave the machine.
    if addrs.is_empty() || !addrs.iter().all(|a| a.ip().is_loopback()) {
        bail!("`hobsmith web` listens on this machine only (127.0.0.1); `{addr}` can be reached from elsewhere");
    }
    if let Some(n) = name.filter(|n| !is_name(n)) {
        bail!("`{n}` is not the full name of a machine, such as box.tail1234.ts.net (no https://, no port)");
    }
    let token = token(&cfg, new_token)?;
    let listener = TcpListener::bind(addrs.as_slice()).with_context(|| format!("listening on {addr}"))?;
    let local = listener.local_addr()?;
    let other = name.map(|n| format!("\nor, through the proxy for it, https://{n}/#{token}")).unwrap_or_default();
    // Whoever started this may read the first line and close the pipe: the page goes on all the same.
    let hello = format!("Open http://{local}/#{token}{other}\n\nThe address holds the token; whoever has it can decide as {by}. Stop with Ctrl-C.\n");
    let _ = std::io::Write::write_all(&mut std::io::stdout(), hello.as_bytes());
    std::io::stdout().flush()?;
    let shared = Arc::new((load, token, by.to_string(), Mutex::new(Cache::default()), name.map(str::to_string)));
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if let Some(new) = replaced() {
            // An older page server cannot read the configuration that a newer Hobsmith knows. The browser asks again.
            drop(stream);
            eprintln!("hobsmith web: Hobsmith was replaced by another version; starting that");
            let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).filter(|a| a != "--new-token").collect();
            let e = std::os::unix::process::CommandExt::exec(std::process::Command::new(new).args(args));
            bail!("starting the new version: {e}");
        }
        let s = shared.clone();
        std::thread::spawn(move || {
            // The configuration may have changed since the start; one that does not load is reported.
            match s.0() {
                Ok(cfg) => drop(handle(&cfg, stream, &local, s.4.as_deref(), &s.1, &s.2, &s.3)),
                Err(e) => drop(respond(&stream, "500 Internal Server Error", "text/plain", format!("{e:#}\n").as_bytes())),
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_requests_addressed_here_are_answered() {
        let a: std::net::SocketAddr = "127.0.0.1:7878".parse().unwrap();
        assert!(host_allowed("127.0.0.1:7878", &a));
        assert!(host_allowed("localhost:7878", &a));
        assert!(!host_allowed("evil.example:7878", &a));
        assert!(!host_allowed("localhost:80", &a));
        assert!(!host_allowed("", &a));
    }

    #[test]
    fn one_more_name_is_answered_and_only_for_its_own_page() {
        let a: SocketAddr = "127.0.0.1:7879".parse().unwrap();
        let n = Some("box.tail1.ts.net");
        assert!(for_us("127.0.0.1:7879", "http://127.0.0.1:7879", &a, None) && for_us("localhost:7879", "", &a, n));
        assert!(for_us("box.tail1.ts.net", "https://box.tail1.ts.net", &a, n) && for_us("Box.tail1.ts.net:443", "", &a, n));
        assert!(!for_us("box.tail1.ts.net", "", &a, None), "not unless it was asked for");
        for (host, origin) in [("box.tail1.ts.net", "http://box.tail1.ts.net"), ("box.tail1.ts.net", "https://evil.example"), ("evil.box.tail1.ts.net", ""), ("box.tail1.ts.net.evil.example", ""), ("box.tail1.ts.net:80", ""), ("127.0.0.1:7879", "https://box.tail1.ts.net")] {
            assert!(!for_us(host, origin, &a, n), "{host} {origin}");
        }
        assert!(is_name("box.tail1.ts.net") && !["https://box.ts.net", "box", "box.ts.net:443", "*.ts.net", "100.1.2.3", "a..b"].iter().any(|n| is_name(n)));
    }

    #[test]
    fn tokens_are_compared_whole() {
        assert!(same("abc", "abc") && !same("abc", "abd") && !same("abc", "ab") && !same("", "abc"));
    }

    #[test]
    fn the_page_brings_nothing_from_elsewhere_and_shows_text_as_text() {
        // Agents write what the page shows; it never becomes markup.
        assert!(!SCRIPT.contains("innerHTML") && !SCRIPT.contains("insertAdjacentHTML") && !SCRIPT.contains("eval("));
        for f in [PAGE, STYLE] {
            assert!(!f.contains("http://") && !f.contains("https://"));
        }
        assert!(!PAGE.contains("<script>") && !PAGE.contains(" style=") && !PAGE.contains("onclick"), "the policy forbids inline code");
    }
}
