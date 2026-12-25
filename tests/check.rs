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
    run(&["init", "--name", "Demo", "--prefix", "DM", "--agent", "opencode"]);
    // What `init` writes works as it is; this is the way to confine it, with a model on this machine.
    let p = t.path().join("hobsmith/profiles.toml");
    let lines = std::fs::read_to_string(&p).unwrap().replace("sandbox = \"none\"", "sandbox = \"bwrap\"").replace("network = \"vendor\"", "network = [\"127.0.0.1:8080\"]");
    std::fs::write(&p, lines.lines().filter(|l| !l.starts_with("program")).map(|l| l.to_string() + "\n").collect::<String>()).unwrap();
    let said = |o: &str| o.contains("runs in the sandbox `bwrap`, and that does not work on this machine");
    assert_eq!(said(&run(&["check"])), !hobsmith::sandbox::bwrap_works());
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
    assert!(command().args(["init", "--name", "Demo", "--prefix", "DM", "--agent", "opencode"]).output().unwrap().status.success());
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
    assert!(run(&["init", "--name", "Demo", "--prefix", "DM", "--agent", "opencode"], std::process::Stdio::null()).status.success());
    for args in [&["guide", "all"][..], &["check"]] {
        let (nobody, out) = std::io::pipe().unwrap();
        drop(nobody);
        let o = run(args, out.into());
        assert!(o.stderr.is_empty(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
    }
}

#[test]
fn a_namesake_does_not_get_the_state_of_another() {
    let t = tempfile::tempdir().unwrap();
    let product = |at: &str| {
        let d = t.path().join(at);
        std::fs::create_dir(&d).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").args(["-c", "user.name=A", "-c", "user.email=a@localhost"]).args(args).current_dir(&d).status().unwrap().success());
        git(&["init", "-q"]);
        let set = |c: &mut Command| {
            c.current_dir(&d).env("XDG_STATE_HOME", t.path().join("state")).env("XDG_CONFIG_HOME", t.path().join("config")).env_remove("HOBSMITH_AGENT");
        };
        let mut c = Command::new(env!("CARGO_BIN_EXE_hobsmith"));
        set(c.args(["init", "--name", "Demo", "--prefix", "DM", "--agent", "opencode"]));
        assert!(c.output().unwrap().status.success());
        let p = d.join("hobsmith/profiles.toml");
        std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replace("model = \"\"", "model = \"fake/model\"")).unwrap();
        std::fs::write(d.join("which"), at).unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", at]);
        d
    };
    let says = |d: &std::path::Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(["resume"]).current_dir(d).env("XDG_STATE_HOME", t.path().join("state")).env("XDG_CONFIG_HOME", t.path().join("config")).env_remove("HOBSMITH_AGENT").output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let state = t.path().join("state/hobsmith/demo");
    let one = product("one");
    assert!(says(&one).contains("no drive is running"));
    std::fs::write(state.join("mark"), "one").unwrap();
    let two = product("two");
    let o = says(&two);
    assert!(o.contains("another product named `Demo` is at") && o.contains("give this one another name"), "{o}");
    // `hobsmith check` says it before the first drive does.
    let check = |d: &std::path::Path| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).arg("check").current_dir(d).env("XDG_STATE_HOME", t.path().join("state")).env("XDG_CONFIG_HOME", t.path().join("config")).env_remove("HOBSMITH_AGENT").output().unwrap();
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    assert!(check(&two).contains("FAIL  hobsmith/project.toml: another product named `Demo` is at"), "{}", check(&two));
    assert!(!check(&one).contains("another product"), "{}", check(&one));
    assert!(check(&one).contains("nothing confines the agents of `author`, `reviewer`"), "{}", check(&one));
    // Moved, it is still the same; and a clone of it changes nothing.
    let moved = t.path().join("moved");
    std::fs::rename(&one, &moved).unwrap();
    assert!(says(&moved).contains("no drive is running") && state.join("mark").is_file());
    assert!(Command::new("git").args(["clone", "-q", "moved", "clone"]).current_dir(t.path()).status().unwrap().success());
    assert!(says(&t.path().join("clone")).contains("no drive is running"));
    assert!(says(&two).contains("moved"), "it is still the one that was moved");
    // Gone, its state is put aside and not lost.
    std::fs::remove_dir_all(&moved).unwrap();
    let o = says(&two);
    assert!(o.contains("is put aside in") && o.contains("no drive is running"), "{o}");
    assert!(!state.join("mark").exists() && t.path().join("state/hobsmith/demo.old-1/mark").is_file());
}

