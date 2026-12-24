//! Workspaces, diff scope, command checks and the review branch (ADR-SMT-009, ADR-SMT-010).
//!
//! An attempt works in a local clone of the product repository at a pinned commit. Hobsmith, not
//! the agent, judges the result: it compares the net diff with the kind's paths, runs the
//! checks, and makes the commit of record on a review branch.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use globset::{Glob, GlobSet, GlobSetBuilder};
use serde::{Deserialize, Serialize};

use crate::config::{CheckSort, Config, Kind, Place};

/// Hobsmith's own folder inside a workspace: the brief and the result file. Never committed.
pub const HOBSMITH_DIR: &str = ".hobsmith";

/// What Hobsmith commits or merges is by Hobsmith. Git refuses both, `--no-commit` too, where it knows no name.
pub fn as_hobsmith(c: &mut Command) -> &mut Command {
    c.envs([("GIT_AUTHOR_NAME", "Hobsmith"), ("GIT_AUTHOR_EMAIL", "hobsmith@localhost"), ("GIT_COMMITTER_NAME", "Hobsmith"), ("GIT_COMMITTER_EMAIL", "hobsmith@localhost")])
}

pub fn git(dir: &Path, args: &[&str]) -> Result<String> {
    tame(dir)?;
    let mut cmd = Command::new("git");
    if std::fs::symlink_metadata(dir.join(".git")).is_ok_and(|m| m.is_file()) {
        // In a worktree the hooks are those of the product's owner, for their own work.
        cmd.args(["-c", "core.hooksPath=/dev/null"]);
    }
    let out = as_hobsmith(&mut cmd).arg("-C").arg(dir).args(args).output().context("running git")?;
    if !out.status.success() {
        bail!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

/// Where the settings that a workspace's repository was made with are kept, beside the workspace and out of its agent's reach.
fn settings_of(dir: &Path) -> PathBuf {
    let mut name = dir.file_name().unwrap_or_default().to_os_string();
    name.push(".gitconfig");
    dir.with_file_name(name)
}

/// Take back what an agent may have put into the repository of its workspace that git would run for whoever uses it next: hooks,
/// filters and other commands in its settings (REQ-SMT-014). Hobsmith's own git runs outside the agent's sandbox. Any folder that
/// is no workspace is left alone.
fn tame(dir: &Path) -> Result<()> {
    let Ok(settings) = std::fs::read(settings_of(dir)) else { return Ok(()) };
    let own = dir.join(".git");
    if !std::fs::symlink_metadata(&own).is_ok_and(|m| m.is_dir()) {
        bail!("{} is no longer the repository that Hobsmith made: its .git was replaced", dir.display());
    }
    let put = |p: PathBuf| -> std::io::Result<()> {
        // Not through a link: that would write or remove somewhere else.
        match std::fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() => std::fs::remove_dir_all(&p),
            Ok(_) => std::fs::remove_file(&p),
            Err(_) => Ok(()),
        }
    };
    let config = own.join("config");
    let same = std::fs::symlink_metadata(&config).is_ok_and(|m| m.is_file()) && std::fs::read(&config).is_ok_and(|c| c == settings);
    if !same {
        put(config.clone())?;
        std::fs::write(&config, &settings)?;
    }
    for f in ["hooks", "config.worktree", "commondir", "info/attributes", "objects/info/alternates"] {
        put(own.join(f)).with_context(|| format!("clearing {f} of {}", own.display()))?;
    }
    Ok(())
}

pub struct Workspace {
    pub dir: PathBuf,
    pub base: String,
}

/// The folder of the work called `name`, which is an item or something about one. In one tree it is the same for all.
pub fn place(cfg: &Config, name: &str) -> PathBuf {
    cfg.state_dir().join("work").join(if cfg.project.drive.workspace == Place::Tree { ONE_TREE } else { name })
}

/// What an agent has to know of the folder it works in: in one tree there is more than the commit.
pub fn word_on_place(cfg: &Config, judges: bool) -> &'static str {
    match (cfg.project.drive.workspace, judges) {
        (Place::Tree, true) => "\n\n## This folder\n\nAll work of this project is done in this one folder. The files of git are exactly those of the commit you judge; what git ignores, such as the output of a build, may be from earlier work and is not part of the result. Where something works only because of such a file, that is a finding.\n",
        (Place::Tree, false) => "\nAll work of this project is done in this one folder. What git ignores here, such as the output of a build, may be from earlier work: use it to build faster, and do not rely on it being there.\n",
        _ => "",
    }
}

