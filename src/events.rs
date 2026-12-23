//! The stream of events of a product (ADR-SMT-030): `events.jsonl` in its state directory, one JSON
//! object per line, numbered by `seq`. Hobsmith writes an event where it writes the same fact to the
//! journal, so the two agree; viewers read the stream and never write it.

use std::io::{BufRead, Read, Seek, SeekFrom, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Map, Value, json};

/// The version of the format; adding a field or a type keeps it.
pub const FORMAT: u64 = 1;

pub const FILE: &str = "events.jsonl";

/// The stream rotates past this size; rotated files are `events.<n>.jsonl`, oldest first, and are
/// compressed at once to `events.<n>.jsonl.gz`.
const ROTATE_BYTES: u64 = 50 * 1024 * 1024;

/// The id of this process's session, the same for all its events.
fn run_id() -> &'static str {
    static RUN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    RUN.get_or_init(|| format!("{}-{}", std::process::id(), crate::lock::epoch_now()))
}

pub fn now_rfc3339() -> String {
    let d = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = d.as_secs() as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem % 3600 / 60, rem % 60, d.subsec_millis())
}

/// An event's `at` in the machine's local time, `YYYY-MM-DD HH:MM:SS`, for people.
pub fn local_time(at: &str) -> String {
    epoch_of(at).and_then(local_epoch).unwrap_or_else(|| at.to_string())
}

/// Seconds since the epoch in the machine's local time, in the same form.
pub fn local_epoch(secs: i64) -> Option<String> {
    let t = secs as _;
    // SAFETY: localtime_r fills the struct we pass and keeps no pointer to it.
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec))
}

/// The day in the machine's local time, as `2026-12-23`.
pub fn today() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    local_epoch(now as i64).map(|t| t[..10].to_string()).unwrap_or_default()
}

/// Seconds since the epoch of an `at` the stream wrote (RFC 3339, UTC).
pub fn epoch_of(at: &str) -> Option<i64> {
    let (date, time) = at.split_once('T')?;
    let d: Vec<i64> = date.split('-').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let t: Vec<f64> = time.trim_end_matches('Z').split(':').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    if d.len() != 3 || t.len() != 3 {
        return None;
    }
    let (y, m) = if d[1] <= 2 { (d[0] - 1, d[1] + 9) } else { (d[0], d[1] - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d[2] - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146097 + doe - 719468) * 86400 + (t[0] * 3600.0 + t[1] * 60.0 + t[2]) as i64)
}

/// The `seq` of the last event of a rotated file, compressed or not, or 0.
fn last_seq_of_rotated(p: &Path) -> u64 {
    open_lines(p).and_then(|r| r.lines().map_while(std::result::Result::ok).filter_map(|l| serde_json::from_str::<Value>(&l).ok()).filter_map(|v| v["seq"].as_u64()).last()).unwrap_or(0)
}

/// The `seq` of the last whole line of an open stream, or 0.
fn last_seq(f: &mut std::fs::File) -> Result<u64> {
    let len = f.metadata()?.len();
    if len == 0 {
        return Ok(0);
    }
    let back = len.min(64 * 1024);
    f.seek(SeekFrom::Start(len - back))?;
    // The window may begin inside a multi-byte character: decode it lossily, so that the first,
    // partial line is simply not a valid event.
    let mut tail = Vec::new();
    f.read_to_end(&mut tail)?;
    let tail = String::from_utf8_lossy(&tail);
    Ok(tail.lines().rev().find_map(|l| serde_json::from_str::<Value>(l).ok()).and_then(|v| v["seq"].as_u64()).unwrap_or(0))
}

/// Append one event to the stream at `path`, under an exclusive lock so that several processes
/// number their events in one order. Returns its `seq`.
pub fn append(path: &Path, kind: &str, item: Option<&str>, fields: Value) -> Result<u64> {
    append_rotating(path, kind, item, fields, ROTATE_BYTES)
}

