//! Work nobody asked for (ADR-SMT-035). Gap rules turn what a query finds missing in the model into
//! work items, without judgement; they are applied when a goal is due for planning, before its
//! planner. The scout, an agent that looks for what no query sees, is a planning round of its own
//! (`drive::plan_goal`); here is only when it is due.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::{Config, Entry, Gap};
use crate::drive::{checkout, commit_model_files};
use crate::journal::Journal;
use crate::model::{ModelClient, Op};
use crate::priority::Priority;
use crate::workspace::git;

/// The queries a gap rule may name; anything else is a script.
pub const QUERIES: &[&str] = &["requirement-without-testcase", "testcase-without-code", "testcase-without-result", "decision-without-work"];

/// Begins the line of a work item that says which rule wrote it, and for what.
pub const MARKER: &str = "Written by Hobsmith's gap rule";

/// Something a query found missing: what lacks it, by id, and a few words on it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Found {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

/// What a rule finds now.
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub rule: String,
    /// Those a work item will be written for.
    pub new: Vec<Found>,
    /// Those an open work item names already.
    pub planned: Vec<Found>,
    /// Those the rule wrote an item for that is done, and which are still there: for a person.
    pub left: Vec<Found>,
    /// Items the rule wrote that are still open.
    pub open: usize,
}

/// An element of the model, from its file.
pub struct Element {
    pub id: String,
    pub front: Value,
    pub body: String,
}

impl Element {
    pub fn text(&self, key: &str) -> String {
        match &self.front[key] {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            v => v.to_string(),
        }
    }

    pub fn list(&self, key: &str) -> Vec<String> {
        match &self.front[key] {
            Value::String(s) => vec![s.clone()],
            Value::Array(a) => a.iter().filter_map(Value::as_str).map(str::to_string).collect(),
            _ => vec![],
        }
    }

    fn found(&self) -> Found {
        Found { id: self.id.clone(), name: self.text("name") }
    }

    /// Whether the front matter has every value asked for (`where`); a list means any of them.
    fn has(&self, want: &BTreeMap<String, toml::Value>) -> bool {
        want.iter().all(|(k, w)| {
            let have = self.list(k);
            let one = |w: &toml::Value| w.as_str().is_some_and(|w| have.iter().any(|h| h == w));
            w.as_array().map(|a| a.iter().any(one)).unwrap_or_else(|| one(w))
        })
    }
}

/// Every element of the model that has an id, read from its file.
pub fn elements(model: &Path) -> Vec<Element> {
    every(model).into_iter().filter(|e| !e.id.is_empty()).collect()
}