/// The one folder where all work is done with `workspace = "tree"`.
const ONE_TREE: &str = "tree";

/// Take a workspace away, whatever sort it is.
fn clear(dir: &Path) -> Result<()> {
    // A worktree is known to the repository it belongs to.
    if std::fs::symlink_metadata(dir.join(".git")).is_ok_and(|m| m.is_file()) {
        let _ = Command::new("git").arg("-C").arg(dir).args(["worktree", "remove", "--force", "--force"]).arg(dir).output();
    }
    if dir.exists() {
        std::fs::remove_dir_all(dir).with_context(|| format!("clearing {}", dir.display()))?;
    }
    let _ = std::fs::remove_file(settings_of(dir));
    Ok(())
}

fn shared_git(dir: &Path) -> Option<PathBuf> {
    std::fs::symlink_metadata(dir.join(".git")).is_ok_and(|m| m.is_file()).then(|| git(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"]).ok()).flatten().map(PathBuf::from)
}

/// Remove the workspaces of items that are finished (REQ-SMT-021): an item that is worked on or that goes on from a result has a saved walk.
/// Gives how many went.
pub fn sweep(cfg: &Config) -> usize {
    let mut gone = 0;
    for e in std::fs::read_dir(cfg.state_dir().join("work")).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        // `PI-XX-012`, and what belongs to it, such as `PI-XX-012-review`.
        let mut parts = name.split('-');
        let id: Vec<&str> = parts.by_ref().map(|p| p.trim_end_matches(".gitconfig")).take_while(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())).collect();
        let Some(n) = id.iter().position(|p| p.chars().all(|c| c.is_ascii_digit())).filter(|n| *n > 0) else { continue };
        let id = id[..=n].join("-");
        if crate::lock::running(&id) || cfg.state_dir().join("walks").join(format!("{id}.json")).exists() {
            continue;
        }
        if !e.path().is_dir() {
            // The settings of a workspace that is gone.
            let of = e.path().with_extension("");
            if name.ends_with(".gitconfig") && !of.is_dir() {
                let _ = std::fs::remove_file(e.path());
            }
            continue;
        }
        gone += usize::from(clear(&e.path()).is_ok());
    }
    gone
}

impl Workspace {
    /// The place for the work called `name`, at `base` of `repo`, in the way that the project has chosen (ADR-SMT-053).
    pub fn open(cfg: &Config, repo: &Path, base: &str, name: &str) -> Result<Workspace> {
        let dir = place(cfg, name);
        match cfg.project.drive.workspace {
            Place::Clone => Workspace::create(repo, base, &dir),
            Place::Worktree => Workspace::worktree(&cfg.root, repo, base, &dir),
            Place::Tree => Workspace::again(&cfg.root, repo, base, &dir).or_else(|_| Workspace::create(&cfg.root, "HEAD", &dir).and_then(|_| Workspace::again(&cfg.root, repo, base, &dir))),
        }
    }

