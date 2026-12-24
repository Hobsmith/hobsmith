//! Driving an agent (ADR-SMT-013, ADR-SMT-005): a built brief in, an event stream and a result
//! file out. Hobsmith enforces the time and silence limits itself, keeps the raw event stream,
//! and judges the workspace, never the agent's own claim.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::Serialize;
use serde_json::Value;

use crate::journal::Usage;

/// How an attempt ended (ADR-SMT-005).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExitClass {
    Finished,
    Blocked,
    LimitReached,
    AgentError,
    InfraError,
}

impl ExitClass {
    pub fn as_str(self) -> &'static str {
        match self {
            ExitClass::Finished => "finished",
            ExitClass::Blocked => "blocked",
            ExitClass::LimitReached => "limit_reached",
            ExitClass::AgentError => "agent_error",
            ExitClass::InfraError => "infra_error",
        }
    }
}

/// Everything an adapter needs for one run.
#[derive(Debug, Clone)]
pub struct RunRequest {
    pub workdir: PathBuf,
    pub brief: String,
    pub model: String,
    pub time_limit: Duration,
    pub silence_limit: Duration,
    /// Where the agent is told to write its result file, inside `workdir`.
    pub result_path: PathBuf,
    /// Where the raw event stream is kept.
    pub log_path: PathBuf,
    /// The Syscribe model folder, relative to `workdir`, offered read-only to agents that can use it.
    pub model_dir: String,
    /// Folders outside the workspace the agent may read but never write (reference material).
    pub read_only_dirs: Vec<PathBuf>,
    /// The one network endpoint an agent that runs commands may reach (`host:port`), if any.
    pub endpoint: Option<String>,
    /// The containment's sandbox: `bwrap`, `ecosystem` (the agent's own), or `none` (the owner
    /// has chosen to run unconfined; 19 December 2026, PI-SMT-030).
    pub sandbox: String,
    /// The program to start, from the ecosystem's `program`; none for the adapter's default.
    pub program: Option<PathBuf>,
    /// A session of this agent to go on with, where the brief is its next message. Only for an adapter
    /// that keeps sessions.
    pub session: Option<String>,
    /// When to tell a session that has changed no file to begin writing (ADR-SMT-037).
    pub write_by: Option<Duration>,
    /// The tokens of context at which a session hands over to a fresh one (ADR-SMT-044). Only for an
    /// adapter that keeps sessions.
    pub hand_over_at: Option<u64>,
    /// The agent judges and writes its findings down as it goes: its note says what it looked at.
    pub judges: bool,
    /// The agent changes nothing and answers in its result file only: a planner or a scout. That file is
    /// what `write_by` waits for.
    pub answers: bool,
    /// The item whose author this is: notes on it reach the session while it works, where the agent takes messages.
    pub author_of: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RunOutcome {
    pub exit: ExitClass,
    pub usage: Vec<Usage>,
    pub agent_version: Option<String>,
    /// The parsed result file, if the agent wrote a readable one.
    pub result: Option<Value>,
    /// Why the run ended as it did, for the record.
    pub detail: String,
    /// The agent's session, when it can be gone on with.
    pub session: Option<String>,
    /// Whether the session was told to begin writing.
    pub nudged: bool,
    /// The handovers from a full session to a fresh one: the tokens it held, and its note.
    pub handovers: Vec<(u64, String)>,
}

pub trait Adapter {
    fn name(&self) -> &'static str;
    /// Whether this adapter can run here at all; checked before any claim or attempt.
    fn ready(&self) -> Result<()> {
        Ok(())
    }
    /// Whether a session under this sandbox can be stopped and gone on with, with what it learned.
    fn keeps_sessions(&self, _sandbox: &str) -> bool {
        false
    }
    fn run(&self, req: &RunRequest) -> Result<RunOutcome>;
}

/// What happened to a supervised process.
pub struct Supervised {
    pub success: bool,
    pub timed_out: bool,
    pub went_silent: bool,
    /// Stopped by the pause it was given.
    pub paused: bool,
    /// Stopped between two steps because it was `full`.
    pub full: bool,
    pub lines: Vec<String>,
}

/// When to stop a session in order to go on with it: after `after`, at the first line that is
/// `at_rest` (between two steps, or `grace` later wherever it is), if `wanted` still says so.
pub struct Pause<'a> {
    pub after: Duration,
    pub grace: Duration,
    pub at_rest: fn(&str) -> bool,
    pub wanted: &'a dyn Fn() -> bool,
}

/// Where a session leaves its note for the one that goes on.
const HANDOVER_FILE: &str = ".hobsmith/handover.md";
/// How often one run may hand over.
const MAX_HANDOVERS: usize = 4;

/// The adapters an ecosystem may name.
pub const ADAPTERS: &[&str] = &["claude-code", "opencode", "pi", "antigravity", "muse", "copilot"];

/// `supervise_keeping` with every line kept, no pause and a new log.
pub fn supervise(cmd: Command, stdin_text: &str, log: &Path, time_limit: Duration, silence: Duration) -> Result<Supervised> {
    supervise_keeping(cmd, stdin_text, log, time_limit, silence, |_| true, None, None, false, None)
}

/// How to talk to an agent that reads messages while it works. Its input stays open until it is done and has taken up all of them.
pub struct Talks {
    pub session: crate::live::Session,
    /// A message as the agent reads it, one line.
    pub wrap: fn(&str) -> String,
    /// Whether a line of its output says that it has taken up a message.
    pub taken: fn(&str) -> bool,
    /// Whether a line says that it is done with what it had, and if so, whether well.
    pub done: fn(&str) -> Option<bool>,
}

impl RunRequest {
    /// The model as every agent's program takes it. Without one it takes the model that its user has set.
    fn model_args(&self) -> Vec<String> {
        let m = self.model.trim();
        if m.is_empty() { vec![] } else { vec!["--model".into(), m.into()] }
    }
}

/// How long an agent that is done, and was told that nothing more comes, may take to end. It may still wait for something that it
/// had started in the background, which nobody waits for.
const END_GRACE: Duration = Duration::from_secs(15);

/// How long an agent that is done may take to take up a note that it was handed.
const NOTE_GRACE: Duration = Duration::from_secs(60);

