//! Mistakes that reviews find again and again become checks (ADR-SMT-042). A task collects what reviews
//! found, an agent says which mistake came back, and an author writes a script that finds it. Hobsmith
//! itself proves the script: it fails on each result that had the mistake, and passes once it was mended.

use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::config::Config;
use crate::journal::Journal;
use crate::workspace::{Workspace, git};

/// Where the scripts lie. The check `known-mistakes` runs every one of them.
pub const FOLDER: &str = "hobsmith/checks/known-mistakes";
/// How many findings an agent reads at once: the newest.
const MAX_FINDINGS: usize = 150;
/// How long a script may take on one version.
const LIMIT: Duration = Duration::from_secs(60);

/// One finding of a review, with the result it was found in.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// `<verdict>.<number in it>`, which stays the same.
    pub id: String,
    pub item: String,
    pub commit: String,
    pub severity: String,
    pub place: String,
    pub what: String,
    pub check: String,
}

/// Every finding of a review whose result is still there, oldest first.
pub fn findings(cfg: &Config, journal: &Journal) -> Result<Vec<Finding>> {
    let mut out = Vec::new();
    for (id, item, commit, evidence) in journal.judged()? {
        let list: Vec<Value> = serde_json::from_str(&evidence).unwrap_or_default();
        // Trials and tasks are no results of the product.
        if list.is_empty() || item.starts_with("task-") || git(&cfg.root, &["cat-file", "-e", &format!("{commit}^{{commit}}")]).is_err() {
            continue;
        }
        for (n, f) in list.iter().enumerate() {
            let text = |k: &str| f[k].as_str().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
            out.push(Finding { id: format!("{id}.{}", n + 1), item: item.clone(), commit: commit.clone(), severity: text("severity"), place: text("where"), what: text("what"), check: text("check") });
        }
    }
    Ok(out)
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n).collect::<String>()) }
}

/// The findings as an agent reads them; none when there is nothing new since the last time it was asked.
pub fn collect(cfg: &Config, journal: &Journal) -> Result<Option<String>> {
    let all = findings(cfg, journal)?;
    let seen = cfg.state_dir().join("findings-seen");
    let newest = all.last().map(|f| f.id.clone()).unwrap_or_default();
    if all.is_empty() || std::fs::read_to_string(&seen).is_ok_and(|s| s.trim() == newest) {
        return Ok(None);
    }
    std::fs::create_dir_all(cfg.state_dir())?;
    std::fs::write(&seen, newest)?;
    let used = used(cfg);
    let list: Vec<String> = all
        .iter()
        .rev()
        .filter(|f| !used.contains(&f.id))
        .take(MAX_FINDINGS)
        .map(|f| format!("- {} ({}, {}) at {}: {}{}", f.id, f.item, f.severity, cut(&f.place, 160), cut(&f.what, 400), if f.check.is_empty() { String::new() } else { format!(" To see it: {}", cut(&f.check, 200)) }))
        .collect();
    Ok(if list.is_empty() { None } else { Some(list.join("\n")) })
}

/// The findings that a work item was already written for.
fn used(cfg: &Config) -> Vec<String> {
    crate::gaps::elements(&cfg.model_dir()).iter().flat_map(|e| cases_of(&e.front)).collect()
}

/// The findings that an item's script has to be proved with: `cases` of its work-item mark.
pub fn cases_of(front: &Value) -> Vec<String> {
    let mark = front["metadata"].as_array().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem");
    match mark.map(|m| &m["cases"]) {
        Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())).collect(),
        Some(Value::Null) | None => vec![],
        Some(one) => vec![one.as_str().map(str::to_string).unwrap_or_else(|| one.to_string())],
    }
}

/// What an agent proposed: a mistake that came back, with the findings that show it.
pub struct Proposal {
    pub slug: String,
    pub name: String,
    pub body: String,
    pub cases: Vec<String>,
}