/// Every element of the model, also those that have a name only, such as the parts of an architecture: their id is empty.
pub fn every(model: &Path) -> Vec<Element> {
    let mut out = Vec::new();
    let mut stack = vec![model.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for p in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let Some(text) = p.extension().filter(|x| *x == "md").and_then(|_| std::fs::read_to_string(&p).ok()) else { continue };
            let Some((front, body)) = text.strip_prefix("---\n").and_then(|t| t.split_once("\n---")) else { continue };
            let Ok(front) = serde_yaml_ng::from_str::<Value>(front) else { continue };
            out.push(Element { id: front["id"].as_str().unwrap_or_default().to_string(), body: body.to_string(), front });
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Whether a text names an id, and not only a longer one that begins with it.
pub fn names(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(i, _)| !text[i + id.len()..].starts_with(|c: char| c.is_ascii_alphanumeric()))
}

/// Which of the ids the product's committed files name, outside the model and the factory's configuration.
fn in_code(cfg: &Config, ids: &[String]) -> Result<BTreeSet<String>> {
    let not = [format!(":(exclude){}", cfg.project.product.model), ":(exclude)hobsmith".to_string()];
    let mut seen = BTreeSet::new();
    for id in ids {
        let out = std::process::Command::new("git").arg("-C").arg(&cfg.root).args(["grep", "-q", "-w", "-F", "-e", id, "HEAD", "--", "."]).args(&not).status()?;
        if out.success() {
            seen.insert(id.clone());
        }
    }
    Ok(seen)
}

/// The requirements that no test case verifies, or that no element satisfies. One that is broken down into
/// others is covered by those.
pub fn lacking(query: &str, all: &[Element]) -> Vec<String> {
    let covered: BTreeSet<String> = all
        .iter()
        .flat_map(|e| match (query, e.text("type").as_str()) {
            ("requirement-without-testcase", "TestCase") => e.list("verifies"),
            ("requirement-without-element", t) if t != "Requirement" => e.list("satisfies"),
            _ => e.list("derivedFrom"),
        })
        .collect();
    all.iter().filter(|e| e.text("type") == "Requirement" && !covered.contains(&e.id)).map(|e| e.id.clone()).collect()
}

/// What a query finds, whether planned already or not.
fn ask(cfg: &Config, all: &[Element], rule: &Gap) -> Result<Vec<Found>> {
    let query = match &rule.query {
        Entry::Named(q) => q.as_str(),
        Entry::Script { script } => return ask_script(cfg, script),
    };
    let of = |ty: &str| all.iter().filter(|e| e.text("type") == ty && e.has(&rule.only)).collect::<Vec<_>>();
    let ids = |v: &[&Element]| v.iter().map(|e| e.id.clone()).collect::<Vec<_>>();
    Ok(match query {
        // Neither tested itself, nor broken down into requirements that are.
        "requirement-without-testcase" => {
            let open = lacking(query, all);
            of("Requirement").into_iter().filter(|r| open.contains(&r.id)).map(Element::found).collect()
        }
        "testcase-without-code" => {
            let cases = of("TestCase");
            let seen = in_code(cfg, &ids(&cases))?;
            cases.into_iter().filter(|t| !seen.contains(&t.id)).map(Element::found).collect()
        }
        // Once results are recorded: a test case that no test of the last run names.
        "testcase-without-result" if !crate::results::ran(cfg) => vec![],
        "testcase-without-result" => {
            let r = crate::results::recorded(cfg).unwrap_or_default();
            of("TestCase").into_iter().filter(|t| !matches!(r.get(&t.id).map(String::as_str), Some("pass" | "fail"))).map(Element::found).collect()
        }
        "decision-without-work" => {
            let adrs: Vec<&Element> = of("ADR").into_iter().filter(|a| a.text("status") == "accepted").filter(|a| !all.iter().any(|e| e.text("type") == "PlanningItem" && names(&e.body, &a.id))).collect();
            let seen = in_code(cfg, &ids(&adrs))?;
            adrs.into_iter().filter(|a| !seen.contains(&a.id)).map(Element::found).collect()
        }
        other => bail!("`{other}` is not a query for a gap rule ({})", QUERIES.join(", ")),
    })
}

/// A script of the product's answers with a JSON list of `{"id": "...", "name": "..."}`.
fn ask_script(cfg: &Config, script: &str) -> Result<Vec<Found>> {
    let mut cmd = std::process::Command::new("sh");
    cmd.arg("-c").arg(script).current_dir(&cfg.root);
    let (ok, out, err) = crate::workspace::within(cmd, crate::config::SCRIPT_LIMIT).with_context(|| format!("running `{script}`"))?;
    match ok {
        Some(true) => {}
        Some(false) => bail!("`{script}` failed: {}", err.trim()),
        None => bail!("`{script}` was stopped: it had not ended after {}", crate::config::duration_words(crate::config::SCRIPT_LIMIT)),
    }
    serde_json::from_str(&out).with_context(|| format!("`{script}` did not print a JSON list of {{\"id\", \"name\"}}"))
}

/// What every rule of the project finds.
pub fn report(cfg: &Config) -> Result<Vec<Report>> {
    let all = elements(&cfg.model_dir());
    let items: Vec<&Element> = all.iter().filter(|e| e.text("type") == "PlanningItem").collect();
    let mut out = Vec::new();
    for (name, rule) in &cfg.kinds.gap {
        let marker = format!("{MARKER} `{name}`");
        let open = items.iter().filter(|e| e.text("status") != "done" && crate::formerly::now(&e.body).contains(&marker)).count();
        let mut r = Report { rule: name.clone(), new: vec![], planned: vec![], left: vec![], open };
        for f in ask(cfg, &all, rule).with_context(|| format!("gap rule `{name}`"))? {
            let naming = |e: &&&Element| names(&e.body, &f.id);
            if items.iter().filter(naming).any(|e| e.text("status") != "done") {
                r.planned.push(f);
            } else if items.iter().filter(naming).any(|e| crate::formerly::now(&e.body).contains(&marker)) {
                r.left.push(f);
            } else {
                r.new.push(f);
            }
        }
        out.push(r);
    }
    Ok(out)
}

/// What the rules' queries find, as text for a scout: every named query, filtered or not by a rule.
pub fn overview(cfg: &Config) -> Result<String> {
    let all = elements(&cfg.model_dir());
    let mut lines = Vec::new();
    for q in QUERIES {
        let rule = Gap { query: Entry::Named(q.to_string()), ..Gap::default() };
        let found = ask(cfg, &all, &rule)?;
        let list: Vec<String> = found.iter().map(|f| f.id.clone()).collect();
        lines.push(format!("- {}: {}", q.replace('-', " "), if list.is_empty() { "none".into() } else { list.join(", ") }));
    }
    Ok(lines.join("\n"))
}

fn default_text(query: &Entry) -> (&'static str, &'static str) {
    match query {
        Entry::Named(q) if q == "requirement-without-testcase" => (
            "Write the missing test cases",
            "No test case verifies the requirements below, and no other requirement is derived from them. Write a test case for each, as the model's other test cases are written, and link it with `verifies`. Where a requirement cannot be tested as it stands, say in the notes what it lacks.",
        ),
        Entry::Named(q) if q == "testcase-without-code" => (
            "Write the tests of the test cases that have none",
            "No file of the product names the test cases below. Look first for a test that already does what a test case describes: then only let it name the test case, and add what is missing. Otherwise write the test. Every test names its test case's id where the report of the tests shows it: in its name, or in a label (for CTest `set_tests_properties(<test> PROPERTIES LABELS \"TC-...\")`, keeping the labels it has). A comment alone gives the test case no result.",
        ),
        Entry::Named(q) if q == "testcase-without-result" => (
            "Give the test cases their tests",
            "No test of the last run names the test cases below, so nobody can say whether they pass. Look first for a test that already does what a test case describes; compare the two step by step, and add what is missing. Otherwise write the test. Then let the test name the test case where the report shows it: in its name, or in a label (for CTest `set_tests_properties(<test> PROPERTIES LABELS \"TC-...\")`, keeping the labels it has). A test case may need several tests; a test names only a test case that it really checks.",
        ),
        Entry::Named(_) => (
            "Carry out the accepted decisions that no work names",
            "No work item and no file outside the model names the accepted decisions below. Read each, compare it with what is there, and do what it asks for that is not done yet. Say in the notes for each where it is carried out.",
        ),
        Entry::Script { .. } => ("Close the gaps a rule of the project found", "A rule of the project found the gaps below. Close each one, or say in the notes why it should stay."),
    }
}

/// What can be seen to hold when a gap is closed.
fn default_criterion(query: &Entry, id: &str) -> String {
    match query {
        Entry::Named(q) if q == "requirement-without-testcase" => format!("A test case of the model verifies {id}, or the note says what {id} lacks to be tested"),
        Entry::Named(q) if q == "testcase-without-code" => format!("A test that does what {id} describes is part of the build and names {id} in its name or a label"),
        Entry::Named(q) if q == "testcase-without-result" => format!("A test that does what {id} describes runs with the product's tests and names {id} in the report"),
        Entry::Named(_) => format!("What {id} decides is carried out, at the place given"),
        Entry::Script { .. } => format!("The gap {id} is closed, or the note says why it stays"),
    }
}

/// Write work items under `goal` for the new gaps of every rule: at most `batch` gaps in an item and
/// `items` open items for a rule at a time. They need no approval (the owner's decision on
/// PI-SMT-021). `only` names the rules to apply; none means all. Returns the ids of the items. A rule
/// that fails is reported by `say` and stops nothing.
pub fn write(cfg: &Config, journal: &Journal, client: &mut ModelClient, goal: &str, only: Option<&[String]>, say: &mut dyn FnMut(&str)) -> Result<Vec<String>> {
    if cfg.kinds.gap.is_empty() {
        return Ok(vec![]);
    }
    let _checkout = checkout(client)?;
    let reports = match report(cfg) {
        Ok(r) => r,
        Err(e) => {
            say(&format!("{goal}: the gap rules are not applied: {e:#}"));
            return Ok(vec![]);
        }
    };
    let revision = git(&cfg.root, &["rev-parse", "--short", "HEAD"])?;
    let pi = format!("PI-{}", cfg.project.product.id_prefix);
    let (mut ops, mut ids) = (Vec::new(), Vec::new());
    for r in reports.iter().filter(|r| only.is_none_or(|o| o.contains(&r.rule))) {
        let rule = &cfg.kinds.gap[&r.rule];
        if !r.left.is_empty() {
            let left: Vec<&str> = r.left.iter().map(|f| f.id.as_str()).collect();
            say(&format!("{goal}: gap rule `{}`: its item is done, and still open: {}", r.rule, left.join(", ")));
        }
        let (default_name, default_body) = default_text(&rule.query);
        for part in r.new.chunks(rule.batch.max(1) as usize).take((rule.items as usize).saturating_sub(r.open)) {
            let highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix).get(&pi).copied().unwrap_or(0);
            let id = format!("{pi}-{:03}", journal.reserve(goal, &pi, highest, 1)?.first);
            let list: Vec<&str> = part.iter().map(|f| f.id.as_str()).collect();
            let lines: Vec<String> = part.iter().map(|f| format!("- {} {}", f.id, f.name)).collect();
            let mut mark = json!({"type": "Hobsmith::WorkItem", "kind": rule.write.kind});
            if !rule.write.writes.is_empty() {
                mark["writes"] = json!(rule.write.writes);
            }
            let mut fields = json!({
                "id": id, "status": "todo", "itemType": "task", "parent": goal, "metadata": [mark],
                "name": format!("{}: {}", rule.write.name.as_deref().unwrap_or(default_name), list.join(", ")),
            });
            let own: Vec<String> = part.iter().map(|f| default_criterion(&rule.query, &f.id)).collect();
            crate::acceptance::put(&mut fields, if rule.write.acceptance.is_empty() { &own } else { &rule.write.acceptance });
            if rule.write.priority != Priority::Medium {
                fields["priority"] = json!(rule.write.priority);
            }
            let doc = format!("{}\n\n{}\n\n{MARKER} `{}` at {revision}, for {goal}.\n", rule.write.body.as_deref().unwrap_or(default_body).trim(), lines.join("\n"), r.rule);
            ops.push(Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(doc) });
            say(&format!("{goal}: gap rule `{}` writes {id} for {}", r.rule, list.join(", ")));
            journal.event("gap", Some(&id), json!({"rule": r.rule, "goal": goal, "for": list}));
            ids.push(id);
        }
    }
    if let Some((first, rest)) = ids.split_first() {
        client.apply_checked(&ops)?;
        commit_model_files(&cfg.root, client, first, rest, &format!("{}: written by Hobsmith's gap rules for {goal}", ids.join(", ")))?;
    }
    Ok(ids)
}

