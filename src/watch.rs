//! Seeing what Hobsmith does (ADR-SMT-030): the state of each item folded from the event stream, the
//! snapshot a viewer starts from, and the text views of `hobsmith watch`, `log` and `history`.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::{Value, json};

use crate::config::Config;

/// What the stream says about one item: its latest run, and what came before.
#[derive(Debug, Clone, Default)]
pub struct ItemState {
    pub item: String,
    pub kind: String,
    pub planning: bool,
    /// The process session of its latest run, and whether that run has ended.
    pub run: String,
    pub ended: bool,
    pub started_at: String,
    pub node: Option<String>,
    pub visit: u64,
    pub variant: Option<String>,
    /// The nodes walked in the latest run, with their verdicts and times.
    pub path: Vec<Value>,
    /// The attempt in progress, if any, and every attempt of the latest run.
    pub attempt: Option<Value>,
    pub attempts: Vec<Value>,
    pub last_agent: Option<Value>,
    pub tokens: BTreeMap<String, f64>,
    pub tools: u64,
    pub checks: Vec<Value>,
    pub reviews: Vec<Value>,
    pub outcome: Option<Value>,
    pub waiting: Vec<String>,
    /// The outage the item's run is waiting out, if any (ADR-SMT-031).
    pub outage: Option<Value>,
    pub runs: u64,
    pub last_seq: u64,
}

impl ItemState {
    pub fn to_json(&self) -> Value {
        json!({
            "item": self.item, "kind": self.kind, "planning": self.planning, "run": self.run, "ended": self.ended,
            "started_at": self.started_at, "node": self.node, "visit": self.visit, "variant": self.variant,
            "path": self.path, "attempt": self.attempt, "attempts": self.attempts, "last_agent": self.last_agent,
            "tokens": self.tokens, "tools": self.tools, "checks": self.checks, "reviews": self.reviews,
            "outcome": self.outcome, "waiting": self.waiting, "outage": self.outage, "runs": self.runs, "last_seq": self.last_seq,
        })
    }

    /// Apply one event of this item.
    pub fn apply(&mut self, e: &Value) {
        let s = |k: &str| e[k].as_str().unwrap_or_default().to_string();
        self.last_seq = e["seq"].as_u64().unwrap_or(self.last_seq);
        match e["type"].as_str().unwrap_or_default() {
            "item_start" => {
                let (item, runs) = (self.item.clone(), self.runs);
                *self = ItemState { item, runs: runs + 1, last_seq: self.last_seq, ..Default::default() };
                self.kind = s("kind");
                self.planning = e["planning"].as_bool().unwrap_or(false);
                self.run = s("run");
                self.started_at = s("at");
            }
            "node_enter" => {
                self.node = Some(s("node"));
                self.visit = e["visit"].as_u64().unwrap_or(0);
                self.variant = e["variant"].as_str().map(str::to_string);
                if self.kind.is_empty() {
                    self.kind = s("kind");
                }
            }
            "node_exit" => self.path.push(json!({"node": e["node"], "verdict": e["verdict"], "to": e["to"], "reason": e["reason"], "duration_ms": e["duration_ms"], "at": e["at"]})),
            "limit" => self.path.push(json!({"node": e["node"], "verdict": "limit", "to": e["to"], "at": e["at"]})),
            "attempt_start" => {
                let a = json!({"attempt": e["attempt"], "role": e["role"], "profile": e["profile"], "model": e["model"], "started_at": e["at"]});
                self.attempt = Some(a.clone());
                self.attempts.push(a);
            }
            "attempt_end" => {
                self.attempt = None;
                if let Some(a) = self.attempts.iter_mut().rev().find(|a| a["attempt"] == e["attempt"] && a["role"] == e["role"]) {
                    for k in ["exit", "status", "cost_usd", "duration_ms", "log", "commit"] {
                        a[k] = e[k].clone();
                    }
                    a["ended_at"] = e["at"].clone();
                }
            }
            "agent" => {
                match e["what"].as_str() {
                    Some("turn") => {
                        for (k, v) in e["tokens"].as_object().into_iter().flatten() {
                            *self.tokens.entry(k.clone()).or_default() += v.as_f64().unwrap_or(0.0);
                        }
                    }
                    Some("tool") => self.tools += 1,
                    _ => {}
                }
                if e["what"] != "turn" {
                    self.last_agent = Some(json!({"what": e["what"], "tool": e["tool"], "target": e["target"], "summary": e["summary"], "at": e["at"]}));
                }
            }
            "check" => self.checks.push(json!({"check": e["check"], "verdict": e["verdict"], "at": e["at"]})),
            "review" => self.reviews.push(json!({"verdict": e["verdict"], "findings": e["findings"], "at": e["at"]})),
            "waiting" => self.waiting.push(s("question")),
            "outage" => self.outage = Some(json!({"what": e["what"], "profile": e["profile"], "until": e["until"], "since": e["at"]})),
            "outage_end" => self.outage = None,
            "item_end" => {
                self.ended = true;
                self.attempt = None;
                self.outcome = Some(json!({"outcome": e["outcome"], "reason": e["reason"], "branch": e["branch"], "cost_usd": e["cost_usd"], "duration_ms": e["duration_ms"], "items": e["items"], "at": e["at"]}));
            }
            _ => {}
        }
    }
}