fn append_rotating(path: &Path, kind: &str, item: Option<&str>, fields: Value, rotate_bytes: u64) -> Result<u64> {
    let mut f = std::fs::OpenOptions::new().create(true).read(true).append(true).open(path).with_context(|| format!("opening {}", path.display()))?;
    // SAFETY: flock on a file descriptor we own; released when `f` is closed.
    if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX) } != 0 {
        anyhow::bail!("locking {}", path.display());
    }
    let mut seq = last_seq(&mut f)?;
    if seq == 0 {
        seq = rotated(path).last().map(|p| last_seq_of_rotated(p)).unwrap_or(0);
    }
    seq += 1;
    let mut ev = Map::new();
    ev.insert("v".into(), json!(FORMAT));
    ev.insert("seq".into(), json!(seq));
    ev.insert("at".into(), json!(now_rfc3339()));
    ev.insert("run".into(), json!(run_id()));
    ev.insert("type".into(), json!(kind));
    if let Some(i) = item {
        ev.insert("item".into(), json!(i));
    }
    if let Value::Object(m) = fields {
        for (k, v) in m {
            if !v.is_null() {
                ev.insert(k, v);
            }
        }
    }
    let mut line = serde_json::to_string(&Value::Object(ev))?;
    line.push('\n');
    f.write_all(line.as_bytes())?;
    if f.metadata()?.len() > rotate_bytes {
        let n = numbered(path).last().map_or(0, |(n, _)| *n) + 1;
        std::fs::rename(path, path.with_file_name(format!("events.{n}.jsonl")))?;
        // Still under the lock, so no other writer meets a half-compressed file. A failure leaves
        // the plain file, which the next rotation compresses; reading handles both.
        for (_, p) in numbered(path) {
            if p.extension().is_some_and(|e| e == "jsonl") {
                let _ = compress(&p);
            }
        }
    }
    Ok(seq)
}

/// Compress a rotated file to `<file>.gz` and remove it. The `.gz` appears whole or not at all, and
/// the plain file goes only after it, so a reader finds one of the two at every moment.
fn compress(plain: &Path) -> Result<()> {
    let name = plain.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let (tmp, gz) = (plain.with_file_name(format!("{name}.gz.tmp")), plain.with_file_name(format!("{name}.gz")));
    let mut src = std::fs::File::open(plain)?;
    let mut enc = flate2::write::GzEncoder::new(std::io::BufWriter::new(std::fs::File::create(&tmp)?), flate2::Compression::new(6));
    std::io::copy(&mut src, &mut enc)?;
    enc.finish()?.flush()?;
    std::fs::rename(&tmp, &gz)?;
    std::fs::remove_file(plain)?;
    Ok(())
}

/// The lines of a rotated or open stream file, decompressing `.gz`. When a file was compressed
/// (or its compressed twin not yet removed) since the path was listed, the other form is read.
fn open_lines(p: &Path) -> Option<Box<dyn BufRead>> {
    let name = p.file_name()?.to_string_lossy().to_string();
    let twin = match name.strip_suffix(".gz") {
        Some(plain) => p.with_file_name(plain),
        None => p.with_file_name(format!("{name}.gz")),
    };
    for q in [p, twin.as_path()] {
        if let Ok(f) = std::fs::File::open(q) {
            return Some(if q.extension().is_some_and(|e| e == "gz") {
                Box::new(std::io::BufReader::new(flate2::read::MultiGzDecoder::new(f)))
            } else {
                Box::new(std::io::BufReader::new(f))
            });
        }
    }
    None
}

/// The rotated files with their numbers, oldest first; a compressed file hides its plain twin.
fn numbered(path: &Path) -> Vec<(u64, PathBuf)> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut v: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let rest = name.strip_prefix("events.")?;
            let n = rest.strip_suffix(".jsonl.gz").or_else(|| rest.strip_suffix(".jsonl"))?.parse().ok()?;
            Some((n, e.path()))
        })
        .collect();
    // `.gz` sorts after the plain name of the same number; keep the compressed one.
    v.sort();
    v.dedup_by(|b, a| a.0 == b.0 && { a.1 = b.1.clone(); true });
    v
}

/// The rotated files of a stream, oldest first: `events.<n>.jsonl`, or `events.<n>.jsonl.gz` once
/// compressed.
pub fn rotated(path: &Path) -> Vec<PathBuf> {
    numbered(path).into_iter().map(|(_, p)| p).collect()
}

