//! One Hobsmith process works on a product at a time, and its agents end with it (ADR-SMT-022).

use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::sync::atomic::{AtomicI32, Ordering};

use anyhow::{Result, bail};

use crate::config::Config;

/// Held for the life of the process; the operating system frees it when the process ends, however
/// it ends.
#[derive(Debug)]
pub struct DriverLock {
    _file: File,
}

/// Take the product's lock, or refuse naming the process that holds it.
pub fn acquire(cfg: &Config) -> Result<DriverLock> {
    acquire_in(&cfg.state_dir(), &cfg.project.product.name)
}

/// Take the lock in a state directory.
pub fn acquire_in(dir: &std::path::Path, product: &str) -> Result<DriverLock> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join("driver.lock");
    let mut file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path)?;
    match file.try_lock() {
        Ok(()) => {
            file.set_len(0)?;
            write!(file, "{}", std::process::id())?;
            file.flush()?;
            Ok(DriverLock { _file: file })
        }
        Err(TryLockError::WouldBlock) => {
            let holder = std::fs::read_to_string(&path).unwrap_or_default();
            let holder = holder.trim();
            bail!(
                "another Hobsmith process{} is working on {}; wait for it to end, or stop it (only one may run, ADR-SMT-022)",
                if holder.is_empty() { String::new() } else { format!(" ({holder})") },
                product
            )
        }
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

const SLOTS: usize = 64;
static AGENTS: [AtomicI32; SLOTS] = [const { AtomicI32::new(0) }; SLOTS];

/// Note an agent's process group, so that it is stopped when Hobsmith is.
pub fn register_agent(pgid: i32) {
    for slot in &AGENTS {
        if slot.compare_exchange(0, pgid, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            return;
        }
    }
}

pub fn unregister_agent(pgid: i32) {
    for slot in &AGENTS {
        let _ = slot.compare_exchange(pgid, 0, Ordering::SeqCst, Ordering::SeqCst);
    }
}

extern "C" fn on_stop(sig: libc::c_int) {
    // Only async-signal-safe calls here: killpg, signal and raise.
    for slot in &AGENTS {
        let pg = slot.load(Ordering::SeqCst);
        if pg > 0 {
            unsafe {
                libc::killpg(pg, libc::SIGTERM);
            }
        }
    }
    unsafe {
        libc::signal(sig, libc::SIG_DFL);
        libc::raise(sig);
    }
}

/// On an interrupt, a termination or a hang-up, stop the agents first, then end as the signal asks.
pub fn stop_agents_with_hobsmith() {
    for sig in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        unsafe {
            libc::signal(sig, on_stop as *const () as libc::sighandler_t);
        }
    }
}


/// Runs in flight in this process: item → (profile, start in seconds since the epoch).
static RUNS: std::sync::Mutex<std::collections::BTreeMap<String, (String, u64)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// The workflow node each run in flight is at (ADR-SMT-028), and since when: item → node, time.
static NODES: std::sync::Mutex<std::collections::BTreeMap<String, (String, u64)>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

/// Record that a run is now at `node` of its workflow, for `hobsmith status`.
pub fn mark_node(item: &str, node: &str) {
    NODES.lock().unwrap_or_else(|e| e.into_inner()).insert(item.to_string(), (node.to_string(), now()));
    beat_now();
}

/// Marks a run in flight for the heartbeat until dropped.
pub struct RunMark(String);

pub fn mark_run(item: &str, profile: &str) -> RunMark {
    RUNS.lock().unwrap_or_else(|e| e.into_inner()).insert(item.to_string(), (profile.to_string(), now()));
    beat_now();
    RunMark(item.to_string())
}

/// The running items that are to make way for something more pressing.
static YIELDS: std::sync::Mutex<std::collections::BTreeSet<String>> = std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Ask a running item to stop after its current step. True when it was not asked before.
pub fn make_way(item: &str) -> bool {
    YIELDS.lock().unwrap_or_else(|e| e.into_inner()).insert(item.to_string())
}

pub fn makes_way(item: &str) -> bool {
    YIELDS.lock().unwrap_or_else(|e| e.into_inner()).contains(item)
}

/// Whether this process is running the item now.
pub fn running(item: &str) -> bool {
    RUNS.lock().unwrap_or_else(|e| e.into_inner()).contains_key(item)
}

