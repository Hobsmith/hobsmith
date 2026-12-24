//! Hobsmith's only access to a product's Syscribe model (ADR-SMT-001, Architecture::ModelClient).
//!
//! Reads and guarded writes go through a long-lived `syscribe mcp` server; claims and releases
//! go through the `syscribe` command-line tool, which reserves them to itself.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The actor name Hobsmith writes under.
pub const ACTOR: &str = "hobsmith";

/// The tools that change the model.
const WRITES: &[&str] = &["apply_changes", "question"];

/// The server ended before it answered.
#[derive(Debug)]
struct Stopped(String);

impl std::fmt::Display for Stopped {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "the Syscribe server stopped while answering `{}`", self.0)
    }
}

impl std::error::Error for Stopped {}

pub struct ModelClient {
    model: PathBuf,
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_request: u64,
}

/// A work item as Hobsmith sees it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WorkItem {
    pub id: String,
    pub name: String,
    pub status: String,
    /// The task kind named by the `Hobsmith::WorkItem` stereotype, if any.
    pub kind: Option<String>,
    /// The items this one fixes (`fixes` of the stereotype): a defect found after they passed
    /// their review counts as a miss of that review (ADR-SMT-025).
    pub fixes: Vec<String>,
    /// How pressing it is with all that waits for it, where Syscribe offers it (ADR-SMT-035).
    #[serde(default)]
    pub priority: crate::priority::Priority,
}

/// One operation of an atomic batch of model changes.
#[derive(Debug, Clone, Serialize)]
pub struct Op {
    pub op: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#ref: Option<String>,
    pub fields: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
}

/// What a batch of changes would do, or did.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BatchOutcome {
    #[serde(default)]
    pub diff: String,
    pub written: bool,
    #[serde(rename = "validationDelta", default)]
    pub delta: Value,
    /// Why a write was refused (`written: false` with no error).
    #[serde(default)]
    pub reason: Option<String>,
}

impl BatchOutcome {
    /// Errors the batch would introduce.
    pub fn new_errors(&self) -> Vec<Value> {
        self.delta.get("newErrors").and_then(Value::as_array).cloned().unwrap_or_default()
    }
}

/// What Hobsmith writes into the model may be the end of a command's output, and the model may be public: the home folder of this
/// machine is written `~`.
pub fn without_home(text: &str, home: Option<&str>) -> String {
    match home.map(|h| h.trim_end_matches('/')).filter(|h| h.len() > 1) {
        Some(h) => text.replace(&format!("{h}/"), "~/"),
        None => text.to_string(),
    }
}

impl ModelClient {
    /// Start a server again in place of one that stopped. A run holds its client for hours, and
    /// the server under it may have been killed meanwhile (PI-EX-475).
    fn restart(&mut self) -> Result<()> {
        *self = ModelClient::start(&self.model.clone())?;
        Ok(())
    }

    /// The process of the server, for a test that stops it.
    pub fn server_pid(&self) -> u32 {
        self.child.id()
    }