/// Every event after `from`, oldest first, from the rotated files and the stream.
pub fn read_from(path: &Path, from: u64) -> Result<Vec<Value>> {
    let mut out = Vec::new();
    for p in rotated(path).into_iter().chain([path.to_path_buf()]) {
        let Some(lines) = open_lines(&p) else { continue };
        for line in lines.lines() {
            let Ok(line) = line else { break };
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && v["seq"].as_u64().is_some_and(|s| s > from)
            {
                out.push(v);
            }
        }
    }
    Ok(out)
}

/// The events of one item after `from`, oldest first. The stream is long and is asked for often: a line of
/// another item is not parsed, and the rotated files are left alone when `from` is not in them.
pub fn of_item(path: &Path, item: &str, from: u64) -> Result<Vec<Value>> {
    let first = open_lines(path).and_then(|l| l.lines().next()?.ok()).and_then(|l| serde_json::from_str::<Value>(&l).ok()).and_then(|v| v["seq"].as_u64());
    let old = if first.is_some_and(|f| f <= from + 1) { vec![] } else { rotated(path) };
    let name = json!(item).to_string();
    let mut out = Vec::new();
    for p in old.into_iter().chain([path.to_path_buf()]) {
        let Some(lines) = open_lines(&p) else { continue };
        for line in lines.lines().map_while(Result::ok).filter(|l| l.contains(&name)) {
            if let Ok(v) = serde_json::from_str::<Value>(&line)
                && v["item"] == item
                && v["seq"].as_u64().is_some_and(|s| s > from)
            {
                out.push(v);
            }
        }
    }
    Ok(out)
}

/// Follows a stream: each call gives the whole lines written since the last, across a rotation.
pub struct Follower {
    path: PathBuf,
    pos: u64,
    /// The number of the newest rotated file, to notice a rotation however long the new file is.
    top: u64,
    pub last: u64,
    partial: Vec<u8>,
}

fn top_rotated(path: &Path) -> u64 {
    numbered(path).last().map_or(0, |(n, _)| *n)
}

/// Take the whole lines off the front of `partial`, leaving any unfinished line in it. The bytes
/// are decoded per line, so a read that stops inside a character never fails the others.
fn whole_lines(partial: &mut Vec<u8>) -> Vec<String> {
    let mut out = Vec::new();
    while let Some(nl) = partial.iter().position(|b| *b == b'\n') {
        let line: Vec<u8> = partial.drain(..=nl).collect();
        out.push(String::from_utf8_lossy(&line).into_owned());
    }
    out
}

impl Follower {
    /// Start after event `from`; the events up to now come from `read_from`.
    pub fn new(path: &Path, from: u64) -> Follower {
        let pos = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        Follower { path: path.to_path_buf(), pos, top: top_rotated(path), last: from, partial: Vec::new() }
    }

    pub fn poll(&mut self) -> Result<Vec<Value>> {
        let len = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
        if len < self.pos || top_rotated(&self.path) != self.top {
            // Rotated: what is left of the old file was read by `read_from` below.
            self.pos = 0;
            self.partial.clear();
            let missed = read_from(&self.path, self.last)?;
            self.top = top_rotated(&self.path);
            self.pos = std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0);
            if let Some(l) = missed.last().and_then(|v| v["seq"].as_u64()) {
                self.last = l;
            }
            return Ok(missed);
        }
        if len == self.pos {
            return Ok(vec![]);
        }
        let mut f = std::fs::File::open(&self.path)?;
        f.seek(SeekFrom::Start(self.pos))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)?;
        self.pos += buf.len() as u64;
        self.partial.extend_from_slice(&buf);
        let mut out = Vec::new();
        for line in whole_lines(&mut self.partial) {
            if let Ok(v) = serde_json::from_str::<Value>(line.trim())
                && let Some(s) = v["seq"].as_u64()
                && s > self.last
            {
                self.last = s;
                out.push(v);
            }
        }
        Ok(out)
    }
}

/// The file or command a tool acted on, as one short line.
fn target_of(input: &Value) -> Option<String> {
    let t = ["file_path", "filePath", "path", "Path", "TargetFile", "CommandLine", "command", "code", "pattern", "url", "query", "description"]
        .iter()
        .find_map(|k| input.get(*k).and_then(Value::as_str).map(str::to_string))
        .or_else(|| (!input.is_null()).then(|| input.to_string()))?;
    let one: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Some(one.chars().take(200).collect())
}