/// Run `cmd` in its own process group, feed it `stdin_text`, log each output line to `log`,
/// and stop the whole group when it runs past `time_limit` or prints nothing for `silence`.
/// A line that `keep` refuses counts as a sign of life and is otherwise dropped.
#[allow(clippy::too_many_arguments)]
pub fn supervise_keeping(mut cmd: Command, stdin_text: &str, log: &Path, time_limit: Duration, silence: Duration, keep: fn(&str) -> bool, mut pause: Option<Pause>, full: Option<&dyn Fn(&str) -> bool>, go_on: bool, talks: Option<&Talks>) -> Result<Supervised> {
    if let Some(dir) = log.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // A session that is gone on with goes on in its log; any other run begins it anew.
    let mut logf = std::fs::OpenOptions::new().create(true).write(true).append(go_on).truncate(!go_on).open(log).with_context(|| format!("creating {}", log.display()))?;
    cmd.env(crate::sandbox::AGENT_ENV, "1");
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0);
    // SAFETY: prctl is async-signal-safe. The kernel sends the agent SIGTERM if the thread that
    // started it dies, so an agent never outlives a Hobsmith that was killed (ADR-SMT-022).
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    let program = cmd.get_program().to_string_lossy().into_owned();
    let mut child = cmd.spawn().with_context(|| format!("starting the agent `{program}`"))?;
    let pgid = child.id() as i32;
    crate::lock::register_agent(pgid);
    // What is sent here is written to the agent; its input ends when the sender is dropped.
    let mut input = {
        let mut stdin = child.stdin.take().context("agent stdin")?;
        let (tx, rx) = mpsc::channel::<String>();
        std::thread::spawn(move || {
            for text in rx {
                if stdin.write_all(text.as_bytes()).and_then(|()| stdin.flush()).is_err() {
                    break;
                }
            }
        });
        let _ = tx.send(talks.map_or_else(|| stdin_text.to_string(), |t| (t.wrap)(stdin_text)));
        talks.is_some().then_some(tx)
    };
    // Messages it was handed, the brief first, and those that it took up; and since when it is done.
    let (mut handed, mut took, mut rests_since) = (1usize, 0usize, None::<Instant>);
    // Since when its input is closed after it was done well, and whether it was ended after that.
    let (mut over_since, mut over) = (None::<Instant>, false);
    let (tx, rx) = mpsc::channel::<String>();
    let out = child.stdout.take().context("agent stdout")?;
    let err = child.stderr.take().context("agent stderr")?;
    let tx2 = tx.clone();
    std::thread::spawn(move || {
        for l in BufReader::new(out).lines().map_while(Result::ok) {
            if tx.send(l).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        for l in BufReader::new(err).lines().map_while(Result::ok) {
            if tx2.send(format!("#stderr {l}")).is_err() {
                break;
            }
        }
    });
    let start = Instant::now();
    let mut last = Instant::now();
    let mut lines = Vec::new();
    let (mut timed_out, mut went_silent, mut paused, mut filled) = (false, false, false, false);
    loop {
        let mut rests = false;
        match rx.recv_timeout(Duration::from_millis(250)) {
            Ok(l) => {
                last = Instant::now();
                rests = pause.as_ref().is_some_and(|p| (p.at_rest)(&l));
                filled = full.is_some_and(|f| f(&l));
                if let (Some(t), true) = (talks, input.is_some()) {
                    if (t.taken)(&l) {
                        took += 1;
                    }
                    match (t.done)(&l) {
                        Some(true) => rests_since = Some(Instant::now()),
                        // It failed: nothing more is to be expected of it.
                        Some(false) => {
                            t.session.close(false);
                            input = None;
                        }
                        // A new turn began. Other lines, such as signs of life, say nothing.
                        None if (t.taken)(&l) => rests_since = None,
                        None => {}
                    }
                }
                if !keep(&l) {
                    continue;
                }
                writeln!(logf, "{l}")?;
                if !l.starts_with("#stderr ") {
                    lines.push(l);
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        if let (Some(t), Some(tx)) = (talks, &input) {
            for note in t.session.notes() {
                let _ = tx.send((t.wrap)(&note));
                handed += 1;
            }
            if let Some(since) = rests_since {
                let all = took >= handed;
                if (all || since.elapsed() > NOTE_GRACE) && t.session.close(all) {
                    input = None;
                    over_since = Some(Instant::now());
                }
            }
        }
        if start.elapsed() > time_limit {
            timed_out = true;
        } else if last.elapsed() > silence {
            went_silent = true;
        }
        if let Some(p) = pause.as_ref().filter(|p| (rests && start.elapsed() > p.after) || start.elapsed() > p.after + p.grace) {
            paused = (p.wanted)() && !timed_out && !went_silent;
            pause = None;
        }
        over = over_since.is_some_and(|s| s.elapsed() > END_GRACE);
        if timed_out || went_silent || paused || filled || over {
            // SAFETY: signalling our own child's process group.
            unsafe { libc::kill(-pgid, libc::SIGTERM) };
            std::thread::sleep(Duration::from_secs(2));
            unsafe { libc::kill(-pgid, libc::SIGKILL) };
            break;
        }
    }
    let status = child.wait();
    crate::lock::unregister_agent(pgid);
    let status = status?;
    Ok(Supervised { success: (status.success() || over) && !timed_out && !went_silent && !paused && !filled, timed_out, went_silent, paused, full: filled, lines })
}

/// Read the result file the brief asked for, if it is there and readable.
pub fn read_result(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Classify a run from how the process ended and the result file (REQ-SMT-030).
pub fn classify(sup: &Supervised, result: Option<&Value>) -> (ExitClass, String) {
    if sup.timed_out {
        return (ExitClass::LimitReached, "time limit reached".into());
    }
    if sup.went_silent {
        return (ExitClass::LimitReached, "no event within the silence limit".into());
    }
    let status = result.and_then(|r| r.get("status")).and_then(Value::as_str);
    match (sup.success, status) {
        (_, Some("blocked")) => (ExitClass::Blocked, result.and_then(|r| r.get("reason")).and_then(Value::as_str).unwrap_or("no reason given").into()),
        (true, Some("finished")) => (ExitClass::Finished, "finished".into()),
        (true, None) => (ExitClass::Finished, "finished without a readable result file".into()),
        (true, Some(other)) => (ExitClass::Finished, format!("result status `{other}` read as finished")),
        (false, _) => (ExitClass::AgentError, said_error(&sup.lines).map_or_else(|| "the agent exited abnormally".into(), |(_, m)| format!("the agent stopped with: {m}"))),
    }
}

/// The kind of an error that says the model is not known.
const NO_MODEL: &str = "provider.no-route";

/// The last error an agent's own output reports, as its kind and its words (OpenCode's `error` events, and Pi's last answer).
pub fn said_error(lines: &[String]) -> Option<(String, String)> {
    let e = lines.iter().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|e| e["type"] == "error" || e["event"] == "result" || e["payload"]["kind"] == "run_terminal" || (e["type"] == "message_end" && e["message"]["role"] == "assistant"))?;
    let one_line = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect::<String>();
    if e["event"] == "result" {
        // Antigravity: how the whole run ended.
        let words = e["result"]["error"].as_str()?;
        let kind = if words.contains("invalid model selection") || (words.contains("NOT_FOUND") && words.contains("model")) { NO_MODEL } else { "provider" };
        return Some((kind.into(), one_line(words)));
    }
    if e["payload"]["kind"] == "run_terminal" {
        // Muse Code: how the run ended.
        let words = e["payload"]["reason"].as_str().filter(|_| e["payload"]["terminal"] != "completed")?;
        let kind = if words.starts_with("model `") && words.contains("does not exist") { NO_MODEL } else { "provider" };
        return Some((kind.into(), one_line(words)));
    }
    if e["type"] == "message_end" {
        // Pi: the last answer of the model is an error, or none is.
        let words = e["message"]["errorMessage"].as_str()?;
        let kind = if words.starts_with("404") && words.contains("model") { NO_MODEL } else { "provider" };
        return Some((kind.into(), one_line(words)));
    }
    let e = &e["error"];
    let words = e["message"].as_str().or_else(|| e["data"]["message"].as_str())?;
    let words = one_line(words);
    Some((e["type"].as_str().or_else(|| e["name"].as_str()).unwrap_or_default().to_string(), words))
}

/// Whether the agent does not know the model it was given. Trying again cannot help.
pub fn no_such_model(log: &Path) -> Option<String> {
    let text = std::fs::read_to_string(log).ok()?;
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    said_error(&lines).filter(|(kind, _)| kind == NO_MODEL).map(|(_, words)| words)
}

/// The version an agent command reports, for the record.
pub fn version_of(program: &str) -> Option<String> {
    let o = Command::new(program).arg("--version").output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

/// Claude Code, in its restricted mode: no tool that runs commands or code, no web access,
/// file tools confined to the workspace, user settings ignored, and Syscribe offered read-only
/// as its only extra tool (PI-SMT-003 trial). With `sandbox = "none"` it has a shell as well, and with
/// it can do whatever the owner can do on this machine (PI-SMT-104).
pub struct ClaudeCode;

/// The built-in tools a restricted Claude Code step gets.
pub const CLAUDE_TOOLS: &str = "Read,Edit,Write,Glob,Grep,ToolSearch";

impl ClaudeCode {
    pub fn command(req: &RunRequest) -> Command {
        // The server watches the model so the agent sees its own edits; it never writes.
        let mcp = serde_json::json!({"mcpServers": {"syscribe": {"command": "syscribe", "args": ["-m", req.model_dir, "mcp", "--read-only"]}}});
        let settings = serde_json::json!({"permissions": {"deny": Self::deny_rules(&req.read_only_dirs)}});
        let shell = req.sandbox == "none";
        let tools = if shell { format!("{CLAUDE_TOOLS},Bash") } else { CLAUDE_TOOLS.to_string() };
        let mut c = Command::new(req.program.clone().unwrap_or_else(|| PathBuf::from("claude")));
        c.current_dir(&req.workdir).env("PWD", &req.workdir).args([
            "-p",
            "--restricted",
            "--tools",
            &tools,
            "--strict-mcp-config",
            "--mcp-config",
            &mcp.to_string(),
            "--allowedTools",
            if shell { "mcp__syscribe,Bash" } else { "mcp__syscribe" },
            "--permission-mode",
            "acceptEdits",
            "--output-format",
            "stream-json",
            "--verbose",
            "--no-session-persistence",
            "--settings",
            &settings.to_string(),
        ]);
        c.args(req.model_args());
        c.args(["--input-format", "stream-json", "--replay-user-messages"]);
        for d in &req.read_only_dirs {
            c.arg("--add-dir").arg(d);
        }
        c
    }

    /// Claude Code takes messages while it works, says each of them again when it takes it up, and is done with a `result`; a message
    /// that comes too late for that gets a turn of its own (tried with 2.1.354).
    fn talks(item: &str) -> Talks {
        Talks {
            session: crate::live::Session::open(item),
            wrap: |text| format!("{}\n", serde_json::json!({"type": "user", "message": {"role": "user", "content": text}})),
            taken: |l| l.contains("\"isReplay\"") && serde_json::from_str::<Value>(l).is_ok_and(|e| e["type"] == "user" && e["isReplay"] == true),
            done: |l| serde_json::from_str::<Value>(l).ok().filter(|e| e["type"] == "result").map(|e| e["is_error"] != true),
        }
    }

    /// Rules refusing every file-writing tool under each folder. Claude Code reads a rule path
    /// with one leading slash as relative to the settings file; an absolute path needs two.
    /// Tried on 19 December 2026: with one slash the writes went through.
    pub fn deny_rules(dirs: &[PathBuf]) -> Vec<String> {
        dirs.iter()
            .flat_map(|d| {
                let abs = d.display().to_string();
                let abs = abs.trim_start_matches('/').to_string();
                ["Edit", "Write", "NotebookEdit"].map(move |t| format!("{t}(//{abs}/**)"))
            })
            .collect()
    }

    /// Usage from the final `result` event, in the units Claude Code reports.
    pub fn usage(lines: &[String]) -> Vec<Usage> {
        // A note that came late had a turn of its own, with a result of its own: its tokens add up, its cost is that of the whole.
        let results: Vec<Value> = lines.iter().filter(|l| l.contains("\"result\"")).filter_map(|l| serde_json::from_str::<Value>(l).ok()).filter(|e| e["type"] == "result").collect();
        let get = |p: &str| {
            let all: Vec<f64> = results.iter().filter_map(|r| r.pointer(p).and_then(Value::as_f64)).collect();
            if p == "/total_cost_usd" { all.last().copied() } else { all.into_iter().reduce(|a, b| a + b) }
        };
        vec![
            Usage { unit: "input_tokens".into(), value: get("/usage/input_tokens") },
            Usage { unit: "output_tokens".into(), value: get("/usage/output_tokens") },
            Usage { unit: "cache_read_tokens".into(), value: get("/usage/cache_read_input_tokens") },
            Usage { unit: "cache_write_tokens".into(), value: get("/usage/cache_creation_input_tokens") },
            Usage { unit: "cost_usd_estimate".into(), value: get("/total_cost_usd") },
            Usage { unit: "duration_ms".into(), value: get("/duration_ms") },
        ]
    }
}

impl Adapter for ClaudeCode {
    fn name(&self) -> &'static str {
        "claude-code"
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        let _ = std::fs::remove_file(&req.result_path);
        let mut cmd = Self::command(req);
        crate::sandbox::guard_signals(&mut cmd);
        // Only the notes on an item have its name; for every other session nobody has any.
        let name = req.author_of.clone().unwrap_or_else(|| req.log_path.display().to_string());
        let talks = Some(Self::talks(&name));
        let sup = supervise_keeping(cmd, &req.brief, &req.log_path, req.time_limit, req.silence_limit, |_| true, None, None, false, talks.as_ref())?;
        let result = read_result(&req.result_path);
        let (exit, detail) = classify(&sup, result.as_ref());
        let program = req.program.clone().unwrap_or_else(|| PathBuf::from("claude"));
        Ok(RunOutcome { exit, usage: Self::usage(&sup.lines), agent_version: version_of(&program.display().to_string()), result, detail, session: None, nudged: false, handovers: vec![] })
    }
}

/// OpenCode, headless, confined by bubblewrap (it has no sandbox of its own). It is never run
/// unconfined: when bubblewrap does not work here, the run is refused.
pub struct OpenCode;

impl OpenCode {
    pub fn program() -> PathBuf {
        let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
        let own = home.join(".opencode/bin/opencode");
        if own.exists() { own } else { PathBuf::from("opencode") }
    }

    pub fn args(req: &RunRequest) -> Vec<String> {
        // `--standalone` keeps the tools in this process: without it they run in a shared
        // background service, outside any sandbox (PI-SMT-003).
        Self::args_for(req, req.session.as_deref(), &req.brief)
    }

    /// The arguments that send `message`, to a session that is there or to a new one.
    fn args_for(req: &RunRequest, session: Option<&str>, message: &str) -> Vec<String> {
        let mut a: Vec<String> = ["run", "--standalone", "--format", "json", "--archived", "--auto"].map(String::from).to_vec();
        a.extend(req.model_args());
        if let Some(s) = session {
            a.extend(["--session".to_string(), s.to_string()]);
        }
        a.push(message.into());
        a
    }

    /// The session the events belong to.
    fn session(lines: &[String]) -> Option<String> {
        lines.iter().find_map(|l| serde_json::from_str::<Value>(l).ok()?["sessionID"].as_str().map(str::to_string))
    }

    /// The tokens a session holds after a step that it means to go on from, from the line that ends the step.
    fn context(line: &str) -> Option<u64> {
        if !line.starts_with("{\"type\":\"step_finish\"") {
            return None;
        }
        let v: Value = serde_json::from_str(line).ok()?;
        let t = &v["part"]["tokens"];
        let n = |v: &Value| v.as_f64().unwrap_or(0.0) as u64;
        // `stop` ends the session by itself.
        (v["part"]["reason"] == "tool-calls").then(|| n(&t["input"]) + n(&t["cache"]["read"]) + n(&t["output"]))
    }

    /// Unconfined, in the workspace. OpenCode takes its project folder from $PWD, not from the
    /// process's working folder: without this it worked in the folder Hobsmith was started from.
    fn open_command(req: &RunRequest, program: &Path, args: Vec<String>) -> Command {
        let mut cmd = Command::new(program);
        cmd.args(args).current_dir(&req.workdir).env("PWD", &req.workdir);
        crate::sandbox::guard_signals(&mut cmd);
        cmd
    }

    /// Usage summed over the `step_finish` events. OpenCode reports a cost of 0 for a local
    /// model; that is recorded as reported.
    pub fn usage(lines: &[String]) -> Vec<Usage> {
        let steps: Vec<Value> = lines
            .iter()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|e| e.get("type").and_then(Value::as_str) == Some("step_finish"))
            .collect();
        let sum = |p: &str| -> Option<f64> {
            if steps.is_empty() {
                return None;
            }
            steps.iter().map(|e| e.pointer(p).and_then(Value::as_f64)).sum()
        };
        vec![
            Usage { unit: "input_tokens".into(), value: sum("/part/tokens/input") },
            Usage { unit: "output_tokens".into(), value: sum("/part/tokens/output") },
            Usage { unit: "reasoning_tokens".into(), value: sum("/part/tokens/reasoning") },
            Usage { unit: "cache_read_tokens".into(), value: sum("/part/tokens/cache/read") },
            Usage { unit: "cost_usd_estimate".into(), value: sum("/part/cost") },
            Usage { unit: "steps".into(), value: if steps.is_empty() { None } else { Some(steps.len() as f64) } },
        ]
    }
}

impl Adapter for OpenCode {
    fn name(&self) -> &'static str {
        "opencode"
    }

    fn keeps_sessions(&self, sandbox: &str) -> bool {
        sandbox == "none"
    }

    fn ready(&self) -> Result<()> {
        if !crate::sandbox::bwrap_works() {
            anyhow::bail!(
                "OpenCode runs only inside bubblewrap, and bubblewrap does not work on this machine \
                 (on Ubuntu: an AppArmor profile granting `userns` to /usr/bin/bwrap is needed)"
            );
        }
        Ok(())
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        use crate::sandbox::{Confinement, wrap};
        if req.sandbox == "none" {
            // Unconfined by the owner's choice: the agent runs in the workspace with the
            // user's own rights and network. Still `--standalone`, so its tools run in this
            // process and stop with it.
            let program = req.program.clone().unwrap_or_else(Self::program);
            let talk = Talk {
                command: &|session, message| (Self::open_command(req, &program, Self::args_for(req, session, message)), String::new()),
                session: Self::session,
                context: &Self::context,
                at_rest: |l| l.starts_with("{\"type\":\"step_finish\""),
                keep: |_| true,
                settle: |_| {},
                usage: Self::usage,
            };
            return converse(req, &program, &talk);
        }
        self.ready()?;
        let _ = std::fs::remove_file(&req.result_path);
        let home = std::env::var_os("HOME").map(PathBuf::from).context("HOME is not set")?;
        let run_dir = req.log_path.parent().map(|d| d.join("run")).unwrap_or_else(|| PathBuf::from("/tmp"));
        std::fs::create_dir_all(&run_dir)?;
        let endpoint = match &req.endpoint {
            Some(addr) => {
                let sock = run_dir.join(format!("llm-{}.sock", std::process::id()));
                let (s, a) = (sock.clone(), addr.clone());
                std::thread::spawn(move || crate::bridge::unix_to_tcp(&s, &a));
                for _ in 0..50 {
                    if sock.exists() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Some((sock, addr.clone()))
            }
            None => None,
        };
        let program = req.program.clone().unwrap_or_else(Self::program);
        let mut read_only = req.read_only_dirs.clone();
        read_only.push(home.join(".opencode"));
        read_only.push(home.join(".config/opencode"));
        read_only.push(home.join(".local/bin"));
        read_only.push(home.join(".cargo"));
        read_only.push(home.join(".rustup"));
        let c = Confinement { workspace: req.workdir.clone(), read_only, endpoint, hobsmith: std::env::current_exe()? };
        let cmd = wrap(&c, &home, &program.display().to_string(), &Self::args(req));
        let sup = supervise(cmd, "", &req.log_path, req.time_limit, req.silence_limit)?;
        let result = read_result(&req.result_path);
        let (exit, detail) = classify(&sup, result.as_ref());
        // Its sessions are gone with bubblewrap's private home.
        Ok(RunOutcome { exit, usage: Self::usage(&sup.lines), agent_version: version_of(&program.display().to_string()), result, detail, session: None, nudged: false, handovers: vec![] })
    }
}

type Say<'a> = dyn Fn(Option<&str>, &str) -> (Command, String) + 'a;

/// How an agent that keeps its sessions is spoken to, and how its output is read.
struct Talk<'a> {
    /// The command that sends a message, to a session that is there or to a new one, and its input.
    command: &'a Say<'a>,
    /// The session that the lines belong to.
    session: fn(&[String]) -> Option<String>,
    /// The tokens a session holds after a step that it means to go on from, from the line that ends the step.
    context: &'a dyn Fn(&str) -> Option<u64>,
    /// Whether a line ends a step.
    at_rest: fn(&str) -> bool,
    /// Lines worth keeping.
    keep: fn(&str) -> bool,
    /// What the exit code does not say.
    settle: fn(&mut Supervised),
    usage: fn(&[String]) -> Vec<Usage>,
}

/// Run an agent that keeps its sessions, unconfined: tell it to write when it only reads, and let a full session hand over
/// to a fresh one (ADR-SMT-037, ADR-SMT-044).
fn converse(req: &RunRequest, program: &Path, talk: &Talk) -> Result<RunOutcome> {
    let _ = std::fs::remove_file(&req.result_path);
    let start = Instant::now();
    let left = || req.time_limit.saturating_sub(start.elapsed()).max(req.time_limit / 10);
    let nothing_written = || !has_written(&req.workdir) && !(req.answers && req.result_path.exists());
    let mut pause = req.write_by.map(|after| Pause { after, grace: Duration::from_secs(300), at_rest: talk.at_rest, wanted: &nothing_written });
    // What the files are when a session begins. An author that only read has nothing to hand over but a list of
    // what to read: the next one reads it all again. It is told to write instead, and has half as much room again.
    let began = std::cell::RefCell::new(written_state(&req.workdir));
    let urged = std::cell::Cell::new(false);
    let wrote = || req.judges || *began.borrow() != written_state(&req.workdir);
    let full = |l: &str| {
        let most = req.hand_over_at.map(|m| if urged.get() { m + m / 2 } else { m });
        most.is_some_and(|most| (talk.context)(l).is_some_and(|c| c > most)) && !req.result_path.exists() && (!urged.get() || wrote())
    };
    let send = |session: Option<&str>, message: &str, pause: Option<Pause>, watch: bool, limit: Duration, go_on: bool| {
        let (cmd, input) = (talk.command)(session, message);
        supervise_keeping(cmd, &input, &req.log_path, limit, req.silence_limit, talk.keep, pause, if watch { Some(&full) } else { None }, go_on, None)
    };
    let note_file = req.workdir.join(HANDOVER_FILE);
    let (mut session, mut message) = (req.session.clone(), req.brief.clone());
    let (mut lines, mut handovers, mut nudged, mut watch) = (Vec::<String>::new(), Vec::new(), false, true);
    let mut sup = loop {
        let first = lines.is_empty();
        // Near the end of its time a session had better finish than hand over.
        let mut sup = send(session.as_deref(), &message, pause.take(), watch && handovers.len() < MAX_HANDOVERS && start.elapsed() < req.time_limit.mul_f64(0.8), if first { req.time_limit } else { left() }, !first)?;
        session = (talk.session)(&sup.lines).or(session);
        let held = sup.lines.iter().rev().find_map(|l| (talk.context)(l)).unwrap_or(0);
        lines.append(&mut sup.lines);
        if sup.paused && session.is_some() {
            nudged = true;
            message = if req.answers {
                format!(
                    "You have used {} of the {} minutes of this session, and there is no result file yet. Without it, all you looked up is lost when the time is up. \
                     Write the result file now, whole and in the form your brief gives, with what you have found and are sure of; leave out what you only suspect. \
                     If time is left then, look on and write it again.",
                    start.elapsed().as_secs() / 60,
                    req.time_limit.as_secs() / 60
                )
            } else { format!(
                "You have used {} of the {} minutes of this session and changed no file yet. What is not in a file is lost when the time is up. \
                 Write down what you have now: begin with the first file, complete or not, and go on from there. Look up only what the next file needs.",
                start.elapsed().as_secs() / 60,
                req.time_limit.as_secs() / 60
            ) };
        } else if sup.full && session.is_some() && !wrote() {
            urged.set(true);
            message = format!(
                "Your session holds {held} tokens and you have written no file in it. You have read enough: write now, from what you know, the first file that is asked for, whole if you can, and go on with the next. \
                 Look up only what the file at hand needs. What you are not sure of, write as you think it is, and check it when the files are there."
            );
        } else if sup.full && session.is_some() {
            let _ = std::fs::remove_file(&note_file);
            let ask = format!(
                "Your session has become long, which makes you slow. A colleague goes on with this work in a new session, with the same brief and the files as they are, and knows nothing else of what you did. \
                 Write a handover to {HANDOVER_FILE}, one or two pages, and do nothing else; write it once and do not count words or polish it: \
                 {} \
                 State only what you know; mark what you suspect. Then stop.",
                if req.judges {
                    "1. What you looked at, file by file and criterion by criterion, how, and with what result; what holds needs its place as much as what does not. \
                     2. What you suspect and did not settle, and what would settle it. \
                     3. What you have not looked at yet, in order, with the most important first. \
                     Your findings go into .hobsmith/findings.jsonl, as your brief says: write down there first what you found and have not written yet. Give no verdict."
                } else {
                    "1. What is done, file by file, and what of it you checked and how. \
                     2. What you found out that is in no file and took you time, each with where it stands (file and line, id). \
                     3. What you decided and why; what you tried that does not work. \
                     4. What is left to do, in order, with the next step first."
                }
            );
            let mut told = send(session.as_deref(), &ask, None, false, left().min(Duration::from_secs(600)), true)?;
            lines.append(&mut told.lines);
            match std::fs::read_to_string(&note_file).ok().filter(|n| !n.trim().is_empty()) {
                Some(note) => {
                    message = format!("{}\n\n## Handover\n\nA session before yours worked on this and wrote what follows for you. The files are as it left them. Go on from there: do not begin again, and do not look up again what it states with its place. Check what it only suspects.\n\n{}\n", req.brief, note.trim());
                    session = None;
                    handovers.push((held, note.trim().to_string()));
                    *began.borrow_mut() = written_state(&req.workdir);
                    urged.set(false);
                }
                // Without a note the old session goes on, as long as it is.
                None => {
                    message = "Go on with your work where you were.".into();
                    watch = false;
                }
            }
        } else {
            break sup;
        }
    };
    sup.lines = lines;
    (talk.settle)(&mut sup);
    let result = read_result(&req.result_path);
    let (exit, detail) = classify(&sup, result.as_ref());
    Ok(RunOutcome { exit, usage: (talk.usage)(&sup.lines), agent_version: version_of(&program.display().to_string()), result, detail, session, nudged, handovers })
}

/// What tells the changed files of a workspace from those of a moment before: names, times and sizes.
fn written_state(dir: &Path) -> Vec<(String, Option<std::time::SystemTime>, u64)> {
    let list = crate::workspace::git(dir, &["-c", "core.quotepath=off", "status", "--porcelain", "-uall"]).unwrap_or_default();
    let head = crate::workspace::git(dir, &["rev-parse", "HEAD"]).unwrap_or_default();
    let mut v: Vec<_> = list
        .lines()
        .map(|l| {
            let name = l.get(3..).unwrap_or(l).to_string();
            let m = std::fs::metadata(dir.join(&name)).ok();
            (name, m.as_ref().and_then(|m| m.modified().ok()), m.map(|m| m.len()).unwrap_or(0))
        })
        .collect();
    v.push((head, None, 0));
    v
}

/// Whether the agent changed anything in its workspace since it was made; Hobsmith's own folder there is
/// not counted.
fn has_written(dir: &Path) -> bool {
    crate::workspace::git(dir, &["status", "--porcelain"]).is_ok_and(|s| !s.is_empty()) || crate::workspace::git(dir, &["reflog", "--format=%gs"]).is_ok_and(|s| s.lines().any(|l| l.starts_with("commit")))
}

/// Pi (PI-SMT-098), written against version 1.4.0. It has no sandbox and asks for no approval, so it runs with
/// `sandbox = "none"` only. The user's own extensions and the settings of the workspace are left out: what an agent can do is
/// for the project to say. Its models and sign-ins are the user's.
pub struct Pi;

impl Pi {
    fn command(req: &RunRequest, program: &Path, session: Option<&str>) -> Command {
        let mut cmd = Command::new(program);
        cmd.args(["--mode", "json", "--offline", "--no-extensions", "--no-approve"]).args(req.model_args());
        // Beside the logs, and not among the user's own sessions.
        if let Some(d) = req.log_path.parent() {
            cmd.arg("--session-dir").arg(d.join("pi-sessions"));
        }
        if let Some(s) = session {
            cmd.args(["--session-id", s]);
        }
        cmd.current_dir(&req.workdir).env("PWD", &req.workdir).env("PI_TELEMETRY", "0");
        crate::sandbox::guard_signals(&mut cmd);
        cmd
    }

    fn session(lines: &[String]) -> Option<String> {
        lines.iter().filter(|l| l.starts_with("{\"type\":\"session\"")).find_map(|l| serde_json::from_str::<Value>(l).ok()?["id"].as_str().map(str::to_string))
    }

    fn tokens(u: &Value) -> u64 {
        ["input", "output", "cacheRead", "cacheWrite"].iter().map(|k| u[k].as_f64().unwrap_or(0.0) as u64).sum()
    }

    fn context(line: &str) -> Option<u64> {
        if !line.starts_with("{\"type\":\"turn_end\"") {
            return None;
        }
        let m = serde_json::from_str::<Value>(line).ok()?["message"].take();
        (m["stopReason"] == "toolUse").then(|| Self::tokens(&m["usage"]))
    }

    /// It ends well also when the model's last answer was an error.
    fn settle(sup: &mut Supervised) {
        if said_error(&sup.lines).is_some() {
            sup.success = false;
        }
    }

    fn usage(lines: &[String]) -> Vec<Usage> {
        let turns: Vec<Value> = lines.iter().filter(|l| l.starts_with("{\"type\":\"turn_end\"")).filter_map(|l| Some(serde_json::from_str::<Value>(l).ok()?["message"]["usage"].take())).collect();
        let sum = |p: &str| (!turns.is_empty()).then(|| turns.iter().filter_map(|u| u.pointer(p).and_then(Value::as_f64)).sum::<f64>());
        vec![
            Usage { unit: "input_tokens".into(), value: sum("/input") },
            Usage { unit: "output_tokens".into(), value: sum("/output") },
            Usage { unit: "reasoning_tokens".into(), value: sum("/reasoning") },
            Usage { unit: "cache_read_tokens".into(), value: sum("/cacheRead") },
            Usage { unit: "cost_usd_estimate".into(), value: sum("/cost/total") },
            Usage { unit: "steps".into(), value: (!turns.is_empty()).then_some(turns.len() as f64) },
        ]
    }
}

impl Adapter for Pi {
    fn name(&self) -> &'static str {
        "pi"
    }

    fn keeps_sessions(&self, sandbox: &str) -> bool {
        sandbox == "none"
    }

    fn ready(&self) -> Result<()> {
        anyhow::bail!("Pi has no sandbox of its own and does not run in Hobsmith's yet; give its containment sandbox = \"none\", with which it can do whatever you can do here")
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        if req.sandbox != "none" {
            self.ready()?;
        }
        let program = req.program.clone().unwrap_or_else(|| PathBuf::from("pi"));
        let talk = Talk {
            command: &|session, message| (Self::command(req, &program, session), message.to_string()),
            session: Self::session,
            context: &Self::context,
            at_rest: |l| l.starts_with("{\"type\":\"turn_end\""),
            // Each word comes as a line of its own, and the whole message after them.
            keep: |l| !l.starts_with("{\"type\":\"message_update\"") && !l.starts_with("{\"type\":\"agent_end\"") && !l.starts_with("{\"type\":\"message_start\""),
            settle: Self::settle,
            usage: Self::usage,
        };
        converse(req, &program, &talk)
    }
}