fn scouted_path(cfg: &Config) -> std::path::PathBuf {
    cfg.state_dir().join("scouted.json")
}

/// How many items of each goal were done when it was last scouted.
fn scouted(cfg: &Config) -> BTreeMap<String, usize> {
    std::fs::read(scouted_path(cfg)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// How many of a goal's items were done when it was last scouted.
pub fn scouted_at(cfg: &Config, goal: &str) -> usize {
    scouted(cfg).get(goal).copied().unwrap_or(0)
}

/// The rules that are due for a goal by their `every`, after `done` of its items.
pub fn rules_due(cfg: &Config, goal: &str, done: usize) -> Vec<String> {
    cfg.kinds.gap.iter().filter(|(name, g)| g.every.is_some_and(|n| scout_due(cfg, &format!("{goal} gap {name}"), n, done))).map(|(name, _)| name.clone()).collect()
}

/// Note that rules were applied to a goal.
pub fn note_applied(cfg: &Config, goal: &str, rules: &[String], done: usize) -> Result<()> {
    rules.iter().try_for_each(|r| note_scouted(cfg, &format!("{goal} gap {r}"), done))
}

/// How many items of a goal were done when something of that name was last noted, if it ever was.
pub fn noted(cfg: &Config, key: &str) -> Option<usize> {
    scouted(cfg).get(key).copied()
}

/// Whether enough of a goal's items were done since its last scouting. A goal never scouted is due
/// after its first `every` items.
pub fn scout_due(cfg: &Config, goal: &str, every: u32, done: usize) -> bool {
    done >= scouted(cfg).get(goal).copied().unwrap_or(0) + every.max(1) as usize
}

/// Note that a goal was scouted, whatever came of it.
pub fn note_scouted(cfg: &Config, goal: &str, done: usize) -> Result<()> {
    let mut m = scouted(cfg);
    m.insert(goal.into(), done);
    std::fs::create_dir_all(cfg.state_dir())?;
    std::fs::write(scouted_path(cfg), serde_json::to_vec(&m)?).context("noting the scouting")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn the_rules_find_what_is_missing_and_not_what_is_planned() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        crate::init::init(r, "Demo", "DM").unwrap();
        for (id, extra) in [("001", ""), ("002", "derivedFrom: [REQ-DM-001]\n"), ("003", "")] {
            put(r, &format!("model/Requirements/REQ-DM-{id}.md"), &format!("---\ntype: Requirement\nid: REQ-DM-{id}\nname: R{id}\n{extra}---\n\nx\n"));
        }
        for (id, level) in [("001", "L1"), ("0010", "L1"), ("003", "L3"), ("004", "L1"), ("005", "L1")] {
            put(r, &format!("model/Tests/TC-DM-{id}.md"), &format!("---\ntype: TestCase\nid: TC-DM-{id}\nname: T{id}\ntestLevel: {level}\nverifies: [REQ-DM-003]\n---\n\nx\n"));
        }
        put(r, "model/Plan/PI-DM-001.md", "---\ntype: PlanningItem\nid: PI-DM-001\nstatus: todo\n---\n\nImplements TC-DM-004.\n");
        put(r, "model/Plan/PI-DM-002.md", "---\ntype: PlanningItem\nid: PI-DM-002\nstatus: done\n---\n\n- TC-DM-005 T\n\nWritten by Hobsmith's gap rule `untested` at abc, for PI-DM-009.\n");
        put(r, "tests/a.c", "// TC-DM-0010\n");
        let kinds = r.join("hobsmith/kinds.toml");
        let text = std::fs::read_to_string(&kinds).unwrap();
        std::fs::write(&kinds, format!("{text}\n[gap.reqs]\nquery = \"requirement-without-testcase\"\nwrite = {{ kind = \"model-work\" }}\n\n[gap.untested]\nquery = \"testcase-without-code\"\nwhere = {{ testLevel = \"L1\" }}\nwrite = {{ kind = \"model-work\" }}\n\n[gap.own]\nquery = {{ script = \"echo '[{{\\\"id\\\": \\\"X-1\\\"}}]'\" }}\nwrite = {{ kind = \"model-work\" }}\n")).unwrap();
        for a in [&["init", "-q"][..], &["add", "."], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "x"]] {
            git(r, a).unwrap();
        }
        let cfg = Config::load(r).unwrap();
        let reports = report(&cfg).unwrap();
        let ids = |v: &[Found]| v.iter().map(|f| f.id.clone()).collect::<Vec<_>>();
        let by: BTreeMap<&str, &Report> = reports.iter().map(|x| (x.rule.as_str(), x)).collect();
        // 001 is broken down, 003 is tested.
        assert_eq!(ids(&by["reqs"].new), ["REQ-DM-002"]);
        // A longer id in the code does not stand for a shorter one; L3 is not asked for.
        assert_eq!(ids(&by["untested"].new), ["TC-DM-001"]);
        assert_eq!((ids(&by["untested"].planned), ids(&by["untested"].left)), (vec!["TC-DM-004".to_string()], vec!["TC-DM-005".to_string()]));
        assert_eq!(ids(&by["own"].new), ["X-1"]);
        assert!(overview(&cfg).unwrap().contains("testcase without code: TC-DM-001, TC-DM-003, TC-DM-004, TC-DM-005"));
    }
}