/// The state of every item in the events, and the last drive event.
#[derive(Debug, Clone, Default)]
pub struct Fold {
    pub items: BTreeMap<String, ItemState>,
    pub drive: Option<Value>,
    pub rate_limit: Option<Value>,
    pub seq: u64,
}

impl Fold {
    pub fn apply(&mut self, e: &Value) {
        self.seq = e["seq"].as_u64().unwrap_or(self.seq);
        if let Some("drive_start" | "drive_end" | "drive_idle") = e["type"].as_str() {
            self.drive = Some(e.clone());
        }
        if e["what"] == "rate_limit" {
            self.rate_limit = Some(json!({"window": e["window"], "utilization": e["utilization"], "status": e["status"], "resets_at": e["resets_at"], "at": e["at"]}));
        }
        if let Some(item) = e["item"].as_str() {
            let st = self.items.entry(item.to_string()).or_insert_with(|| ItemState { item: item.to_string(), ..Default::default() });
            st.apply(e);
        }
    }
}

/// Whether the process of a run id (`<pid>-<start>`) is a live Hobsmith.
pub fn run_alive(run: &str) -> bool {
    run.split('-').next().and_then(|p| p.parse::<u32>().ok()).is_some_and(crate::lock::hobsmith_alive)
}

pub fn events_path(cfg: &Config) -> std::path::PathBuf {
    cfg.state_dir().join(crate::events::FILE)
}

/// Fold the whole stream of a product.
pub fn fold(cfg: &Config) -> Result<Fold> {
    let mut f = Fold::default();
    for e in crate::events::read_from(&events_path(cfg), 0)? {
        f.apply(&e);
    }
    Ok(f)
}

/// The graph of a kind as JSON: nodes with their sort, edges with their verdicts, limits.
pub fn graph_json(cfg: &Config, kind: &str) -> Option<Value> {
    let k = cfg.kinds.kind.get(kind)?;
    let g = crate::workflow::graph_of(cfg, k)?;
    let mut v = serde_json::to_value(&g).ok()?;
    for (name, n) in &g.node {
        v["node"][name]["sort"] = json!(n.sort().map(|s| format!("{s:?}").to_lowercase()).unwrap_or_default());
    }
    Some(v)
}

