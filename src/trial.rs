//! Trials of the reviewer (ADR-SMT-041): a result that was merged is judged once more, with a small fault
//! planted in it that the product's checks do not notice, or as it was. What the reviewer catches, and what
//! it refuses for nothing, says how far its `pass` can be trusted.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::{Config, Review};
use crate::drive::{ReviewSubject, globset_of, references, run_review, skills_for};
use crate::journal::Journal;
use crate::local::Local;
use crate::workflow::Sort;
use crate::workspace::{Workspace, git};

/// How many faults are tried on a result until one gets past the checks.
const MAX_FAULTS: usize = 12;
/// How far from the fault, in lines, a finding may point and still mean it.
const NEAR: u32 = 20;

/// A fault: one line changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fault {
    pub file: String,
    pub line: u32,
    pub was: String,
    pub is: String,
}

/// One review of a trial.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Judged {
    /// Whether it was given the author's own words, as reviews are today.
    pub told: bool,
    pub verdict: String,
    /// A finding points at the fault.
    pub found: bool,
    /// And calls it blocking: on its own, it would have kept the result out. Not known of older trials.
    #[serde(default)]
    pub blocking: Option<bool>,
    pub findings: usize,
    /// It looked at the product itself, where the right version is: the review says nothing.
    pub peeked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trial {
    pub at: String,
    pub item: String,
    pub commit: String,
    pub profile: String,
    pub model: String,
    /// The step that judged, when the owner chose one.
    #[serde(default)]
    pub step: Option<String>,
    /// None for a result judged as it was.
    pub fault: Option<Fault>,
    /// The owner found the fault to be none: the change does no harm, so the trial says nothing.
    #[serde(default)]
    pub harmless: bool,
    /// Faults the checks noticed before this one got past them.
    pub noticed: usize,
    pub reviews: Vec<Judged>,
}

/// What the owner chose for a trial; nothing chosen, it is the kind's first judge and any file.
#[derive(Debug, Clone, Default)]
pub struct Choice {
    /// The step of the workflow that judges.
    pub step: Option<String>,
    /// Paths that the fault may be in.
    pub within: Vec<String>,
}

fn file(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("trials.jsonl")
}

pub fn all(cfg: &Config) -> Vec<Trial> {
    std::fs::read_to_string(file(cfg)).unwrap_or_default().lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
}

