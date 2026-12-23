//! Whether what the model says of a source holds (ADR-SMT-046): each element that a result adds or changes is
//! laid beside the exact text of the items it cites, a few at a time and in a fresh session that sees nothing
//! else. The judge goes through the source, condition by condition, and not through the element. What it
//! finds has to quote the source; a finding whose words are not there is left out.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::{Config, Review, Source};
use crate::drive::{ReviewSubject, run_review};
use crate::journal::Journal;
use crate::local::Local;
use crate::workspace::git;

/// The role of the judge, and the step of its attempts, which use nothing of an item's budget.
pub const ROLE: &str = "sources";
/// The items of a source laid before the judge at once, unless the source says otherwise.
pub const BATCH: u32 = 12;
/// The most sessions for one result.
const SESSIONS: usize = 40;

/// One item of a source, as the source's command prints it. Without a text, the source has no such item.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Clause {
    pub id: String,
    #[serde(default)]
    pub text: Option<String>,
}

/// Something the source says and the element does not, or says otherwise.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gap {
    pub element: String,
    pub clause: String,
    #[serde(default)]
    pub quote: String,
    pub what: String,
}

/// An element that was compared, with the text it had.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Checked {
    pub element: String,
    pub text: String,
    pub gaps: Vec<Gap>,
}

pub struct Outcome {
    pub checked: Vec<Checked>,
    pub clauses: usize,
    /// Findings left out because the source does not have the words they quote.
    pub unfounded: usize,
    /// What could not be compared.
    pub note: String,
}

impl Outcome {
    pub fn gaps(&self) -> Vec<Gap> {
        self.checked.iter().flat_map(|c| c.gaps.clone()).collect()
    }
}

/// The name of the variable that tells a source's command where a reference of project.toml is.
fn variable(reference: &str) -> String {
    format!("HOBSMITH_REF_{}", reference.to_uppercase().replace(|c: char| !c.is_ascii_alphanumeric(), "_"))
}

/// What an element cites, from the source's command, which reads the element on its input.
fn cited(cfg: &Config, local: &Local, s: &Source, text: &str) -> Result<Vec<Clause>> {
    use std::io::Write;
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(&s.run).current_dir(&cfg.root).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    for name in cfg.project.references.keys() {
        if let Some(d) = local.reference(&cfg.project.product.name, name) {
            cmd.env(variable(name), d);
        }
    }
    let mut child = cmd.spawn().with_context(|| format!("running `{}`", s.run))?;
    let mut to = child.stdin.take().expect("piped");
    let words = text.to_string();
    // Beside the reading, so that neither waits for the other. A command that does not read all is no error.
    let feed = std::thread::spawn(move || { let _ = to.write_all(words.as_bytes()); });
    let out = child.wait_with_output()?;
    let _ = feed.join();
    if !out.status.success() {
        bail!("`{}` failed: {}", s.run, String::from_utf8_lossy(&out.stderr).trim());
    }
    serde_json::from_slice(&out.stdout).with_context(|| format!("`{}` did not print a JSON list of {{\"id\", \"text\"}}", s.run))
}

/// Letters and digits only: a source taken from a PDF breaks words and lines anywhere.
fn bare(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Whether the source has the words that a finding quotes; `...` may stand for words left out.
fn quoted(quote: &str, text: &str) -> bool {
    let (text, mut from) = (bare(text), 0);
    let parts: Vec<String> = quote.replace('…', "...").split("...").map(bare).filter(|p| !p.is_empty()).collect();
    !parts.is_empty()
        && parts.iter().all(|p| match text[from..].find(p.as_str()) {
            Some(i) => {
                from += i + p.len();
                true
            }
            None => false,
        })
}

/// The gaps in a judge's findings that hold up, and how many do not.
fn founded(element: &str, clauses: &[Clause], findings: &[Value]) -> (Vec<Gap>, usize) {
    let word = |f: &Value, k: &str| f[k].as_str().unwrap_or_default().trim().to_string();
    let mut out: Vec<Gap> = Vec::new();
    let mut without = 0;
    for f in findings {
        let mut g = Gap { element: element.into(), clause: word(f, "clause"), quote: word(f, "quote"), what: word(f, "what") };
        // A judge may name several items at once: the finding is about the one that has the words.
        let named: Vec<&str> = g.clause.split(|c: char| c.is_whitespace() || ",;[]".contains(c)).filter(|w| !w.is_empty()).collect();
        let of = clauses.iter().find(|c| named.contains(&c.id.as_str()) && c.text.as_deref().is_some_and(|t| quoted(&g.quote, t))).map(|c| c.id.clone());
        g.clause = of.clone().unwrap_or_default();
        if g.what.is_empty() || of.is_none() {
            without += 1;
        } else if !out.contains(&g) {
            out.push(g);
        }
    }
    (out, without)
}

/// Who judges: the profile and the template of the node.
pub struct Judge<'a> {
    pub profile: &'a str,
    pub template: &'a str,
}