/// Read a proposal from an agent's answer. The error says what is wrong with it, for the agent.
pub fn proposal(cfg: &Config, journal: &Journal, answer: &Value) -> Result<Proposal> {
    let text = |k: &str| answer[k].as_str().unwrap_or_default().trim().to_string();
    let (slug, rule, how) = (text("name"), text("text"), text("how"));
    if slug.is_empty() || slug.len() > 40 || !slug.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
        bail!("`name` has to be a short name such as `tests-not-listed`: small letters, digits and `-`");
    }
    if rule.is_empty() {
        bail!("`text` has to say the rule that was broken");
    }
    let there = Path::new(FOLDER);
    if ["py", "sh"].iter().any(|x| cfg.root.join(there).join(format!("{slug}.{x}")).exists()) {
        bail!("there is a script `{slug}` in {FOLDER} already");
    }
    let all = findings(cfg, journal)?;
    let used = used(cfg);
    let mut cases: Vec<&Finding> = Vec::new();
    for c in answer["cases"].as_array().into_iter().flatten() {
        let id = c.as_str().map(str::to_string).unwrap_or_else(|| c.to_string());
        let f = all.iter().find(|f| f.id == id).with_context(|| format!("there is no finding `{id}` in the list"))?;
        if used.contains(&id) {
            bail!("a work item was already written for finding {id}");
        }
        if !cases.contains(&f) {
            cases.push(f);
        }
    }
    let mut items: Vec<&str> = cases.iter().map(|f| f.item.as_str()).collect();
    items.sort();
    items.dedup();
    if items.len() < 2 {
        bail!("`cases` has to name findings of at least two different work items: a mistake made once does not come back");
    }
    let shown: Vec<String> = cases.iter().map(|f| format!("- Finding {} in the result of {}, commit {}, at {}: {}", f.id, f.item, &f.commit[..12.min(f.commit.len())], f.place, f.what)).collect();
    let body = format!("Reviews found the same mistake in the results of {}:\n\n{rule}\n\n{}The cases:\n\n{}\n\nWrite one script `{FOLDER}/{slug}.py` (or `.sh`) that finds this mistake.", items.join(", "), if how.is_empty() { String::new() } else { format!("How a script could see it: {how}\n\n") }, shown.join("\n"));
    Ok(Proposal { name: format!("A check for a mistake that came back: {slug}"), slug, body, cases: cases.iter().map(|f| f.id.clone()).collect() })
}

/// The file names in a finding's place: `model/Tests/_index.md:10 (L1 row) and a.c` gives `_index.md` and `a.c`.
fn files_in(place: &str) -> Vec<String> {
    place
        .split(|c: char| c.is_whitespace() || "(),;`'\"".contains(c))
        .map(|w| w.split(':').next().unwrap_or(w))
        .filter_map(|w| w.rsplit('/').next())
        .filter(|w| w.rsplit_once('.').is_some_and(|(a, b)| !a.is_empty() && (1..=5).contains(&b.len()) && b.chars().all(|c| c.is_ascii_alphanumeric()) && !b.chars().all(|c| c.is_ascii_digit())))
        .map(str::to_string)
        .collect()
}

/// Run a script on the version in `dir`: whether it passed, and what it said.
fn run(cfg: &Config, dir: &Path, script: &str, log: &Path) -> Result<(bool, String)> {
    if !script.chars().all(|c| c.is_ascii_alphanumeric() || "/._-".contains(c)) {
        bail!("`{script}` is no name for a script: letters, digits, `.`, `_` and `-`");
    }
    // An agent wrote it: it runs as the check that will use it does.
    let cmd = crate::workspace::shell_as(cfg, "known-mistakes", &format!("{} ./{script}", if script.ends_with(".py") { "python3" } else { "sh" }), dir)?;
    let done = crate::agent::supervise(cmd, "", log, LIMIT, LIMIT)?;
    let text = std::fs::read_to_string(log).unwrap_or_default();
    if done.timed_out || done.went_silent {
        bail!("it took longer than {} s", LIMIT.as_secs());
    }
    Ok((done.success, text))
}