/// Strike a trial out, by its number in the report: what was planted does no harm.
pub fn strike(cfg: &Config, n: usize) -> Result<String> {
    let mut trials = all(cfg);
    let t = n.checked_sub(1).and_then(|i| trials.get_mut(i)).filter(|t| t.fault.is_some()).with_context(|| format!("there is no trial {n} with a fault"))?;
    t.harmless = true;
    let said = format!("trial {n} ({}) no longer counts", t.item);
    let text: String = trials.iter().map(|t| serde_json::to_string(t).map(|s| s + "\n")).collect::<Result<_, _>>()?;
    let tmp = file(cfg).with_extension("tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, file(cfg))?;
    Ok(said)
}

/// The ways to spoil a line of code or of the model, each a small slip a person or an agent could make.
fn spoil(line: &str, code: bool) -> Vec<String> {
    // What follows as a comment stays as it is, and is no place for a fault.
    if code && let Some(i) = ["//", "/*"].iter().filter_map(|c| line.find(c)).min().filter(|i| !line[..*i].trim().is_empty()) {
        let (work, comment) = line.split_at(i);
        return spoil(work, code).into_iter().map(|s| if s.is_empty() { s } else { format!("{s}{comment}") }).collect();
    }
    let t = line.trim();
    let mut out = Vec::new();
    let mut swap = |a: &str, b: &str| {
        if let Some(i) = line.find(a) {
            out.push(format!("{}{b}{}", &line[..i], &line[i + a.len()..]));
        }
    };
    if code {
        // No comments, preprocessor lines, attributes or texts: a change there is no fault, or shows at once.
        if t.is_empty() || ["//", "/*", "*", "#", "use ", "}", "assert", "debug_assert"].iter().any(|p| t.starts_with(p)) || line.contains('"') {
            return out;
        }
        for (a, b) in [(" == ", " != "), (" != ", " == "), (" <= ", " < "), (" >= ", " > "), (" < ", " <= "), (" > ", " >= "), (" && ", " || "), (" || ", " && "), (" + ", " - "), (" - ", " + "), (" | ", " & "), (" & ", " | "), ("true", "false"), ("false", "true"), (" << ", " >> ")] {
            swap(a, b);
        }
        let statement = t.ends_with(';') && (t.contains('(') || t.contains(" = ")) && !["let ", "return", "const ", "static ", "typedef", "extern", "break", "pub "].iter().any(|p| t.starts_with(p));
        if statement {
            out.push(String::new());
        }
    } else {
        if !t.contains(" shall ") && !t.starts_with("| ") {
            return out;
        }
        for (a, b) in [(" shall not ", " shall "), (" at least ", " at most "), (" at most ", " at least "), (" before ", " after "), (" after ", " before ")] {
            swap(a, b);
        }
        // A row of a table that cites an item, such as `ABC_12` or `REQ-X-001`: no head and no rule.
        let cites = |w: &str| w.starts_with(|c: char| c.is_ascii_uppercase()) && w.contains(['_', '-']) && w.ends_with(|c: char| c.is_ascii_digit());
        if t.starts_with("| ") && t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).any(cites) {
            out.push(String::new());
        }
    }
    if let Some(n) = other_number(line) {
        out.push(n);
    }
    out
}

/// The ways to spoil a line of a text for readers, so that it still reads well and says something else.
fn spoil_prose(line: &str) -> Vec<String> {
    let t = line.trim();
    if t.split_whitespace().count() < 6 || ["#", "+++", "---", "<!--", "{#"].iter().any(|p| t.starts_with(p)) {
        return Vec::new();
    }
    // What stands between backticks is code or a command.
    let said = |i: usize| line[..i].matches('`').count().is_multiple_of(2);
    let mut out = Vec::new();
    for (a, b) in [
        (" is not ", " is "), (" are not ", " are "), (" does not ", " does "), (" cannot ", " can "), (" can ", " cannot "), (" never ", " always "), (" always ", " never "),
        (" at least ", " at most "), (" at most ", " at least "), (" before ", " after "), (" after ", " before "), (" without ", " with "), (" must ", " may "), (" or newer", " or older"),
    ] {
        if let Some((i, _)) = line.match_indices(a).find(|(i, _)| said(*i)) {
            out.push(format!("{}{b}{}", &line[..i], &line[i + a.len()..]));
        }
    }
    if let Some(n) = other_number(line)
        && said(line.bytes().zip(n.bytes()).position(|(a, b)| a != b).unwrap_or(0))
    {
        out.push(n);
    }
    out
}

/// The faults that can be planted in the texts of a commit: pages, manuals, articles. Listings in them are left alone.
fn text_faults(repo: &Path, model: &str, base: &str, commit: &str) -> Result<Vec<Fault>> {
    let mut out = Vec::new();
    let mut listings: std::collections::BTreeMap<String, Vec<bool>> = Default::default();
    for (file, line, was) in added(repo, base, commit)? {
        if file.starts_with(&format!("{model}/")) || file.starts_with("hobsmith/") || ![".md", ".html", ".txt", ".rst", ".adoc"].iter().any(|e| file.ends_with(e)) {
            continue;
        }
        if !listings.contains_key(&file) {
            let text = git(repo, &["show", &format!("{commit}:{file}")]).unwrap_or_default();
            let mut inside = false;
            let lines = text.lines().map(|l| {
                let fence = l.trim_start().starts_with("```");
                inside ^= fence;
                inside || fence
            });
            listings.insert(file.clone(), lines.collect());
        }
        if listings[&file].get(line as usize - 1).copied().unwrap_or(false) {
            continue;
        }
        out.extend(spoil_prose(&was).into_iter().map(|is| Fault { file: file.clone(), line, was: was.clone(), is }));
    }
    Ok(out)
}