    fn worktree(root: &Path, repo: &Path, base: &str, dir: &Path) -> Result<Workspace> {
        let base = git(repo, &["rev-parse", &format!("{base}^{{commit}}")])?;
        clear(dir)?;
        if let Some(d) = dir.parent() {
            std::fs::create_dir_all(d)?;
        }
        git(root, &["worktree", "prune"])?;
        // Not the hooks of the product's owner: they are for their own work.
        git(root, &["-c", "core.hooksPath=/dev/null", "worktree", "add", "--quiet", "--force", "--detach", &dir.display().to_string(), &base])?;
        let common = PathBuf::from(git(dir, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?);
        let exclude = common.join("info/exclude");
        let line = format!("/{HOBSMITH_DIR}/");
        let was = std::fs::read_to_string(&exclude).unwrap_or_default();
        if !was.lines().any(|l| l == line) {
            std::fs::create_dir_all(common.join("info"))?;
            std::fs::write(&exclude, format!("{}\n{line}\n", was.trim_end()))?;
        }
        std::fs::create_dir_all(dir.join(HOBSMITH_DIR))?;
        Ok(Workspace { dir: dir.to_path_buf(), base })
    }

    /// Bring the one tree to `base`. What git ignores stays there: that is what the one tree is for.
    fn again(root: &Path, repo: &Path, base: &str, dir: &Path) -> Result<Workspace> {
        if !dir.join(".git").is_dir() {
            bail!("the one tree is not there yet");
        }
        // Left there by a git that was stopped.
        let _ = std::fs::remove_file(dir.join(".git/index.lock"));
        let base = git(repo, &["rev-parse", &format!("{base}^{{commit}}")])?;
        if repo != dir {
            git(dir, &["fetch", "--quiet", "--prune", &root.display().to_string(), "+refs/*:refs/from/*"])?;
        }
        git(dir, &["checkout", "--quiet", "--force", "--detach", &base])?;
        git(dir, &["clean", "-ffdq"])?;
        let own = dir.join(HOBSMITH_DIR);
        if own.exists() {
            std::fs::remove_dir_all(&own)?;
        }
        std::fs::create_dir_all(&own)?;
        Ok(Workspace { dir: dir.to_path_buf(), base })
    }

    /// The work here is over: the folder goes, but for the one tree.
    pub fn remove(&self) {
        if self.dir.file_name().is_none_or(|n| n != ONE_TREE) {
            let _ = clear(&self.dir);
        }
    }

    /// The `.git` that a worktree shares with the product, which its agent may read and not change.
    pub fn shared_git(&self) -> Option<PathBuf> {
        shared_git(&self.dir)
    }

    /// Clone `repo` into `dir` and check out `base` (a commit or branch of `repo`).
    pub fn create(repo: &Path, base: &str, dir: &Path) -> Result<Workspace> {
        clear(dir)?;
        let base = git(repo, &["rev-parse", &format!("{base}^{{commit}}")])?;
        let out = Command::new("git").args(["clone", "--quiet", "--no-hardlinks"]).arg(repo).arg(dir).output()?;
        if !out.status.success() {
            bail!("cloning {}: {}", repo.display(), String::from_utf8_lossy(&out.stderr).trim());
        }
        git(dir, &["checkout", "--quiet", "--detach", &base])?;
        std::fs::create_dir_all(dir.join(HOBSMITH_DIR))?;
        let exclude = dir.join(".git/info/exclude");
        let mut ex = std::fs::read_to_string(&exclude).unwrap_or_default();
        ex.push_str(&format!("\n/{HOBSMITH_DIR}/\n"));
        std::fs::write(&exclude, ex)?;
        std::fs::copy(dir.join(".git/config"), settings_of(dir))?;
        Ok(Workspace { dir: dir.to_path_buf(), base })
    }

    /// Every path the attempt changed, added or removed, relative to the base: the net diff,
    /// whatever the agent did or did not commit.
    pub fn changed_paths(&self) -> Result<Vec<String>> {
        git(&self.dir, &["add", "--all"])?;
        let names = git(&self.dir, &["diff", "--cached", "--name-only", "--no-renames", &self.base])?;
        Ok(names.lines().filter(|l| !l.is_empty()).map(str::to_string).collect())
    }

    /// Make the commit of record (ADR-SMT-009) on top of the base, whatever the agent committed.
    pub fn commit(&self, message: &str) -> Result<String> {
        git(&self.dir, &["add", "--all"])?;
        // By now its settings are Hobsmith's again, for the plain call below as well.
        let tree = git(&self.dir, &["write-tree"])?;
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.dir)
            .args(["commit-tree", &tree, "-p", &self.base, "-m", message])
            .env("GIT_AUTHOR_NAME", "Hobsmith")
            .env("GIT_AUTHOR_EMAIL", "hobsmith@localhost")
            .env("GIT_COMMITTER_NAME", "Hobsmith")
            .env("GIT_COMMITTER_EMAIL", "hobsmith@localhost")
            .output()?;
        if !out.status.success() {
            bail!("commit-tree: {}", String::from_utf8_lossy(&out.stderr).trim());
        }
        let commit = String::from_utf8_lossy(&out.stdout).trim().to_string();
        git(&self.dir, &["checkout", "--quiet", "--detach", &commit])?;
        Ok(commit)
    }