fn short(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(200).collect()
}

/// The most of one message of an agent that the stream keeps.
const MAX_TEXT: usize = 8000;

/// What an agent said: a short line of it, and the whole where that is more.
fn said(t: &str) -> Value {
    let (summary, whole) = (short(t), t.trim());
    if whole == summary {
        return json!({"what": "text", "summary": summary});
    }
    json!({"what": "text", "summary": summary, "text": whole.chars().take(MAX_TEXT).collect::<String>()})
}

/// The `agent` events of one line of an agent's log (ADR-SMT-030 §1), for the JSON lines of
/// OpenCode, Claude Code, Pi, Antigravity, Muse Code and Copilot CLI alike: `what` is `tool`, `text`, `turn` (tokens of one model turn), `result`
/// or `rate_limit`.
pub fn agent_events(line: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    match line.get("type").and_then(Value::as_str) {
        // OpenCode
        Some("tool_use") => {
            let part = &line["part"];
            out.push(json!({"what": "tool", "tool": part["tool"], "target": target_of(&part["state"]["input"]), "status": part["state"]["status"]}));
        }
        Some("text") => {
            if let Some(t) = line["part"]["text"].as_str().filter(|t| !t.trim().is_empty()) {
                out.push(said(t));
            }
        }
        Some("step_finish") => {
            let t = &line["part"]["tokens"];
            out.push(json!({"what": "turn", "tokens": {"input": t["input"], "output": t["output"], "reasoning": t["reasoning"], "cache_read": t["cache"]["read"], "cache_write": t["cache"]["write"]}}));
        }
        // Claude Code
        Some("assistant") => {
            for c in line["message"]["content"].as_array().into_iter().flatten() {
                match c.get("type").and_then(Value::as_str) {
                    Some("tool_use") => out.push(json!({"what": "tool", "tool": c["name"], "target": target_of(&c["input"])})),
                    Some("text") => {
                        if let Some(t) = c["text"].as_str().filter(|t| !t.trim().is_empty()) {
                            out.push(said(t));
                        }
                    }
                    _ => {}
                }
            }
            let u = &line["message"]["usage"];
            if u.is_object() {
                out.push(json!({"what": "turn", "message": line["message"]["id"], "tokens": {"input": u["input_tokens"], "output": u["output_tokens"], "cache_read": u["cache_read_input_tokens"], "cache_write": u["cache_creation_input_tokens"]}}));
            }
        }
        Some("result") if line.get("exitCode").is_some() => {
            out.push(json!({"what": "result", "duration_ms": line["usage"]["sessionDurationMs"], "premium_requests": line["usage"]["premiumRequests"]}));
        }
        Some("result") => {
            let u = &line["usage"];
            out.push(json!({"what": "result", "cost_usd": line["total_cost_usd"], "duration_ms": line["duration_ms"], "tokens": {"input": u["input_tokens"], "output": u["output_tokens"], "cache_read": u["cache_read_input_tokens"], "cache_write": u["cache_creation_input_tokens"]}}));
        }
        // Pi
        Some("tool_execution_start") => {
            out.push(json!({"what": "tool", "tool": line["toolName"], "target": target_of(&line["args"])}));
        }
        Some("message_end") if line["message"]["role"] == "assistant" => {
            let m = &line["message"];
            for t in m["content"].as_array().into_iter().flatten().filter(|c| c["type"] == "text").filter_map(|c| c["text"].as_str()).filter(|t| !t.trim().is_empty()) {
                out.push(said(t));
            }
            let u = &m["usage"];
            out.push(json!({"what": "turn", "tokens": {"input": u["input"], "output": u["output"], "reasoning": u["reasoning"], "cache_read": u["cacheRead"], "cache_write": u["cacheWrite"]}}));
        }
        // Antigravity
        None if line["event"] == "step_update" => {
            let s = &line["step_update"];
            match (s["step_type"].as_str(), s["state"].as_str()) {
                (Some("tool"), Some("ACTIVE")) => out.push(json!({"what": "tool", "tool": s["tool_name"], "target": target_of(&s["tool_info"]["parameters"])})),
                (Some("agent_response"), Some("DONE")) => {
                    if let Some(t) = s["text_delta"].as_str().filter(|t| !t.trim().is_empty()) {
                        out.push(said(t));
                    }
                    let u = &s["usage"];
                    out.push(json!({"what": "turn", "tokens": {"input": u["input_tokens"], "output": u["output_tokens"], "reasoning": u["thinking_tokens"], "cache_read": u["cache_read_tokens"]}}));
                }
                _ => {}
            }
        }
        // Muse Code
        None if line["payload_type"] == "tool.result" => {
            let p = &line["payload"];
            out.push(json!({"what": "tool", "tool": p["correlation_facts"]["tool_name"], "target": p["edit_facts"]["path"]}));
        }
        None if line["payload_type"] == "run.usage" => {
            for m in line["payload"]["models"].as_array().into_iter().flatten() {
                out.push(json!({"what": "turn", "tokens": {"input": m["input_tokens"], "output": m["output_tokens"], "reasoning": m["reasoning_tokens"], "cache_read": m["cached_tokens"]}}));
            }
        }
        // Copilot CLI, which reports the tokens a turn read only when it ends
        Some("tool.execution_start") => {
            let d = &line["data"];
            out.push(json!({"what": "tool", "tool": d["toolName"], "target": target_of(&d["arguments"])}));
        }
        Some("assistant.message") => {
            let d = &line["data"];
            if let Some(t) = d["content"].as_str().filter(|t| !t.trim().is_empty()) {
                out.push(said(t));
            }
            if d["outputTokens"].is_number() {
                out.push(json!({"what": "turn", "tokens": {"output": d["outputTokens"]}}));
            }
        }
        Some("rate_limit_event") => {
            let r = &line["rate_limit_info"];
            if r.get("utilization").is_none_or(Value::is_null) {
                return out;
            }
            out.push(json!({"what": "rate_limit", "status": r["status"], "window": r["rateLimitType"], "utilization": r["utilization"], "resets_at": r["resetsAt"]}));
        }
        _ => {}
    }
    out
}

