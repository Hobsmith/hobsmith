//! All work items of the product, for the page to draw (ADR-SMT-040): what is done, what is open, and what
//! waits for what.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::config::Config;
use crate::gaps::{Element, elements};

/// The open items in an order in which each comes after those it waits for, and right after the last of
/// them where that can be. `queue` gives the order of the rest.
fn in_order(queue: &[String], after: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    fn put(i: &String, queue: &[String], after: &BTreeMap<String, Vec<String>>, out: &mut Vec<String>) {
        if out.contains(i) || after.get(i).is_some_and(|a| a.iter().any(|b| !out.contains(b))) {
            return;
        }
        out.push(i.clone());
        for d in queue.iter().filter(|d| after.get(*d).is_some_and(|a| a.contains(i))) {
            put(d, queue, after, out);
        }
    }
    for i in queue {
        put(i, queue, after, &mut out);
    }
    // What waits in a circle stands at the end.
    let rest: Vec<String> = queue.iter().filter(|i| !out.contains(i)).cloned().collect();
    out.extend(rest);
    out
}

/// `running` are the items that agents work on; `queue` those that can start, the next one first.
pub fn of(cfg: &Config, running: &[String], queue: &[String], tasks: &[String]) -> Value {
    let all = elements(&cfg.model_dir());
    let marked = |e: &&Element| e.text("type") == "PlanningItem" && e.front["metadata"].as_array().into_iter().flatten().any(|m| m["type"] == "Hobsmith::WorkItem");
    let kind = |e: &Element| e.front["metadata"].as_array().into_iter().flatten().find_map(|m| m["kind"].as_str()).unwrap_or_default().to_string();
    let is_goal = |e: &Element| cfg.kinds.kind.get(&kind(e)).is_some_and(|k| k.planner.is_some());
    let items: Vec<&Element> = all.iter().filter(marked).collect();
    let open: BTreeMap<String, &Element> = items.iter().filter(|e| e.text("status") != "done" && !is_goal(e)).map(|e| (e.id.clone(), *e)).collect();
    let after: BTreeMap<String, Vec<String>> = open.iter().map(|(i, e)| (i.clone(), e.list("blockedBy").into_iter().filter(|b| open.contains_key(b)).collect())).collect();
    let mut order: Vec<String> = running.iter().chain(queue).filter(|i| open.contains_key(*i)).cloned().collect();
    order.extend(open.keys().filter(|i| !running.contains(i) && !queue.contains(i)).cloned());
    order.dedup();
    let rows: Vec<Value> = in_order(&order, &after)
        .iter()
        .map(|i| {
            let e = open[i];
            let state = if running.contains(i) { "now" } else if queue.first() == Some(i) { "next" } else if queue.contains(i) { "ready" } else { "waits" };
            json!({"id": i, "name": e.text("name"), "kind": kind(e), "priority": e.front["priority"], "state": state, "after": after[i]})
        })
        .collect();
    let goals: Vec<Value> = items.iter().filter(|e| is_goal(e) && e.text("status") != "done").map(|e| json!({"id": e.id, "name": e.text("name")})).collect();
    // The latest first: ids count up.
    let done: Vec<Value> = items.iter().rev().filter(|e| e.text("status") == "done").map(|e| json!({"id": e.id, "name": e.text("name")})).collect();
    json!({"loop": crate::outer::of(cfg, &all, running, tasks), "done": done, "items": rows, "goals": goals})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_waits_stands_right_after_what_it_waits_for() {
        let q: Vec<String> = ["A", "B", "C", "D", "E", "X", "Y"].map(String::from).into();
        let after: BTreeMap<String, Vec<String>> = [("D", vec!["A"]), ("E", vec!["D", "B"]), ("X", vec!["Y"]), ("Y", vec!["X"])].into_iter().map(|(a, b)| (a.to_string(), b.into_iter().map(String::from).collect())).collect();
        assert_eq!(in_order(&q, &after), ["A", "D", "B", "E", "C", "X", "Y"]);
    }
}