#[test]
fn a_project_can_ask_that_nobody_judges_with_the_authors_model() {
    let t = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).env("XDG_STATE_HOME", t.path().join("state")).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    run(&["init", "--name", "Judged", "--prefix", "JD", "--agent", "opencode"]);
    let (project, profiles) = (t.path().join("hobsmith/project.toml"), t.path().join("hobsmith/profiles.toml"));
    let was = std::fs::read_to_string(&profiles).unwrap();
    let models = |author: &str, reviewer: &str| {
        let (a, r) = was.split_at(was.find("[profile.reviewer]").unwrap());
        std::fs::write(&profiles, format!("{}{}", a.replace("model = \"\"", &format!("model = \"{author}\"")), r.replace("model = \"\"", &format!("model = \"{reviewer}\"")))).unwrap();
    };
    models("one", "one");
    let asked = "asks for another model";
    assert!(run(&["check"]).contains("`one` also judges the results") && !run(&["check"]).contains(asked), "a warning");
    std::fs::write(&project, std::fs::read_to_string(&project).unwrap() + "\n[review]\nother_model = true\n").unwrap();
    let o = run(&["check"]);
    assert!(o.contains("kind `model-work`: `review` judges with `one`, as its author `author` does"), "{o}");
    assert!(run(&["drive"]).contains("the configuration has"), "nothing runs");
    models("one", "");
    assert!(run(&["check"]).contains("`review` names no model, so nobody can tell"));
    models("one", "two");
    assert!(!run(&["check"]).contains(asked), "{}", run(&["check"]));
    // A variant that would judge with the author's model counts as well.
    let kinds = t.path().join("hobsmith/kinds.toml");
    let k = std::fs::read_to_string(&kinds).unwrap();
    let at = "[kind.model-work.workflow.node.review]\n";
    assert!(k.contains(at));
    std::fs::write(&kinds, k.replace(at, &format!("{at}variants = [{{ when = {{ visit = \">=2\" }}, profile = \"author\" }}]\n"))).unwrap();
    assert!(run(&["check"]).contains("`review` judges with `one`"), "{}", run(&["check"]));
}

#[test]
fn work_begins_only_with_programs_it_can_work_with_and_their_versions_are_kept() {
    let t = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| assert!(Command::new("git").args(args).current_dir(t.path()).status().unwrap().success());
    git(&["init", "-q"]);
    let bin = t.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).env("PATH", &path).env("XDG_STATE_HOME", t.path().join("state")).env_remove("HOBSMITH_AGENT").output().unwrap();
        (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
    };
    run(&["init", "--name", "Tooled", "--prefix", "TL", "--agent", "opencode"]);
    let p = t.path().join("hobsmith/profiles.toml");
    std::fs::write(&p, std::fs::read_to_string(&p).unwrap().replace("model = \"\"", "model = \"fake/model\"").replace("sandbox = \"bwrap\"", "sandbox = \"none\"")).unwrap();
    git(&["add", "hobsmith", "model"]);
    git(&["-c", "user.name=a", "-c", "user.email=a@localhost", "commit", "-qm", "begin"]);
    // A Syscribe of long ago stands first on the PATH.
    let old = bin.join("syscribe");
    std::fs::write(&old, "#!/bin/sh\necho syscribe 0.12.0\n").unwrap();
    assert!(Command::new("chmod").arg("+x").arg(&old).status().unwrap().success());
    let (ok, o) = run(&["drive"]);
    assert!(!ok && o.contains("Hobsmith needs syscribe") && o.contains("0.12.0 is here") && o.contains("nothing was started"), "{o}");
    let events = t.path().join("state/hobsmith/tooled/events.jsonl");
    assert!(!std::fs::read_to_string(&events).unwrap_or_default().contains("work_start"));
    std::fs::remove_file(&old).unwrap();
    if !Command::new("syscribe").arg("--version").output().is_ok_and(|o| o.status.success()) {
        return;
    }
    let (_, o) = run(&["drive"]);
    let kept = std::fs::read_to_string(&events).unwrap_or_else(|e| panic!("{e}: {o}"));
    let start = kept.lines().find(|l| l.contains("work_start")).unwrap_or_else(|| panic!("{o}\n{kept}"));
    let e: serde_json::Value = serde_json::from_str(start).unwrap();
    assert_eq!(e["versions"]["hobsmith"], env!("CARGO_PKG_VERSION"));
    assert!(e["versions"]["syscribe"].is_string() && e["versions"]["git"].is_string(), "{start}");
}

