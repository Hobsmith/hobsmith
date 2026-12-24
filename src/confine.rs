//! Confinement of a program by the kernel itself, without any privilege (ADR-SMT-049): Landlock for files, ports,
//! signals and other processes, seccomp for sockets. For plugins, whose programs are small and say what they need.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Result, bail};

/// The first Landlock that knows ports (Linux 6.7).
const ABI: i64 = 4;

const EXECUTE: u64 = 1;
const WRITE_FILE: u64 = 1 << 1;
const READ_FILE: u64 = 1 << 2;
const READ_DIR: u64 = 1 << 3;
const TRUNCATE: u64 = 1 << 14;
/// Everything about files that ABI 4 knows: bits 0 to 14.
const ALL_FILES: u64 = (1 << 15) - 1;
/// What makes sense for a file; the rest is for folders.
const OF_A_FILE: u64 = EXECUTE | WRITE_FILE | READ_FILE | TRUNCATE;
const BIND_TCP: u64 = 1;
const CONNECT_TCP: u64 = 1 << 1;

/// What a program may touch.
#[derive(Debug, Clone, Default)]
pub struct Limits {
    /// Read and run.
    pub read: Vec<PathBuf>,
    /// Read, write, make and remove; not run.
    pub write: Vec<PathBuf>,
    /// All of it, and run what is made there: where something is built.
    pub work: Vec<PathBuf>,
    /// Read what the kernel says of processes. Of those outside it still hides memory and environment.
    pub processes: bool,
    /// TCP ports it may connect to. Without any it has no network at all.
    pub ports: Vec<u16>,
}

fn abi() -> i64 {
    // SAFETY: with a null attribute and the version flag the call only reports a number.
    unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, std::ptr::null::<u8>(), 0usize, 1u32) }
}

/// Whether this kernel can do it.
pub fn works() -> bool {
    cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) && abi() >= ABI
}

#[repr(C)]
struct Attr {
    files: u64,
    net: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct PathRule {
    allowed: u64,
    parent: i32,
}

#[repr(C)]
struct PortRule {
    allowed: u64,
    port: u64,
}

/// The Landlock rules, made in this process; the child only puts them on.
fn rules(l: &Limits) -> Result<OwnedFd> {
    let abi = abi();
    // From ABI 6 on: no signal and no abstract socket out of its own tree.
    let attr = Attr { files: ALL_FILES, net: BIND_TCP | CONNECT_TCP, scoped: if abi >= 6 { 3 } else { 0 } };
    let size = if abi >= 6 { 24usize } else { 16 };
    // SAFETY: the kernel reads `size` bytes of a value that is at least that long.
    let fd = unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, &attr as *const Attr, size, 0u32) };
    if fd < 0 {
        bail!("making the kernel's rules: {}", std::io::Error::last_os_error());
    }
    // SAFETY: a descriptor the kernel just gave to us.
    let set = unsafe { OwnedFd::from_raw_fd(fd as i32) };
    let allow = |p: &Path, rights: u64| -> Result<()> {
        let c = std::ffi::CString::new(p.as_os_str().as_bytes())?;
        // SAFETY: a valid string; the descriptor is ours and closed at the end.
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if fd < 0 {
            // What is not there needs no rule.
            return Ok(());
        }
        // SAFETY: as above.
        let at = unsafe { OwnedFd::from_raw_fd(fd) };
        let r = PathRule { allowed: if p.is_dir() { rights } else { rights & OF_A_FILE }, parent: at.as_raw_fd() };
        // SAFETY: rule type 1 takes a `PathRule`.
        if unsafe { libc::syscall(libc::SYS_landlock_add_rule, set.as_raw_fd(), 1, &r as *const PathRule, 0u32) } != 0 {
            bail!("a rule for {}: {}", p.display(), std::io::Error::last_os_error());
        }
        Ok(())
    };
    for p in &l.read {
        allow(p, EXECUTE | READ_FILE | READ_DIR)?;
    }
    for p in &l.write {
        allow(p, ALL_FILES & !EXECUTE)?;
    }
    for p in &l.work {
        allow(p, ALL_FILES)?;
    }
    if l.processes {
        allow(Path::new("/proc"), READ_FILE | READ_DIR)?;
    }
    for p in ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/lib32", "/etc", "/opt"] {
        allow(Path::new(p), EXECUTE | READ_FILE | READ_DIR)?;
    }
    // Where the names of machines are looked up, when /etc/resolv.conf points there.
    if !l.ports.is_empty() {
        allow(Path::new("/run/systemd/resolve"), READ_FILE | READ_DIR)?;
    }
    for p in ["/dev/null", "/dev/zero", "/dev/urandom", "/dev/random"] {
        allow(Path::new(p), READ_FILE | WRITE_FILE)?;
    }
    for p in &l.ports {
        let r = PortRule { allowed: CONNECT_TCP, port: u64::from(*p) };
        // SAFETY: rule type 2 takes a `PortRule`.
        if unsafe { libc::syscall(libc::SYS_landlock_add_rule, set.as_raw_fd(), 2, &r as *const PortRule, 0u32) } != 0 {
            bail!("a rule for port {p}: {}", std::io::Error::last_os_error());
        }
    }
    Ok(set)
}

