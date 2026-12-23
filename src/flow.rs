//! Where an item is in the workflow of its kind, for the page to draw (ADR-SMT-040): the way from the start
//! to the end when all goes well, the ways back and aside, what was walked, and what comes next.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::{Value, json};

use crate::config::Config;
use crate::workflow::{Node, PERSON, Sort, Workflow};

/// The verdicts that lead on when all goes well, the likeliest first.
const ON: &[&str] = &["done", "pass", "accept", "approved", "found", "go_on"];

/// The nodes from the start to an end when every step goes well.
fn main_way(g: &Workflow) -> Vec<String> {
    let mut out = vec![g.start.clone()];
    while let Some(n) = out.last().and_then(|n| g.node.get(n)) {
        match ON.iter().find_map(|v| n.on.get(*v)).map(|e| e.to().to_string()) {
            Some(to) if !out.contains(&to) => out.push(to),
            _ => break,
        }
    }
    out
}

/// What a step is, in a few words, and more on it.
fn words(cfg: &Config, name: &str, n: Option<&Node>) -> (String, String) {
    let capital = |s: &str| {
        let s = s.replace(['-', '_'], " ");
        let mut c = s.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    };
    let Some(n) = n else { return ("Ask you".into(), "it needs an answer".into()) };
    match n.sort() {
        Ok(Sort::Agent) => {
            let model = n.profile.as_deref().and_then(|p| cfg.profiles.profile.get(p)).map(|p| p.model.rsplit('/').next().unwrap_or(&p.model).to_string()).unwrap_or_default();
            (capital(name), [n.role.clone().unwrap_or_default(), model].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "))
        }
        Ok(Sort::All | Sort::Any) => ("Automatic checks".into(), n.all.iter().chain(&n.any).map(|c| c.replace('-', " ")).collect::<Vec<_>>().join(", ")),
        Ok(Sort::Command) => (capital(name), format!("the check {}", n.command.as_deref().unwrap_or_default().replace('-', " "))),
        Ok(Sort::Action) => {
            let (a, b) = match n.action.as_deref().unwrap_or_default() {
                "hobsmith:merge" => ("Merge", "into the product"),
                "hobsmith:hold" => ("Wait for you", "the result is held for your decision"),
                "hobsmith:plant-faults" => ("Test the tests", "do they notice planted faults?"),
                "hobsmith:check-sources" => ("Compare with the source", "is each condition of what it cites there?"),
                "hobsmith:prove" => ("Prove the script", "on the versions that had the mistake"),
                "hobsmith:pause" => ("Stop for now", "it is tried again later"),
                "hobsmith:drop" => ("Drop", "the item is not done"),
                "hobsmith:replan" => ("Split", "into smaller items"),
                "hobsmith:rewrite" => ("New text", "the item asks for something else"),
                "hobsmith:restart" => ("Start over", "without the last changes"),
                "hobsmith:approve-plan" => ("Write the plan", "its items can start"),
                "hobsmith:propose-plan" => ("Propose the plan", "for you to approve"),
                other => return (capital(name), other.to_string()),
            };
            (a.into(), b.into())
        }
        _ => (capital(name), String::new()),
    }
}

/// The flow of an item, from its events; none when it never ran or its kind has no workflow.
pub fn of(cfg: &Config, item: &str) -> Result<Option<Value>> {
    let events = crate::events::of_item(&crate::watch::events_path(cfg), item, 0)?;
    let Some(kind) = events.iter().rev().find(|e| e["type"] == "item_start" || e["type"] == "node_enter").and_then(|e| e["kind"].as_str()) else { return Ok(None) };
    let Some(g) = cfg.kinds.kind.get(kind).and_then(|k| crate::workflow::graph_of(cfg, k)) else { return Ok(None) };
    Ok(Some(draw(cfg, &g, &events)))
}

/// The same with all there is to know of it, for the technical view: what each step is and may answer, how
/// often it may be tried, every decision that was made, and every agent's session with its tokens.
pub fn full(cfg: &Config, item: &str) -> Result<Option<Value>> {
    let events = crate::events::of_item(&crate::watch::events_path(cfg), item, 0)?;
    let Some(kind) = events.iter().rev().find(|e| e["type"] == "item_start" || e["type"] == "node_enter").and_then(|e| e["kind"].as_str()) else { return Ok(None) };
    let Some(g) = cfg.kinds.kind.get(kind).and_then(|k| crate::workflow::graph_of(cfg, k)) else { return Ok(None) };
    let mut v = draw(cfg, &g, &events);
    let (trace, sessions, checks, tries) = record(&events);
    for n in v["nodes"].as_array_mut().into_iter().flatten() {
        let name = n["name"].as_str().unwrap_or_default().to_string();
        let Some(node) = g.node.get(&name) else {
            n["sort"] = json!("person");
            continue;
        };
        n["sort"] = json!(node.sort().map(|s| format!("{s:?}").to_lowercase()).unwrap_or_default());
        n["role"] = json!(node.role);
        n["profile"] = json!(node.profile);
        n["model"] = json!(node.profile.as_deref().and_then(|p| cfg.profiles.profile.get(p)).map(|p| p.model.clone()));
        n["hand_over_at"] = json!(node.profile.as_deref().and_then(|p| cfg.profiles.profile.get(p)).and_then(|p| p.hand_over_for(item)));
        n["limit"] = json!(node.limit.as_ref().map(|l| json!({"visits": l.visits, "on": l.on})));
        n["try"] = json!(tries.get(&name).copied().unwrap_or(0));
        n["checks"] = node.all.iter().chain(&node.any).map(|c| json!({"name": c, "verdict": checks.get(c)})).collect();
    }
    v["kind"] = json!(kind);
    v["trace"] = trace;
    v["sessions"] = sessions;
    Ok(Some(v))
}

/// What the events say: the decisions in order, the sessions of agents, the last verdict of each check, and
/// which try of a step the last run is at.
fn record(events: &[Value]) -> (Value, Value, BTreeMap<String, String>, BTreeMap<String, u64>) {
    let (mut trace, mut checks, mut tries) = (Vec::new(), BTreeMap::new(), BTreeMap::new());
    let mut sessions: Vec<Value> = Vec::new();
    let time = |e: &Value| e["at"].as_str().map(crate::events::local_time);
    let mut run = 0;
    for e in events {
        // An agent's events belong to its latest session.
        let of = |s: &Vec<Value>| s.iter().rposition(|s| s["role"] == e["role"] && s["attempt"] == e["attempt"]);
        match e["type"].as_str().unwrap_or_default() {
            "item_start" => run += 1,
            "node_enter" => {
                tries.insert(e["node"].as_str().unwrap_or_default().to_string(), e["visit"].as_u64().unwrap_or(1));
            }
            "node_exit" => {
                let node = e["node"].as_str().unwrap_or_default();
                trace.push(json!({"run": run, "time": time(e), "node": node, "try": tries.get(node), "verdict": e["verdict"], "to": e["to"], "ms": e["duration_ms"], "reason": e["reason"].as_str().map(|r| r.chars().take(240).collect::<String>())}));
            }
            "limit" => trace.push(json!({"run": run, "time": time(e), "node": e["node"], "verdict": "limit", "to": e["to"], "reason": format!("{} tries were made", e["visits"])})),
            "item_end" => trace.push(json!({"run": run, "time": time(e), "node": "", "verdict": e["outcome"], "reason": e["reason"].as_str().map(|r| r.chars().take(240).collect::<String>())})),
            "check" => {
                checks.insert(e["check"].as_str().unwrap_or_default().to_string(), e["verdict"].as_str().unwrap_or_default().to_string());
            }
            "attempt_start" => sessions.push(json!({"role": e["role"], "attempt": e["attempt"], "model": e["model"], "start": time(e), "context": 0, "most": 0, "out": 0, "tools": 0, "handovers": 0, "exit": Value::Null, "last": ""})),
            "attempt_end" => {
                if let Some(i) = of(&sessions) {
                    sessions[i]["exit"] = e["exit"].clone();
                }
            }
            "handover" => {
                if let Some(i) = of(&sessions) {
                    sessions[i]["handovers"] = json!(sessions[i]["handovers"].as_u64().unwrap_or(0) + 1);
                }
            }
            "agent" => {
                let Some(i) = of(&sessions) else { continue };
                let s = &mut sessions[i];
                match e["what"].as_str().unwrap_or_default() {
                    "turn" => {
                        let n = |k: &str| e["tokens"][k].as_f64().unwrap_or(0.0) as u64;
                        let context = n("input") + n("cache_read") + n("output");
                        s["context"] = json!(context);
                        s["most"] = json!(s["most"].as_u64().unwrap_or(0).max(context));
                        s["out"] = json!(s["out"].as_u64().unwrap_or(0) + n("output"));
                    }
                    "tool" => {
                        s["tools"] = json!(s["tools"].as_u64().unwrap_or(0) + 1);
                        s["last"] = json!(format!("{} {}", e["tool"].as_str().unwrap_or_default(), e["target"].as_str().unwrap_or_default()));
                    }
                    "text" => s["last"] = json!(format!("» {}", e["summary"].as_str().unwrap_or_default())),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    (json!(trace), json!(sessions), checks, tries)
}

fn draw(cfg: &Config, g: &Workflow, events: &[Value]) -> Value {
    let way = main_way(g);
    // What was walked: the visits, time and last verdict of each step, and how often each edge.
    let mut seen: BTreeMap<String, (u32, u64, String)> = BTreeMap::new();
    let mut taken: BTreeMap<(String, String), (u32, String)> = BTreeMap::new();
    let mut now: Option<String> = None;
    let mut ended = false;
    for e in events {
        let node = e["node"].as_str().unwrap_or_default().to_string();
        match e["type"].as_str().unwrap_or_default() {
            "item_start" => ended = false,
            "node_enter" => {
                now = Some(node);
                ended = false;
            }
            "node_exit" => {
                let s = seen.entry(node.clone()).or_default();
                s.0 += 1;
                s.1 += e["duration_ms"].as_u64().unwrap_or(0);
                s.2 = e["verdict"].as_str().unwrap_or_default().to_string();
                if let Some(to) = e["to"].as_str() {
                    let t = taken.entry((node, to.to_string())).or_default();
                    t.0 += 1;
                    t.1 = s.2.clone();
                    // Until it is entered, the next step is where the item stands.
                    now = Some(to.to_string());
                }
            }
            "item_end" => ended = true,
            _ => {}
        }
    }
    // An action that ends the run is entered and never left.
    if ended && let Some(n) = now.take() {
        seen.entry(n).or_insert((1, 0, String::new()));
    }
    let next: Vec<String> = match &now {
        None => vec![],
        Some(n) => match way.iter().position(|w| w == n) {
            Some(i) => way.get(i + 1).cloned().into_iter().collect(),
            None => g.node.get(n).map(|n| n.on.values().map(|e| e.to().to_string()).collect()).unwrap_or_default(),
        },
    };
    let mut names: Vec<String> = way.clone();
    names.extend(g.node.keys().filter(|n| !way.contains(n)).cloned());
    names.push(PERSON.into());
    let nodes: Vec<Value> = names
        .iter()
        .map(|n| {
            let (title, detail) = words(cfg, n, g.node.get(n));
            let (visits, ms, verdict) = seen.get(n).cloned().unwrap_or_default();
            // On another round the steps after this one are still to come, whatever they said before.
            let ahead = now.as_ref().and_then(|at| way.iter().position(|w| w == at)).is_some_and(|at| way.iter().position(|w| w == n).is_some_and(|i| i > at));
            let state = if now.as_ref() == Some(n) { "now" } else if next.contains(n) && (ahead || visits == 0) { "next" } else if ahead { "later" } else if visits > 0 { "done" } else { "later" };
            json!({"name": n, "title": title, "detail": detail, "visits": visits, "minutes": ms / 60_000, "good": verdict.is_empty() || ON.contains(&verdict.as_str()), "verdict": verdict, "state": state, "main": way.contains(n)})
        })
        .collect();
    let mut edges: Vec<Value> = Vec::new();
    for (from, n) in &g.node {
        let mut to: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (v, e) in &n.on {
            to.entry(e.to().to_string()).or_default().push(v.clone());
        }
        if let Some(l) = &n.limit {
            to.entry(l.on.clone()).or_default().push("limit".into());
        }
        // Edges that no graph writes: an answer without one goes to the owner, a cut-off step to itself.
        for (_, t) in taken.keys().filter(|(f, _)| f == from) {
            to.entry(t.clone()).or_default();
        }
        for (t, mut verdicts) in to {
            let (count, verdict) = taken.get(&(from.clone(), t.clone())).cloned().unwrap_or_default();
            if verdicts.is_empty() {
                verdicts.push(verdict.clone());
            }
            edges.push(json!({"from": from, "to": t, "on": verdicts, "count": count, "verdict": verdict}));
        }
    }
    json!({"nodes": nodes, "edges": edges, "ended": ended})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_what_was_walked_and_what_is_next() {
        let t = tempfile::tempdir().unwrap();
        crate::init::init(t.path(), "Demo", "DM").unwrap();
        let cfg = Config::load(t.path()).unwrap();
        let g = crate::workflow::graph_of(&cfg, &cfg.kinds.kind["model-work"]).unwrap();
        assert_eq!(main_way(&g), ["author", "gate", "review", "land"]);
        let enter = |n: &str| json!({"type": "node_enter", "node": n});
        let exit = |n: &str, v: &str, to: &str| json!({"type": "node_exit", "node": n, "verdict": v, "to": to, "duration_ms": 90_000});
        let mut e = vec![json!({"type": "item_start"}), enter("author"), exit("author", "done", "gate"), enter("gate"), exit("gate", "pass", "review"), enter("review"), exit("review", "revise", "author"), enter("author")];
        let f = draw(&cfg, &g, &e);
        let node = |f: &Value, n: &str| f["nodes"].as_array().unwrap().iter().find(|x| x["name"] == n).unwrap().clone();
        assert_eq!((node(&f, "author")["state"].as_str(), node(&f, "gate")["state"].as_str(), node(&f, "review")["visits"].as_u64(), node(&f, "land")["state"].as_str()), (Some("now"), Some("next"), Some(1), Some("later")));
        assert_eq!(node(&f, "land")["title"], "Merge");
        let edge = |f: &Value, a: &str, b: &str| f["edges"].as_array().unwrap().iter().find(|x| x["from"] == a && x["to"] == b).unwrap().clone();
        assert_eq!((edge(&f, "review", "author")["count"].as_u64(), edge(&f, "review", "author")["verdict"].as_str()), (Some(1), Some("revise")));
        // Between two steps the next one is where it stands; an ended run stands nowhere.
        e.push(exit("author", "done", "gate"));
        assert_eq!((node(&draw(&cfg, &g, &e), "gate")["state"].as_str(), node(&draw(&cfg, &g, &e), "review")["state"].as_str()), (Some("now"), Some("next")));
        e.extend([enter("gate"), exit("gate", "pass", "review"), enter("review"), exit("review", "pass", "land"), enter("land"), json!({"type": "item_end"})]);
        let f = draw(&cfg, &g, &e);
        assert!(f["ended"] == true && f["nodes"].as_array().unwrap().iter().all(|n| n["state"] != "now" && n["state"] != "next"));
        assert_eq!(node(&f, "land")["state"], "done");
    }

    #[test]
    fn the_record_has_every_decision_and_session() {
        let e = [
            json!({"type": "item_start"}),
            json!({"type": "node_enter", "node": "author", "visit": 2}),
            json!({"type": "attempt_start", "role": "developer", "attempt": 1, "model": "m"}),
            json!({"type": "agent", "what": "turn", "role": "developer", "attempt": 1, "tokens": {"input": 100, "cache_read": 900, "output": 50}}),
            json!({"type": "agent", "what": "tool", "role": "developer", "attempt": 1, "tool": "write", "target": "a.c"}),
            json!({"type": "agent", "what": "turn", "role": "developer", "attempt": 1, "tokens": {"input": 10, "cache_read": 400, "output": 5}}),
            json!({"type": "attempt_end", "role": "developer", "attempt": 1, "exit": "finished"}),
            json!({"type": "check", "check": "unit", "verdict": "fail"}),
            json!({"type": "node_exit", "node": "author", "verdict": "done", "to": "gate", "duration_ms": 5}),
            json!({"type": "limit", "node": "review", "visits": 3, "to": "arbiter"}),
        ];
        let (trace, s, checks, tries) = record(&e);
        assert_eq!((trace[0]["try"].as_u64(), trace[0]["to"].as_str(), trace[1]["verdict"].as_str()), (Some(2), Some("gate"), Some("limit")));
        assert_eq!((s[0]["context"].as_u64(), s[0]["most"].as_u64(), s[0]["out"].as_u64(), s[0]["tools"].as_u64(), s[0]["last"].as_str()), (Some(415), Some(1050), Some(55), Some(1), Some("write a.c")));
        assert_eq!((checks["unit"].as_str(), tries["author"]), ("fail", 2));
    }
}
