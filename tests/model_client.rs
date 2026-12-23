//! Integration tests against a real `syscribe` (skipped when it is not installed).

use serde_json::json;
use hobsmith::model::{ModelClient, Op};

fn have_syscribe() -> bool {
    std::process::Command::new("syscribe").arg("--version").output().is_ok_and(|o| o.status.success())
}

#[test]
fn creates_marked_work_items_atomically_and_reads_them_back() {
    if !have_syscribe() {
        eprintln!("syscribe not installed; skipped");
        return;
    }
    let t = tempfile::tempdir().unwrap();
    hobsmith::init::init(t.path(), "Demo", "DM").unwrap();
    let mut c = ModelClient::start(&t.path().join("model")).unwrap();

    let goal = c.next_id("PI-DM").unwrap();
    assert_eq!(goal, "PI-DM-001");
    let make = |id: &str, parent: Option<&str>, kind: &str| Op {
        op: "create".into(),
        r#type: Some("PlanningItem".into()),
        parent: Some("Plan".into()),
        r#ref: None,
        fields: {
            let mut f = json!({"id": id, "name": format!("{id} name"), "status": "todo", "itemType": "task",
                               "metadata": [{"type": "Hobsmith::WorkItem", "kind": kind}]});
            if let Some(p) = parent { f["parent"] = json!(p); } else { f["achieves"] = json!(["REQ-DM-001"]); }
            f
        },
        doc: Some("Body.".into()),
    };

    let req = Op {
        op: "create".into(),
        r#type: Some("Requirement".into()),
        parent: Some("Requirements".into()),
        r#ref: None,
        fields: json!({"id": "REQ-DM-001", "name": "The demo shall work", "status": "draft", "reqClass": "stakeholder", "verificationMethod": "test"}),
        doc: Some("The demo shall work.".into()),
    };
    c.apply_checked(std::slice::from_ref(&req)).unwrap();

    // A dry run writes nothing and reports the diff.
    let ops = [make("PI-DM-001", None, "goal"), make("PI-DM-002", Some("PI-DM-001"), "model-work")];
    let dry = c.apply(&ops, true).unwrap();
    assert!(!dry.written);
    assert!(dry.diff.contains("PI-DM-002"));
    assert!(!t.path().join("model/Plan/PI-DM-002.md").exists());

    // A batch with a broken reference is refused as a whole.
    let bad = [make("PI-DM-003", Some("PI-DM-001"), "model-work"), make("PI-DM-004", Some("PI-DM-999"), "model-work")];
    let refused = c.apply_checked(&bad);
    assert!(refused.is_err(), "a batch adding validation errors must be refused");
    assert!(!t.path().join("model/Plan/PI-DM-003.md").exists(), "a refused batch must write nothing");

    let done = c.apply_checked(&ops).unwrap();
    assert!(done.written);
    let w = c.work_item("PI-DM-002").unwrap();
    assert_eq!(w.kind.as_deref(), Some("model-work"));
    c.claim("PI-DM-002").unwrap();
    c.release("PI-DM-002").unwrap();
}

#[test]
fn a_killed_server_is_replaced() {
    if !have_syscribe() {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    hobsmith::init::init(t.path(), "Demo", "DM").unwrap();
    let mut c = ModelClient::start(&t.path().join("model")).unwrap();
    let before = c.server_pid();
    std::process::Command::new("kill").args(["-9", &before.to_string()]).status().unwrap();
    c.reload().unwrap();
    assert_ne!(c.server_pid(), before);
}