/// Google's Antigravity CLI (PI-SMT-099), written against version 1.6.3. Its own sandbox needs what Ubuntu forbids and
/// Hobsmith's does not hold it yet, so it runs with `sandbox = "none"` only. Its settings and sign-in are the user's.
pub struct Antigravity;

impl Antigravity {
    fn command(req: &RunRequest, program: &Path, session: Option<&str>, message: &str) -> (Command, String) {
        let mut cmd = Command::new(program);
        // `--no-server`: otherwise its tools run in a shared process that outlives this one.
        cmd.args(["--no-server", "--input-format", "stream-json", "--output-format", "stream-json", "--dangerously-skip-permissions", "--disable-slash-commands"]).args(req.model_args());
        if let Some(s) = session {
            cmd.args(["--conversation", s]);
        }
        cmd.current_dir(&req.workdir).env("PWD", &req.workdir);
        crate::sandbox::guard_signals(&mut cmd);
        (cmd, format!("{}\n", serde_json::json!({"event": "user", "message": {"content": message}})))
    }

    fn step(line: &str) -> Option<Value> {
        line.starts_with("{\"event\":\"step_update\"").then(|| serde_json::from_str::<Value>(line).ok()).flatten().map(|mut v| v["step_update"].take()).filter(|s| s["state"] == "DONE")
    }