#[test]
fn a_kind_is_worked_on_only_under_the_levels_that_it_allows() {
    let t = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).env("XDG_STATE_HOME", t.path().join("state")).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    run(&["init", "--name", "Levels", "--prefix", "LV", "--agent", "opencode"]);
    let edit = |f: &str, a: &str, b: &str| {
        let f = t.path().join("hobsmith").join(f);
        let was = std::fs::read_to_string(&f).unwrap();
        assert!(was.contains(a), "{a}: {was}");
        std::fs::write(&f, was.replacen(a, b, 1)).unwrap();
    };
    let said = "allows only the containment `mine`, and `review` runs profile `reviewer` under `agent`";
    edit("kinds.toml", "[kind.model-work]\n", "[kind.model-work]\ncontainment = [\"mine\"]\n");
    let o = run(&["check"]);
    assert!(o.contains(&format!("kind `model-work` {said}")), "{o}");
    assert!(run(&["drive"]).contains("the configuration has"), "nothing runs");
    // The same for files: whoever may change them has to be under it.
    edit("kinds.toml", "containment = [\"mine\"]\n", "");
    assert!(!run(&["check"]).contains("allows only"));
    edit("components.toml", "[component.model]\n", "[component.model]\ncontainment = [\"mine\"]\n");
    assert!(run(&["check"]).contains(&format!("component `model`, which kind `model-work` may change, {said}")), "{}", run(&["check"]));
    edit("components.toml", "containment = [\"mine\"]", "containment = [\"agent\"]");
    assert!(!run(&["check"]).contains("allows only"), "{}", run(&["check"]));
}