/// The snapshot a viewer starts from (ADR-SMT-030 §2). `next` is what `hobsmith next` would do,
/// when the caller has it.
pub fn snapshot(cfg: &Config, f: &Fold, next: Option<Value>) -> Value {
    let now = crate::lock::epoch_now();
    let beat: Option<Value> = std::fs::read_to_string(crate::lock::heartbeat_path(cfg)).ok().and_then(|t| serde_json::from_str(&t).ok());
    let pid = beat.as_ref().and_then(|b| b["pid"].as_u64()).unwrap_or(0) as u32;
    let alive = pid != 0 && crate::lock::hobsmith_alive(pid);
    let age = beat.as_ref().and_then(|b| b["at"].as_u64()).map(|at| now.saturating_sub(at));
    let running: Vec<&ItemState> = f.items.values().filter(|s| !s.ended && run_alive(&s.run)).collect();
    let mut graphs = serde_json::Map::new();
    for s in &running {
        if !s.planning
            && !graphs.contains_key(&s.kind)
            && let Some(g) = graph_json(cfg, &s.kind)
        {
            graphs.insert(s.kind.clone(), g);
        }
    }
    let mut recent: Vec<&ItemState> = f.items.values().filter(|s| s.ended).collect();
    recent.sort_by_key(|s| std::cmp::Reverse(s.last_seq));
    let waiting: Vec<Value> = f.items.values().filter(|s| s.ended && !s.waiting.is_empty()).map(|s| json!({"item": s.item, "questions": s.waiting})).collect();
    json!({
        "type": "snapshot",
        "v": crate::events::FORMAT,
        "seq": f.seq,
        "product": cfg.project.product.name,
        "driver": {"pid": alive.then_some(pid), "alive": alive, "heartbeat_age": age, "last": f.drive},
        "running": running.iter().map(|s| s.to_json()).collect::<Vec<_>>(),
        "graphs": graphs,
        "recent": recent.iter().take(20).map(|s| s.to_json()).collect::<Vec<_>>(),
        "waiting": waiting,
        "rate_limit": f.rate_limit,
        "next": next,
    })
}

fn secs_since(at: &str) -> Option<u64> {
    Some((crate::lock::epoch_now() as i64 - crate::events::epoch_of(at)?).max(0) as u64)
}

fn ago(at: &Value) -> String {
    match at.as_str().and_then(secs_since) {
        Some(s) if s < 120 => format!("{s} s ago"),
        Some(s) if s < 7200 => format!("{} min ago", s / 60),
        Some(s) => format!("{} h ago", s / 3600),
        None => String::new(),
    }
}

fn path_text(s: &ItemState) -> String {
    let mut out: Vec<String> = s.path.iter().map(|p| format!("{} {}", p["node"].as_str().unwrap_or("?"), p["verdict"].as_str().unwrap_or("?"))).collect();
    if let Some(n) = &s.node
        && !s.ended
    {
        out.push(format!("[{n}]"));
    }
    out.join(" → ")
}

fn tokens_text(t: &BTreeMap<String, f64>) -> String {
    let g = |k: &str| t.get(k).copied().unwrap_or(0.0);
    if t.is_empty() {
        return String::new();
    }
    format!("tokens: {:.0}k in, {:.0}k out, {:.0}k cached", (g("input") + g("cache_write")) / 1000.0, g("output") / 1000.0, g("cache_read") / 1000.0)
}

