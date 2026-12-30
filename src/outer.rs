//! The loop around the items, for the page to draw (ADR-SMT-040): a goal is planned, its items are done and
//! merged, the product is tested, what is missing becomes new items, and when none is open it is planned
//! again. What stands here is what the configuration has and the events say.

use serde_json::{Value, json};

use crate::config::Config;
use crate::gaps::Element;

/// Where a work item came from, by the line that Hobsmith put into its text.
pub fn origin(body: &str) -> &'static str {
    let body = crate::formerly::now(body);
    let has = |m: &str| body.contains(m);
    if has(crate::plan::PLAN_MARKER) {
        "plan"
    } else if has(crate::plan::SCOUT_MARKER) {
        "scout"
    } else if has(crate::drive::FOLLOW_UP_MARKER) {
        "review"
    } else if has(crate::gaps::MARKER) {
        "gap"
    } else if has(crate::task::MARKER) {
        "task"
    } else if has("Split from ") && has("by Hobsmith's workflow") {
        "split"
    } else {
        "hand"
    }
}

fn schedule_says(cfg: &Config, name: &str, s: &crate::config::Schedule) -> (String, String) {
    let task = crate::schedule::task_of(name, s);
    let what = cfg.kinds.task.get(&task).and_then(|t| t.description.clone()).unwrap_or_else(|| {
        if s.gaps {
            "Look for what is missing".into()
        } else if s.scout {
            "Look for work that the plan misses".into()
        } else {
            s.command.clone().unwrap_or_else(|| "Write a work item".into())
        }
    });
    let last = crate::schedule::last_runs(cfg).get(name).copied();
    let when = match crate::schedule::next(s, last.unwrap_or(crate::lock::epoch_now() as i64)) {
        Some(t) => format!("next {}", crate::events::local_epoch(t).unwrap_or_default().get(..16).unwrap_or_default()),
        None => "after every merge".into(),
    };
    (what, when)
}

