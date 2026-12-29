//! Whether a result has everything the item asks for (ADR-SMT-047), before anyone judges it: each file and each
//! element that the item `makes`, and what the kind wants of every new element. What is left out needs a reason.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;
use serde_json::Value;

use crate::config::Config;
use crate::workspace::{Workspace, git};

/// The queries a kind may have in `complete`: those the model alone answers.
pub const QUERIES: &[&str] = &["requirement-without-testcase", "requirement-without-element"];

/// What the item's `Hobsmith::WorkItem` says it makes.
pub fn makes(front: &Value) -> Vec<String> {
    let mark = front["metadata"].as_array().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem");
    match mark.map(|m| &m["makes"]) {
        Some(Value::String(s)) => vec![s.clone()],
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => vec![],
    }
}

/// A path or a pattern, and not the id of an element.
pub fn is_path(m: &str) -> bool {
    m.contains(['/', '.', '*'])
}

/// What the author says it left out, with the reason.
pub fn left_out(result: Option<&Value>) -> Vec<(String, String)> {
    let word = |v: &Value, k: &str| v[k].as_str().unwrap_or_default().trim().to_string();
    result.and_then(|r| r["left_out"].as_array()).into_iter().flatten().map(|v| (word(v, "what"), word(v, "why"))).filter(|(a, b)| !a.is_empty() && !b.is_empty()).collect()
}

/// What is not there. Each begins with the word that the author's `left_out` names it by.
pub fn missing(cfg: &Config, w: &Workspace, makes: &[String], queries: &[String]) -> Result<Vec<(String, String)>> {
    let changed = w.changed_paths()?;
    let mut out = Vec::new();
    for m in makes {
        if is_path(m) {
            let glob = crate::drive::globset_of(std::slice::from_ref(m))?;
            // A path without a wildcard may also be a folder.
            let hit = |p: &str| glob.is_match(p) || p.strip_prefix(m.trim_end_matches('/')).is_some_and(|r| r.starts_with('/'));
            if changed.iter().any(|p| hit(p) && w.dir.join(p).exists()) {
                continue;
            }
            let there = git(&w.dir, &["-c", "core.quotepath=off", "ls-files"])?.lines().any(hit);
            out.push((m.clone(), if there { "it is as it was before".into() } else { "there is no such file".to_string() }));
        } else if !changed.iter().any(|p| std::fs::read_to_string(w.dir.join(p)).is_ok_and(|t| crate::gaps::names(&t, m))) {
            out.push((m.clone(), "no file of the result names it".into()));
        }
    }
    if !queries.is_empty() {
        let new: BTreeSet<String> = new_elements(cfg, w, &changed);
        let all = crate::gaps::every(&w.dir.join(&cfg.project.product.model));
        for q in queries {
            for id in crate::gaps::lacking(q, &all).into_iter().filter(|id| new.contains(id)) {
                out.push((id, match q.as_str() {
                    "requirement-without-testcase" => "no test case verifies this new requirement",
                    _ => "no element of the architecture satisfies this new requirement",
                }.into()));
            }
        }
    }
    Ok(out)
}

/// The ids of the elements that the result adds.
fn new_elements(cfg: &Config, w: &Workspace, changed: &[String]) -> BTreeSet<String> {
    let model = format!("{}/", cfg.project.product.model);
    let before = |p: &str| git(&w.dir, &["cat-file", "-e", &format!("{}:{p}", w.base)]).is_ok();
    changed
        .iter()
        .filter(|p| p.starts_with(&model) && !before(p))
        .filter_map(|p| Path::new(p).file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect()
}

/// What an author is told of it, beside the item's text.
pub fn brief(makes: &[String]) -> String {
    if makes.is_empty() {
        return String::new();
    }
    format!(
        "\nThis item makes the following. Hobsmith looks for each in your result, and sends it back when one is not there (a path: a file that you\n\
         added or changed; an id: a file of yours that names it):\n{}\n\
         If one is rightly left out, say so in your result file: \"left_out\": [{{\"what\": \"<as written above>\", \"why\": \"...\"}}].\n",
        makes.iter().map(|m| format!("- {m}")).collect::<Vec<_>>().join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn what_an_item_makes_is_looked_for_in_the_result() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("p");
        crate::init::init(&root, "Complete demo", "CD").unwrap();
        let cfg = Config::load(&root).unwrap();
        let g = |a: &[&str]| git(&root, &[&["-c", "user.name=t", "-c", "user.email=t@t"], a].concat()).unwrap();
        std::fs::write(root.join("old.md"), "old").unwrap();
        git(&root, &["init", "-q", "-b", "main"]).unwrap();
        g(&["add", "."]);
        g(&["commit", "-qm", "base"]);
        let base = git(&root, &["rev-parse", "HEAD"]).unwrap();
        let w = Workspace::create(&root, &base, &t.path().join("w")).unwrap();
        std::fs::create_dir_all(w.dir.join("src/m")).unwrap();
        std::fs::write(w.dir.join("src/m/a_test.c"), "/* TC-CD-0010 */").unwrap();
        std::fs::write(w.dir.join("model/Requirements/REQ-CD-009.md"), "---\ntype: Requirement\nid: REQ-CD-009\nname: x\n---\n\nx\n").unwrap();
        let asks: Vec<String> = ["src/m/*_test.c", "src/m", "old.md", "src/b.c", "TC-CD-001", "TC-CD-0010"].map(String::from).to_vec();
        let m = missing(&cfg, &w, &asks, &["requirement-without-testcase".into(), "requirement-without-element".into()]).unwrap();
        let of: Vec<&str> = m.iter().map(|(a, _)| a.as_str()).collect();
        assert_eq!(of, ["old.md", "src/b.c", "TC-CD-001", "REQ-CD-009", "REQ-CD-009"]);
        // A part of the architecture has a name and no id.
        std::fs::write(w.dir.join("model/Part.md"), "---\ntype: PartDef\nname: Part\nsatisfies: [REQ-CD-009]\n---\n\nx\n").unwrap();
        assert!(missing(&cfg, &w, &[], &["requirement-without-element".into()]).unwrap().is_empty());
        assert!(m[0].1.contains("as it was") && m[1].1.contains("no such file"));
        assert_eq!(makes(&json!({"metadata": [{"type": "Hobsmith::WorkItem", "kind": "code", "makes": ["a.c"]}]})), ["a.c"]);
        assert_eq!(left_out(Some(&json!({"left_out": [{"what": "a.c", "why": "not needed"}, {"what": "b.c"}]}))), [("a.c".to_string(), "not needed".to_string())]);
    }
}