    fn session(lines: &[String]) -> Option<String> {
        lines.iter().find_map(|l| serde_json::from_str::<Value>(l).ok()?["conversation_id"].as_str().filter(|s| !s.is_empty()).map(str::to_string))
    }

    /// The tokens an answer of the model held: Google counts what came from the cache apart.
    fn tokens(step: &Value) -> Option<u64> {
        let u = step.get("usage")?;
        Some(["input_tokens", "output_tokens", "thinking_tokens", "cache_read_tokens"].iter().map(|k| u[k].as_f64().unwrap_or(0.0) as u64).sum())
    }

    /// Between two steps is after a tool has done its work; what the session holds was said before, with the answer that called it.
    fn context(held: &std::cell::Cell<u64>, line: &str) -> Option<u64> {
        let s = Self::step(line)?;
        if let Some(n) = Self::tokens(&s) {
            held.set(n);
        }
        (s["step_type"] == "tool" && held.get() > 0).then(|| held.get())
    }

    /// Summed over the answers: the numbers of its last line are those of the whole conversation, with earlier runs.
    fn usage(lines: &[String]) -> Vec<Usage> {
        let steps: Vec<Value> = lines.iter().filter_map(|l| Self::step(l)?.get("usage").cloned()).collect();
        let sum = |k: &str| (!steps.is_empty()).then(|| steps.iter().filter_map(|u| u[k].as_f64()).sum::<f64>());
        vec![
            Usage { unit: "input_tokens".into(), value: sum("input_tokens") },
            Usage { unit: "output_tokens".into(), value: sum("output_tokens") },
            Usage { unit: "reasoning_tokens".into(), value: sum("thinking_tokens") },
            Usage { unit: "cache_read_tokens".into(), value: sum("cache_read_tokens") },
            Usage { unit: "steps".into(), value: (!steps.is_empty()).then_some(steps.len() as f64) },
        ]
    }
}