#[test]
fn settings_that_do_nothing_are_named_and_break_nothing() {
    let t = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(t.path()).env("XDG_STATE_HOME", t.path().join("state")).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    assert!(Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
    run(&["init", "--name", "Idle", "--prefix", "ID", "--agent", "opencode"]);
    assert!(!run(&["check"]).contains("does nothing"), "{}", run(&["check"]));
    let f = t.path().join("hobsmith/components.toml");
    let was = std::fs::read_to_string(&f).unwrap().replace("[component.model]\n", "[component.model]\nrigour = \"standard\"\nimplements = \"A::B\"\n").replace("[environment.host]\n", "[environment.host]\nsetup = \"make\"\n");
    std::fs::write(&f, was + "\n[check.owner-review]\nsort = \"person\"\n\n[check.old]\nsort = \"command\"\nrun = \"true\"\n\n[rigour.standard]\nchecks = [\"model-valid\"]\n").unwrap();
    let o = run(&["check"]);
    assert!(o.contains("check `owner-review` with `sort = \"person\"` does nothing") && o.contains("`rigour` does nothing") && o.contains("`setup` of environment `host` does nothing") && o.contains("`implements` does nothing") && !o.contains("components.toml: check `old`"), "{o}");
    assert!(!o.contains("FAIL  hobsmith/components.toml"), "{o}");
}

#[test]
fn a_new_project_works_with_the_agent_that_is_here() {
    let t = tempfile::tempdir().unwrap();
    let (at, home) = (t.path().join("my-web-shop"), t.path().join("home"));
    std::fs::create_dir_all(&at).unwrap();
    assert!(Command::new("git").args(["init", "-q"]).current_dir(&at).status().unwrap().success());
    let run = |args: &[&str]| {
        let path = format!("{}:/usr/bin:/bin", home.join("bin").display());
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(&at).env("HOME", &home).env("PATH", path).env("XDG_STATE_HOME", t.path().join("state")).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let put = |p: &str| {
        let p = home.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "#!/bin/sh\necho 1.0\n").unwrap();
        assert!(Command::new("chmod").arg("+x").arg(&p).status().unwrap().success());
    };
    let profiles = at.join("hobsmith/profiles.toml");
    let o = run(&["init"]);
    assert!(o.contains("agent      Claude Code") && o.contains("It is NOT here yet"), "{o}");
    std::fs::remove_file(&profiles).unwrap();
    // OpenCode where its installer puts it, which is on no PATH yet; the name and the prefix come from the folder.
    put(".opencode/bin/opencode");
    let o = run(&["init"]);
    assert!(o.contains("agent      OpenCode, with the model that it is set to\n"), "{o}");
    assert!(std::fs::read_to_string(&profiles).unwrap().contains("program = \"~/.opencode/bin/opencode\""));
    let project = std::fs::read_to_string(at.join("hobsmith/project.toml")).unwrap();
    assert!(project.contains("name = \"my-web-shop\"") && project.contains("id_prefix = \"MWS\""), "{project}");
    let o = run(&["check"]);
    assert!(!o.contains("profiles.toml: ") || !o.contains("error"), "{o}");
    // What is there stays; of two agents Claude Code is taken, and one can say which.
    put("bin/claude");
    assert!(!run(&["init"]).contains("agent "));
    std::fs::remove_file(&profiles).unwrap();
    assert!(run(&["init"]).contains("agent      Claude Code, with"));
    std::fs::remove_file(&profiles).unwrap();
    assert!(run(&["init", "--agent", "opencode"]).contains("agent      OpenCode"));
    assert!(run(&["init", "--agent", "nix"]).contains("Hobsmith knows claude, opencode, copilot"));
}

#[test]
fn every_command_finds_the_project_from_a_folder_below() {
    let t = tempfile::tempdir().unwrap();
    let below = t.path().join("some/where");
    std::fs::create_dir_all(&below).unwrap();
    let run = |at: &std::path::Path, args: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_hobsmith")).args(args).current_dir(at).env("XDG_STATE_HOME", t.path().join("state")).env("XDG_CONFIG_HOME", t.path().join("config")).stdin(std::process::Stdio::null()).output().unwrap();
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
    };
    let git = |args: &[&str]| assert!(Command::new("git").args(args).current_dir(t.path()).status().unwrap().success());
    git(&["init", "-q"]);
    run(t.path(), &["init", "--name", "Below", "--prefix", "BL", "--agent", "opencode"]);
    let p = t.path().join("hobsmith/profiles.toml");
    let lines = std::fs::read_to_string(&p).unwrap();
    std::fs::write(&p, lines.lines().map(|l| if l.starts_with("adapter") { format!("{l}\nprogram = \"/bin/true\"\n") } else if l.starts_with("program") { String::new() } else { format!("{l}\n") }).collect::<String>()).unwrap();
    for c in [&["check"][..], &["next"], &["status"], &["status", "--usage"], &["approvals"], &["allow", "1"], &["refuse", "1", "no"], &["plugins"], &["plugin", "enable", "x"], &["skills"], &["gaps"], &["task"], &["schedule"], &["graph", "goal"], &["history", "PI-BL-1"], &["log", "PI-BL-1"], &["watch", "--once"]] {
        let o = run(&below, c);
        assert!(!o.contains("project.toml: No such file") && !o.contains("no top-level repository"), "{c:?}: {o}");
    }
    let o = run(std::path::Path::new("/"), &["approvals"]);
    assert!(o.contains("no top-level repository at or above"), "{o}");
}