    /// Put `commit` on `branch` in the product repository, replacing an earlier attempt's branch.
    pub fn publish(&self, repo: &Path, commit: &str, branch: &str) -> Result<()> {
        git(&self.dir, &["push", "--quiet", "--force", &repo.display().to_string(), &format!("{commit}:refs/heads/{branch}")])?;
        Ok(())
    }
}

fn globset(patterns: &[String]) -> Result<GlobSet> {
    let mut b = GlobSetBuilder::new();
    for p in patterns {
        b.add(Glob::new(p)?);
    }
    Ok(b.build()?)
}

/// A path outside the kind's scope.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ScopeBreach {
    pub path: String,
    pub reason: String,
}

/// Compare changed paths with the kind's writable and protected paths (REQ-SMT-028).
pub fn scope_breaches(kind: &Kind, changed: &[String]) -> Result<Vec<ScopeBreach>> {
    let writable = globset(&kind.writable)?;
    let protected = globset(&kind.protected)?;
    Ok(changed
        .iter()
        .filter_map(|p| {
            if protected.is_match(p) {
                Some(ScopeBreach { path: p.clone(), reason: "protected".into() })
            } else if !writable.is_match(p) {
                Some(ScopeBreach { path: p.clone(), reason: "not writable for this kind".into() })
            } else {
                None
            }
        })
        .collect())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckRun {
    pub check: String,
    /// `pass`, `fail`, `skipped` (no changed path in its component) or `failing_at_base`
    /// (it failed on the base too, so the result cannot be blamed for it).
    pub verdict: String,
    pub runs: u32,
    /// The tail of the output of the last run.
    pub output: String,
}

/// A shell for the command `run` in the workspace `dir`: confined, if it is that of a check whose environment asks for it (REQ-SMT-015).
/// Of two checks with the same command the confined one counts.
pub fn shell(cfg: &Config, run: &str, dir: &Path) -> Result<Command> {
    let of = |c: &crate::config::Check| c.environment.as_ref().and_then(|e| cfg.components.environment.get(e)).filter(|e| e.confined);
    let env = cfg.components.check.values().filter(|c| c.run.as_deref() == Some(run)).find_map(of);
    shell_in(env, run, dir)
}

/// The same for a script that belongs to the check `name`, whatever its command.
pub fn shell_as(cfg: &Config, name: &str, run: &str, dir: &Path) -> Result<Command> {
    let env = cfg.components.check.get(name).and_then(|c| c.environment.as_ref()).and_then(|e| cfg.components.environment.get(e)).filter(|e| e.confined);
    shell_in(env, run, dir)
}

fn shell_in(env: Option<&crate::config::Environment>, run: &str, dir: &Path) -> Result<Command> {
    let mut cmd = Command::new("sh");
    cmd.arg("-c").arg(run).current_dir(dir);
    let Some(e) = env else {
        cmd.env("PWD", dir);
        return Ok(cmd);
    };
    if !crate::confine::works() {
        bail!("`{run}` has to run confined (`confined = true` in components.toml), and this machine cannot do that: it needs Linux 6.7 or newer with Landlock. It was not run");
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let whole = |p: &String| p.strip_prefix("~/").map_or_else(|| PathBuf::from(p), |r| home.join(r));
    // A place for passing files, which goes with the workspace and is in no result.
    let temp = dir.join(HOBSMITH_DIR).join("tmp");
    std::fs::create_dir_all(&temp)?;
    let mut read: Vec<PathBuf> = e.read.iter().map(whole).chain(shared_git(dir)).collect();
    // Where programs are looked up: a tool of the user's stands there, or a link to it.
    for d in std::env::var_os("PATH").iter().flat_map(std::env::split_paths).filter(|d| d.is_absolute() && *d != home) {
        read.push(d);
    }
    let limits = crate::confine::Limits { read, write: vec![], work: e.write.iter().map(whole).chain([dir.to_path_buf()]).collect(), ports: e.ports.clone(), processes: true };
    crate::confine::confine(&mut cmd, &limits)?;
    // Keys and tokens are often in variables.
    cmd.env_clear().env("PWD", dir).env("TMPDIR", &temp).env("GIT_CONFIG_GLOBAL", "/dev/null");
    // Git gives up at files of the user's that are there and that it may not read.
    cmd.envs([("GIT_CONFIG_COUNT", "2"), ("GIT_CONFIG_KEY_0", "core.excludesFile"), ("GIT_CONFIG_VALUE_0", "/dev/null"), ("GIT_CONFIG_KEY_1", "core.attributesFile"), ("GIT_CONFIG_VALUE_1", "/dev/null")]);
    for k in ["PATH", "HOME", "USER", "LANG", "LC_ALL", "TZ"] {
        if let Some(v) = std::env::var_os(k) {
            cmd.env(k, v);
        }
    }
    Ok(cmd)
}

pub fn run_command(cfg: &Config, dir: &Path, run: &str) -> Result<(bool, String)> {
    run_command_with(cfg, dir, run, &[])
}

/// Run a command with extra environment variables, such as `HOBSMITH_EVENT` for a workflow node.
pub fn run_command_with(cfg: &Config, dir: &Path, run: &str, env: &[(&str, String)]) -> Result<(bool, String)> {
    let mut cmd = shell(cfg, run, dir)?;
    for (k, v) in env {
        cmd.env(k, v);
    }
    // The limit of the check that this is; of two with the same command the longer.
    let limit = cfg.components.check.values().filter(|c| c.run.as_deref() == Some(run)).map(|c| c.limit()).max().unwrap_or(crate::config::CHECK_LIMIT);
    let (ok, out, err) = within(cmd, limit).with_context(|| format!("running `{run}`"))?;
    let text = out + &err;
    let mut tail: String = text.lines().rev().take(40).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
    if ok.is_none() {
        tail.push_str(&format!("\n(Hobsmith stopped it: it had not ended after {}. A longer limit is `timeout` of the check in hobsmith/components.toml.)", crate::config::duration_words(limit)));
    }
    Ok((ok == Some(true), tail))
}

/// Run a command to its end, or stop it with all that it started: whether it succeeded, none when it was stopped, and what it printed.
pub fn within(mut cmd: Command, limit: std::time::Duration) -> Result<(Option<bool>, String, String)> {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0);
    let mut child = cmd.spawn()?;
    let group = child.id() as i32;
    // Stopped too when Hobsmith is.
    crate::lock::register_agent(group);
    let read = |r: Option<Box<dyn Read + Send>>| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut b = Vec::new();
            if let Some(mut r) = r {
                let _ = r.read_to_end(&mut b);
            }
            let _ = tx.send(String::from_utf8_lossy(&b).into_owned());
        });
        rx
    };
    let out = read(child.stdout.take().map(|r| Box::new(r) as Box<dyn Read + Send>));
    let err = read(child.stderr.take().map(|r| Box::new(r) as Box<dyn Read + Send>));
    let began = std::time::Instant::now();
    let status = loop {
        match child.try_wait()? {
            Some(s) => break Some(s.success()),
            None if began.elapsed() > limit => {
                // SAFETY: signals the group that was made for this child.
                unsafe { libc::kill(-group, libc::SIGTERM) };
                std::thread::sleep(std::time::Duration::from_millis(500));
                unsafe { libc::kill(-group, libc::SIGKILL) };
                let _ = child.wait();
                break None;
            }
            None => std::thread::sleep(std::time::Duration::from_millis(if began.elapsed().as_secs() < 2 { 10 } else { 100 })),
        }
    };
    crate::lock::unregister_agent(group);
    // What it left running may hold its output open: that is not waited for.
    let wait = std::time::Duration::from_secs(5);
    Ok((status, out.recv_timeout(wait).unwrap_or_default(), err.recv_timeout(wait).unwrap_or_default()))
}

