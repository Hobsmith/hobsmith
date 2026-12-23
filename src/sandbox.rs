//! Confinement with bubblewrap for agents that run commands (ADR-SMT-007, PI-SMT-030): no
//! network but the bridged model endpoint, the file system read-only except the workspace and a
//! private home, and a new session so the agent cannot reach Hobsmith's terminal.

use std::path::{Path, PathBuf};
use std::process::Command;

/// What one sandboxed run may see.
#[derive(Debug, Clone)]
pub struct Confinement {
    /// Read-write: the workspace.
    pub workspace: PathBuf,
    /// Read-only folders beside the system ones: the agent's install, its configuration, the
    /// tools the checks need, reference material.
    pub read_only: Vec<PathBuf>,
    /// The Unix socket of the outer bridge, and the TCP address the inner bridge listens on.
    pub endpoint: Option<(PathBuf, String)>,
    /// The `hobsmith` binary, run inside as the inner bridge.
    pub hobsmith: PathBuf,
}

pub const INNER_SOCKET: &str = "/run/hobsmith/llm.sock";

/// Set in the environment of every agent, so that a command can tell it was started by one.
pub const AGENT_ENV: &str = "HOBSMITH_AGENT";

const LANDLOCK_CREATE_RULESET: libc::c_long = 444;
const LANDLOCK_RESTRICT_SELF: libc::c_long = 446;
/// `LANDLOCK_SCOPE_SIGNAL`, from Landlock ABI 6 (Linux 6.12).
const SCOPE_SIGNAL: u64 = 1 << 1;

/// Whether this kernel can keep an agent from signalling processes it did not start.
pub fn signal_guard_works() -> bool {
    // SAFETY: with a null attribute and the version flag (1) the call only reports the ABI.
    unsafe { libc::syscall(LANDLOCK_CREATE_RULESET, std::ptr::null::<u8>(), 0usize, 1u32) >= 6 }
}

/// Keep the command, and everything it starts, from signalling any process outside its own tree
/// (ADR-SMT-034): on 21 December 2026 an unconfined agent killed a Syscribe server that was not
/// its own. Needs no privilege and no user namespace. Where the kernel is too old, nothing changes.
/// Not for a command that starts bubblewrap: it sets `no_new_privs`, which can stop bubblewrap's
/// AppArmor profile from applying, and bubblewrap has a process namespace of its own.
pub fn guard_signals(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    if !signal_guard_works() {
        return;
    }
    // SAFETY: only system calls between fork and exec, on a value of our own stack.
    unsafe {
        cmd.pre_exec(|| {
            let attr: [u64; 3] = [0, 0, SCOPE_SIGNAL]; // no file or network rule, signals scoped
            let fd = libc::syscall(LANDLOCK_CREATE_RULESET, attr.as_ptr(), std::mem::size_of_val(&attr), 0u32);
            if fd < 0 {
                return Err(std::io::Error::last_os_error());
            }
            let ok = libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0 && libc::syscall(LANDLOCK_RESTRICT_SELF, fd, 0u32) == 0;
            let err = std::io::Error::last_os_error();
            libc::close(fd as i32);
            if ok { Ok(()) } else { Err(err) }
        });
    }
}

/// Is bubblewrap usable here? (Ubuntu's AppArmor restriction on user namespaces stops it.)
pub fn bwrap_works() -> bool {
    Command::new("bwrap")
        .args(["--unshare-all", "--ro-bind", "/", "/", "true"])
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Wrap `program args` in bubblewrap under `c`. The home folder is a private, empty tmpfs.
pub fn wrap(c: &Confinement, home: &Path, program: &str, args: &[String]) -> Command {
    let mut b = Command::new("bwrap");
    b.args(["--unshare-all", "--die-with-parent", "--new-session", "--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp", "--tmpfs", "/run"]);
    for sys in ["/usr", "/etc", "/opt"] {
        b.args(["--ro-bind-try", sys, sys]);
    }
    for link in ["/bin", "/sbin", "/lib", "/lib64", "/lib32"] {
        b.args(["--ro-bind-try", link, link]);
    }
    b.arg("--tmpfs").arg(home);
    for d in &c.read_only {
        b.arg("--ro-bind-try").arg(d).arg(d);
    }
    b.arg("--bind").arg(&c.workspace).arg(&c.workspace);
    b.arg("--ro-bind").arg(&c.hobsmith).arg("/run/hobsmith-bin");
    b.arg("--setenv").arg("HOME").arg(home);
    b.arg("--chdir").arg(&c.workspace);
    let mut inner = String::new();
    if let Some((outer_sock, addr)) = &c.endpoint {
        b.arg("--dir").arg("/run/hobsmith");
        b.arg("--bind").arg(outer_sock).arg(INNER_SOCKET);
        inner.push_str(&format!("/run/hobsmith-bin bridge tcp {addr} {INNER_SOCKET} & sleep 0.2; "));
    }
    inner.push_str("exec \"$0\" \"$@\"");
    b.args(["sh", "-c", &inner, program]);
    b.args(args);
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guarded_command_signals_its_own_children_only() {
        if !signal_guard_works() {
            return;
        }
        let mut other = Command::new("sleep").arg("30").spawn().unwrap();
        let mut c = Command::new("sh");
        c.args(["-c", &format!("kill {} 2>/dev/null && echo outside; sleep 30 & kill $! && echo own", other.id())]);
        guard_signals(&mut c);
        let out = c.output().unwrap();
        let alive = other.try_wait().unwrap().is_none();
        other.kill().unwrap();
        other.wait().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "own");
        assert!(alive);
    }

    #[test]
    fn wrap_binds_workspace_rw_and_bridges_the_endpoint() {
        let c = Confinement {
            workspace: "/w".into(),
            read_only: vec!["/home/u/.opencode".into()],
            endpoint: Some(("/s/llm.sock".into(), "127.0.0.1:8080".into())),
            hobsmith: "/bin/hobsmith".into(),
        };
        let cmd = wrap(&c, Path::new("/home/u"), "opencode", &["run".into()]);
        let a: Vec<String> = cmd.get_args().map(|x| x.to_string_lossy().into_owned()).collect();
        let s = a.join(" ");
        assert!(s.contains("--unshare-all"));
        assert!(s.contains("--bind /w /w"));
        assert!(s.contains("--ro-bind-try /home/u/.opencode /home/u/.opencode"));
        assert!(s.contains("--bind /s/llm.sock /run/hobsmith/llm.sock"));
        assert!(s.contains("bridge tcp 127.0.0.1:8080 /run/hobsmith/llm.sock"));
        assert_eq!(&a[a.len() - 2..], ["opencode", "run"]);
    }
}