/// Turns an agent's log into `agent` events while it is written, until dropped; the last lines
/// are read when it is dropped.
pub struct LogWatch {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl LogWatch {
    /// `workspace` is cut from the front of the paths the agent's tools name.
    pub fn start(events: &Path, item: &str, attempt: i64, role: &str, log: &Path, workspace: &Path) -> LogWatch {
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (events, item, role, log, flag) = (events.to_path_buf(), item.to_string(), role.to_string(), log.to_path_buf(), stop.clone());
        let prefix = format!("{}/", workspace.display());
        let thread = std::thread::spawn(move || {
            let mut pos = 0u64;
            let mut partial: Vec<u8> = Vec::new();
            // Claude Code repeats a message's usage with each of its parts: one turn per message.
            let mut turns = std::collections::BTreeSet::<String>::new();
            // Antigravity tells an answer in pieces, of which only the last is marked as such.
            let mut pieces = String::new();
            loop {
                let last = flag.load(std::sync::atomic::Ordering::SeqCst);
                if let Ok(mut f) = std::fs::File::open(&log)
                    && f.seek(SeekFrom::Start(pos)).is_ok()
                {
                    let mut buf = Vec::new();
                    if f.read_to_end(&mut buf).is_ok() {
                        pos += buf.len() as u64;
                        partial.extend_from_slice(&buf);
                        for line in whole_lines(&mut partial) {
                            let Ok(mut v) = serde_json::from_str::<Value>(line.trim()) else { continue };
                            if v["step_update"]["step_type"] == "agent_response" {
                                pieces.push_str(v["step_update"]["text_delta"].as_str().unwrap_or_default());
                                if v["step_update"]["state"] != "DONE" {
                                    continue;
                                }
                                v["step_update"]["text_delta"] = json!(std::mem::take(&mut pieces));
                            }
                            // Muse Code does too, and marks none: an answer ends where something else begins.
                            if v["payload_type"] == "run.output.delta" {
                                pieces.push_str(v["payload"]["text"].as_str().unwrap_or_default());
                                continue;
                            }
                            let mut seen = agent_events(&v);
                            if v["payload_type"].is_string() && !pieces.trim().is_empty() {
                                seen.insert(0, said(&std::mem::take(&mut pieces)));
                            }
                            for mut e in seen {
                                if let Some(m) = e.get("message").and_then(Value::as_str).map(str::to_string) {
                                    if !turns.insert(m) {
                                        continue;
                                    }
                                    e.as_object_mut().map(|o| o.remove("message"));
                                }
                                if let Some(t) = e.get("target").and_then(Value::as_str) {
                                    e["target"] = json!(t.replace(&prefix, ""));
                                }
                                e["attempt"] = json!(attempt);
                                e["role"] = json!(role);
                                let _ = append(&events, "agent", Some(&item), e);
                            }
                        }
                    }
                }
                if last {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });
        LogWatch { stop, thread: Some(thread) }
    }
}

impl Drop for LogWatch {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copilot_lines_become_agent_events() {
        let of = |l: &str| agent_events(&serde_json::from_str(l).unwrap());
        assert_eq!(of(r#"{"type":"tool.execution_start","data":{"toolName":"create","arguments":{"path":"a.md","file_text":"x"}}}"#), vec![json!({"what": "tool", "tool": "create", "target": "a.md"})]);
        let m = of(r#"{"type":"assistant.message","data":{"content":"First, a file.","outputTokens":50}}"#);
        assert_eq!(m, vec![json!({"what": "text", "summary": "First, a file."}), json!({"what": "turn", "tokens": {"output": 50}})]);
        let r = of(r#"{"type":"result","exitCode":0,"usage":{"premiumRequests":1,"sessionDurationMs":124}}"#);
        assert_eq!(r, vec![json!({"what": "result", "duration_ms": 124, "premium_requests": 1})]);
    }

    #[test]
    fn a_long_message_is_kept_whole_beside_its_short_line() {
        let long = format!("First.\n\n- {}", "x".repeat(300));
        let e = agent_events(&json!({"type": "text", "part": {"text": format!("{long}\n")}})).remove(0);
        assert_eq!((e["text"].as_str(), e["summary"].as_str().map(str::len)), (Some(long.as_str()), Some(200)));
        assert!(agent_events(&json!({"type": "text", "part": {"text": " Short. "}}))[0].get("text").is_none());
    }

    #[test]
    fn the_events_of_an_item_are_found_across_rotations() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(FILE);
        for i in 0..40 {
            append_rotating(&p, "agent", Some(if i % 2 == 0 { "PI-1" } else { "PI-10" }), json!({"what": "text", "summary": format!("PI-1 {i}")}), 600).unwrap();
        }
        assert!(!rotated(&p).is_empty());
        let all = of_item(&p, "PI-1", 0).unwrap();
        assert_eq!((all.len(), all[0]["seq"].as_u64(), all[19]["seq"].as_u64()), (20, Some(1), Some(39)));
        assert_eq!(of_item(&p, "PI-1", 5).unwrap().len(), 17);
        assert_eq!(of_item(&p, "PI-1", 37).unwrap().len(), 1);
        assert!(of_item(&p, "PI-1", 40).unwrap().is_empty() && of_item(&p, "PI-2", 0).unwrap().is_empty());
    }

    #[test]
    fn events_are_numbered_and_followed() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(FILE);
        assert_eq!(append(&p, "drive_start", None, json!({"pid": 1})).unwrap(), 1);
        let mut f = Follower::new(&p, 1);
        assert_eq!(append(&p, "node_enter", Some("PI-1"), json!({"node": "author", "variant": null})).unwrap(), 2);
        let got = f.poll().unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0]["type"].as_str(), got[0]["item"].as_str(), got[0]["v"].as_u64()), (Some("node_enter"), Some("PI-1"), Some(1)));
        assert!(got[0].get("variant").is_none());
        assert_eq!(read_from(&p, 0).unwrap().len(), 2);
        assert!(f.poll().unwrap().is_empty());
        let at = got[0]["at"].as_str().unwrap();
        assert_eq!((at.len(), &at[10..11], &at[23..]), (24, "T", "Z"));
    }

    #[test]
    fn a_window_that_starts_inside_a_character_still_numbers_the_next_event() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(FILE);
        // A long run of two-byte characters, so that the 64 KiB window `last_seq` reads begins
        // inside one: pad after the run until the window's first byte is a continuation byte.
        let mut pad = 0;
        let content = loop {
            let line1 = "{\"seq\":1,\"type\":\"a\"}\n";
            let body = format!("{}{}\n{{\"seq\":2,\"type\":\"b\"}}\n", "é".repeat(40_000), "a".repeat(pad));
            let content = format!("{line1}{body}");
            let w = content.len() - 64 * 1024;
            if content.as_bytes()[w] & 0xC0 == 0x80 {
                break content;
            }
            pad += 1;
        };
        std::fs::write(&p, content).unwrap();
        assert_eq!(append(&p, "node_enter", None, json!({})).unwrap(), 3);
    }

