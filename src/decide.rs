//! Deciding what to do next (ADR-SMT-012): a pure function of what the model offers, the
//! configuration and recorded verdicts. It keeps no state of its own.

use serde::Serialize;

use crate::config::Config;
use crate::model::WorkItem;
use crate::priority::Priority;

/// What Hobsmith would do with one work item, or why it would not.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    /// Launch a planning step for a goal.
    Plan { item: String, name: String, planner: String },
    /// Drive the item through its kind's pipeline.
    Drive { item: String, name: String, kind: String, priority: Priority },
    /// The item cannot start; `whose_turn` is `person`, `agent`, `item` or `configuration`.
    NotReady { item: String, reason: String, whose_turn: String },
}

/// Decide for each offered item, and explain each item the model did not offer.
pub fn decide(cfg: &Config, offered: &[WorkItem], skipped: &[(String, String)]) -> Vec<Action> {
    let mut out = Vec::new();
    for w in offered {
        let not_ready = |reason: String| Action::NotReady { item: w.id.clone(), reason, whose_turn: "configuration".into() };
        match w.kind.as_deref() {
            None => out.push(Action::NotReady {
                item: w.id.clone(),
                reason: "it names no task kind (stereotype Hobsmith::WorkItem, value `kind`)".into(),
                whose_turn: "person".into(),
            }),
            Some(k) => match cfg.kinds.kind.get(k) {
                None => out.push(not_ready(format!("its task kind `{k}` is not defined in hobsmith/kinds.toml"))),
                Some(kind) => match &kind.planner {
                    Some(p) => out.push(Action::Plan { item: w.id.clone(), name: w.name.clone(), planner: p.clone() }),
                    None => out.push(Action::Drive { item: w.id.clone(), name: w.name.clone(), kind: k.into(), priority: w.priority }),
                },
            },
        }
    }
    for (id, reason) in skipped {
        let whose = if reason.contains("on a person") || reason.contains("question") || reason.contains("approv") {
            "person"
        } else if reason.contains("claimed") {
            "agent"
        } else {
            "item"
        };
        out.push(Action::NotReady { item: id.clone(), reason: reason.clone(), whose_turn: whose.into() });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        let t = tempfile::tempdir().unwrap();
        crate::init::init(t.path(), "Demo", "DM").unwrap();
        let mut c = Config::load(t.path()).unwrap();
        c.root = std::path::PathBuf::from("/nonexistent"); // the decision must not touch files
        std::mem::forget(t);
        c
    }

    fn item(id: &str, kind: Option<&str>) -> WorkItem {
        WorkItem { id: id.into(), name: format!("{id} name"), status: "todo".into(), kind: kind.map(str::to_string), fixes: vec![], priority: Priority::default() }
    }

    #[test]
    fn goal_is_planned_kind_is_driven_unknown_is_refused() {
        let c = cfg();
        let a = decide(&c, &[item("G", Some("goal")), item("W", Some("model-work")), item("X", Some("nope")), item("N", None)], &[]);
        assert!(matches!(&a[0], Action::Plan { item, .. } if item == "G"));
        assert!(matches!(&a[1], Action::Drive { kind, .. } if kind == "model-work"));
        assert!(matches!(&a[2], Action::NotReady { whose_turn, reason, .. } if whose_turn == "configuration" && reason.contains("nope")));
        assert!(matches!(&a[3], Action::NotReady { whose_turn, .. } if whose_turn == "person"));
    }

    #[test]
    fn skipped_items_say_whose_turn() {
        let c = cfg();
        let a = decide(&c, &[], &[("Q".into(), "open question Q1".into()), ("C".into(), "claimed by claude".into()), ("B".into(), "status blocked".into()), ("P".into(), "waiting on a person: P#Q1".into())]);
        let whose: Vec<_> = a.iter().map(|x| match x { Action::NotReady { whose_turn, .. } => whose_turn.as_str(), _ => "" }).collect();
        assert_eq!(whose, ["person", "agent", "item", "person"]);
    }

    #[test]
    fn same_inputs_same_actions() {
        let c = cfg();
        let items = [item("G", Some("goal"))];
        assert_eq!(decide(&c, &items, &[]), decide(&c, &items, &[]));
    }
}