/// The text view of `hobsmith watch`.
pub fn render_text(snap: &Value, f: &Fold) -> String {
    let mut o = String::new();
    let d = &snap["driver"];
    o.push_str(&format!("{}  ·  event {}\n", snap["product"].as_str().unwrap_or(""), snap["seq"]));
    if d["alive"].as_bool() == Some(true) {
        o.push_str(&format!("driver    process {}, heartbeat {} s ago\n", d["pid"], d["heartbeat_age"]));
    } else {
        o.push_str("driver    none running\n");
    }
    if let Some(r) = snap["rate_limit"].as_object() {
        o.push_str(&format!("limits    Claude {} window at {:.0}% ({})\n", r.get("window").and_then(Value::as_str).unwrap_or("?"), r.get("utilization").and_then(Value::as_f64).unwrap_or(0.0) * 100.0, r.get("status").and_then(Value::as_str).unwrap_or("?")));
    }
    o.push('\n');
    let running: Vec<&ItemState> = f.items.values().filter(|s| !s.ended && run_alive(&s.run)).collect();
    if running.is_empty() {
        o.push_str("nothing running\n");
    }
    for s in running {
        o.push_str(&format!("▶ {}  ({}{}), started {}\n", s.item, if s.planning { "planning " } else { "" }, s.kind, ago(&json!(s.started_at))));
        o.push_str(&format!("  at        {} (visit {}{})\n", s.node.as_deref().unwrap_or("-"), s.visit, s.variant.as_deref().map(|v| format!(", {v}")).unwrap_or_default()));
        o.push_str(&format!("  path      {}\n", path_text(s)));
        if let Some(x) = &s.outage {
            o.push_str(&format!("  waiting   {} (since {})\n", x["what"].as_str().unwrap_or(""), ago(&x["since"])));
        }
        if let Some(a) = &s.attempt {
            o.push_str(&format!("  attempt   {} {} with {} ({}), {}\n", a["role"].as_str().unwrap_or(""), a["attempt"], a["profile"].as_str().unwrap_or(""), a["model"].as_str().unwrap_or(""), ago(&a["started_at"])));
        }
        if let Some(l) = &s.last_agent {
            let what = match l["what"].as_str() {
                Some("tool") => format!("{} {}", l["tool"].as_str().unwrap_or(""), l["target"].as_str().unwrap_or("")),
                _ => format!("says: {}", l["summary"].as_str().unwrap_or("")),
            };
            o.push_str(&format!("  agent     {}  ({})\n", what.chars().take(110).collect::<String>(), ago(&l["at"])));
        }
        let t = tokens_text(&s.tokens);
        if !t.is_empty() || s.tools > 0 {
            o.push_str(&format!("  work      {} tool call(s); {t}\n", s.tools));
        }
        o.push('\n');
    }
    let mut recent: Vec<&ItemState> = f.items.values().filter(|s| s.ended).collect();
    recent.sort_by_key(|s| std::cmp::Reverse(s.last_seq));
    if !recent.is_empty() {
        o.push_str("recent\n");
    }
    for s in recent.into_iter().take(8) {
        let out = s.outcome.as_ref().map(|o| o["outcome"].as_str().unwrap_or("").to_string()).unwrap_or_default();
        let at = s.outcome.as_ref().map(|o| ago(&o["at"])).unwrap_or_default();
        o.push_str(&format!("  {:<11} {:<10} {}  ({at})\n", s.item, out, path_text(s).chars().take(90).collect::<String>()));
    }
    for w in snap["waiting"].as_array().into_iter().flatten() {
        for q in w["questions"].as_array().into_iter().flatten() {
            o.push_str(&format!("waiting   {}: {}\n", w["item"].as_str().unwrap_or(""), q.as_str().unwrap_or("").chars().take(120).collect::<String>()));
        }
    }
    o
}

/// One line of `hobsmith log` for an agent event, or none.
pub fn log_line(e: &Value) -> Option<String> {
    let local = e["at"].as_str().map(crate::events::local_time).unwrap_or_default();
    let time = local.get(11..).unwrap_or(&local);
    let who = format!("{} {}", e["role"].as_str().unwrap_or(""), e["attempt"]);
    let body = match e["what"].as_str()? {
        "tool" => format!("{:<8} {}", e["tool"].as_str().unwrap_or(""), e["target"].as_str().unwrap_or("")),
        "text" => format!("says     {}", e["summary"].as_str().unwrap_or("")),
        "turn" => {
            let t = &e["tokens"];
            let parts: Vec<String> = [("output", "out"), ("input", "in"), ("cache_read", "cached")].iter().filter(|(k, _)| t[*k].is_number()).map(|(k, name)| format!("{} {name}", t[*k])).collect();
            format!("turn     {}", parts.join(", "))
        }
        "result" => format!("result   ${:.2}", e["cost_usd"].as_f64().unwrap_or(0.0)),
        "rate_limit" => format!("limit    {} at {:.0}%", e["window"].as_str().unwrap_or(""), e["utilization"].as_f64().unwrap_or(0.0) * 100.0),
        _ => return None,
    };
    Some(format!("{time}  {who:<14} {body}"))
}

