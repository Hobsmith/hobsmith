//! Which work goes first (ADR-SMT-035): the `priority` of a work item. Syscribe keeps it and works out
//! what it means for the items it waits on (`effectivePriority` of `next_item`).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::gaps::Element;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    #[default]
    /// `normal` is the word Hobsmith had before Syscribe had priorities.
    #[serde(alias = "normal")]
    #[value(alias = "normal")]
    Medium,
    /// Before everything medium.
    High,
    /// Now: a running item makes way after its current step.
    Urgent,
}

impl Priority {
    pub fn parse(s: &str) -> Option<Priority> {
        serde_json::from_value(Value::String(s.trim().to_string())).ok()
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Priority::Low => "low",
            Priority::Medium => "medium",
            Priority::High => "high",
            Priority::Urgent => "urgent",
        }
    }
}

/// Open items that still keep a priority in the work-item mark, where Hobsmith had it before Syscribe did.
/// It counts for nothing there.
pub fn misplaced(all: &[Element]) -> Vec<String> {
    let mark = |e: &Element| e.front["metadata"].as_array()?.iter().find(|m| m["type"] == "Hobsmith::WorkItem")?.get("priority").cloned();
    all.iter().filter(|e| e.front["status"] != "done" && mark(e).is_some()).map(|e| e.id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_levels_are_syscribes_and_normal_is_still_understood() {
        assert!(Priority::Urgent > Priority::High && Priority::High > Priority::Medium && Priority::Medium > Priority::Low);
        assert_eq!(Priority::parse("urgent").map(Priority::as_str), Some("urgent"));
        assert_eq!(Priority::parse("normal").map(Priority::as_str), Some("medium"));
        assert_eq!((Priority::parse("soon"), json!(Priority::Medium)), (None, json!("medium")));
    }

    #[test]
    fn a_priority_in_the_mark_is_reported() {
        let item = |id: &str, status: &str, mark: Value| Element { id: id.into(), front: json!({"status": status, "metadata": [mark]}), body: String::new() };
        let old = json!({"type": "Hobsmith::WorkItem", "kind": "code", "priority": "high"});
        let all = [item("A", "todo", old.clone()), item("B", "done", old), item("C", "todo", json!({"type": "Hobsmith::WorkItem"}))];
        assert_eq!(misplaced(&all), ["A"]);
    }
}
