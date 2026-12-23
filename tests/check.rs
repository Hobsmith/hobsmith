//! `hobsmith check` and `hobsmith web` on a new project.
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

#[test]
fn the_page_goes_on_when_nobody_reads_what_it_prints() {
    let t = tempfile::tempdir().unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    let command = || {
        let mut c = Command::new(env!("CARGO_BIN_EXE_hobsmith"));
        c.current_dir(t.path()).env("XDG_STATE_HOME", t.path().join("state")).env("XDG_CONFIG_HOME", t.path().join("config")).env_remove("HOBSMITH_AGENT");
        c
    };
    assert!(command().args(["init", "--name", "Demo", "--prefix", "DM"]).output().unwrap().status.success());
    let p = t.path().join("hobsmith/profiles.toml");
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replace("model = \"\"", "model = \"fake/model\"")).unwrap();
    let (nobody, out) = std::io::pipe().unwrap();
    drop(nobody);
    let mut web = command().args(["web", "--listen", "127.0.0.1:0", "--by", "Me"]).stdout(out).stderr(std::process::Stdio::null()).spawn().unwrap();
    std::thread::sleep(std::time::Duration::from_secs(2));
    let over = web.try_wait().unwrap();
    let _ = web.kill();
    let _ = web.wait();
    assert_eq!(over, None, "the page ended by itself");
}