    #[test]
    fn whole_lines_keep_an_unfinished_line_as_bytes() {
        let mut partial = "bé\nc".as_bytes().to_vec();
        assert_eq!(whole_lines(&mut partial), vec!["bé\n".to_string()]);
        assert_eq!(partial, b"c");
    }

    #[test]
    fn rotated_files_are_compressed_and_still_read() {
        let t = tempfile::tempdir().unwrap();
        let p = t.path().join(FILE);
        // A plain rotated file left by an older Hobsmith, which the next rotation compresses.
        std::fs::write(t.path().join("events.1.jsonl"), "{\"seq\":1,\"type\":\"drive_start\"}\n").unwrap();
        let mut f = Follower::new(&p, 1);
        for i in 0..40 {
            let seq = append_rotating(&p, "node_enter", Some("PI-1"), json!({"node": "author", "visit": i}), 600).unwrap();
            assert_eq!(seq, i + 2);
        }
        let names: Vec<String> = std::fs::read_dir(t.path()).unwrap().flatten().map(|e| e.file_name().to_string_lossy().to_string()).collect();
        assert!(names.iter().any(|n| n == "events.1.jsonl.gz"), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with(".jsonl") && n != FILE), "plain rotated files remain: {names:?}");
        assert!(!names.iter().any(|n| n.ends_with(".tmp")), "{names:?}");
        assert!(rotated(&p).len() > 3, "{names:?}");
        let all = read_from(&p, 0).unwrap();
        assert_eq!(all.iter().filter_map(|e| e["seq"].as_u64()).collect::<Vec<_>>(), (1..=41).collect::<Vec<_>>());
        assert_eq!(read_from(&p, 38).unwrap().len(), 3);
        // A follower that missed a rotation, even of compressed files, still gets every event once.
        let got = f.poll().unwrap();
        assert_eq!(got.iter().filter_map(|e| e["seq"].as_u64()).collect::<Vec<_>>(), (2..=41).collect::<Vec<_>>());
        // A new run numbers on from the compressed files when the open one is empty.
        std::fs::write(&p, "").unwrap();
        assert_eq!(append_rotating(&p, "drive_start", None, json!({}), 1 << 20).unwrap(), 42);
    }

