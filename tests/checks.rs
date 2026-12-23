//! Command checks on a real layout made by `hobsmith init` (skipped without syscribe).

use hobsmith::config::Config;
use hobsmith::workspace::{Workspace, git, run_named_checks};

#[test]
fn model_check_passes_fails_and_is_skipped() {
    if std::process::Command::new("syscribe").arg("--version").output().is_err() {
        return;
    }
    let r = tempfile::tempdir().unwrap();
    hobsmith::init::init(r.path(), "Demo", "DM").unwrap();
    for a in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "t"], &["config", "user.email", "t@t"], &["add", "."], &["commit", "-qm", "init"]] {
        git(r.path(), a).unwrap();
    }
    let cfg = Config::load(r.path()).unwrap();
    let gate = vec!["model-valid".to_string()];
    let s = tempfile::tempdir().unwrap();

    let ws = Workspace::create(r.path(), "main", &s.path().join("ws1")).unwrap();
    std::fs::write(ws.dir.join("notes.txt"), "x").unwrap();
    let v = run_named_checks(&cfg, &gate, &ws, &ws.changed_paths().unwrap(), s.path()).unwrap();
    assert_eq!(v[0].verdict, "skipped");

    std::fs::write(ws.dir.join("model/Plan/PI-DM-001.md"), "---\ntype: PlanningItem\nid: PI-DM-001\nname: x\nstatus: todo\nparent: PI-DM-999\n---\n").unwrap();
    let v = run_named_checks(&cfg, &gate, &ws, &ws.changed_paths().unwrap(), s.path()).unwrap();
    assert_eq!((v[0].verdict.as_str(), v[0].runs), ("fail", 2));

    std::fs::remove_file(ws.dir.join("model/Plan/PI-DM-001.md")).unwrap();
    let idx = ws.dir.join("model/_index.md");
    let body = std::fs::read_to_string(&idx).unwrap() + "\nA sentence added by the attempt.\n";
    std::fs::write(&idx, body).unwrap();
    let v = run_named_checks(&cfg, &gate, &ws, &ws.changed_paths().unwrap(), s.path()).unwrap();
    assert_eq!(v[0].verdict, "pass", "{}", v[0].output);
}
