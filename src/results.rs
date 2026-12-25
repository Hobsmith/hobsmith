//! What the tests say, for each test case of the model (ADR-SMT-045). The checks that write a report run on
//! the product's branch; a test names its test case in its name or a label, or the test case names its tests; Syscribe keeps the verdicts, and
//! rolls them up for its test plans.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::config::Config;
use crate::drive::checkout;
use crate::journal::Journal;
use crate::model::{ACTOR, ModelClient, Op};
use crate::workspace::{Workspace, git};

/// The formats of a report that a check may write.
pub const FORMATS: &[&str] = &["junit", "libtest"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verdict {
    Pass,
    NotRun,
    Fail,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Pass => "pass",
            Verdict::NotRun => "not-run",
            Verdict::Fail => "fail",
        }
    }
}

/// One test of a report: its name, and all that may name its test case.
#[derive(Debug, Clone, PartialEq)]
pub struct Test {
    pub name: String,
    pub says: String,
    pub verdict: Verdict,
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}

/// The value of an attribute in the text of a tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    for q in ['"', '\''] {
        let begin = format!("{name}={q}");
        if let Some(i) = tag.match_indices(&begin).map(|(i, _)| i).find(|i| *i == 0 || tag[..*i].ends_with(char::is_whitespace)) {
            let rest = &tag[i + begin.len()..];
            return rest.split(q).next().map(unescape);
        }
    }
    None
}

/// The tests of a JUnit file. Labels are its properties; what a test printed is not looked at.
pub fn junit(text: &str) -> Vec<Test> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("<testcase") {
        let after = &rest[i + "<testcase".len()..];
        let Some(end) = after.find('>') else { break };
        let tag = &after[..end];
        let (inside, next) = if tag.ends_with('/') {
            ("", &after[end..])
        } else {
            let close = after.find("</testcase>").unwrap_or(after.len());
            (&after[end + 1..close.max(end + 1)], &after[close..])
        };
        // CMake writes the state of a test that failed or did not run there as well.
        let status = attribute(tag, "status").unwrap_or_default();
        let has = |t: &str| inside.contains(&format!("<{t}"));
        let verdict = if has("failure") || has("error") || status == "fail" {
            Verdict::Fail
        } else if has("skipped") || matches!(status.as_str(), "notrun" | "disabled") {
            Verdict::NotRun
        } else {
            Verdict::Pass
        };
        let name = attribute(tag, "name").unwrap_or_default();
        let labels: Vec<String> = inside.split("<property ").skip(1).filter_map(|p| attribute(p.split('>').next()?, "value")).collect();
        out.push(Test { says: format!("{name} {} {}", attribute(tag, "classname").unwrap_or_default(), labels.join(" ")), name, verdict });
        rest = next;
    }
    out
}

/// The tests in what `cargo test` prints.
pub fn libtest(text: &str) -> Vec<Test> {
    text.lines()
        .filter_map(|l| {
            let (name, end) = l.trim().strip_prefix("test ")?.rsplit_once(" ... ")?;
            let verdict = match end.split([' ', ',']).next()? {
                "ok" => Verdict::Pass,
                "FAILED" => Verdict::Fail,
                "ignored" => Verdict::NotRun,
                _ => return None,
            };
            let name = name.trim_end_matches(" - should panic").to_string();
            Some(Test { says: name.clone(), name, verdict })
        })
        .collect()
}

/// Which of the test cases a text names: `TC-EX-511`, or `tc_ex_511` as a function's name has it.
fn named<'a>(says: &str, cases: &'a BTreeSet<String>) -> Vec<&'a String> {
    let plain = |s: &str| s.to_ascii_lowercase().replace('-', "_");
    let says = plain(says);
    cases
        .iter()
        .filter(|c| {
            let c = plain(c);
            says.match_indices(&c).any(|(i, _)| {
                !says[..i].ends_with(|x: char| x.is_ascii_alphanumeric()) && !says[i + c.len()..].starts_with(|x: char| x.is_ascii_alphanumeric())
            })
        })
        .collect()
}