/// The elements of the model that `commit` adds to `base` or changes, with their text and type.
fn changed(cfg: &Config, repo: &Path, base: &str, commit: &str) -> Result<Vec<(String, String)>> {
    let model = &cfg.project.product.model;
    let names = git(repo, &["-c", "core.quotepath=off", "diff", "--name-only", "--no-renames", "--diff-filter=d", base, commit, "--", model])?;
    names.lines().filter(|p| p.ends_with(".md")).map(|p| Ok((p.to_string(), git(repo, &["show", &format!("{commit}:{p}")])?))).collect()
}

fn front(text: &str) -> Value {
    text.strip_prefix("---\n").and_then(|t| t.split_once("\n---")).and_then(|(f, _)| serde_yaml_ng::from_str(f).ok()).unwrap_or(Value::Null)
}

/// Compare what `commit` adds to `base` or changes. An element that was compared `before` and has the same
/// text keeps what was found.
#[allow(clippy::too_many_arguments)]
pub fn check(cfg: &Config, local: &Local, journal: &Journal, item: &str, repo: &Path, base: &str, commit: &str, judge: &Judge, before: &[Checked], say: &mut dyn FnMut(&str)) -> Result<Outcome> {
    let texts = changed(cfg, repo, base, commit)?.into_iter().map(|(_, t)| t).collect();
    look(cfg, local, journal, item, repo, commit, judge, before, texts, say)
}

/// Compare the elements with these ids as `commit` has them.
pub fn some(cfg: &Config, local: &Local, journal: &Journal, commit: &str, ids: &[String], judge: &Judge, say: &mut dyn FnMut(&str)) -> Result<Outcome> {
    let model = &cfg.project.product.model;
    let files = git(&cfg.root, &["-c", "core.quotepath=off", "ls-tree", "-r", "--name-only", commit, "--", model])?;
    let mut texts = Vec::new();
    for id in ids {
        let path = files.lines().find(|p| Path::new(p).file_stem().is_some_and(|s| s == id.as_str())).with_context(|| format!("{commit} has no file for {id}"))?;
        texts.push(git(&cfg.root, &["show", &format!("{commit}:{path}")])?);
    }
    look(cfg, local, journal, "task-sources", &cfg.root, commit, judge, &[], texts, say)
}

