//! Checks that fail on the product's branch itself (REQ-SMT-016). Such a failure is not held against a result, so while it
//! lasts the check protects nothing: the owner hears of it, once until it passes again.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::config::Config;
use crate::workspace::CheckRun;

/// Items that run at once share the file.
static FILE: Mutex<()> = Mutex::new(());

fn path(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("broken-checks.json")
}

/// The checks known to be broken, each with the commit it was found at.
pub fn known(cfg: &Config) -> BTreeMap<String, String> {
    std::fs::read(path(cfg)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

/// What these runs of the checks, of a result that was made on `base`, say of the branch. Changes `known` and gives the
/// checks that are newly broken.
fn learn(known: &mut BTreeMap<String, String>, base: &str, runs: &[CheckRun]) -> Vec<String> {
    let mut new = Vec::new();
    for r in runs {
        match r.verdict.as_str() {
            "failing_at_base" if !known.contains_key(&r.check) => {
                known.insert(r.check.clone(), base.to_string());
                new.push(r.check.clone());
            }
            // It passes on the base, and fails for the result alone.
            "fail" => {
                known.remove(&r.check);
            }
            // On the same base it is the result that repairs it, and the branch has not got that yet.
            "pass" if known.get(&r.check).is_some_and(|at| at != base) => {
                known.remove(&r.check);
            }
            _ => {}
        }
    }
    new
}

/// Note what the runs say, and give what the owner is to be told now, if anything.
pub fn note(cfg: &Config, base: &str, runs: &[CheckRun]) -> Option<String> {
    let _one = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let before = known(cfg);
    let mut now = before.clone();
    let new = learn(&mut now, base, runs);
    if now != before {
        let _ = std::fs::write(path(cfg), serde_json::to_vec_pretty(&now).unwrap_or_default());
    }
    let names = new.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
    (!new.is_empty()).then(|| format!("{names} fails on the product's branch already, at {}. Until it is mended there, it is not held against any result, and finds no new fault", &base[..base.len().min(12)]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_check_is_told_once_until_it_passes_again() {
        let run = |v: &str| vec![CheckRun { check: "unit".into(), verdict: v.into(), runs: 2, output: String::new() }];
        let mut k = BTreeMap::new();
        assert_eq!(learn(&mut k, "a", &run("failing_at_base")), ["unit"]);
        assert!(learn(&mut k, "a", &run("failing_at_base")).is_empty() && learn(&mut k, "b", &run("failing_at_base")).is_empty(), "once");
        assert!(learn(&mut k, "a", &run("pass")).is_empty() && k.len() == 1, "the result that mends it is not merged yet");
        learn(&mut k, "a", &run("skipped"));
        assert_eq!(k.len(), 1);
        learn(&mut k, "c", &run("pass"));
        assert!(k.is_empty(), "it passes on a later base");
        assert_eq!(learn(&mut k, "d", &run("failing_at_base")), ["unit"], "and is told anew");
        learn(&mut k, "d", &run("fail"));
        assert!(k.is_empty(), "it passes on the base");
    }
}
