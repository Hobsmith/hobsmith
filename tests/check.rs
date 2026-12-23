//! `hobsmith check` on a new project.
use std::process::Command;

#[test]
fn a_sandbox_that_does_not_work_here_is_said_before_the_first_run() {
    let t = tempfile::tempdir().unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).output().unwrap();
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    run(&["init", "--name", "Demo", "--prefix", "DM"]);
    let said = |o: &str| o.contains("runs in the sandbox `bwrap`, and that does not work on this machine");
    assert_eq!(said(&run(&["check"])), !hobsmith::sandbox::bwrap_works());
    let p = t.path().join("hobsmith/profiles.toml");
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replace("sandbox = \"bwrap\"", "sandbox = \"none\"")).unwrap();
    assert!(!said(&run(&["check"])));
}