impl Adapter for Antigravity {
    fn name(&self) -> &'static str {
        "antigravity"
    }

    fn keeps_sessions(&self, sandbox: &str) -> bool {
        sandbox == "none"
    }

    fn ready(&self) -> Result<()> {
        anyhow::bail!("Antigravity does not run in Hobsmith's sandbox yet; give its containment sandbox = \"none\", with which it can do whatever you can do here")
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        if req.sandbox != "none" {
            self.ready()?;
        }
        let program = req.program.clone().unwrap_or_else(|| PathBuf::from("agy"));
        let held = std::cell::Cell::new(0);
        let talk = Talk {
            command: &|session, message| Self::command(req, &program, session, message),
            session: Self::session,
            context: &|l| Self::context(&held, l),
            at_rest: |l| Self::step(l).is_some_and(|s| s["step_type"] == "tool"),
            keep: |_| true,
            settle: |_| {},
            usage: Self::usage,
        };
        converse(req, &program, &talk)
    }
}

/// Meta's Muse Code (PI-SMT-099), written against version 1.5.4. Its own sandbox needs a newer bubblewrap than Ubuntu has, and
/// what Ubuntu forbids; Hobsmith's does not hold it yet. So it runs with `sandbox = "none"` only. It does not say what a
/// session holds between two steps, so it never hands over; it condenses a long session by itself.
pub struct Muse;