/// The seccomp filter: which sockets may be made. Never one to a program of this machine (AF_UNIX), which could be asked
/// to do what this one may not, such as Docker or the user's service manager.
fn sockets(net: bool) -> Vec<libc::sock_filter> {
    const LOAD: u16 = 0x20; // BPF_LD | BPF_W | BPF_ABS
    const EQ: u16 = 0x15; // BPF_JMP | BPF_JEQ | BPF_K
    const GE: u16 = 0x35; // BPF_JMP | BPF_JGE | BPF_K
    const RET: u16 = 0x06; // BPF_RET | BPF_K
    const ALLOW: u32 = 0x7fff_0000;
    const KILL: u32 = 0x8000_0000;
    const DENY: u32 = 0x0005_0000 | libc::EACCES as u32;
    let arch: u32 = if cfg!(target_arch = "aarch64") { 0xc000_00b7 } else { 0xc000_003e };
    let op = |code, k| libc::sock_filter { code, jt: 0, jf: 0, k };
    let when = |code, k, jt, jf| libc::sock_filter { code, jt, jf, k };
    let mut f = vec![
        op(LOAD, 4), // the architecture: another one has other numbers
        when(EQ, arch, 1, 0),
        op(RET, KILL),
        op(LOAD, 0), // the number of the call
        when(GE, 0x4000_0000, 0, 1), // the x32 numbers of x86_64
        op(RET, KILL),
        when(EQ, libc::SYS_io_uring_setup as u32, 0, 1), // makes sockets past this filter
        op(RET, DENY),
        when(EQ, libc::SYS_socket as u32, 1, 0),
        op(RET, ALLOW),
        op(LOAD, 16), // the family it asks for
    ];
    if net {
        for family in [libc::AF_INET, libc::AF_INET6, libc::AF_NETLINK] {
            f.push(when(EQ, family as u32, 0, 1));
            f.push(op(RET, ALLOW));
        }
    }
    f.push(op(RET, DENY));
    f
}

/// Confine what `cmd` starts, and everything that starts in turn.
pub fn confine(cmd: &mut Command, l: &Limits) -> Result<()> {
    use std::os::unix::process::CommandExt;
    if !works() {
        bail!("this kernel cannot confine a program (it needs Linux 6.7 with Landlock)");
    }
    let set = rules(l)?;
    let filter = sockets(!l.ports.is_empty());
    // SAFETY: only system calls between fork and exec, on values made before.
    unsafe {
        cmd.pre_exec(move || {
            let prog = libc::sock_fprog { len: filter.len() as u16, filter: filter.as_ptr() as *mut _ };
            let ok = libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) == 0
                && libc::syscall(libc::SYS_landlock_restrict_self, set.as_raw_fd(), 0u32) == 0
                && libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &prog as *const libc::sock_fprog) == 0;
            if ok { Ok(()) } else { Err(std::io::Error::last_os_error()) }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_confined_program_has_what_it_was_given_and_no_more() {
        if !works() {
            return;
        }
        let t = tempfile::tempdir().unwrap();
        for d in ["code", "data", "other"] {
            std::fs::create_dir(t.path().join(d)).unwrap();
        }
        std::fs::write(t.path().join("other/secret"), "s").unwrap();
        std::fs::write(t.path().join("code/in"), "i").unwrap();
        let here = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let there = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let sock = t.path().join("data/s");
        let _unix = std::os::unix::net::UnixListener::bind(&sock).unwrap();
        let (a, b) = (here.local_addr().unwrap().port(), there.local_addr().unwrap().port());
        let run = |ports: Vec<u16>, script: &str| {
            let mut c = Command::new("bash");
            c.arg("-c").arg(script).current_dir(t.path().join("code"));
            confine(&mut c, &Limits { read: vec![t.path().join("code")], write: vec![t.path().join("data")], ports, ..Limits::default() }).unwrap();
            c.output().unwrap().status.success()
        };
        assert!(run(vec![], "cat in && echo x > ../data/f && cat ../data/f"));
        for no in ["cat ../other/secret", "echo x > out", "echo x > ../other/f", "cp /bin/true ../data/t && ../data/t", "cat /proc/1/environ", "ls ~"] {
            assert!(!run(vec![], no), "{no}");
        }
        assert!(!run(vec![], &format!("exec 3<>/dev/tcp/127.0.0.1/{a}")), "no network");
        assert!(run(vec![a], &format!("exec 3<>/dev/tcp/127.0.0.1/{a}")), "its port");
        assert!(!run(vec![a], &format!("exec 3<>/dev/tcp/127.0.0.1/{b}")), "another port");
        let py = |s: &str| format!("python3 -c 'import socket; {s}'");
        if Command::new("python3").arg("-c").arg("").status().is_ok_and(|s| s.success()) {
            assert!(!run(vec![a], &py(&format!("socket.socket(socket.AF_UNIX).connect(\"{}\")", sock.display()))), "no program of this machine");
            assert!(!run(vec![], &py("socket.socket(socket.AF_INET, socket.SOCK_DGRAM)")) && run(vec![a], &py("socket.socket(socket.AF_INET, socket.SOCK_DGRAM)")));
        }
        // SAFETY: only asks whether this process is there; the confined one may not.
        assert!(!run(vec![], &format!("kill -0 {}", std::process::id())) || abi() < 6);
    }
}
