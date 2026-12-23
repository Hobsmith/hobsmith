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
    // An agent that is not here is named; one line tells of the common model; a repository without a commit is said to be one.
    let set = |a: &str, b: &str| std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replace(a, b)).unwrap();
    set("model = \"\"", "model = \"fake/model\"");
    let bare = |args: &[&str]| {
        let git = String::from_utf8(Command::new("sh").args(["-c", "command -v git; command -v syscribe"]).output().unwrap().stdout).unwrap();
        let bin = t.path().join("bin");
        let _ = std::fs::create_dir(&bin);
        for f in git.lines() {
            let _ = std::os::unix::fs::symlink(f, bin.join(std::path::Path::new(f).file_name().unwrap()));
        }
        let mut c = Command::new(env!("CARGO_BIN_EXE_hobsmith"));
        c.args(args).current_dir(t.path()).env("PATH", &bin).env("HOME", t.path()).env("XDG_STATE_HOME", t.path().join("state")).env_remove("HOBSMITH_AGENT");
        let o = c.output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let o = bare(&["check"]);
    assert!(o.contains("the agent opencode is not here: no program `opencode`") && !o.contains("configuration ok"), "{o}");
    assert_eq!(o.matches("fake/model").count(), 1, "{o}");
    let o = bare(&["drive"]);
    assert!(o.contains("has no commit yet"), "{o}");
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

#[test]
fn a_reader_who_has_enough_is_no_crash() {
    let t = tempfile::tempdir().unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    let run = |args: &[&str], out: std::process::Stdio| Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).stdout(out).stderr(std::process::Stdio::piped()).spawn().unwrap().wait_with_output().unwrap();
    assert!(run(&["init", "--name", "Demo", "--prefix", "DM"], std::process::Stdio::null()).status.success());
    for args in [&["guide", "all"][..], &["check"]] {
        let (nobody, out) = std::io::pipe().unwrap();
        drop(nobody);
        let o = run(args, out.into());
        assert!(o.stderr.is_empty(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    }
}