/// One line of `hobsmith history` for an event of an item, or none.
pub fn history_line(e: &Value) -> Option<String> {
    let time = e["at"].as_str().map(crate::events::local_time).unwrap_or_default();
    let body = match e["type"].as_str()? {
        "item_start" => format!("── run started ({})", e["kind"].as_str().unwrap_or("")),
        "node_exit" => format!("{:<12} → {:<10} {}", e["node"].as_str().unwrap_or(""), e["verdict"].as_str().unwrap_or(""), e["reason"].as_str().unwrap_or("").chars().take(100).collect::<String>()),
        "limit" => format!("{:<12} limit of {} visit(s) → {}", e["node"].as_str().unwrap_or(""), e["visits"], e["to"].as_str().unwrap_or("")),
        "attempt_end" => format!(
            "  attempt {} {} ({}) ended {}{}",
            e["role"].as_str().unwrap_or(""),
            e["attempt"],
            e["profile"].as_str().unwrap_or(""),
            e["exit"].as_str().unwrap_or(""),
            e["cost_usd"].as_f64().map(|c| format!(", ${c:.2}")).unwrap_or_default()
        ),
        "check" => format!("  check {} {}", e["check"].as_str().unwrap_or(""), e["verdict"].as_str().unwrap_or("")),
        "review" => format!("  review {} {}", e["verdict"].as_str().unwrap_or(""), e["findings"]),
        "waiting" => format!("  waits on the owner: {}", e["question"].as_str().unwrap_or("")),
        "outage" => format!("  outage: {}", e["what"].as_str().unwrap_or("")),
        "outage_end" => format!("  outage over after {} s{}", e["waited_s"], if e["gave_up"] == true { "; gave up" } else { "" }),
        "item_end" => format!("── {} {}", e["outcome"].as_str().unwrap_or(""), e["reason"].as_str().unwrap_or("").chars().take(100).collect::<String>()),
        _ => return None,
    };
    Some(format!("{time}  {body}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fold_follows_a_walk() {
        let ev = [
            json!({"seq": 1, "type": "item_start", "item": "PI-1", "kind": "code", "run": "1-1", "at": "2026-12-20T10:00:00.000Z"}),
            json!({"seq": 2, "type": "node_enter", "item": "PI-1", "node": "author", "visit": 1, "variant": "default"}),
            json!({"seq": 3, "type": "attempt_start", "item": "PI-1", "attempt": 1, "role": "developer", "profile": "p", "model": "m"}),
            json!({"seq": 4, "type": "agent", "item": "PI-1", "what": "tool", "tool": "edit", "target": "a.c"}),
            json!({"seq": 5, "type": "agent", "item": "PI-1", "what": "turn", "tokens": {"output": 10, "input": 5}}),
            json!({"seq": 6, "type": "attempt_end", "item": "PI-1", "attempt": 1, "role": "developer", "exit": "finished"}),
            json!({"seq": 7, "type": "node_exit", "item": "PI-1", "node": "author", "verdict": "done", "to": "gate"}),
            json!({"seq": 8, "type": "node_enter", "item": "PI-1", "node": "gate", "visit": 1}),
        ];
        let mut f = Fold::default();
        for e in &ev {
            f.apply(e);
        }
        let s = &f.items["PI-1"];
        assert_eq!((s.node.as_deref(), s.tools, s.tokens["output"], s.attempt.is_none(), s.ended), (Some("gate"), 1, 10.0, true, false));
        assert_eq!(path_text(s), "author done → [gate]");
        assert_eq!(s.attempts[0]["exit"], "finished");
        f.apply(&json!({"seq": 9, "type": "item_end", "item": "PI-1", "outcome": "passed"}));
        assert!(f.items["PI-1"].ended);
        f.apply(&json!({"seq": 10, "type": "item_start", "item": "PI-1", "kind": "code", "run": "2-2"}));
        assert_eq!((f.items["PI-1"].runs, f.items["PI-1"].path.len()), (2, 0));
        assert!(log_line(&json!({"at": "2026-12-20T10:00:01.000Z", "what": "tool", "tool": "edit", "target": "a.c", "role": "developer", "attempt": 1})).unwrap().ends_with("  developer 1    edit     a.c"));
        assert_eq!(crate::events::epoch_of("1970-01-02T00:00:01.000Z"), Some(86401));
    }
}
