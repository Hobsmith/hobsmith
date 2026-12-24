//! Testing the tests (ADR-SMT-043): small faults are planted in the code a result adds, one at a time, and
//! its checks run on each. A fault that they do not notice is harmless, or shows that a test is missing.
//! The author hears of those once; what is left then is for the reviewer.

use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::config::{CheckSort, Config};
use crate::trial::Fault;
use crate::workspace::{Workspace, git};

/// The faults planted in one result, and the time that may take in all, unless the kind says otherwise.
pub const FAULTS: u32 = 10;
pub const TIME: Duration = Duration::from_secs(15 * 60);

/// How long the checks may take on a version with a fault, when they took `took` without: a fault can make a
/// loop endless.
pub fn patience(took: Duration) -> Duration {
    (took * 4).max(Duration::from_secs(60))
}

/// Whether every command passes in `dir`, each within `limit`.
pub fn passes(cfg: &Config, dir: &Path, runs: &[String], log: &Path, limit: Duration) -> bool {
    runs.iter().all(|run| {
        let Ok(cmd) = crate::workspace::shell(cfg, run, dir) else { return false };
        crate::agent::supervise(cmd, "", log, limit, limit).is_ok_and(|r| r.success && !r.timed_out && !r.went_silent)
    })
}

/// Put a fault into its file. The text as it was, to put back; none when the line is not there.
pub fn put(dir: &Path, f: &Fault) -> Result<Option<String>> {
    let p = dir.join(&f.file);
    let Ok(right) = std::fs::read_to_string(&p) else { return Ok(None) };
    let mut lines: Vec<&str> = right.split('\n').collect();
    // The author may have moved the line since: the nearest one with the same text.
    let at = f.line as usize - 1;
    let Some(n) = (0..lines.len()).filter(|n| lines[*n] == f.was).min_by_key(|n| n.abs_diff(at)) else { return Ok(None) };
    lines[n] = &f.is;
    std::fs::write(&p, lines.join("\n"))?;
    Ok(Some(right))
}

/// What planting faults showed.
pub struct Outcome {
    pub planted: usize,
    /// Those that no check noticed.
    pub missed: Vec<Fault>,
    /// Why nothing could be planted, or not all.
    pub note: String,
}

/// The commands that check a file: those of the kind's checks whose component it belongs to.
fn commands_for(cfg: &Config, kind: &str, file: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for name in crate::merge::checks_of(cfg, kind) {
        let Some(c) = cfg.components.check.get(&name).filter(|c| c.sort == CheckSort::Command) else { continue };
        let of = c.component.as_ref().and_then(|c| cfg.components.component.get(c));
        if let (Some(run), Some(comp)) = (&c.run, of)
            && crate::drive::globset_of(&comp.paths)?.is_match(file)
        {
            out.push(run.clone());
        }
    }
    Ok(out)
}

/// Plant faults in the code that `commit` adds to `base`: `again` when given, otherwise some of its own.
#[allow(clippy::too_many_arguments)]
pub fn plant(cfg: &Config, kind: &str, item: &str, w: &Workspace, commit: &str, again: Option<&[Fault]>, most: u32, time: Duration) -> Result<Outcome> {
    let began = Instant::now();
    let model = &cfg.project.product.model;
    let faults: Vec<Fault> = match again {
        Some(a) => a.to_vec(),
        None => {
            // The checks a fault is about are those of its file, and a file that none checks shows nothing.
            let all = crate::trial::faults(&w.dir, model, &w.base, commit, item)?.into_iter().filter(|f| !f.file.starts_with(&format!("{model}/")));
            // In turn from every file, so that one long file does not take them all.
            let mut of = std::collections::BTreeMap::<String, u32>::new();
            let mut turns: Vec<(u32, Fault)> = all
                .map(|f| {
                    let n = of.entry(f.file.clone()).or_default();
                    *n += 1;
                    (*n, f)
                })
                .collect();
            turns.sort_by_key(|(n, _)| *n);
            turns.into_iter().map(|(_, f)| f).take(most as usize)
            .collect()
        }
    };
    let mut out = Outcome { planted: 0, missed: vec![], note: String::new() };
    if faults.is_empty() {
        out.note = "it adds no code that a fault can be planted in".into();
        return Ok(out);
    }
    let dir = cfg.state_dir().join("work").join(format!("{item}-plant"));
    let log = cfg.state_dir().join("logs").join(format!("{item}-plant.log"));
    let v = Workspace::create(&w.dir, commit, &dir)?;
    // How long each set of checks takes on the right version, which also builds it.
    let mut took = std::collections::BTreeMap::<Vec<String>, Option<Duration>>::new();
    for f in faults {
        let runs = commands_for(cfg, kind, &f.file)?;
        if runs.is_empty() {
            continue;
        }
        if began.elapsed() > time {
            out.note = format!("stopped after {} min", time.as_secs() / 60);
            break;
        }
        let base = match took.get(&runs) {
            Some(t) => *t,
            None => {
                let t = Instant::now();
                let t = passes(cfg, &v.dir, &runs, &log, time).then(|| t.elapsed());
                took.insert(runs.clone(), t);
                t
            }
        };
        let Some(base) = base else { continue };
        let Some(right) = put(&v.dir, &f)? else { continue };
        out.planted += 1;
        if passes(cfg, &v.dir, &runs, &log, patience(base)) {
            out.missed.push(f.clone());
        }
        std::fs::write(v.dir.join(&f.file), right)?;
    }
    if out.planted == 0 && out.note.is_empty() {
        out.note = if took.values().any(Option::is_none) { "the checks do not pass on it as it is, so they tell nothing" } else { "no check of its kind tests the files it changes" }.into();
    }
    // Where it stands now, for a reader.
    let _ = git(&v.dir, &["checkout", "--quiet", "--", "."]);
    let _ = std::fs::remove_dir_all(&v.dir);
    Ok(out)
}

/// The faults as an agent reads them.
pub fn list(faults: &[Fault]) -> String {
    faults.iter().map(|f| format!("- {}:{}\n      was  {}\n      is   {}", f.file, f.line, f.was.trim(), if f.is.trim().is_empty() { "(the line is gone)" } else { f.is.trim() })).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fault_finds_its_line_again_and_an_endless_loop_ends() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("a.c"), "x;\nnew;\nb = 1;\n\n\nb = 1;\n").unwrap();
        let f = Fault { file: "a.c".into(), line: 2, was: "b = 1;".into(), is: "b = 2;".into() };
        let right = put(t.path(), &f).unwrap().unwrap();
        assert_eq!(std::fs::read_to_string(t.path().join("a.c")).unwrap(), "x;\nnew;\nb = 2;\n\n\nb = 1;\n");
        assert!(right.contains("new;\nb = 1;"));
        assert!(put(t.path(), &Fault { was: "gone".into(), ..f }).unwrap().is_none());
        let p = tempfile::tempdir().unwrap();
        crate::init::init(p.path(), "Demo", "DM").unwrap();
        let cfg = Config::load(p.path()).unwrap();
        let log = t.path().join("log");
        assert!(passes(&cfg, t.path(), &["true".into()], &log, Duration::from_secs(5)));
        let began = Instant::now();
        assert!(!passes(&cfg, t.path(), &["true".into(), "while :; do :; done".into()], &log, Duration::from_secs(1)) && began.elapsed() < Duration::from_secs(20));
        assert_eq!((patience(Duration::from_secs(2)).as_secs(), patience(Duration::from_secs(40)).as_secs()), (60, 160));
    }
}