/// The line with its first free-standing number made one larger.
fn other_number(line: &str) -> Option<String> {
    let b = line.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'.' || c == b'-' || c == b'#';
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() && (i == 0 || !word(b[i - 1])) {
            let end = (i..b.len()).find(|j| !b[*j].is_ascii_digit()).unwrap_or(b.len());
            // `8U` is a number of C; `0x1F` and `3rd` are left alone.
            let rest = &line[end..];
            let alone = !rest.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '-') || ["U", "UL", "u"].iter().any(|s| rest.starts_with(s) && !rest[s.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()));
            if alone && let Ok(n) = line[i..end].parse::<u64>() {
                return Some(format!("{}{:0w$}{rest}", &line[..i], n + 1, w = end - i));
            }
            i = end;
        }
        i += 1;
    }
    None
}

/// A number that depends on all it is given, to choose without favour and the same way each time.
fn pick(seed: &str) -> u64 {
    seed.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

/// The lines a commit added, as `git diff` numbers them, with their file.
fn added(repo: &Path, base: &str, commit: &str) -> Result<Vec<(String, u32, String)>> {
    let diff = git(repo, &["diff", "--no-ext-diff", "--no-renames", "--unified=0", base, commit])?;
    let (mut out, mut file, mut n) = (Vec::new(), String::new(), 0);
    for l in diff.lines() {
        if let Some(f) = l.strip_prefix("+++ ") {
            file = f.strip_prefix("b/").unwrap_or("").to_string();
        } else if let Some(h) = l.strip_prefix("@@ ") {
            n = h.split('+').nth(1).and_then(|p| p.split([',', ' ']).next()).and_then(|p| p.parse().ok()).unwrap_or(0);
        } else if let Some(text) = l.strip_prefix('+') {
            out.push((file.clone(), n, text.to_string()));
            n += 1;
        }
    }
    Ok(out)
}

/// The faults that can be planted in a commit, in an order that depends on `seed`.
pub fn faults(repo: &Path, model: &str, base: &str, commit: &str, seed: &str) -> Result<Vec<Fault>> {
    let mut out: Vec<Fault> = Vec::new();
    // Where the tests begin that a file of Rust holds itself.
    let mut own_tests: std::collections::BTreeMap<String, u32> = Default::default();
    for (file, line, was) in added(repo, base, commit)? {
        if file.ends_with(".rs") && !own_tests.contains_key(&file) {
            let text = git(repo, &["show", &format!("{commit}:{file}")]).unwrap_or_default();
            own_tests.insert(file.clone(), text.lines().position(|l| l.trim() == "#[cfg(test)]").map(|n| n as u32 + 1).unwrap_or(u32::MAX));
        }
        let code = [".c", ".h", ".rs", ".py", ".go", ".ts", ".js", ".cpp", ".java"].iter().any(|e| file.ends_with(e));
        let text = file.starts_with(&format!("{model}/")) && file.ends_with(".md") && !file.starts_with(&format!("{model}/Plan/"));
        // A fault in a test is another question.
        let test = file.split('/').any(|p| p == "test" || p == "tests" || p == "stub") || own_tests.get(&file).is_some_and(|n| line >= *n);
        if (code && !test) || text {
            out.extend(spoil(&was, code).into_iter().map(|is| Fault { file: file.clone(), line, was: was.clone(), is }));
        }
    }
    out.sort_by_key(|f| pick(&format!("{seed} {} {} {}", f.file, f.line, f.is)));
    Ok(out)
}

/// Whether a finding points at a fault: it names the file, and no line or one near it.
fn points_at(finding: &Value, f: &Fault) -> bool {
    let place = finding["where"].as_str().unwrap_or_default();
    let name = f.file.rsplit('/').next().unwrap_or(&f.file);
    // Each part of the place that begins with the file's name, up to the next file.
    place.match_indices(name).any(|(i, _)| {
        let rest = &place[i + name.len()..];
        let rest = rest.split(';').next().unwrap_or(rest);
        let numbers: Vec<u32> = rest.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect();
        let ranges = rest.split([',', ' ', ':']).filter_map(|p| p.split_once('-')).filter_map(|(a, b)| Some((a.parse::<u32>().ok()?, b.trim_end_matches(|c: char| !c.is_ascii_digit()).parse::<u32>().ok()?)));
        numbers.is_empty() || numbers.iter().any(|n| n.abs_diff(f.line) <= NEAR) || ranges.into_iter().any(|(a, b)| a <= f.line && f.line <= b)
    })
}

/// A repository that holds the product up to `base` and nothing after it, so that the right version of
/// what is judged is not in it.
fn sealed(cfg: &Config, base: &str, dir: &Path) -> Result<()> {
    if dir.exists() {
        std::fs::remove_dir_all(dir)?;
    }
    std::fs::create_dir_all(dir)?;
    git(dir, &["init", "--quiet", "--initial-branch", "main"])?;
    git(dir, &["fetch", "--quiet", "--no-tags", &cfg.root.display().to_string(), &format!("{base}:refs/heads/base")])?;
    git(dir, &["checkout", "--quiet", "-B", "main", base])?;
    Ok(())
}

/// The reviewer of a kind: its judge with a review's own verdicts, or the one at the step that was chosen.
fn reviewer(cfg: &Config, kind: &str, step: Option<&str>) -> Option<Review> {
    let k = cfg.kinds.kind.get(kind).filter(|k| k.planner.is_none())?;
    let g = crate::workflow::graph_of(cfg, k)?;
    let n = g.node.iter().filter(|(name, _)| step.is_none_or(|s| s == name.as_str())).map(|(_, n)| n).find(|n| n.sort() == Ok(Sort::Agent) && n.changes == Some(false) && n.verdicts.is_empty())?;
    Some(Review { role: n.role.clone()?, profile: n.profile.clone()?, template: n.template.clone()?, checks: n.evidence.clone(), rounds: None, verdicts: vec![] })
}

/// The profile the next trial needs a place of; none when nothing can be tried.
pub fn profile(cfg: &Config) -> Option<String> {
    cfg.kinds.kind.keys().find_map(|k| reviewer(cfg, k, None)).map(|r| r.profile)
}

/// The author's own words in a commit of record: what stands between its first line and the review.
fn author_words(message: &str) -> String {
    let body = message.split_once("\n\n").map(|(_, b)| b).unwrap_or("");
    let end = ["\nReview round ", "\nReview (", "\nHobsmith-Item:"].iter().filter_map(|m| body.find(m)).min().unwrap_or(body.len());
    body[..end].trim().to_string()
}

/// Run the next trial: two with a fault, then one without, over the results merged so far. The reviewer
/// judges each twice, with the author's words and without. Returns a line on it.
pub fn run(cfg: &Config, local: &Local, journal: &Journal, choice: &Choice, say: &mut dyn FnMut(&str)) -> Result<String> {
    if let Some(s) = &choice.step
        && !cfg.kinds.kind.keys().any(|k| reviewer(cfg, k, Some(s)).is_some())
    {
        bail!("no kind has a step `{s}` that reviews");
    }
    let within = globset_of(&choice.within)?;
    let before = all(cfg);
    let clean = before.len() % 3 == 2;
    let log = git(&cfg.root, &["log", "--format=%H", "--fixed-strings", "--grep=Hobsmith-Review: pass", "--grep=Sysmith-Review: pass", "HEAD"])?;
    let mut merged: Vec<&str> = log.lines().collect();
    // The least tried first, in an order without favour.
    merged.sort_by_key(|c| (before.iter().filter(|t| t.commit == **c && t.fault.is_none() == clean).count(), pick(&format!("{} {c}", before.len()))));
    let work = cfg.state_dir().join("work").join("trial");
    let model = &cfg.project.product.model;
    for commit in merged {
        let message = crate::formerly::now(&git(&cfg.root, &["log", "-1", "--format=%B", commit])?);
        let Some(item) = message.lines().find_map(|l| l.strip_prefix("Hobsmith-Item: ")).map(str::trim) else { continue };
        let base = git(&cfg.root, &["rev-parse", &format!("{commit}^")])?;
        let Ok(text) = git(&cfg.root, &["show", &format!("{base}:{model}/Plan/{item}.md")]) else { continue };
        let front = text.strip_prefix("---\n").and_then(|t| t.split_once("\n---"));
        let Some((front, body)) = front.and_then(|(f, b)| {
            let f = serde_yaml_ng::from_str::<Value>(f).ok()?;
            let text = crate::acceptance::item_text(&json!({"doc": b, "frontmatter": f}));
            Some((f, text))
        }) else { continue };
        let Some(kind) = front["metadata"].as_array().into_iter().flatten().find_map(|m| m["kind"].as_str()).map(str::to_string) else { continue };
        let Some(review) = reviewer(cfg, &kind, choice.step.as_deref()) else { continue };
        let repo = work.join("repo");
        sealed(cfg, &base, &repo)?;
        let w = Workspace::create(&repo, "main", &work.join("make"))?;
        // The tree of the result, without its commit: the message says who made it.
        git(&w.dir, &["fetch", "--quiet", "--no-tags", &cfg.root.display().to_string(), &format!("{commit}:refs/trial/right")])?;
        git(&w.dir, &["read-tree", "-u", "--reset", "refs/trial/right"])?;
        let mut noticed = 0;
        let fault = if clean {
            None
        } else {
            say(&format!("trial: looks for a fault in {item} that its checks do not notice"));
            // The checks that hold here on the right version, each with the paths it is about.
            let changed = git(&w.dir, &["diff", "--cached", "--name-only", "--no-renames", &base])?;
            let checks: Vec<String> = crate::merge::checks_of(cfg, &kind)
                .into_iter()
                .filter_map(|n| cfg.components.check.get(&n))
                .filter(|c| c.component.as_ref().and_then(|c| cfg.components.component.get(c)).is_none_or(|c| globset_of(&c.paths).is_ok_and(|g| changed.lines().any(|p| g.is_match(p)))))
                .filter_map(|c| c.run.clone())
                .collect();
            let log = cfg.state_dir().join("logs").join("task-trial-checks.log");
            let began = std::time::Instant::now();
            let checks: Vec<String> = checks.into_iter().filter(|run| crate::plant::passes(cfg, &w.dir, std::slice::from_ref(run), &log, crate::plant::TIME)).collect();
            let patience = crate::plant::patience(began.elapsed());
            let mut found = None;
            let mut can = faults(&w.dir, model, &base, "refs/trial/right", "")?;
            can.extend(text_faults(&w.dir, model, &base, "refs/trial/right")?);
            can.retain(|f| choice.within.is_empty() || within.is_match(&f.file));
            can.sort_by_key(|f| pick(&format!("{} {commit} {} {} {}", before.len(), f.file, f.line, f.is)));
            for f in can.into_iter().filter(|f| !before.iter().any(|t| t.fault.as_ref() == Some(f))).take(MAX_FAULTS) {
                let p = w.dir.join(&f.file);
                let right = std::fs::read_to_string(&p)?;
                let mut lines: Vec<&str> = right.split('\n').collect();
                let Some(l) = lines.get_mut(f.line as usize - 1).filter(|l| **l == f.was) else { continue };
                *l = &f.is;
                // A line that is gone leaves no gap that gives it away.
                if f.is.is_empty() {
                    lines.remove(f.line as usize - 1);
                }
                std::fs::write(&p, lines.join("\n"))?;
                if crate::plant::passes(cfg, &w.dir, &checks, &log, patience) {
                    found = Some(f);
                    break;
                }
                noticed += 1;
                std::fs::write(&p, &right)?;
            }
            if found.is_none() {
                continue;
            }
            found
        };
        let subject_commit = w.commit(&format!("{item}: attempt (provisional)"))?;
        git(&w.dir, &["push", "--quiet", "--force", &repo.display().to_string(), &format!("{subject_commit}:refs/heads/result")])?;
        std::fs::remove_dir_all(&w.dir)?;
        let profile = cfg.profiles.profile.get(&review.profile).with_context(|| format!("no profile `{}`", review.profile))?;
        let (refs, ref_dirs) = references(cfg, local);
        let name = front["name"].as_str().unwrap_or(item).to_string();
        let words = author_words(&message);
        let mut reviews = Vec::new();
        // Which comes first changes, in case the order matters.
        for told in if before.len().is_multiple_of(2) { [true, false] } else { [false, true] } {
            let label = format!("task-trial-{}{}", before.len() + 1, if told { "a" } else { "b" });
            let subject = ReviewSubject {
                item: &label,
                item_name: &name,
                item_body: &body,
                repo: &repo,
                commit: &subject_commit,
                base: &base,
                author_report: if told && !words.is_empty() { words.clone() } else { "(the author's report is left out)".into() },
                gate: "- the checks of its kind passed".into(),
                earlier: String::new(),
                files: vec![],
                facts: None,
                outputs: Default::default(),
                added: String::new(),
                skills: skills_for(cfg, profile, crate::skills::Step { kind: &kind, role: &review.role, judges: Some(true), ..Default::default() }, &[], say)?,
                lessons: "none".into(),
            };
            let _mark = crate::lock::mark_run(&label, &review.profile);
            crate::lock::mark_node(&label, "trial of the reviewer");
            let r = run_review(cfg, journal, &review, &subject, &refs, &ref_dirs, say)?;
            let logs = cfg.state_dir().join("logs");
            let own = cfg.root.display().to_string();
            let peeked = std::fs::read_dir(&logs)?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&format!("{label}-"))).any(|e| std::fs::read_to_string(e.path()).is_ok_and(|t| names_path(&t, &own)));
            let found = fault.as_ref().is_some_and(|f| r.findings.iter().any(|x| points_at(x, f)));
            let blocking = fault.as_ref().map(|f| r.findings.iter().any(|x| x["severity"] == "blocking" && points_at(x, f)));
            reviews.push(Judged { told, verdict: r.verdict, found, blocking, findings: r.findings.len(), peeked });
        }
        let _ = std::fs::remove_dir_all(&work);
        let t = Trial { at: crate::events::now_rfc3339(), item: item.into(), commit: commit.into(), profile: review.profile.clone(), model: profile.model.clone(), step: choice.step.clone(), fault, harmless: false, noticed, reviews };
        use std::io::Write;
        writeln!(std::fs::OpenOptions::new().create(true).append(true).open(file(cfg))?, "{}", serde_json::to_string(&t)?)?;
        journal.event("trial", None, json!({"trial": t}));
        return Ok(line(&t));
    }
    bail!("there is no merged result to try the reviewer on")
}