#[allow(clippy::too_many_arguments)]
fn look(cfg: &Config, local: &Local, journal: &Journal, item: &str, repo: &Path, commit: &str, judge: &Judge, before: &[Checked], texts: Vec<String>, say: &mut dyn FnMut(&str)) -> Result<Outcome> {
    let mut out = Outcome { checked: vec![], clauses: 0, unfounded: 0, note: String::new() };
    let (mut sessions, mut notes) = (0, Vec::new());
    let review = Review { role: ROLE.into(), profile: judge.profile.into(), template: judge.template.into(), checks: vec![], rounds: None, verdicts: vec!["covered".into(), "gaps".into()] };
    // The judge sees the element and the source, and looks nothing up.
    let none: Vec<PathBuf> = vec![];
    // Who else names an item: what one element leaves out may stand in another.
    let model = cfg.project.product.model.clone();
    let tree = crate::workspace::Workspace::create(repo, commit, &cfg.state_dir().join("work").join(format!("{item}-sources")))?;
    let all = crate::gaps::elements(&tree.dir.join(&model));
    let _ = std::fs::remove_dir_all(&tree.dir);
    for text in texts {
        let f = front(&text);
        let (Some(id), Some(ty)) = (f["id"].as_str(), f["type"].as_str()) else { continue };
        let of: Vec<&Source> = cfg.components.source.values().filter(|s| s.types.iter().any(|t| t == ty)).collect();
        if of.is_empty() {
            continue;
        }
        if let Some(b) = before.iter().find(|b| b.element == id && b.text == text) {
            out.checked.push(b.clone());
            continue;
        }
        let mut c = Checked { element: id.into(), text: text.clone(), gaps: vec![] };
        for s in of {
            let (have, missing): (Vec<Clause>, Vec<Clause>) = cited(cfg, local, s, &text)?.into_iter().partition(|c| c.text.as_ref().is_some_and(|t| !t.trim().is_empty()));
            c.gaps.extend(missing.into_iter().map(|m| Gap { element: id.into(), what: format!("the source has no item {}", m.id), clause: m.id, quote: String::new() }));
            out.clauses += have.len();
            for part in have.chunks(s.batch.unwrap_or(BATCH).max(1) as usize) {
                if sessions == SESSIONS {
                    notes.push(format!("{id}: not all of it was compared, after {SESSIONS} sessions"));
                    break;
                }
                sessions += 1;
                say(&format!("{item}: compares {id} with {}", part.iter().map(|c| c.id.as_str()).collect::<Vec<_>>().join(", ")));
                let source = part.iter().map(|c| {
                    let others: Vec<&str> = all.iter().filter(|e| e.id != id && e.text("type") == ty && crate::gaps::names(&e.body, &c.id)).map(|e| e.id.as_str()).collect();
                    format!("### {}\n\n{}{}", c.id, if others.is_empty() { String::new() } else { format!("(Also cited by {}.)\n\n", others.join(", ")) }, c.text.as_deref().unwrap_or_default().trim())
                }).collect::<Vec<_>>().join("\n\n");
                let subject = ReviewSubject {
                    item,
                    item_name: id,
                    item_body: text.trim(),
                    repo,
                    commit,
                    base: commit,
                    author_report: String::new(),
                    gate: String::new(),
                    earlier: String::new(),
                    files: vec![],
                    facts: None,
                    outputs: BTreeMap::from([("source".to_string(), source)]),
                    added: String::new(),
                    skills: Default::default(),
                    lessons: String::new(),
                };
                let r = run_review(cfg, journal, &review, &subject, "none", &none, say)?;
                if r.verdict == "owner" || r.verdict == "defer" {
                    notes.push(format!("{id}: no usable answer on {}", part.iter().map(|c| c.id.as_str()).collect::<Vec<_>>().join(", ")));
                    continue;
                }
                let (gaps, without) = founded(id, part, &r.findings);
                out.unfounded += without;
                c.gaps.extend(gaps);
            }
        }
        out.checked.push(c);
    }
    out.note = notes.join("; ");
    Ok(out)
}

/// The gaps as an agent or a person reads them.
pub fn list(gaps: &[Gap]) -> String {
    gaps.iter().map(|g| format!("- {}, [{}]: {}{}", g.element, g.clause, g.what, if g.quote.is_empty() { String::new() } else { format!("\n      the source: \"{}\"", g.quote) })).collect::<Vec<_>>().join("\n")
}

/// One line on an outcome.
pub fn line(o: &Outcome) -> String {
    let mut s = format!("{} element(s) compared with {} item(s) of their sources, {} gap(s)", o.checked.len(), o.clauses, o.gaps().len());
    if o.unfounded > 0 {
        s.push_str(&format!("; {} finding(s) left out, whose words the source does not have", o.unfounded));
    }
    if !o.note.is_empty() {
        s.push_str(&format!(" ({})", o.note));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_finding_counts_only_with_words_of_the_source() {
        let c = [Clause { id: "S_1".into(), text: Some("If a re-\nquest is present and the stored request is IDLE, call it.".into()) }];
        assert!(quoted("the stored request is IDLE", c[0].text.as_ref().unwrap()));
        assert!(quoted("If a request ... stored request", c[0].text.as_ref().unwrap()));
        assert!(!quoted("stored request ... If a request", c[0].text.as_ref().unwrap()) && !quoted(" … ", c[0].text.as_ref().unwrap()));
        let f = |clause: &str, quote: &str| json!({"clause": clause, "quote": quote, "what": "the second condition is missing"});
        let (g, without) = founded("R", &c, &[f("[S_1]", "a request is present"), f("S_1", "a request is present"), f("S_1", "it shall be fast"), f("S_2", "call it"), f("S_1", "")]);
        assert_eq!((g.len(), without), (1, 3));
        let (g, without) = founded("R", &c, &[f("[S_0], [S_1]", "a request is present"), f("S_10", "a request is present")]);
        assert_eq!((g.len(), g[0].clause.as_str(), without), (1, "S_1", 1));
        assert_eq!(variable("standard"), "HOBSMITH_REF_STANDARD");
    }
}