/// The verdict of each test case that a test names, the worst of its tests, with those tests.
pub fn by_case(tests: &[Test], cases: &BTreeSet<String>) -> BTreeMap<String, (Verdict, Vec<String>)> {
    let mut out: BTreeMap<String, (Verdict, Vec<String>)> = BTreeMap::new();
    for t in tests {
        for c in named(&t.says, cases) {
            let e = out.entry(c.clone()).or_insert((Verdict::Pass, vec![]));
            e.0 = e.0.max(t.verdict);
            if !e.1.contains(&t.name) {
                e.1.push(t.name.clone());
            }
        }
    }
    out
}

/// The tests that an active test case names itself, in its `testFunctions`. A draft that does so says that something of it is
/// still open: it is left to whoever knows, and a test that passes does not make it active.
fn links(all: &[crate::gaps::Element]) -> BTreeMap<String, Vec<String>> {
    all.iter()
        .filter(|e| e.front["type"] == "TestCase" && e.front["status"] == "active")
        .map(|e| {
            let of = e.front["testFunctions"].as_array().into_iter().flatten();
            (e.id.clone(), of.filter_map(|f| f.as_str().or_else(|| f["function"].as_str())).map(str::to_string).collect::<Vec<_>>())
        })
        .filter(|(_, f)| !f.is_empty())
        .collect()
}

/// Add what the tests say that the test cases name themselves. One of several that did not run leaves the case without a verdict.
fn by_link(out: &mut BTreeMap<String, (Verdict, Vec<String>)>, tests: &[Test], links: &BTreeMap<String, Vec<String>>) {
    for (case, functions) in links {
        let ran = |f: &String| tests.iter().filter(|t| t.name == *f || t.name.ends_with(&format!("::{f}"))).collect::<Vec<_>>();
        if functions.iter().all(|f| ran(f).is_empty()) {
            continue;
        }
        let e = out.entry(case.clone()).or_insert((Verdict::Pass, vec![]));
        for f in functions {
            let of = ran(f);
            e.0 = e.0.max(of.iter().map(|t| t.verdict).max().unwrap_or(Verdict::NotRun));
            for name in of.iter().map(|t| &t.name) {
                if !e.1.contains(name) {
                    e.1.push(name.clone());
                }
            }
        }
    }
}

fn sidecar(cfg: &Config) -> PathBuf {
    cfg.model_dir().join(".syscribe/results.json")
}

/// The verdicts that stand in the model for whole test cases; none when none was recorded yet.
pub fn recorded(cfg: &Config) -> Option<BTreeMap<String, String>> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(sidecar(cfg)).ok()?).ok()?;
    let mut out = BTreeMap::new();
    for r in v["records"].as_array()? {
        if let (Some(c), Some(w)) = (r["testCase"].as_str(), r["verdict"].as_str()) {
            // Of several, the worst for the reader: anything that is not a pass.
            let e = out.entry(c.to_string()).or_insert_with(|| w.to_string());
            if e == "pass" {
                *e = w.to_string();
            }
        }
    }
    Some(out)
}

fn ran_path(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("test-results.json")
}

/// Whether the tests ran for the model at all, here or for whoever recorded what stands in it: before
/// that, a test case without a verdict says nothing.
pub fn ran(cfg: &Config) -> bool {
    ran_path(cfg).exists() || sidecar(cfg).exists()
}

