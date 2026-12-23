//! What the workflow decides without a person (ADR-SMT-028 §7), on a layout made by `hobsmith init`
//! (skipped without syscribe).

use serde_json::json;
use hobsmith::config::Config;
use hobsmith::drive::{FOLLOW_UP_MARKER, follow_up_findings};
use hobsmith::journal::Journal;
use hobsmith::model::ModelClient;
use hobsmith::workspace::git;

#[test]
fn defaults_delegate_and_open_findings_become_one_follow_up() {
    if std::process::Command::new("syscribe").arg("--version").output().is_err() {
        return;
    }
    let r = tempfile::tempdir().unwrap();
    hobsmith::init::init(r.path(), "Demo", "DM").unwrap();
    std::fs::write(r.path().join("model/Plan/PI-DM-100.md"), "---\ntype: PlanningItem\nid: PI-DM-100\nname: A goal\nstatus: todo\nitemType: feature\nachieves:\n- REQ-DM-001\n---\n\nA goal.\n").unwrap();
    std::fs::create_dir_all(r.path().join("model/Requirements")).unwrap();
    std::fs::write(r.path().join("model/Requirements/REQ-DM-001.md"), "---\ntype: Requirement\nid: REQ-DM-001\nname: A thing\nstatus: draft\nreqClass: stakeholder\nverificationMethod: test\n---\n\nThe demo shall do a thing.\n").unwrap();
    std::fs::write(
        r.path().join("model/Plan/PI-DM-001.md"),
        "---\ntype: PlanningItem\nid: PI-DM-001\nname: Write a thing\nstatus: todo\nitemType: task\nparent: PI-DM-100\nmetadata:\n- type: Hobsmith::WorkItem\n  kind: model-work\n  writes:\n  - model/Requirements/**\n---\n\nWrite a thing.\n",
    )
    .unwrap();
    for a in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "t"], &["config", "user.email", "t@t"], &["add", "."], &["commit", "-qm", "init"]] {
        git(r.path(), a).unwrap();
    }
    let cfg = Config::load(r.path()).unwrap();
    // A new product leaves plans and ADRs to the workflow, and its Syscribe policy agrees.
    assert!(!cfg.project.owner.reserves("plan.approve") && !cfg.project.owner.reserves("adr.accept"));
    let project: Vec<_> = cfg.problems().into_iter().filter(|p| p.file.ends_with("project.toml")).collect();
    assert!(project.is_empty(), "{project:?}");

    let s = tempfile::tempdir().unwrap();
    let journal = Journal::open(&s.path().join("journal.sqlite")).unwrap();
    let mut client = ModelClient::start(&cfg.model_dir()).unwrap();
    let nit = json!({"severity": "nit", "where": "a.md", "what": "a comma"});
    let minor = json!({"severity": "minor", "where": "b.md:3", "what": "the limit is not stated", "because": "REQ-DM-001", "check": "state it"});

    // Nits alone stay in the merge's message.
    assert_eq!(follow_up_findings(&cfg, &journal, &mut client, "PI-DM-001", std::slice::from_ref(&nit)).unwrap(), None);

    let id = follow_up_findings(&cfg, &journal, &mut client, "PI-DM-001", &[nit.clone(), minor.clone()]).unwrap().expect("a follow-up item");
    client.reload().unwrap();
    let w = client.work_item(&id).unwrap();
    assert_eq!((w.status.as_str(), w.kind.as_deref()), ("todo", Some("model-work")));
    assert_eq!(e_parent(&mut client, &id).as_deref(), Some("PI-DM-100"), "a follow-up sits beside its item");
    let e = client.call("get_element", json!({"ref": id, "detail": true})).unwrap();
    let doc = e.get("doc").and_then(|d| d.as_str()).unwrap();
    assert!(doc.contains("the limit is not stated") && !doc.contains("a comma") && doc.contains(FOLLOW_UP_MARKER), "{doc}");
    assert_eq!(e.pointer("/frontmatter/metadata/0/writes/0").and_then(|v| v.as_str()), Some("model/Requirements/**"), "{e}");
    assert!(git(r.path(), &["status", "--porcelain"]).unwrap().is_empty(), "the follow-up is committed");
    let v = std::process::Command::new("syscribe").arg("-m").arg(cfg.model_dir()).arg("validate").output().unwrap();
    assert!(v.status.success(), "{}{}", String::from_utf8_lossy(&v.stdout), String::from_utf8_lossy(&v.stderr));

    // A follow-up's own findings get no further follow-up.
    assert_eq!(follow_up_findings(&cfg, &journal, &mut client, &id, &[minor]).unwrap(), None);
}

fn e_parent(client: &mut ModelClient, id: &str) -> Option<String> {
    client.call("get_element", json!({"ref": id, "detail": true})).ok()?.pointer("/frontmatter/parent")?.as_str().map(str::to_string)
}

#[test]
fn a_planned_kind_has_a_planning_graph_that_is_checked() {
    if std::process::Command::new("syscribe").arg("--version").output().is_err() {
        return;
    }
    use hobsmith::workflow::{Node, plan_graph, plan_problems};
    let r = tempfile::tempdir().unwrap();
    hobsmith::init::init(r.path(), "Demo", "DM").unwrap();
    let cfg = Config::load(r.path()).unwrap();
    let goal = &cfg.kinds.kind["goal"];
    // Written down or not, a planned kind walks a graph: plan, review, approve or ask the owner.
    let g = plan_graph(&cfg, goal).expect("a planning graph");
    assert_eq!(g.start, "plan");
    for n in ["plan", "review", "approve", "ask", "stuck"] {
        assert!(g.node.contains_key(n), "{n}");
    }
    assert_eq!(g.next("review", "pass").0, "approve");
    assert_eq!(g.next("review", "revise").0, "plan");
    assert!(plan_problems(&cfg, "goal", &g).is_empty(), "{:?}", plan_problems(&cfg, "goal", &g));
    // A command node, an item action and a second proposing agent are refused.
    let mut bad = g.clone();
    bad.node.insert("run".into(), Node { command: Some("model-valid".into()), ..Node::default() });
    bad.node.insert("merge".into(), Node::action("hobsmith:merge"));
    bad.node.insert("again".into(), Node::agent("planner", "author", "templates/plan.md"));
    let m = plan_problems(&cfg, "goal", &bad).join("\n");
    assert!(m.contains("`run` is a command") && m.contains("`hobsmith:merge` is not an action of planning") && m.contains("`again` is a second proposing agent"), "{m}");
}