/// Where this process writes its heartbeat, once it keeps one.
static BEAT: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

fn beat_now() {
    if let Some(p) = BEAT.get() {
        write_heartbeat(p);
    }
}

impl Drop for RunMark {
    fn drop(&mut self) {
        RUNS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
        YIELDS.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
        NODES.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.0);
        beat_now();
    }
}

/// The heartbeat file of a product (ADR-SMT-023).
pub fn heartbeat_path(cfg: &Config) -> std::path::PathBuf {
    cfg.state_dir().join("heartbeat.json")
}

fn write_heartbeat(path: &std::path::Path) {
    let nodes = NODES.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let runs: Vec<serde_json::Value> = RUNS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .map(|(item, (profile, started))| serde_json::json!({"item": item, "profile": profile, "started": started, "node": nodes.get(item).map(|n| &n.0), "node_since": nodes.get(item).map(|n| n.1)}))
        .collect();
    let beat = serde_json::json!({"pid": std::process::id(), "at": now(), "runs": runs});
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, beat.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// Why a run of the heartbeat looks stalled, if it does: the step it is at has taken longer than `limit` seconds. How long
/// the whole run takes says nothing, as it goes through many steps.
pub fn stalled(run: &serde_json::Value, now: u64, limit: u64) -> Option<String> {
    let since = run["node_since"].as_u64().or(run["started"].as_u64())?;
    let took = now.saturating_sub(since);
    (took > limit).then(|| {
        let at = run["node"].as_str().map(|n| format!(" at `{n}`")).unwrap_or_default();
        format!("{} is{at} for {} min, more than its limit of {} min", run["item"].as_str().unwrap_or_default(), took / 60, limit / 60)
    })
}

/// Write the heartbeat now and every 30 seconds for the life of the process.
pub fn keep_heartbeat(cfg: &Config) {
    let path = heartbeat_path(cfg);
    let _ = BEAT.set(path.clone());
    write_heartbeat(&path);
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
            write_heartbeat(&path);
        }
    });
}

/// Whether the process that wrote a heartbeat is a live Hobsmith.
pub fn hobsmith_alive(pid: u32) -> bool {
    // `<pid> (<name>) <state> ...`; a process that ended but was not collected is in state Z.
    std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|s| s.split_once('(').is_some_and(|(_, r)| r.starts_with("hobsmith") && !r.contains(") Z")))
}

/// The process driving a product now, from its heartbeat.
pub fn driver(cfg: &Config) -> Option<u32> {
    let beat: serde_json::Value = serde_json::from_slice(&std::fs::read(heartbeat_path(cfg)).ok()?).ok()?;
    beat["pid"].as_u64().map(|p| p as u32).filter(|p| hobsmith_alive(*p))
}

/// Tell a driving process to end now; it stops its agents first.
pub fn end_driver(pid: u32) -> Result<()> {
    // SAFETY: a plain signal to a process found to be a Hobsmith.
    if unsafe { libc::kill(pid as i32, libc::SIGTERM) } != 0 {
        bail!("process {pid} could not be told to end: {}", std::io::Error::last_os_error());
    }
    Ok(())
}

/// Seconds since the epoch.
pub fn epoch_now() -> u64 {
    now()
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_long_run_is_not_stalled_and_a_long_step_is() {
        let run = |since: Option<u64>| serde_json::json!({"item": "PI-1", "started": 0, "node": "review", "node_since": since});
        assert_eq!(super::stalled(&run(Some(9000)), 10000, 7800), None);
        assert_eq!(super::stalled(&run(Some(1000)), 10000, 7800).unwrap(), "PI-1 is at `review` for 150 min, more than its limit of 130 min");
        assert!(super::stalled(&run(None), 10000, 7800).is_some(), "a heartbeat of an older version");
    }

    #[test]
    fn one_holder() {
        let d = tempfile::tempdir().unwrap();
        let held = super::acquire_in(d.path(), "P").unwrap();
        let refused = super::acquire_in(d.path(), "P").unwrap_err().to_string();
        assert!(refused.contains(&std::process::id().to_string()), "{refused}");
        drop(held);
        // Another test forking at this moment holds a copy of the lock until it calls exec.
        let again = (0..50).find_map(|_| super::acquire_in(d.path(), "P").ok().or_else(|| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            None
        }));
        assert!(again.is_some());
    }
}