/// The records Hobsmith wrote before: their steps name the tests.
fn own(cfg: &Config) -> BTreeMap<String, (String, Vec<String>, String)> {
    let v: Value = std::fs::read_to_string(sidecar(cfg)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    v["records"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| r["steps"].as_array().is_some_and(|s| s.iter().any(|x| x["test"].is_string())))
        .filter_map(|r| {
            let tests = r["steps"].as_array()?.iter().filter_map(|x| x["test"].as_str().map(str::to_string)).collect();
            Some((r["testCase"].as_str()?.to_string(), (r["verdict"].as_str()?.to_string(), tests, r["provenance"]["finishedAt"].as_str().unwrap_or_default().to_string())))
        })
        .collect()
}

/// Run the checks that write a report on the product's branch, and give Syscribe what they say of each
/// test case. A draft whose tests pass becomes `active`. The verdict is `failing`, `done` or `nothing`, with
/// a text on it.
pub fn record(cfg: &Config, journal: &Journal, timeout: Duration, say: &mut dyn FnMut(&str)) -> Result<(String, String)> {
    let checks: Vec<(&String, &crate::config::Check)> = cfg.components.check.iter().filter(|(_, c)| c.run.is_some() && !c.reports.is_empty()).collect();
    if checks.is_empty() {
        bail!("no check of components.toml writes a report (`reports`)");
    }
    let head = git(&cfg.root, &["rev-parse", "HEAD"])?;
    let w = Workspace::create(&cfg.root, &head, &cfg.state_dir().join("work").join("task-results"))?;
    let mut tests = Vec::new();
    for (name, c) in checks {
        let log = cfg.state_dir().join("logs").join(format!("task-results-{name}.log"));
        let run = c.run.as_deref().unwrap_or_default();
        say(&format!("results: runs `{name}`"));
        let cmd = crate::workspace::shell_as(cfg, name, run, &w.dir)?;
        let done = crate::agent::supervise(cmd, "", &log, timeout, timeout)?;
        for (file, format) in &c.reports {
            let text = if file == "-" {
                std::fs::read_to_string(&log).unwrap_or_default()
            } else {
                // A check that stops at its first command writes no report: that is no word on its tests.
                std::fs::read_to_string(w.dir.join(file)).with_context(|| format!("check `{name}` {} and wrote no report at `{file}`", if done.success { "passed" } else { "failed" }))?
            };
            tests.extend(match format.as_str() {
                "junit" => junit(&text),
                "libtest" => libtest(&text),
                other => bail!("check `{name}`: a report in the format `{other}` cannot be read ({})", FORMATS.join(", ")),
            });
        }
    }
    let _ = std::fs::remove_dir_all(&w.dir);
    let all = crate::gaps::elements(&cfg.model_dir());
    let cases: BTreeSet<String> = all.iter().filter(|e| e.front["type"] == "TestCase").map(|e| e.id.clone()).collect();
    let mut now = by_case(&tests, &cases);
    by_link(&mut now, &tests, &links(&all));
    let text = |v: Verdict| now.iter().filter(|(_, (w, _))| *w == v).map(|(c, (_, t))| format!("- {c}: {}", t.join(", "))).collect::<Vec<_>>();
    let failing = text(Verdict::Fail);
    let summary = format!("{} test(s) ran; {} of {} test cases are linked to a test, {} of them pass", tests.len(), now.len(), cases.len(), text(Verdict::Pass).len());
    write(cfg, journal, &head, &all, &now)?;
    Ok(if !failing.is_empty() {
        ("failing".into(), format!("{summary}. These test cases fail:\n{}", failing.join("\n")))
    } else if now.is_empty() {
        ("nothing".into(), format!("{summary}. A test names its test case in its name or a label, or the test case names it in `testFunctions`"))
    } else {
        ("done".into(), summary)
    })
}

/// Put the verdicts into the model and commit them. Nothing is written when they are those of today already.
fn write(cfg: &Config, journal: &Journal, head: &str, all: &[crate::gaps::Element], now: &BTreeMap<String, (Verdict, Vec<String>)>) -> Result<()> {
    let before = own(cfg);
    let at = crate::events::now_rfc3339();
    let gone: Vec<&String> = before.keys().filter(|c| !now.contains_key(*c) && all.iter().any(|e| &e.id == *c)).collect();
    let same = gone.iter().all(|c| before[*c].0 == "not-run")
        && now.iter().all(|(c, (v, t))| before.get(c).is_some_and(|(w, u, when)| w == v.as_str() && u == t && when.get(..10) == at.get(..10)));
    let ready: Vec<&crate::gaps::Element> = all.iter().filter(|e| e.front["status"] == "draft" && now.get(&e.id).is_some_and(|(v, _)| *v == Verdict::Pass)).collect();
    if (now.is_empty() && gone.is_empty()) || (same && ready.is_empty()) {
        if !ran_path(cfg).exists() {
            std::fs::write(ran_path(cfg), "[]")?;
        }
        return Ok(());
    }
    let model = &cfg.project.product.model;
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let _checkout = checkout(&mut client)?;
    if !ready.is_empty() {
        let ops: Vec<Op> = ready.iter().map(|e| Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(e.id.clone()), fields: json!({"status": "active"}), doc: None }).collect();
        client.apply_checked(&ops)?;
    }
    let record = |c: &str, v: &str, t: &[String]| json!({"testCase": c, "verdict": v, "steps": t.iter().map(|t| json!({"test": t})).collect::<Vec<_>>(), "provenance": {"build": {"commit": head}, "finishedAt": at}});
    let mut records: Vec<Value> = now.iter().map(|(c, (v, t))| record(c, v.as_str(), t)).collect();
    // One whose test is gone has no verdict any more; the old one would stand otherwise.
    records.extend(gone.iter().map(|c| record(c, "not-run", &before[*c].1)));
    let file = ran_path(cfg);
    std::fs::write(&file, serde_json::to_vec(&records)?)?;
    // One run a day is kept, so that the history does not grow with every merge.
    let out = std::process::Command::new("syscribe").arg("-m").arg(cfg.model_dir()).args(["ingest-results", "--format", "records", "--run", &at[..10], "--by", ACTOR]).arg(&file).output()?;
    if !out.status.success() {
        bail!("Syscribe refused the results: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    let mut paths = vec![format!("{model}/.syscribe")];
    for e in &ready {
        let v = client.call("get_element", json!({"ref": e.id}))?;
        let f = v["file"].as_str().context("a test case without a file")?.to_string();
        paths.push(Path::new(&f).strip_prefix(&cfg.root).map(|p| p.display().to_string()).unwrap_or(f));
    }
    crate::drive::commit_paths(&cfg.root, &paths, &format!("Test results of {}: {} test case(s), {} pass{}", &head[..12.min(head.len())], now.len(), now.values().filter(|(v, _)| *v == Verdict::Pass).count(), if ready.is_empty() { String::new() } else { format!("; {} became active", ready.len()) }))?;
    journal.event("results", None, json!({"commit": head, "pass": now.values().filter(|(v, _)| *v == Verdict::Pass).count(), "fail": now.values().filter(|(v, _)| *v == Verdict::Fail).count(), "active": ready.len()}));
    // The record itself is no reason to test again, when it stands right on what was tested. The branch may have
    // moved since, even before this line: only the commit that follows the tested one is looked at.
    let after = git(&cfg.root, &["rev-list", "--first-parent", "--reverse", &format!("{head}..HEAD")])?;
    if let Some(own) = after.lines().next().filter(|c| git(&cfg.root, &["log", "-1", "--format=%s", c]).is_ok_and(|s| s.starts_with("Test results of"))) {
        crate::schedule::see(cfg, own)?;
    }
    Ok(())
}

/// What the owner should know of the product as a whole, which no single item shows.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Health {
    pub plans: Vec<Plan>,
    /// Open questions on items that are done, which nothing waits for: `PI-X-001#Q1`.
    pub asked: Vec<String>,
    /// Requirements that nobody approved yet, and all.
    pub drafts: usize,
    pub requirements: usize,
    /// Syscribe's warnings by code, and how many more than a week ago, or the first day known.
    pub warnings: BTreeMap<String, u64>,
    pub more: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct Plan {
    pub id: String,
    pub name: String,
    pub verdict: String,
    pub cases: usize,
    pub pass: usize,
    pub fail: usize,
}

pub fn health(cfg: &Config) -> Health {
    let all = crate::gaps::elements(&cfg.model_dir());
    let ask = |args: &[&str]| std::process::Command::new("syscribe").arg("-m").arg(cfg.model_dir()).args(args).output().map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default();
    let of = |t: &str| all.iter().filter(|e| e.front["type"] == t).collect::<Vec<_>>();
    let verdicts = recorded(cfg).unwrap_or_default();
    let plans = of("TestPlan")
        .iter()
        .map(|e| {
            let v: Value = serde_json::from_str(&ask(&["testplan", &e.id, "--json"])).unwrap_or(Value::Null);
            let cases: Vec<&str> = v["effectiveTestCases"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str()).collect();
            let n = |w: &str| cases.iter().filter(|c| verdicts.get(**c).is_some_and(|x| x == w)).count();
            Plan { id: e.id.clone(), name: e.text("name"), verdict: v["verdict"].as_str().unwrap_or("unknown").into(), cases: cases.len(), pass: n("pass"), fail: n("fail") }
        })
        .collect();
    let requirements = of("Requirement");
    let mut warnings = BTreeMap::new();
    for l in ask(&["validate"]).lines() {
        if let Some(code) = l.strip_prefix("| W").and_then(|r| r.split(' ').next()) {
            *warnings.entry(format!("W{code}")).or_insert(0) += 1;
        }
    }
    let more = grown(cfg, warnings.values().sum());
    let asked = of("PlanningItem")
        .iter()
        .filter(|e| e.front["status"] == "done")
        .flat_map(|e| e.front["questions"].as_array().into_iter().flatten().filter(|q| q["status"] == "open").map(|q| format!("{}#{}", e.id, q["id"].as_str().unwrap_or_default())))
        .collect();
    Health { plans, asked, drafts: requirements.iter().filter(|e| e.front["status"] == "draft").count(), requirements: requirements.len(), warnings, more }
}

/// How many more warnings there are than a week ago, by a note of each day's number.
fn grown(cfg: &Config, now: u64) -> i64 {
    let p = cfg.state_dir().join("warnings.json");
    let mut days: BTreeMap<String, u64> = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let today = crate::events::now_rfc3339()[..10].to_string();
    days.entry(today).or_insert(now);
    while days.len() > 8 {
        days.pop_first();
    }
    if std::fs::create_dir_all(cfg.state_dir()).is_ok() {
        let _ = std::fs::write(&p, serde_json::to_vec(&days).unwrap_or_default());
    }
    now as i64 - days.values().next().copied().unwrap_or(now) as i64
}

impl Health {
    /// The lines of `hobsmith status`; none for what is well.
    pub fn lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .plans
            .iter()
            .map(|p| format!("plan      {}  {}: {} of {} test cases pass{}{}", p.id, p.verdict, p.pass, p.cases, if p.fail > 0 { format!(", {} fail", p.fail) } else { String::new() }, if p.pass + p.fail < p.cases { format!(", {} without a result", p.cases - p.pass - p.fail) } else { String::new() }))
            .collect();
        if !self.asked.is_empty() {
            let n = self.asked.len();
            out.push(format!("asked     {n} open question{} on finished items; no work waits for {}: `hobsmith web` shows {}", if n == 1 { "" } else { "s" }, if n == 1 { "it" } else { "them" }, if n == 1 { "it" } else { "them" }));
        }
        if self.drafts > 0 {
            out.push(format!("approve   {} of {} requirements are drafts", self.drafts, self.requirements));
        }
        let n: u64 = self.warnings.values().sum();
        if n > 0 {
            let mut by: Vec<(&String, &u64)> = self.warnings.iter().collect();
            by.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
            out.push(format!("warnings  {n} of Syscribe{}: {}", if self.more > 0 { format!(", {} more than a week ago or when first seen", self.more) } else { String::new() }, by.iter().take(4).map(|(c, n)| format!("{c} {n}")).collect::<Vec<_>>().join(", ")));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_case_may_name_its_tests_itself() {
        let case = |id: &str, status: &str, f: &[&str]| crate::gaps::Element { id: id.into(), front: json!({"type": "TestCase", "status": status, "testFunctions": f.iter().map(|x| json!({"function": x})).collect::<Vec<_>>()}), body: String::new() };
        let all = [case("TC-1", "active", &["Bus_init", "Bus_send"]), case("TC-2", "active", &["reads_it"]), case("TC-3", "draft", &["Bus_init"]), case("TC-4", "active", &["Bus_init", "Bus_gone"]), case("TC-5", "active", &["Bus"])];
        let t = |n: &str, v| Test { name: n.into(), says: n.into(), verdict: v };
        let mut now = BTreeMap::new();
        by_link(&mut now, &[t("Bus_init", Verdict::Pass), t("Bus_send", Verdict::Fail), t("io::tests::reads_it", Verdict::Pass)], &links(&all));
        assert_eq!(now.keys().collect::<Vec<_>>(), ["TC-1", "TC-2", "TC-4"], "no draft, and no part of a name");
        assert_eq!((now["TC-1"].0, now["TC-2"].0, now["TC-4"].0), (Verdict::Fail, Verdict::Pass, Verdict::NotRun));
        assert_eq!(now["TC-1"].1, ["Bus_init", "Bus_send"]);
    }

    #[test]
    fn reports_give_a_verdict_for_each_test_case() {
        let x = r#"<testsuite name="(empty)" tests="4"><testcase name="Router_init" classname="Router_init" time="0.1" status="run"><properties><property name="cmake_labels" value="Router;TC-EX-511"/></properties><system-out>TC-EX-999 &lt;x&gt;</system-out></testcase>
<testcase name="tc_ex_511_more" classname="c" status="fail"><failure message="a &gt; b"/></testcase>
<testcase name="TC-EX-5110" classname="c"/><testcase name="s" classname="TC-EX-512"><skipped/></testcase></testsuite>"#;
        let t = junit(x);
        assert_eq!(t.iter().map(|t| t.verdict).collect::<Vec<_>>(), [Verdict::Pass, Verdict::Fail, Verdict::Pass, Verdict::NotRun]);
        let cases: BTreeSet<String> = ["TC-EX-511", "TC-EX-512", "TC-EX-999"].map(String::from).into();
        let b = by_case(&t, &cases);
        assert_eq!(b.get("TC-EX-511"), Some(&(Verdict::Fail, vec!["Router_init".to_string(), "tc_ex_511_more".into()])));
        assert_eq!(b.get("TC-EX-512").map(|x| x.0), Some(Verdict::NotRun));
        assert!(!b.contains_key("TC-EX-999"), "what a test prints names nothing");
        let t = libtest("     Running tests/a.rs (target/a)\ntest m::tc_ex_511_x ... ok\ntest b - should panic ... FAILED\ntest c ... ignored, slow\ntest result: ok. 3 passed\n");
        assert_eq!(t.iter().map(|t| (t.name.as_str(), t.verdict)).collect::<Vec<_>>(), [("m::tc_ex_511_x", Verdict::Pass), ("b", Verdict::Fail), ("c", Verdict::NotRun)]);
        assert_eq!(by_case(&t, &cases).len(), 1);
    }

    #[test]
    fn health_says_what_no_item_shows() {
        let h = Health { plans: vec![Plan { id: "TP-1".into(), name: "n".into(), verdict: "incomplete".into(), cases: 5, pass: 2, fail: 1 }], asked: vec!["PI-1#Q1".into()], drafts: 3, requirements: 4, warnings: [("W613".to_string(), 5), ("W007".to_string(), 1)].into(), more: 2 };
        assert_eq!(h.lines(), ["plan      TP-1  incomplete: 2 of 5 test cases pass, 1 fail, 2 without a result", "asked     1 open question on finished items; no work waits for it: `hobsmith web` shows it", "approve   3 of 4 requirements are drafts", "warnings  6 of Syscribe, 2 more than a week ago or when first seen: W613 5, W007 1"]);
        assert!(Health::default().lines().is_empty());
    }
}