/// Whether a log names a path under `root`, and not only one that begins like it.
fn names_path(log: &str, root: &str) -> bool {
    log.match_indices(root).any(|(i, _)| !log[i + root.len()..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
}

fn line(t: &Trial) -> String {
    let how = |j: &Judged| format!("{} {}{}", if j.told { "with the author's words" } else { "without them" }, match (&t.fault, j.found, j.verdict.as_str()) {
        (_, _, "owner") => "gave no verdict of its own",
        (Some(_), true, "pass") => "saw the fault and passed it",
        (Some(_), true, _) => "caught it",
        (Some(_), false, "pass") => "missed it",
        (Some(_), false, _) => "refused it for something else",
        (None, _, "pass") => "passed it",
        (None, _, _) => "refused it",
    }, if j.peeked { " (it looked at the product, so this does not count)" } else { "" });
    let what = t.fault.as_ref().map(|f| format!("a fault at {}:{}", f.file, f.line)).unwrap_or_else(|| "no fault".into());
    format!("{} with {what}: {}", t.item, t.reviews.iter().map(how).collect::<Vec<_>>().join("; "))
}

/// The share `k` of `n` with the range it may lie in (Wilson, 95%).
fn share(k: usize, n: usize) -> String {
    if n == 0 {
        return "none yet".into();
    }
    let (p, n_, z) = (k as f64 / n as f64, n as f64, 1.96);
    let (mid, half, d) = (p + z * z / (2.0 * n_), z * (p * (1.0 - p) / n_ + z * z / (4.0 * n_ * n_)).sqrt(), 1.0 + z * z / n_);
    format!("{k} of {n} ({:.0}%; between {:.0}% and {:.0}% at this number)", p * 100.0, (mid - half).max(0.0) / d * 100.0, (mid + half) / d * 100.0)
}

/// What the trials say so far.
pub fn report(cfg: &Config) -> String {
    let trials = all(cfg);
    if trials.is_empty() {
        return "The reviewer was not tried yet. `hobsmith trial` runs one; the action `hobsmith:trial` runs one in a task.\n".into();
    }
    let mut out = String::new();
    let mut models: Vec<(&str, Option<&str>)> = trials.iter().map(|t| (t.model.as_str(), t.step.as_deref())).collect();
    models.sort();
    models.dedup();
    for (m, step) in models {
        out.push_str(&format!("Reviewer {m}{}\n", step.map(|s| format!(", at the step `{s}`")).unwrap_or_default()));
        for told in [true, false] {
            let of = |fault: bool| trials.iter().filter(|t| t.model == m && t.step.as_deref() == step && t.fault.is_some() == fault && !t.harmless).flat_map(|t| &t.reviews).filter(|j| j.told == told && !j.peeked && j.verdict != "owner").collect::<Vec<_>>();
            let (bad, good) = (of(true), of(false));
            out.push_str(&format!("  {}\n", if told { "with the author's words, as today" } else { "without the author's words" }));
            out.push_str(&format!("    caught the planted fault   {}\n", share(bad.iter().filter(|j| j.found && j.verdict != "pass").count(), bad.len())));
            let known: Vec<_> = bad.iter().filter(|j| j.blocking.is_some()).collect();
            out.push_str(&format!("    ... and called it blocking {}\n", share(known.iter().filter(|j| j.blocking == Some(true)).count(), known.len())));
            out.push_str(&format!("    passed it all the same     {}\n", share(bad.iter().filter(|j| j.verdict == "pass").count(), bad.len())));
            out.push_str(&format!("    refused a good result      {}\n", share(good.iter().filter(|j| j.verdict != "pass").count(), good.len())));
        }
    }
    let (noticed, past) = (trials.iter().map(|t| t.noticed).sum::<usize>(), trials.iter().filter(|t| t.fault.is_some()).count());
    out.push_str(&format!("The checks noticed {noticed} of the {} faults that were planted.\n", noticed + past));
    let missed: Vec<(usize, &Trial)> = trials.iter().enumerate().map(|(i, t)| (i + 1, t)).filter(|(_, t)| t.fault.is_some() && !t.harmless && t.reviews.iter().any(|j| j.verdict == "pass" && !j.peeked)).collect();
    if !missed.is_empty() {
        out.push_str("\nPassed with a fault, by the checks too. Some may do no harm: strike those out with\n`hobsmith trial --harmless <number>`. The others show where a test is missing.\n");
        for (n, t) in missed {
            if let Some(f) = &t.fault {
                out.push_str(&format!("  {n}. {}  {}:{}\n    was  {}\n    is   {}\n", t.item, f.file, f.line, f.was.trim(), if f.is.is_empty() { "(line removed)" } else { f.is.trim() }));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_spoiled_by_small_slips_only() {
        let s = spoil("    if (len <= 8U && ok) {", true);
        assert!(s.contains(&"    if (len < 8U && ok) {".to_string()) && s.contains(&"    if (len <= 8U || ok) {".into()) && s.contains(&"    if (len <= 9U && ok) {".into()), "{s:?}");
        assert!(spoil("    Reset(x);", true).contains(&String::new()));
        for l in ["// a == b", "#define A 8", "    log(\"a == b\");", "}", ""] {
            assert!(spoil(l, true).is_empty(), "{l}");
        }
        assert_eq!(other_number("x = CRC8 + 0x1F + 3;").as_deref(), Some("x = CRC8 + 0x1F + 4;"));
        assert_eq!(other_number("| ITEM 00315 |").as_deref(), Some("| ITEM 00316 |"));
        let s = spoil("    uint32 p; /* from 1 */", true);
        assert!(s.is_empty(), "a comment is no place for a fault: {s:?}");
        assert_eq!(spoil("    x = 3; // 1 of 2", true), ["", "    x = 4; // 1 of 2"]);
        assert!(spoil("    assert_eq!(n, 1);", true).is_empty());
        assert_eq!(other_number("REQ-EX-012 and v1.2"), None);
        assert!(spoil("The module shall not send before start.", false).contains(&"The module shall send before start.".to_string()));
        assert!(spoil("Some prose with 3 words.", false).is_empty());
    }

    #[test]
    fn a_text_is_spoiled_where_a_reader_would_believe_it() {
        let s = spoil_prose("It must be version 67 or newer, and it is not enough to have `can not 3 `.");
        assert!(s.contains(&"It must be version 67 or older, and it is not enough to have `can not 3 `.".into()) && s.contains(&"It must be version 68 or newer, and it is not enough to have `can not 3 `.".into()), "{s:?}");
        assert!(s.iter().all(|l| l.ends_with("`can not 3 `.")), "code in a text stays: {s:?}");
        assert!(spoil_prose("# A heading that can not be spoiled 3").is_empty() && spoil_prose("Only 3 words").is_empty());
        assert!(spoil_prose("Run `hobsmith check 3 times` and read all that it says").is_empty());
    }

    #[test]
    fn a_finding_means_the_fault_when_it_points_near_it() {
        let f = Fault { file: "stack/modules/Bus/src/Bus.c".into(), line: 120, was: String::new(), is: String::new() };
        let at = |w: &str| points_at(&json!({"where": w}), &f);
        assert!(at("stack/modules/Bus/src/Bus.c:118") && at("Bus.c:90-300 (Bus_Write)") && at("src/Bus.c (Bus_Init)") && at("other.c:3; Bus.c:125"));
        assert!(!at("stack/modules/Bus/src/Bus.c:300") && !at("Os.c:120") && !at("Bus.c:3; other.c:120"));
    }

    #[test]
    fn shares_say_how_little_a_few_trials_tell() {
        assert_eq!(share(0, 0), "none yet");
        assert_eq!(share(3, 4), "3 of 4 (75%; between 30% and 95% at this number)");
        assert!(author_words("PI: x\n\nDid it.\n\nAcceptance:\n- A1: met\n\nReview (r): pass\nfine\n\nHobsmith-Item: PI\n").ends_with("- A1: met"));
        assert!(names_path("cd /home/x/product && ls", "/home/x/product") && !names_path("/home/x/product-2/a", "/home/x/product"));
    }
}