impl Muse {
    fn command(req: &RunRequest, program: &Path, session: Option<&str>, message: &str) -> Command {
        // A brief can be longer than an argument may be, and it takes none from its input.
        let prompt = req.log_path.with_extension("prompt.md");
        let _ = prompt.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(&prompt, message);
        let mut cmd = Command::new(program);
        cmd.args(["exec", "--json", "--yolo", "--disable-reminders", "--disable-request-user-input", "--no-foreign-personal-context"]).args(req.model_args()).arg("--prompt-file").arg(prompt);
        if let Some(s) = session {
            cmd.args(["--session-id", s]);
        }
        cmd.current_dir(&req.workdir).env("PWD", &req.workdir);
        crate::sandbox::guard_signals(&mut cmd);
        cmd
    }

    fn session(lines: &[String]) -> Option<String> {
        lines.iter().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|e| e["stream"]["kind"] == "session")?["stream"]["id"].as_str().map(str::to_string)
    }

    /// It is said once, at the end of each run.
    fn usage(lines: &[String]) -> Vec<Usage> {
        let models: Vec<Value> = lines.iter().filter(|l| l.contains("\"run.usage\"")).filter_map(|l| serde_json::from_str::<Value>(l).ok()?["payload"]["models"].as_array().cloned()).flatten().collect();
        let sum = |k: &str| (!models.is_empty()).then(|| models.iter().filter_map(|m| m[k].as_f64()).sum::<f64>());
        let cached = sum("cached_tokens");
        vec![
            // Meta counts what came from the cache as read, too.
            Usage { unit: "input_tokens".into(), value: sum("input_tokens").map(|n| (n - cached.unwrap_or(0.0)).max(0.0)) },
            Usage { unit: "output_tokens".into(), value: sum("output_tokens") },
            Usage { unit: "reasoning_tokens".into(), value: sum("reasoning_tokens") },
            Usage { unit: "cache_read_tokens".into(), value: cached },
            Usage { unit: "steps".into(), value: sum("calls") },
        ]
    }
}

impl Adapter for Muse {
    fn name(&self) -> &'static str {
        "muse"
    }

    fn keeps_sessions(&self, sandbox: &str) -> bool {
        sandbox == "none"
    }

    fn ready(&self) -> Result<()> {
        anyhow::bail!("Muse Code does not run in Hobsmith's sandbox yet; give its containment sandbox = \"none\", with which it can do whatever you can do here")
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        if req.sandbox != "none" {
            self.ready()?;
        }
        let program = req.program.clone().unwrap_or_else(|| PathBuf::from("muse"));
        let talk = Talk {
            command: &|session, message| (Self::command(req, &program, session, message), String::new()),
            session: Self::session,
            context: &|_| None,
            at_rest: |l| l.contains("\"payload_type\":\"tool.result\""),
            // Its bookkeeping of every task is long and says nothing that the rest does not.
            keep: |l| !["accepted", "scheduled", "side_effect_intent", "started", "status", "output", "tool_output_ref"].iter().any(|k| l.contains(&format!("\"payload_type\":\"task.lifecycle.{k}\""))),
            settle: |_| {},
            usage: Self::usage,
        };
        converse(req, &program, &talk)
    }
}

/// GitHub Copilot CLI (PI-SMT-071), written against version 1.0.129 with a scripted model server;
/// not yet tried with GitHub's own models. With `sandbox = "none"` it gets every tool. With
/// `sandbox = "ecosystem"` it gets no shell, writes only in the workspace, reads the reference
/// folders, and has Syscribe read-only, as Claude Code does. A containment that allows one
/// `host:port` makes it use the model server there, offline and without a GitHub account.
pub struct Copilot;

/// The built-in tools a Copilot step without a shell gets.
pub const COPILOT_TOOLS: &str = "view,create,edit,grep,glob";
/// Every tool of Syscribe's server, which is started read-only.
const COPILOT_SYSCRIBE: &str = "syscribe/*";

impl Copilot {
    /// Where the run's usage is written: beside its log, outside the workspace.
    fn usage_path(req: &RunRequest) -> PathBuf {
        req.log_path.with_extension("usage.json")
    }

    pub fn command(req: &RunRequest, hobsmith: &Path) -> Command {
        let mut c = Command::new(req.program.clone().unwrap_or_else(|| PathBuf::from("copilot")));
        c.current_dir(&req.workdir).env("PWD", &req.workdir).env("COPILOT_AUTO_UPDATE", "false");
        c.args(req.model_args()).args(["--output-format", "json", "--no-ask-user", "--no-color", "--disable-builtin-mcps"]);
        // The sign-in is for Copilot itself, not for the commands its agent runs.
        c.args(["--secret-env-vars", "COPILOT_GITHUB_TOKEN,GH_TOKEN,GITHUB_TOKEN"]);
        c.arg("--usage-output-file").arg(Self::usage_path(req));
        if let Some(addr) = &req.endpoint {
            c.env("COPILOT_OFFLINE", "true").env("COPILOT_PROVIDER_BASE_URL", format!("http://{addr}/v1"));
        }
        // Copilot asks a server for `server/discover` before anything else, and Syscribe 0.66 ends on
        // that; `hobsmith mcp-shim` answers it (bridge.rs).
        let model = req.workdir.join(&req.model_dir);
        let mcp = serde_json::json!({"mcpServers": {"syscribe": {"command": hobsmith, "args": ["mcp-shim", "syscribe", "-m", model, "mcp", "--read-only"], "tools": ["*"]}}});
        c.args(["--additional-mcp-config", &mcp.to_string()]);
        if req.sandbox == "none" {
            c.arg("--allow-all");
        } else {
            c.args(["--available-tools", &format!("{COPILOT_TOOLS},{COPILOT_SYSCRIBE}"), "--allow-tool", "read,write,syscribe", "--disallow-temp-dir"]);
        }
        for d in &req.read_only_dirs {
            c.arg("--add-dir").arg(d).arg("--deny-tool").arg(format!("write({}/**)", d.display()));
        }
        c
    }

    /// Whether a line is worth keeping: the pieces of a message as it is written are not, since the
    /// whole message follows.
    fn keep(line: &str) -> bool {
        !["assistant.message_delta", "assistant.tool_call_delta", "assistant.reasoning_delta", "assistant.streaming_delta"].iter().any(|t| line.starts_with(&format!("{{\"type\":\"{t}\"")))
    }

    /// Usage from the file Copilot writes when it ends; a run that was cut short has none.
    pub fn usage(file: Option<&Value>) -> Vec<Usage> {
        let models: Vec<&Value> = file.and_then(|f| f["modelMetrics"].as_object()).into_iter().flat_map(|m| m.values()).collect();
        let sum = |k: &str| (!models.is_empty()).then(|| models.iter().filter_map(|m| m["usage"][k].as_f64()).sum());
        // Credits come in billionths, and only for GitHub's own models.
        let credits = file.filter(|f| f["aiCreditsStatus"] != "unavailable").and_then(|f| f["totalNanoAiu"].as_f64()).map(|n| n / 1e9);
        vec![
            Usage { unit: "input_tokens".into(), value: sum("inputTokens") },
            Usage { unit: "output_tokens".into(), value: sum("outputTokens") },
            Usage { unit: "cache_read_tokens".into(), value: sum("cacheReadTokens") },
            Usage { unit: "cache_write_tokens".into(), value: sum("cacheWriteTokens") },
            Usage { unit: "premium_requests".into(), value: file.and_then(|f| f["totalPremiumRequestCost"].as_f64()) },
            Usage { unit: "ai_credits".into(), value: credits },
        ]
    }