/// `running` are the items under way, `tasks` the tasks.
pub fn of(cfg: &Config, all: &[Element], running: &[String], tasks: &[String]) -> Value {
    let kind_of = |e: &Element| e.front["metadata"].as_array().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem").and_then(|m| m["kind"].as_str()).unwrap_or_default().to_string();
    let goal = all.iter().find(|e| e.text("status") != "done" && cfg.kinds.kind.get(&kind_of(e)).is_some_and(|k| k.planner.is_some()));
    let Some(goal) = goal else { return Value::Null };
    let kind = &cfg.kinds.kind[&kind_of(goal)];
    let children: Vec<&Element> = all.iter().filter(|e| e.text("type") == "PlanningItem" && e.text("parent") == goal.id).collect();
    let (done, open): (Vec<&&Element>, Vec<&&Element>) = children.iter().partition(|e| e.text("status") == "done");
    let events = crate::events::of_item(&crate::watch::events_path(cfg), &goal.id, 0).unwrap_or_default();
    let last = events.iter().rev().find(|e| e["type"] == "item_end" && e["planning"] == true && e["outcome"] == "approved").and_then(|e| e["at"].as_str()).map(crate::events::local_time);
    let planning = running.contains(&goal.id);
    let judged = planning && events.iter().rev().find(|e| e["type"] == "node_enter").is_some_and(|e| e["node"] != "plan");
    let working = running.iter().any(|r| *r != goal.id);
    let after_merge: Vec<(&String, &crate::config::Schedule)> = cfg.kinds.schedule.iter().filter(|(_, s)| s.after_merge).collect();
    let testing = after_merge.iter().any(|(n, s)| tasks.contains(&crate::schedule::task_of(n, s)));
    let state = |on: bool| if on { "now" } else { "later" };
    let step = |name: &str, title: &str, detail: String, on: bool| json!({"name": name, "title": title, "detail": detail, "state": state(on), "main": true, "visits": 0});
    let mut steps = vec![step("plan", "Plan the next steps", match &last {
        None => "no plan is recorded yet".into(),
        Some(l) => format!("last {}", l.get(..16).unwrap_or(l)),
    }, planning && !judged)];
    if kind.review.is_some() {
        steps.push(step("review", "Review the plan", "right, and small enough?".into(), judged));
    }
    steps.push(step("work", "Do the items", format!("{} open, {} done", open.len(), done.len()), working));
    steps.push(step("merge", "Merge", "each when its review passed".into(), false));
    if !after_merge.is_empty() {
        let v = crate::results::recorded(cfg).unwrap_or_default();
        let cases = all.iter().filter(|e| e.text("type") == "TestCase").count();
        steps.push(step("test", "Test the product", format!("{} of {cases} test cases pass", v.values().filter(|v| *v == "pass").count()), testing));
    }
    // What else brings work.
    let mut feeds: Vec<Value> = Vec::new();
    if let Some(s) = &kind.scout {
        let left = (crate::gaps::scouted_at(cfg, &goal.id) + s.every.max(1) as usize).saturating_sub(done.len());
        feeds.push(json!({"title": "Scout", "what": "Looks for work that the plan misses", "when": if left == 0 { "due now".into() } else { format!("after {left} more finished item{}", if left == 1 { "" } else { "s" }) }}));
    }
    if !cfg.kinds.gap.is_empty() {
        feeds.push(json!({"title": "What is missing", "what": format!("The rule{} {}", if cfg.kinds.gap.len() == 1 { "" } else { "s" }, cfg.kinds.gap.keys().map(|k| format!("“{}”", k.replace('-', " "))).collect::<Vec<_>>().join(", ")), "when": if after_merge.is_empty() { "before each planning" } else { "after the tests, and before each planning" }}));
    }
    for (n, s) in cfg.kinds.schedule.iter().filter(|(_, s)| !s.after_merge) {
        let (what, when) = schedule_says(cfg, n, s);
        feeds.push(json!({"title": n.replace('-', " "), "what": what, "when": when}));
    }
    let mut from: Vec<(&str, &str, usize)> = vec![("plan", "the plan", 0), ("scout", "the scout", 0), ("review", "open remarks of a review", 0), ("gap", "something missing", 0), ("task", "a task or a failing test", 0), ("split", "an item that was split", 0), ("hand", "a person", 0)];
    for e in &open {
        let o = origin(&e.body);
        if let Some(f) = from.iter_mut().find(|f| f.0 == o) {
            f.2 += 1;
        }
    }
    let from: Vec<Value> = from.into_iter().filter(|f| f.2 > 0).map(|f| json!({"from": f.1, "open": f.2})).collect();
    json!({"goal": goal.text("name"), "nodes": steps, "open": open.len(), "gaps": !cfg.kinds.gap.is_empty(), "feeds": feeds, "from": from})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_says_what_is_configured_and_where_items_came_from() {
        let t = tempfile::tempdir().unwrap();
        crate::init::init(t.path(), "Outer loop demo", "DM").unwrap();
        let cfg = Config::load(t.path()).unwrap();
        let item = |id: &str, kind: &str, status: &str, parent: &str, body: &str| Element { id: id.into(), front: json!({"type": "PlanningItem", "name": id, "status": status, "parent": parent, "metadata": [{"type": "Hobsmith::WorkItem", "kind": kind}]}), body: body.into() };
        let all = [
            item("G", "goal", "todo", "", ""),
            item("A", "model-work", "done", "G", "Proposed by Hobsmith's planning step for G"),
            item("B", "model-work", "todo", "G", "Proposed by Hobsmith's planning step for G"),
            item("C", "model-work", "todo", "G", "Follow-up of the review of A, by Hobsmith's workflow."),
            item("D", "model-work", "blocked", "G", "Do this."),
        ];
        let o = of(&cfg, &all, &["B".to_string()], &[]);
        let node = |n: &str| o["nodes"].as_array().unwrap().iter().find(|x| x["name"] == n).cloned();
        assert_eq!((node("work").unwrap()["detail"].as_str(), node("work").unwrap()["state"].as_str(), node("plan").unwrap()["state"].as_str()), (Some("3 open, 1 done"), Some("now"), Some("later")));
        assert!(node("test").is_none(), "nothing runs after a merge here");
        assert_eq!(o["from"], json!([{"from": "the plan", "open": 1}, {"from": "open remarks of a review", "open": 1}, {"from": "a person", "open": 1}]));
        assert!(of(&cfg, &all[1..], &[], &[]).is_null(), "no goal, no loop");
    }
}