    /// Start a Syscribe server for the model at `model`.
    pub fn start(model: &Path) -> Result<ModelClient> {
        let mut child = Command::new("syscribe")
            .arg("-m")
            .arg(model)
            .args(["mcp", "--no-watch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .context("starting `syscribe mcp`; is syscribe installed?")?;
        let stdin = child.stdin.take().context("server stdin")?;
        let stdout = BufReader::new(child.stdout.take().context("server stdout")?);
        let mut c = ModelClient { model: model.to_path_buf(), child, stdin, stdout, next_request: 1 };
        c.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "hobsmith", "version": env!("CARGO_PKG_VERSION")}}),
        )?;
        c.notify("notifications/initialized")?;
        Ok(c)
    }

    fn notify(&mut self, method: &str) -> Result<()> {
        writeln!(self.stdin, "{}", json!({"jsonrpc": "2.0", "method": method}))?;
        self.stdin.flush()?;
        Ok(())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.next_request;
        self.next_request += 1;
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        if writeln!(self.stdin, "{line}").and_then(|_| self.stdin.flush()).is_err() {
            return Err(Stopped(method.into()).into());
        }
        let mut line = String::new();
        loop {
            line.clear();
            if self.stdout.read_line(&mut line)? == 0 {
                return Err(Stopped(method.into()).into());
            }
            let msg: Value = match serde_json::from_str(&line) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if msg.get("id").and_then(Value::as_u64) != Some(id) {
                continue; // a notification, or a stale reply
            }
            if let Some(err) = msg.get("error") {
                bail!("Syscribe server error on `{method}`: {err}");
            }
            return Ok(msg.get("result").cloned().unwrap_or(Value::Null));
        }
    }

    /// Call a tool and return its JSON answer. A tool error is an `Err` with its message.
    pub fn call(&mut self, tool: &str, args: Value) -> Result<Value> {
        let params = json!({"name": tool, "arguments": args});
        // A server found dead before the call is replaced. One that dies during it may have done
        // the work already, so only a call that changes nothing is made again.
        if !matches!(self.child.try_wait(), Ok(None)) {
            self.restart()?;
        }
        let result = match self.request("tools/call", params.clone()) {
            Err(e) if !WRITES.contains(&tool) && e.downcast_ref::<Stopped>().is_some() => {
                self.restart()?;
                self.request("tools/call", params)?
            }
            r => r?,
        };
        let text = result
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if result.get("isError").and_then(Value::as_bool).unwrap_or(false) {
            bail!("{tool}: {text}");
        }
        Ok(serde_json::from_str(&text).unwrap_or(Value::String(text)))
    }

    /// The work item `id`, with its task kind if it has one.
    pub fn work_item(&mut self, id: &str) -> Result<WorkItem> {
        let v = self.call("get_element", json!({"ref": id}))?;
        Ok(work_item_from(&v))
    }

    /// The work items Syscribe would offer now, and those it skipped with their reasons.
    pub fn next_items(&mut self, limit: u32) -> Result<Value> {
        self.call("next_item", json!({"limit": limit}))
    }

    /// The bounded briefing bundle for an element.
    pub fn context(&mut self, id: &str, max_bytes: u32) -> Result<Value> {
        self.call("context", json!({"element": id, "max_bytes": max_bytes}))
    }

    pub fn next_id(&mut self, prefix: &str) -> Result<String> {
        let v = self.call("next_id", json!({"prefix": prefix}))?;
        v.get("id").and_then(Value::as_str).map(str::to_string).ok_or_else(|| anyhow!("next_id gave no id"))
    }

    /// Apply a batch of changes as one: all of them or none. With `dry_run`, nothing is written
    /// and the outcome says what would change and which findings it would add.
    pub fn apply(&mut self, ops: &[Op], dry_run: bool) -> Result<BatchOutcome> {
        let v = self.call("apply_changes", json!({"operations": ops, "dry_run": dry_run, "by": ACTOR}))?;
        serde_json::from_value(v).context("reading the apply_changes outcome")
    }

    /// Apply a batch only if a dry run shows it adds no validation error. Syscribe's batch is
    /// all-or-nothing when an operation fails, but it does write a batch that leaves the model
    /// invalid; Hobsmith never does.
    pub fn apply_checked(&mut self, ops: &[Op]) -> Result<BatchOutcome> {
        let dry = self.apply(ops, true)?;
        let errors = dry.new_errors();
        if !errors.is_empty() {
            bail!("the change would add {} validation error(s): {}", errors.len(), serde_json::to_string(&errors)?);
        }
        let done = self.apply(ops, false)?;
        if !done.written {
            bail!("the change was refused: {}", done.reason.as_deref().unwrap_or("no reason given"));
        }
        Ok(done)
    }

    /// Add a question for a person to a work item.
    pub fn ask(&mut self, item: &str, text: &str) -> Result<Value> {
        let text = without_home(text, std::env::var("HOME").ok().as_deref());
        self.call("question", json!({"item": item, "op": "add", "text": text, "dry_run": false, "by": ACTOR}))
    }

    /// Questions of one work item.
    pub fn questions(&mut self, item: &str) -> Result<Value> {
        self.call("questions", json!({"item": item}))
    }

    /// Re-read the model from disk.
    pub fn reload(&mut self) -> Result<()> {
        self.call("reload", json!({}))?;
        Ok(())
    }

    /// Claim a work item through the command-line tool (claims are reserved to it).
    pub fn claim(&self, id: &str) -> Result<()> {
        self.cli(&["claim", id, "--by", ACTOR])
    }

    pub fn release(&self, id: &str) -> Result<()> {
        self.cli(&["release", id, "--by", ACTOR])
    }

    /// Log that an item that recurs was done this time, with the commit that did it or a note.
    pub fn complete(&self, id: &str, commit: Option<&str>, note: Option<&str>) -> Result<()> {
        let more: Vec<String> = commit.map(|c| format!("evidence.commit={c}")).into_iter().chain(note.map(|n| format!("note={n}"))).collect();
        let mut args = vec!["set", id, "completion.add", "outcome=done"];
        args.extend(more.iter().map(String::as_str));
        args.extend(["--by", ACTOR]);
        self.cli(&args)
    }

    fn cli(&self, args: &[&str]) -> Result<()> {
        let out = Command::new("syscribe").arg("-m").arg(&self.model).args(args).output()?;
        if !out.status.success() {
            bail!("syscribe {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
        }
        Ok(())
    }
}

impl Drop for ModelClient {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Read a work item out of a `get_element` answer.
pub fn work_item_from(v: &Value) -> WorkItem {
    let s = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_string();
    let st = v
        .get("stereotypes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|st| st.get("def").and_then(Value::as_str) == Some("Hobsmith::WorkItem"));
    let kind = st.and_then(|st| st.pointer("/values/kind")).and_then(Value::as_str).map(str::to_string);
    let fixes = match st.and_then(|st| st.pointer("/values/fixes")) {
        Some(Value::String(f)) => vec![f.clone()],
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => vec![],
    };
    WorkItem { id: s("id"), name: s("name"), status: s("status"), kind, fixes, priority: Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_does_not_name_the_home_folder() {
        assert_eq!(without_home("File \"/home/example/.local/x.py\", /home/example2/y", Some("/home/example")), "File \"~/.local/x.py\", /home/example2/y");
        assert_eq!(without_home("/a", Some("/")), "/a");
        assert_eq!(without_home("/a", None), "/a");
    }

    #[test]
    fn reads_kind_from_stereotype() {
        let v = json!({"id": "PI-X-001", "name": "n", "status": "todo", "type": "PlanningItem",
            "stereotypes": [{"def": "Other::Thing", "values": {"kind": "no"}},
                            {"def": "Hobsmith::WorkItem", "defaulted": [], "values": {"kind": "goal", "fixes": ["PI-X-000"]}}]});
        let w = work_item_from(&v);
        assert_eq!(w.kind.as_deref(), Some("goal"));
        assert_eq!(w.fixes, vec!["PI-X-000".to_string()]);
        assert_eq!(w.status, "todo");
        let plain = work_item_from(&json!({"id": "PI-X-002", "name": "n", "status": "todo"}));
        assert_eq!(plain.kind, None);
    }
}