    /// What Copilot said went wrong, if it did.
    fn error(lines: &[String]) -> Option<String> {
        let e = lines.iter().rev().filter_map(|l| serde_json::from_str::<Value>(l).ok()).find(|e| e["type"] == "session.error")?;
        e["data"]["message"].as_str().map(|m| m.split_whitespace().collect::<Vec<_>>().join(" "))
    }
}

impl Adapter for Copilot {
    fn name(&self) -> &'static str {
        "copilot"
    }

    fn run(&self, req: &RunRequest) -> Result<RunOutcome> {
        if req.sandbox == "bwrap" {
            anyhow::bail!("Copilot does not run inside bubblewrap here; give its containment sandbox = \"ecosystem\" (no shell) or \"none\"");
        }
        let _ = std::fs::remove_file(&req.result_path);
        let _ = std::fs::remove_file(Self::usage_path(req));
        let mut cmd = Self::command(req, &std::env::current_exe()?);
        crate::sandbox::guard_signals(&mut cmd);
        let sup = supervise_keeping(cmd, &req.brief, &req.log_path, req.time_limit, req.silence_limit, Self::keep, None, None, false, None)?;
        let result = read_result(&req.result_path);
        let (exit, mut detail) = classify(&sup, result.as_ref());
        if exit == ExitClass::AgentError
            && let Some(e) = Self::error(&sup.lines)
        {
            detail = e;
        }
        let program = req.program.clone().unwrap_or_else(|| PathBuf::from("copilot"));
        let usage = Self::usage(read_result(&Self::usage_path(req)).as_ref());
        Ok(RunOutcome { exit, usage, agent_version: version_of(&program.display().to_string()), result, detail, session: None, nudged: false, handovers: vec![] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sup(success: bool, timed_out: bool, went_silent: bool) -> Supervised {
        Supervised { success, timed_out, went_silent, paused: false, full: false, lines: vec![] }
    }

    #[test]
    fn classification() {
        let fin = serde_json::json!({"status": "finished"});
        let blk = serde_json::json!({"status": "blocked", "reason": "spec missing"});
        assert_eq!(classify(&sup(true, false, false), Some(&fin)).0, ExitClass::Finished);
        assert_eq!(classify(&sup(true, false, false), None).0, ExitClass::Finished);
        assert_eq!(classify(&sup(false, false, false), None).0, ExitClass::AgentError);
        assert_eq!(classify(&sup(true, false, false), Some(&blk)), (ExitClass::Blocked, "spec missing".into()));
        assert_eq!(classify(&sup(false, true, false), Some(&fin)).0, ExitClass::LimitReached);
        assert_eq!(classify(&sup(false, false, true), None).0, ExitClass::LimitReached);
    }

    #[test]
    fn the_agents_own_error_is_told() {
        let line = r#"{"type":"error","sessionID":"s","error":{"type":"provider.no-route","message":"Model unavailable: x/y"}}"#;
        let s = Supervised { lines: vec!["{}".into(), line.into()], ..sup(false, false, false) };
        assert_eq!(classify(&s, None), (ExitClass::AgentError, "the agent stopped with: Model unavailable: x/y".into()));
        let t = tempfile::tempdir().unwrap();
        let log = t.path().join("log");
        std::fs::write(&log, line).unwrap();
        assert_eq!(no_such_model(&log).as_deref(), Some("Model unavailable: x/y"));
        std::fs::write(&log, line.replace("provider.no-route", "provider.timeout")).unwrap();
        assert!(no_such_model(&log).is_none());
    }

    #[test]
    fn pi_is_read_from_a_recorded_run() {
        // Version 1.4.0, shortened.
        let run: Vec<String> = [
            r#"{"type":"session","version":3,"id":"01a2a221-a8d0-7426-8965-beea177c7db7","timestamp":"2026-12-23T09:00:44.624Z","cwd":"/w"}"#,
            r#"{"type":"turn_end","message":{"role":"assistant","content":[{"type":"toolCall","id":"t1","name":"write","arguments":{"path":"a.txt"}}],"usage":{"input":600,"output":20,"cacheRead":400,"cacheWrite":0,"reasoning":5,"totalTokens":1020,"cost":{"total":0.5}},"stopReason":"toolUse"},"toolResults":[{}]}"#,
            r#"{"type":"message_end","message":{"role":"assistant","content":[{"type":"text","text":"Done."}],"usage":{"input":1600,"output":20,"cacheRead":400,"cacheWrite":0},"stopReason":"stop"}}"#,
            r#"{"type":"turn_end","message":{"role":"assistant","content":[{"type":"text","text":"Done."}],"usage":{"input":1600,"output":20,"cacheRead":400,"cacheWrite":0,"reasoning":0,"cost":{"total":0.25}},"stopReason":"stop"},"toolResults":[]}"#,
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(Pi::session(&run).as_deref(), Some("01a2a221-a8d0-7426-8965-beea177c7db7"));
        assert_eq!((Pi::context(&run[1]), Pi::context(&run[3])), (Some(1020), None), "the last answer ends the session by itself");
        let u: std::collections::BTreeMap<String, Option<f64>> = Pi::usage(&run).into_iter().map(|u| (u.unit, u.value)).collect();
        assert_eq!((u["input_tokens"], u["output_tokens"], u["cache_read_tokens"], u["cost_usd_estimate"], u["steps"]), (Some(2200.0), Some(40.0), Some(800.0), Some(0.75), Some(2.0)));
        let mut good = Supervised { lines: run.clone(), ..sup(true, false, false) };
        Pi::settle(&mut good);
        assert!(good.success);
        // It ends with 0 although the model could not be reached; an error that a later answer made good is none.
        let failed = r#"{"type":"message_end","message":{"role":"assistant","content":[],"stopReason":"error","errorMessage":"404: {\"message\":\"model not found, try pulling it first\"}"}}"#.to_string();
        let mut bad = Supervised { lines: [run.clone(), vec![failed.clone()]].concat(), ..sup(true, false, false) };
        Pi::settle(&mut bad);
        assert_eq!(classify(&bad, None).0, ExitClass::AgentError);
        assert!(classify(&bad, None).1.contains("model not found"));
        let mut mended = Supervised { lines: [vec![failed.clone()], run].concat(), ..sup(true, false, false) };
        Pi::settle(&mut mended);
        assert!(mended.success);
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("log"), failed).unwrap();
        assert!(no_such_model(&t.path().join("log")).is_some());
    }

    #[test]
    fn antigravity_is_read_from_a_recorded_run() {
        // Version 1.6.3, shortened.
        let run: Vec<String> = [
            r#"{"event":"init","conversation_id":"9d1fb166-119c-4c8a-a0a1-464aebf0555b","init":{"cwd":"/w","tools":["write_file"]}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"9d1f","step_index":1,"state":"ACTIVE","step_type":"agent_response","text_delta":"I write "}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"9d1f","step_index":1,"state":"DONE","step_type":"agent_response","text_delta":"it.\n","usage":{"input_tokens":600,"output_tokens":20,"thinking_tokens":5,"cache_read_tokens":400,"total_tokens":625}}}"#,
            r#"{"event":"step_update","step_update":{"conversation_id":"9d1f","step_index":2,"state":"DONE","step_type":"tool","tool_name":"write_file","tool_info":{"name":"write_file","parameters":{"Path":"/w/a.txt"}}}}"#,
            r#"{"event":"result","result":{"conversation_id":"9d1f","status":"SUCCESS","response":"I write it.","usage":{"input_tokens":99999,"output_tokens":99999}}}"#,
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(Antigravity::session(&run).as_deref(), Some("9d1fb166-119c-4c8a-a0a1-464aebf0555b"));
        let held = std::cell::Cell::new(0);
        let seen: Vec<Option<u64>> = run.iter().map(|l| Antigravity::context(&held, l)).collect();
        assert_eq!(seen, vec![None, None, None, Some(1025), None], "only once the tool has done its work");
        assert_eq!(Antigravity::usage(&run)[0].value, Some(600.0), "not the sum of the whole conversation");
        assert!(said_error(&run).is_none());
        for words in ["agent executor error: generating and executing: Error 404, Message: model not found, Status: NOT_FOUND, Details: []", "invalid model selection (--model \\\"nope\\\"): model nope is not recognized"] {
            let failed = [run.clone(), vec![format!(r#"{{"event":"result","result":{{"status":"ERROR","response":"","error":"{words}"}}}}"#)]].concat();
            assert_eq!(said_error(&failed).unwrap().0, NO_MODEL, "{words}");
        }
    }

    #[test]
    fn muse_is_read_from_a_recorded_run() {
        // Version 1.5.4, shortened.
        let run: Vec<String> = [
            r#"{"schema_version":1,"stream":{"kind":"session","id":"01a2a265-b614-7471-9e7f-0a0a0a0a0a0a"},"sequence":1,"payload_type":"runtime.command.accepted","payload":{"kind":"command_accepted"}}"#,
            r#"{"schema_version":1,"stream":{"kind":"session","id":"01a2"},"payload_type":"tool.result","payload":{"kind":"tool_result","call_id":"c1","text":"wrote 6 bytes","edit_facts":{"tool_name":"write_file","path":"a.txt"},"correlation_facts":{"tool_name":"write_file","outcome":"success"}}}"#,
            r#"{"schema_version":1,"stream":{"kind":"exec.usage","id":"01a2"},"payload_type":"run.usage","payload":{"kind":"run_usage","models":[{"model":"m","input_tokens":3000,"cached_tokens":800,"output_tokens":40,"reasoning_tokens":10,"calls":2}],"calls":2}}"#,
            r#"{"schema_version":1,"stream":{"kind":"session","id":"01a2"},"payload_type":"run.terminal.completed","payload":{"kind":"run_terminal","terminal":"completed","text":"Done.","reason":null}}"#,
        ]
        .map(String::from)
        .to_vec();
        assert_eq!(Muse::session(&run).as_deref(), Some("01a2a265-b614-7471-9e7f-0a0a0a0a0a0a"));
        let u: std::collections::BTreeMap<String, Option<f64>> = Muse::usage(&run).into_iter().map(|u| (u.unit, u.value)).collect();
        assert_eq!((u["input_tokens"], u["cache_read_tokens"], u["steps"]), (Some(2200.0), Some(800.0), Some(2.0)));
        assert!(said_error(&run).is_none());
        let failed = r#"{"stream":{"kind":"session","id":"01a2"},"payload_type":"run.terminal.failed","payload":{"kind":"run_terminal","terminal":"failed","text":"","reason":"model `x` does not exist or you lack access"}}"#;
        assert_eq!(said_error(&[run, vec![failed.to_string()]].concat()).unwrap().0, NO_MODEL);
    }

    #[test]
    fn supervise_logs_and_stops_a_silent_process() {
        let t = tempfile::tempdir().unwrap();
        let log = t.path().join("log");
        let mut c = Command::new("sh");
        c.args(["-c", "read x; echo got $x; sleep 30"]);
        let s = supervise(c, "hello\n", &log, Duration::from_secs(20), Duration::from_secs(1)).unwrap();
        assert!(s.went_silent && !s.success);
        assert_eq!(s.lines, vec!["got hello".to_string()]);
        assert!(std::fs::read_to_string(&log).unwrap().contains("got hello"));
    }

    #[test]
    fn supervise_stops_at_the_time_limit() {
        let t = tempfile::tempdir().unwrap();
        let mut c = Command::new("sh");
        c.args(["-c", "while true; do echo tick; sleep 0.2; done"]);
        let s = supervise(c, "", &t.path().join("log"), Duration::from_secs(1), Duration::from_secs(10)).unwrap();
        assert!(s.timed_out);
    }

    #[test]
    fn opencode_usage_sums_steps() {
        let lines = vec![
            r#"{"type":"step_finish","part":{"cost":0,"tokens":{"input":8880,"output":35,"reasoning":0,"cache":{"read":0,"write":0}}}}"#.to_string(),
            r#"{"type":"text","part":{}}"#.to_string(),
            r#"{"type":"step_finish","part":{"cost":0,"tokens":{"input":289,"output":65,"reasoning":0,"cache":{"read":8620,"write":0}}}}"#.to_string(),
        ];
        let u = OpenCode::usage(&lines);
        assert_eq!(u[0].value, Some(9169.0));
        assert_eq!(u[3].value, Some(8620.0));
        assert_eq!(u[5].value, Some(2.0));
        assert!(OpenCode::usage(&[]).iter().all(|x| x.value.is_none()));
    }

    #[test]
    fn claude_has_a_shell_only_when_nothing_confines_it() {
        let args = |sandbox: &str| ClaudeCode::command(&copilot_request(sandbox, None)).get_args().map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
        assert!(!args("ecosystem").contains("Bash") && !args("bwrap").contains("Bash"));
        assert!(args("none").contains(&format!("--tools {CLAUDE_TOOLS},Bash")) && args("none").contains("mcp__syscribe,Bash") && args("none").contains("--restricted"));
    }

    #[test]
    fn deny_rules_use_absolute_form() {
        let r = ClaudeCode::deny_rules(&[PathBuf::from("/home/x/specs")]);
        assert_eq!(r[0], "Edit(//home/x/specs/**)");
        assert_eq!(r.len(), 3);
    }

    #[test]
    fn claude_usage_from_result_event() {
        let lines = vec![
            r#"{"type":"system","subtype":"init"}"#.to_string(),
            r#"{"type":"result","total_cost_usd":0.05,"duration_ms":900,"usage":{"input_tokens":8,"output_tokens":876,"cache_read_input_tokens":88178,"cache_creation_input_tokens":14071}}"#.to_string(),
        ];
        let u = ClaudeCode::usage(&lines);
        assert_eq!(u[1].value, Some(876.0));
        assert_eq!(u[4].value, Some(0.05));
        assert!(ClaudeCode::usage(&[]).iter().all(|x| x.value.is_none()));
    }

    fn copilot_request(sandbox: &str, endpoint: Option<&str>) -> RunRequest {
        RunRequest {
            workdir: "/w".into(), brief: "b".into(), model: "m".into(), time_limit: Duration::from_secs(1), silence_limit: Duration::from_secs(1),
            result_path: "/w/.hobsmith/result.json".into(), log_path: "/s/logs/PI-1-author-1.jsonl".into(), model_dir: "model".into(),
            read_only_dirs: vec!["/specs".into()], endpoint: endpoint.map(str::to_string), sandbox: sandbox.into(), program: None, session: None, write_by: None, hand_over_at: None, judges: false, answers: false, author_of: None,
        }
    }

    #[test]
    fn copilot_without_a_shell_writes_only_in_the_workspace() {
        let c = Copilot::command(&copilot_request("ecosystem", None), Path::new("/bin/hobsmith"));
        let a = c.get_args().map(|x| x.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
        assert!(!a.contains("--allow-all") && !a.contains("bash"), "{a}");
        // `syscribe-*` hides them all (tried with 1.0.129).
        assert!(a.contains("glob,syscribe/* "), "{a}");
        assert!(a.contains("--deny-tool write(/specs/**)") && a.contains("--disallow-temp-dir"), "{a}");
        assert!(a.contains(r#""/w/model","mcp","--read-only""#), "{a}");
        assert!(a.contains("--usage-output-file /s/logs/PI-1-author-1.usage.json"), "{a}");
        assert!(!c.get_envs().any(|(k, _)| k == "COPILOT_OFFLINE"));
        let local = Copilot::command(&copilot_request("none", Some("127.0.0.1:8080")), Path::new("/bin/hobsmith"));
        assert!(local.get_envs().any(|(k, v)| k == "COPILOT_PROVIDER_BASE_URL" && v == Some("http://127.0.0.1:8080/v1".as_ref())));
        assert!(local.get_args().any(|a| a == "--allow-all"));
    }

    #[test]
    fn copilot_usage_and_errors_from_a_recorded_run() {
        let file = serde_json::json!({"totalPremiumRequestCost": 1, "totalNanoAiu": 2_500_000_000u64, "aiCreditsStatus": "available", "modelMetrics": {
            "a": {"usage": {"inputTokens": 5000, "outputTokens": 250, "cacheReadTokens": 3000, "cacheWriteTokens": 0}},
            "b": {"usage": {"inputTokens": 10, "outputTokens": 1, "cacheReadTokens": 0, "cacheWriteTokens": 0}}}});
        let u = Copilot::usage(Some(&file));
        assert_eq!((u[0].value, u[1].value, u[4].value, u[5].value), (Some(5010.0), Some(251.0), Some(1.0), Some(2.5)));
        assert!(Copilot::usage(None).iter().all(|x| x.value.is_none()));
        let lines = vec![r#"{"type":"session.error","data":{"errorType":"authentication","message":"Authentication failed\n  Check your key.","statusCode":401}}"#.to_string(), r#"{"type":"result","exitCode":1}"#.to_string()];
        assert_eq!(Copilot::error(&lines).as_deref(), Some("Authentication failed Check your key."));
        assert!(!Copilot::keep(r#"{"type":"assistant.message_delta","data":{}}"#) && Copilot::keep(r#"{"type":"assistant.message","data":{}}"#));
    }
}