    #[test]
    fn both_agents_logs_give_the_same_events() {
        let oc = json!({"type": "tool_use", "part": {"tool": "edit", "state": {"input": {"filePath": "stack/a.c", "oldString": "x"}, "status": "completed"}}});
        assert_eq!(agent_events(&oc), vec![json!({"what": "tool", "tool": "edit", "target": "stack/a.c", "status": "completed"})]);
        let cc = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "name": "Bash", "input": {"command": "ctest  --test-dir\n b"}}], "usage": {"input_tokens": 2, "output_tokens": 16, "cache_read_input_tokens": 4419, "cache_creation_input_tokens": 9168}}});
        let e = agent_events(&cc);
        assert_eq!(e[0], json!({"what": "tool", "tool": "Bash", "target": "ctest --test-dir b"}));
        assert_eq!(e[1]["tokens"]["cache_read"], json!(4419));
        let t = tempfile::tempdir().unwrap();
        let (ev, log) = (t.path().join(FILE), t.path().join("a.jsonl"));
        let w = LogWatch::start(&ev, "PI-1", 3, "developer", &log, t.path());
        std::fs::write(&log, format!("{oc}\n{{\"type\": \"text\", \"part\": {{\"text\": \"done\"}}}}\n")).unwrap();
        drop(w);
        let got = read_from(&ev, 0).unwrap();
        assert_eq!(got.len(), 2);
        assert_eq!((got[1]["what"].as_str(), got[1]["attempt"].as_i64(), got[1]["item"].as_str()), (Some("text"), Some(3), Some("PI-1")));
    }
}