/// Prove the script that `changed` adds, on the versions of the item's cases. The workspace `w` holds the
/// result. Returns what was shown, or what is wrong.
pub fn prove(cfg: &Config, journal: &Journal, item: &str, w: &Workspace, changed: &[String], cases: &[String]) -> Result<std::result::Result<String, Vec<String>>> {
    let scripts: Vec<&String> = changed.iter().filter(|p| p.starts_with(&format!("{FOLDER}/")) && (p.ends_with(".py") || p.ends_with(".sh")) && w.dir.join(p).is_file()).collect();
    let [script] = scripts.as_slice() else {
        return Ok(Err(vec![format!("the result has to add or change one script (.py or .sh) in {FOLDER}; it has {}", scripts.len())]));
    };
    if cases.is_empty() {
        return Ok(Err(vec!["the item names no `cases` to prove a script with".into()]));
    }
    let all = findings(cfg, journal)?;
    let log = cfg.state_dir().join("logs").join(format!("{item}-proof.log"));
    let scratch = cfg.state_dir().join("work").join(format!("{item}-proof"));
    let tail = |t: &str| t.lines().rev().take(12).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n");
    let mut wrong = Vec::new();
    let mut shown = Vec::new();
    let on = |commit: &str| -> Result<(bool, String)> {
        let v = Workspace::create(&cfg.root, commit, &scratch)?;
        let to = v.dir.join(script);
        std::fs::create_dir_all(to.parent().context("no folder")?)?;
        std::fs::copy(w.dir.join(script), &to)?;
        let r = run(cfg, &v.dir, script, &log);
        let _ = std::fs::remove_dir_all(&v.dir);
        r
    };
    let mut mended: Vec<String> = Vec::new();
    let mut with_mistake: Vec<String> = Vec::new();
    for id in cases {
        let Some(f) = all.iter().find(|f| f.id == *id) else {
            wrong.push(format!("the version of finding {id} is not there any more"));
            continue;
        };
        let short = &f.commit[..12.min(f.commit.len())];
        match on(&f.commit) {
            Err(e) => wrong.push(format!("on {short}, which has the mistake (finding {id}): {e:#}")),
            Ok((true, said)) => wrong.push(format!("it passes on {short}, which has the mistake (finding {id} at {}). It said:\n{}", f.place, tail(&said))),
            Ok((false, said)) => {
                let files = files_in(&f.place);
                if !files.is_empty() && !files.iter().any(|n| said.contains(n.as_str())) {
                    wrong.push(format!("on {short} it fails, but names none of the files where the mistake is ({}), so it may fail for another reason. It said:\n{}", files.join(", "), tail(&said)));
                } else {
                    shown.push(format!("fails on {short} (finding {id} of {})", f.item));
                }
            }
        }
        if !mended.contains(&f.item) {
            mended.push(f.item.clone());
        }
        with_mistake.push(f.commit.clone());
    }
    // The same results once they were mended and merged, and the product as it is now.
    for i in mended {
        let branch = format!("hobsmith/{i}");
        let Ok(commit) = git(&cfg.root, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]) else { continue };
        if git(&cfg.root, &["merge-base", "--is-ancestor", &commit, "HEAD"]).is_err() {
            continue;
        }
        // A finding that did not block may be merged as it stands: then this version has the mistake too.
        if with_mistake.iter().any(|c| same_files(&cfg.root, c, &commit)) {
            shown.push(format!("{i} was merged with the mistake, so its merged result proves nothing"));
            continue;
        }
        match on(&commit) {
            Ok((true, _)) => shown.push(format!("passes on the merged result of {i}")),
            Ok((false, said)) => wrong.push(format!("it fails on {}, the merged result of {i}, where the mistake was mended. It said:\n{}", &commit[..12.min(commit.len())], tail(&said))),
            Err(e) => wrong.push(format!("on the merged result of {i}: {e:#}")),
        }
    }
    match run(cfg, &w.dir, script, &log) {
        Ok((true, _)) => shown.push("passes on the product as it is".into()),
        Ok((false, said)) => wrong.push(format!("it fails on the product as it is. Is each of these real? Then say so in your notes and finish as blocked; if not, the script is wrong. It said:\n{}", tail(&said))),
        Err(e) => wrong.push(format!("on the product as it is: {e:#}")),
    }
    Ok(if wrong.is_empty() { Ok(format!("`{script}` {}", shown.join(", "))) } else { Err(wrong) })
}

/// Whether two commits hold the same files.
fn same_files(root: &Path, a: &str, b: &str) -> bool {
    let tree = |c: &str| git(root, &["rev-parse", "--verify", "--quiet", &format!("{c}^{{tree}}")]).ok();
    tree(a).is_some_and(|t| tree(b) == Some(t))
}

/// The fields of the mark of an item that asks for a script.
pub fn mark(p: &Proposal, kind: &str) -> Value {
    json!({"type": "Hobsmith::WorkItem", "kind": kind, "writes": [format!("{FOLDER}/{}.*", p.slug)], "cases": p.cases})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_names_its_files() {
        assert_eq!(files_in("model/Tests/_index.md:10 (L1 row) and model/Tests/TP-EX-021.md (testCases list)"), ["_index.md", "TP-EX-021.md"]);
        assert_eq!(files_in("src/a.c:3-9; `b.rs`, version 1.2 of it"), ["a.c", "b.rs"]);
        assert!(files_in("the whole module").is_empty());
    }

    #[test]
    fn a_result_merged_as_it_stands_has_the_files_of_the_case() {
        let dir = std::env::temp_dir().join(format!("hobsmith-same-files-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let g = |a: &[&str]| git(&dir, &[&["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"], a].concat()).unwrap();
        let commit = |text: &str, how: &str| {
            std::fs::write(dir.join("a"), text).unwrap();
            g(&["add", "a"]);
            g(&["commit", "-q", how, "-m", "x"]);
            g(&["rev-parse", "HEAD"])
        };
        g(&["init", "-q"]);
        let case = commit("mistake", "--allow-empty");
        let as_it_stands = commit("mistake", "--allow-empty");
        let mended = commit("mended", "--allow-empty");
        assert_ne!(case, as_it_stands);
        assert!(same_files(&dir, &case, &as_it_stands));
        assert!(!same_files(&dir, &case, &mended));
        assert!(!same_files(&dir, "nothing", "nothing"), "an unknown commit is like no other");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_items_cases_are_read_from_its_mark() {
        let front = |c: Value| json!({"metadata": [{"type": "X", "cases": ["9.9"]}, {"type": "Hobsmith::WorkItem", "cases": c}]});
        assert_eq!(cases_of(&front(json!(["4.1", 5.2]))), ["4.1", "5.2"]);
        assert_eq!((cases_of(&front(json!("4.1"))), cases_of(&json!({}))), (vec!["4.1".to_string()], vec![]));
    }
}