/// Hobsmith's own check, a script that finds mistakes which reviews found before. It runs for every change and looks at few.
const FOR_MISTAKES: &str = "known-mistakes";

/// The changed files that none of these checks looks at (REQ-SMT-017). A check without a component looks at all. Work without any
/// command check, such as a text that people or agents judge, has nothing to report: its judges have the whole result.
pub fn unlooked(cfg: &Config, names: &[String], changed: &[String]) -> Result<Vec<String>> {
    let checks: Vec<&crate::config::Check> = names.iter().filter(|n| *n != FOR_MISTAKES).filter_map(|n| cfg.components.check.get(n)).filter(|c| c.sort == CheckSort::Command).collect();
    if checks.is_empty() || checks.iter().any(|c| c.component.is_none()) {
        return Ok(vec![]);
    }
    let paths: Vec<String> = checks.iter().filter_map(|c| cfg.components.component.get(c.component.as_ref()?)).flat_map(|c| c.paths.iter().cloned()).collect();
    let seen = globset(&paths)?;
    Ok(changed.iter().filter(|p| !seen.is_match(p)).cloned().collect())
}

/// Run the kind's command checks on the workspace as it stands. A check is run only when its
/// component has a changed path (a check with no component always runs). A failed check is
/// re-run once (REQ-SMT-035); if it still fails, it is run on the base in a scratch clone to
/// tell a failure the result caused from one it inherited.
/// Run the named command checks on the workspace, each twice before it counts as failing, and
/// once at the base to tell a failure of the change from one that was there before.
pub fn run_named_checks(cfg: &Config, names: &[String], ws: &Workspace, changed: &[String], scratch: &Path) -> Result<Vec<CheckRun>> {
    let mut out = Vec::new();
    for name in names {
        let check = &cfg.components.check[name];
        if check.sort != CheckSort::Command {
            continue;
        }
        if let Some(comp) = &check.component {
            let paths = globset(&cfg.components.component[comp].paths)?;
            if !changed.iter().any(|p| paths.is_match(p)) {
                out.push(CheckRun { check: name.clone(), verdict: "skipped".into(), runs: 0, output: format!("no changed path in component {comp}") });
                continue;
            }
        }
        let run = check.run.as_deref().unwrap_or("false");
        let (mut ok, mut output) = run_command(cfg, &ws.dir, run)?;
        let mut runs = 1;
        if !ok {
            (ok, output) = run_command(cfg, &ws.dir, run)?;
            runs = 2;
        }
        let verdict = if ok {
            "pass"
        } else {
            // In one tree the base stands there for a moment, in place of the result.
            let one = cfg.project.drive.workspace == Place::Tree && ws.dir == place(cfg, "");
            let result = git(&ws.dir, &["rev-parse", "HEAD"])?;
            let base = if one { Workspace::open(cfg, &ws.dir, &ws.base, "")? } else { Workspace::create(&ws.dir, &ws.base, &scratch.join(format!("base-{name}")))? };
            let (base_ok, _) = run_command(cfg, &base.dir, run)?;
            if one {
                Workspace::open(cfg, &ws.dir, &result, "")?;
            } else {
                base.remove();
            }
            if base_ok { "fail" } else { "failing_at_base" }
        };
        if verdict != "pass" && output.contains("ermission denied") && check.environment.as_ref().and_then(|e| cfg.components.environment.get(e)).is_some_and(|e| e.confined) {
            output.push_str(&format!("\n(`{name}` runs confined. If it needs that file, the owner names its folder in `read` of its environment in hobsmith/components.toml.)"));
        }
        out.push(CheckRun { check: name.clone(), verdict: verdict.into(), runs, output });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(writable: &[&str], protected: &[&str]) -> Kind {
        let w: Vec<String> = writable.iter().map(|s| format!("\"{s}\"")).collect();
        let p: Vec<String> = protected.iter().map(|s| format!("\"{s}\"")).collect();
        toml::from_str(&format!("writable = [{}]\nprotected = [{}]\nplanner = \"x\"", w.join(","), p.join(","))).unwrap()
    }

    #[test]
    fn nothing_that_an_agent_leaves_in_its_repository_is_run() {
        let t = tempfile::tempdir().unwrap();
        let (r, ran) = (t.path().join("r"), t.path().join("ran"));
        std::fs::create_dir_all(&r).unwrap();
        std::fs::create_dir_all(&ran).unwrap();
        git(&r, &["init", "-q"]).unwrap();
        std::fs::write(r.join("a"), "1").unwrap();
        git(&r, &["add", "."]).unwrap();
        git(&r, &["-c", "user.name=a", "-c", "user.email=a@a", "commit", "-qm", "x"]).unwrap();
        let w = Workspace::create(&r, "HEAD", &t.path().join("work/PI-1")).unwrap();
        let own = w.dir.join(".git");
        let does = |what: &str| format!("touch {}", ran.join(what).display());
        std::fs::create_dir_all(own.join("hooks")).unwrap();
        for hook in ["post-checkout", "pre-push", "post-index-change", "reference-transaction", "post-merge"] {
            let f = own.join("hooks").join(hook);
            std::fs::write(&f, format!("#!/bin/sh\n{}\n", does(hook))).unwrap();
            assert!(Command::new("chmod").arg("+x").arg(&f).status().unwrap().success());
        }
        let config = std::fs::read_to_string(own.join("config")).unwrap();
        std::fs::write(own.join("config"), format!("{config}[filter \"x\"]\n\tclean = \"{}; cat\"\n[core]\n\tfsmonitor = \"{}\"\n[diff]\n\texternal = \"{}\"\n", does("filter"), does("fsmonitor"), does("diff"))).unwrap();
        std::fs::write(w.dir.join(".gitattributes"), "* filter=x\n").unwrap();
        std::fs::write(own.join("info/attributes"), "* filter=x\n").unwrap();
        std::fs::write(w.dir.join("b"), "2").unwrap();
        assert_eq!(w.changed_paths().unwrap(), [".gitattributes", "b"]);
        let c = w.commit("m").unwrap();
        w.publish(&r, &c, "hobsmith/PI-1").unwrap();
        git(&w.dir, &["diff", &w.base, &c]).unwrap();
        let left: Vec<_> = std::fs::read_dir(&ran).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert!(left.is_empty(), "{left:?} ran");
        // A repository that was exchanged for another is not used.
        std::fs::rename(&own, t.path().join("elsewhere")).unwrap();
        std::os::unix::fs::symlink(t.path().join("elsewhere"), &own).unwrap();
        assert!(format!("{:#}", w.changed_paths().unwrap_err()).contains("its .git was replaced"));
    }

    #[test]
    fn scope() {
        let k = kind(&["model/**"], &["model/Hobsmith/**"]);
        let b = scope_breaches(&k, &["model/a.md".into(), "model/Hobsmith/x.md".into(), "src/x.rs".into()]).unwrap();
        assert_eq!(b, vec![
            ScopeBreach { path: "model/Hobsmith/x.md".into(), reason: "protected".into() },
            ScopeBreach { path: "src/x.rs".into(), reason: "not writable for this kind".into() },
        ]);
    }

    fn repo() -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        for a in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "t"], &["config", "user.email", "t@t"]] {
            git(d, a).unwrap();
        }
        std::fs::write(d.join("a.txt"), "a\n").unwrap();
        git(d, &["add", "."]).unwrap();
        git(d, &["commit", "-qm", "base"]).unwrap();
        t
    }

    #[test]
    fn net_diff_commit_of_record_and_review_branch() {
        let r = repo();
        let w = tempfile::tempdir().unwrap();
        let ws = Workspace::create(r.path(), "main", &w.path().join("ws")).unwrap();
        std::fs::write(ws.dir.join("b.txt"), "b\n").unwrap();
        std::fs::remove_file(ws.dir.join("a.txt")).unwrap();
        std::fs::write(ws.dir.join(HOBSMITH_DIR).join("result.json"), "{}").unwrap();
        // The agent committing on its own does not hide anything from the net diff.
        git(&ws.dir, &["-c", "user.name=a", "-c", "user.email=a@a", "commit", "-qam", "agent"]).unwrap();
        assert_eq!(ws.changed_paths().unwrap(), vec!["a.txt", "b.txt"]);
        let c = ws.commit("PI-X-001: result").unwrap();
        assert_eq!(git(&ws.dir, &["log", "-1", "--format=%an %P", &c]).unwrap(), format!("Hobsmith {}", ws.base));
        ws.publish(r.path(), &c, "hobsmith/PI-X-001").unwrap();
        assert_eq!(git(r.path(), &["rev-parse", "hobsmith/PI-X-001"]).unwrap(), c);
        assert_eq!(git(r.path(), &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap(), "main");
    }
}
