//! A planning round's write and release against a real Syscribe model (skipped without syscribe).

use serde_json::json;
use hobsmith::model::{ModelClient, Op};
use hobsmith::plan::{Proposed, release_approved, write_plan};

#[test]
fn planned_items_wait_for_approval_then_their_dependencies() {
    if std::process::Command::new("syscribe").arg("--version").output().is_err() {
        return;
    }
    let t = tempfile::tempdir().unwrap();
    hobsmith::init::init(t.path(), "Demo", "DM").unwrap();
    let model = t.path().join("model");
    let mut c = ModelClient::start(&model).unwrap();
    let req = Op { op: "create".into(), r#type: Some("Requirement".into()), parent: Some("Requirements".into()), r#ref: None,
        fields: json!({"id": "REQ-DM-001", "name": "Demo works", "status": "draft", "reqClass": "stakeholder", "verificationMethod": "test"}), doc: Some("The demo shall work.".into()) };
    let goal = Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None,
        fields: json!({"id": "PI-DM-001", "name": "Goal", "status": "todo", "itemType": "feature", "achieves": ["REQ-DM-001"], "metadata": [{"type": "Hobsmith::WorkItem", "kind": "goal"}]}), doc: Some("The goal.".into()) };
    c.apply_checked(&[req, goal]).unwrap();

    let items = vec![
        Proposed { key: "a".into(), name: "First".into(), kind: "model-work".into(), body: "Do a.".into(), after: vec![], writes: vec![], makes: vec![], needs: vec![], acceptance: vec!["it is done".into()], priority: None },
        Proposed { key: "b".into(), name: "Second".into(), kind: "model-work".into(), body: "Do b.".into(), after: vec!["a".into()], writes: vec!["src/b/**".into()], makes: vec![], needs: vec![], acceptance: vec!["it is done".into()], priority: None },
    ];
    let (ids, q) = write_plan(&mut c, "PI-DM-001", &items, &["PI-DM-002".into(), "PI-DM-003".into()], hobsmith::plan::PLAN_MARKER, "", None).unwrap();
    assert_eq!(ids, ["PI-DM-002", "PI-DM-003"]);
    assert_eq!(q, "Q1");
    assert_eq!(c.work_item("PI-DM-002").unwrap().status, "blocked");
    let b = c.call("get_element", serde_json::json!({"ref": "PI-DM-003", "detail": true})).unwrap();
    assert_eq!(b.pointer("/frontmatter/metadata/0/writes/0").and_then(|v| v.as_str()), Some("src/b/**"), "{b}");

    // Not yet answered: nothing moves.
    assert!(release_approved(&mut c).unwrap().0.is_empty());

    // The owner approves (as a person would, through the command-line tool).
    let st = std::process::Command::new("syscribe").arg("-m").arg(&model)
        .args(["set", "PI-DM-001", "question.answer", "Q1", "text=approve", "--as-human"]).output().unwrap();
    assert!(st.status.success(), "{}", String::from_utf8_lossy(&st.stderr));
    c.reload().unwrap();
    let (released, refused) = release_approved(&mut c).unwrap();
    assert_eq!(released, ["PI-DM-002"]);
    assert!(refused.is_empty());
    assert_eq!(c.work_item("PI-DM-003").unwrap().status, "blocked");
    // Running it again changes nothing.
    assert!(release_approved(&mut c).unwrap().0.is_empty());

    // A plan the workflow approves itself (ADR-SMT-028 §7): its items start without the owner,
    // and the model, answered by Hobsmith, still validates.
    let more = vec![Proposed { key: "c".into(), name: "Third".into(), kind: "model-work".into(), body: "Do c.".into(), after: vec![], writes: vec![], makes: vec![], needs: vec![], acceptance: vec!["it is done".into()], priority: None }];
    let (ids, q) = write_plan(&mut c, "PI-DM-001", &more, &["PI-DM-004".into()], hobsmith::plan::PLAN_MARKER, "", Some("The plan review passed.")).unwrap();
    assert_eq!((ids.as_slice(), q.as_str()), (["PI-DM-004".to_string()].as_slice(), "Q2"));
    let (released, _) = release_approved(&mut c).unwrap();
    assert_eq!(released, ["PI-DM-004"]);
    let v = std::process::Command::new("syscribe").arg("-m").arg(&model).arg("validate").output().unwrap();
    assert!(v.status.success(), "{}{}", String::from_utf8_lossy(&v.stdout), String::from_utf8_lossy(&v.stderr));
}
