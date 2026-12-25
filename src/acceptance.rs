//! Acceptance criteria of a work item, and an author's answer to each (ADR-SMT-038). Syscribe keeps both:
//! the criteria in the item's `acceptance`, and the evidence with the criteria it proves. Agents read the
//! criteria as a list at the end of the item's text, and write them there when they give it a new text.

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// The line of an item's text that its criteria follow.
pub const HEADING: &str = "Acceptance:";

/// One thing that can be seen to hold when the item is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Criterion {
    pub id: String,
    pub text: String,
}

/// An author's answer to a criterion.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    pub id: String,
    pub met: bool,
    /// Ids of model elements, or paths of the repository.
    pub evidence: Vec<String>,
    pub note: String,
}

fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Give a new item its criteria.
pub fn put(fields: &mut Value, criteria: &[String]) {
    let list: Vec<Value> = criteria.iter().map(|c| one_line(c)).filter(|c| !c.is_empty()).enumerate().map(|(i, c)| json!({"id": format!("A{}", i + 1), "text": c})).collect();
    if !list.is_empty() {
        fields["acceptance"] = json!(list);
    }
}

/// The ids an entry of evidence names, and whether it only says why they are not met.
fn names(evidence: &Value) -> (Vec<&str>, bool) {
    let ids = match &evidence["criterion"] {
        Value::Array(l) => l.iter().filter_map(Value::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    };
    (ids, evidence["rationale"].as_str().is_some_and(|r| !r.trim().is_empty()))
}

/// The criteria of an item that hold now: those of its `acceptance` that were not withdrawn. A criterion is
/// withdrawn by an entry of evidence that names it with a reason; Syscribe lets no agent remove one.
fn active(front: &Value) -> Vec<Criterion> {
    let list = |k: &str| front[k].as_array().cloned().unwrap_or_default();
    let evidence = list("evidence");
    let withdrawn = |id: &str| {
        let mut of = evidence.iter().map(names).filter(|(ids, _)| ids.contains(&id)).peekable();
        of.peek().is_some() && of.all(|(_, waived)| waived)
    };
    list("acceptance")
        .iter()
        .filter_map(|c| Some(Criterion { id: c["id"].as_str()?.into(), text: one_line(c["text"].as_str()?) }))
        .filter(|c| !withdrawn(&c.id))
        .collect()
}

/// An item's text for an agent, from Syscribe's answer about it: its body, and its criteria at the end.
pub fn item_text(element: &Value) -> String {
    let doc = element["doc"].as_str().unwrap_or_default().trim();
    let list: Vec<String> = active(&element["frontmatter"]).iter().map(|c| format!("- {}: {}", c.id, c.text)).collect();
    if list.is_empty() { doc.to_string() } else { format!("{doc}\n\n{HEADING}\n\n{}", list.join("\n")) }
}

/// The criteria of an item that no evidence names yet.
pub fn unproved(front: &Value) -> Vec<String> {
    let named: Vec<&str> = front["evidence"].as_array().into_iter().flatten().flat_map(|e| e["criterion"].as_array().map(|l| l.iter().filter_map(Value::as_str).collect()).unwrap_or_else(|| e["criterion"].as_str().into_iter().collect::<Vec<_>>())).collect();
    active(front).into_iter().filter(|c| !named.contains(&c.id.as_str())).map(|c| c.id).collect()
}

/// A new text for an item, as an agent wrote it: the text without its list of criteria, and the fields to
/// write for the list. A criterion with the same words keeps its id, a new one gets a new id, and one that
/// is not in the list any more is withdrawn. Without a list the criteria stay.
pub fn rewritten(front: &Value, text: &str, head: &str) -> (String, Value) {
    let (rest, wanted) = split(text);
    if wanted.is_empty() {
        return (rest, json!({}));
    }
    let now = active(front);
    let mut acceptance = front["acceptance"].as_array().cloned().unwrap_or_default();
    let mut evidence = front["evidence"].as_array().cloned().unwrap_or_default();
    let mut last = acceptance.iter().filter_map(|c| c["id"].as_str()?.strip_prefix('A')?.parse::<u32>().ok()).max().unwrap_or(0);
    for w in wanted.iter().filter(|w| !now.iter().any(|c| c.text == w.text)) {
        last += 1;
        acceptance.push(json!({"id": format!("A{last}"), "text": w.text}));
    }
    let gone: Vec<&str> = now.iter().filter(|c| !wanted.iter().any(|w| w.text == c.text)).map(|c| c.id.as_str()).collect();
    let mut fields = json!({"acceptance": acceptance});
    if !gone.is_empty() {
        evidence.push(json!({"commit": head, "criterion": gone, "rationale": "Withdrawn when Hobsmith's workflow gave the item a new text."}));
        fields["evidence"] = json!(evidence);
    }
    (rest, fields)
}

/// Split `A2: text` into its id and text.
fn entry(line: &str) -> Option<(&str, &str)> {
    let (id, text) = line.trim_start().strip_prefix("- ")?.split_once(':')?;
    let n = id.trim().strip_prefix('A')?;
    (!n.is_empty() && n.chars().all(|c| c.is_ascii_digit())).then(|| (id.trim(), text.trim()))
}

/// The criteria at the end of an item's text (`item_text`).
pub fn criteria(body: &str) -> Vec<Criterion> {
    split(body).1
}

/// A text without its list of criteria, and the criteria: the entries `- A1: ...` after the heading, up to
/// the next paragraph that is no list.
fn split(body: &str) -> (String, Vec<Criterion>) {
    let heading = |l: &str| l.trim() == HEADING || l.trim().trim_start_matches('#').trim() == HEADING.trim_end_matches(':');
    let lines: Vec<&str> = body.lines().collect();
    let mut out: Vec<Criterion> = Vec::new();
    let Some(start) = lines.iter().position(|l| heading(l)) else { return (body.trim().to_string(), out) };
    let mut end = start + 1;
    for line in &lines[start + 1..] {
        if let Some((id, text)) = entry(line) {
            out.push(Criterion { id: id.into(), text: one_line(text) });
        } else if line.starts_with(' ') && !line.trim().is_empty() {
            if let Some(c) = out.last_mut() {
                c.text.push_str(&format!(" {}", line.trim()));
            }
        } else if !line.trim().is_empty() {
            break;
        }
        end += 1;
    }
    if out.is_empty() {
        return (body.trim().to_string(), out);
    }
    let (before, after) = (lines[..start].join("\n"), lines[end..].join("\n"));
    (format!("{}\n\n{}", before.trim(), after.trim()).trim().to_string(), out)
}

/// The answers of a result file: `"acceptance": [{"id": "A1", "met": true, "evidence": ["..."], "note": ""}]`.
pub fn answers(result: Option<&Value>) -> Vec<Answer> {
    let text = |v: &Value| v.as_str().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    result
        .and_then(|r| r["acceptance"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|a| {
            let evidence = match &a["evidence"] {
                Value::Array(l) => l.iter().filter_map(text).collect(),
                one => text(one).into_iter().collect(),
            };
            Some(Answer { id: text(&a["id"])?, met: a["met"].as_bool().unwrap_or(false), evidence, note: text(&a["note"]).unwrap_or_default() })
        })
        .collect()
}

/// The file of an element given by its qualified name, `Architecture::Can::Driver`, as a path of the repository.
fn file_of_name(root: &Path, model: &str, name: &str) -> Option<String> {
    let name = name.split('#').next().unwrap_or(name);
    let parts: Vec<&str> = name.split("::").collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_alphanumeric() || "_- ".contains(c))) {
        return None;
    }
    let path = format!("{model}/{}", parts.join("/"));
    [format!("{path}.md"), format!("{path}/_index.md")].into_iter().find(|p| root.join(p).is_file())
}

/// Whether a piece of evidence is there: a path under `root`, without a line number, or an element of the model.
fn exists(root: &Path, model: &str, evidence: &str) -> bool {
    let path = path_of(evidence);
    let inside = !path.starts_with('/') && !path.split('/').any(|p| p == "..") && !path.starts_with(".hobsmith");
    (inside && root.join(path).exists()) || file_of_name(root, model, evidence).is_some() || crate::ids::exists(&root.join(model), evidence.split('#').next().unwrap_or(evidence))
}

/// The file of a test given by its name, as test runners print it: `tests/test_a.py::Case::test_b`, or `tests.test_a.Case.test_b`.
fn file_of_test(root: &Path, name: &str) -> Option<String> {
    let there = |p: &str| !p.starts_with(['/', '.']) && !p.split('/').any(|s| s == "..") && root.join(p).is_file();
    if let Some((file, _)) = name.split_once("::") {
        return there(file).then(|| file.to_string());
    }
    let parts: Vec<&str> = name.split('.').collect();
    if parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_alphanumeric() || c == '_')) {
        return None;
    }
    (1..parts.len()).rev().map(|n| format!("{}.py", parts[..n].join("/"))).find(|p| there(p))
}

/// Evidence that begins with a file or an element that is there and goes on with words: the words go to
/// the note, where they belong. What names nothing stays as it is, for `problems` to report.
pub fn tidy(root: &Path, model: &str, answers: Vec<Answer>) -> Vec<Answer> {
    answers
        .into_iter()
        .map(|mut a| {
            for e in &mut a.evidence {
                if exists(root, model, e) {
                    continue;
                }
                if let Some(file) = file_of_test(root, e) {
                    a.note = if a.note.is_empty() { e.clone() } else { format!("{}; {e}", a.note) };
                    *e = file;
                    continue;
                }
                let Some((first, words)) = e.split_once(char::is_whitespace) else { continue };
                let first = first.trim_end_matches([',', ';', ':']);
                // `tests a_range...` means tests, not the folder of that name.
                if (first.contains(['/', '.', '-']) || first.contains("::")) && exists(root, model, first) {
                    let said = format!("{first}: {}", words.trim());
                    a.note = if a.note.is_empty() { said } else { format!("{}; {said}", a.note) };
                    *e = first.to_string();
                }
            }
            a
        })
        .collect()
}

/// `src/a.c:12` names the file `src/a.c`.
fn path_of(evidence: &str) -> &str {
    match evidence.split_once(':') {
        Some((p, l)) if l.starts_with(|c: char| c.is_ascii_digit()) => p,
        _ => evidence,
    }
}

/// What is missing in the answers: a criterion without one, one that is met without evidence that is
/// there, one that is not met without a reason.
pub fn problems(root: &Path, model: &str, criteria: &[Criterion], answers: &[Answer]) -> Vec<String> {
    let mut out = Vec::new();
    for c in criteria {
        let Some(a) = answers.iter().find(|a| a.id == c.id) else {
            out.push(format!("{} has no answer: {}", c.id, c.text));
            continue;
        };
        if !a.met {
            if a.note.is_empty() {
                out.push(format!("{} is not met, and `note` does not say why: {}", c.id, c.text));
            }
            continue;
        }
        if a.evidence.is_empty() {
            out.push(format!("{} is said to be met without `evidence`: {}", c.id, c.text));
        }
        for e in a.evidence.iter().filter(|e| !exists(root, model, e)) {
            out.push(format!("{}: `{e}` is neither a file here nor an element of the model", c.id));
        }
    }
    out
}

/// What an author is told of the criteria, beside the item's text.
pub fn brief(criteria: &[Criterion]) -> String {
    if criteria.is_empty() {
        return String::new();
    }
    let ids: Vec<&str> = criteria.iter().map(|c| c.id.as_str()).collect();
    format!(
        "\nThis item has acceptance criteria ({}). Your result file answers every one of them, beside its other fields:\n\
         \"acceptance\": [{{\"id\": \"A1\", \"met\": true, \"evidence\": [\"<a file, or the id of a model element>\"], \"note\": \"\"}}]\n\
         Each entry of `evidence` is one path, one id or one qualified name and nothing else; the name of a test and any explanation go in `note`.\n\
         The evidence is where a reader sees that it holds: the test, the test case, the element or the file. For one that is not\n\
         met, give \"met\": false and the reason in `note`. A result that leaves one out is sent back.\n",
        ids.join(", ")
    )
}

/// The answers, one line for each criterion, for the reviewer and the commit of record.
pub fn report(criteria: &[Criterion], answers: &[Answer]) -> String {
    criteria
        .iter()
        .map(|c| match answers.iter().find(|a| a.id == c.id) {
            None => format!("- {}: no answer. ({})", c.id, c.text),
            Some(a) => {
                let how = if a.met { format!("met, see {}", if a.evidence.is_empty() { "(no evidence)".into() } else { a.evidence.join(", ") }) } else { "not met".to_string() };
                let note = if a.note.is_empty() { String::new() } else { format!(". {}", a.note.split_whitespace().collect::<Vec<_>>().join(" ")) };
                format!("- {}: {how}{note}. ({})", c.id, c.text)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Begins a line of a commit of record: a criterion and its evidence, `A1 | TC-X-001 | src/a.c`.
pub const TRAILER: &str = "Hobsmith-Evidence: ";
/// The same for one that is not met, with the reason: `A2 | no clock here`.
const UNMET: &str = "Hobsmith-Unmet: ";

pub fn trailer(answers: &[Answer]) -> String {
    answers
        .iter()
        .map(|a| if a.met { format!("{TRAILER}{} | {}\n", a.id, a.evidence.join(" | ")) } else { format!("{UNMET}{} | {}\n", a.id, one_line(&a.note)) })
        .collect()
}

/// The evidence of an item whose result `commit` is merged: what it had, the commit, and what the author
/// gave for each criterion, as far as it is there still (`given`). Every criterion is settled, as Syscribe
/// asks: by its evidence, by the commit where that is gone, or with the reason why it is not met.
pub fn settle(front: &Value, message: &str, commit: &str, root: &Path, model: &str, given: bool) -> Vec<Value> {
    let message = crate::formerly::now(message);
    let line = |begin: &str, id: &str| {
        message.lines().filter_map(|l| l.strip_prefix(begin)).filter_map(|l| l.split_once(" | ")).find(|(i, _)| *i == id).map(|(_, rest)| rest)
    };
    let mut of: Vec<(Value, Vec<String>)> = Vec::new();
    let (mut by_commit, mut unmet) = (Vec::new(), Vec::new());
    for c in active(front) {
        let Some(list) = line(TRAILER, &c.id) else {
            let why = line(UNMET, &c.id).filter(|w| !w.is_empty()).unwrap_or("The author gave no answer to it; the result passed its review.");
            unmet.push(json!({"commit": commit, "criterion": c.id, "rationale": why}));
            continue;
        };
        let there: Vec<Value> = if given { list.split(" | ").filter_map(|e| target(root, model, e)).collect() } else { vec![] };
        if there.is_empty() {
            by_commit.push(c.id.clone());
        }
        for t in there {
            match of.iter_mut().find(|(v, _)| *v == t) {
                Some((_, ids)) if ids.contains(&c.id) => {}
                Some((_, ids)) => ids.push(c.id.clone()),
                None => of.push((t, vec![c.id.clone()])),
            }
        }
    }
    let with = |mut v: Value, ids: Vec<String>| {
        match ids.as_slice() {
            [] => {}
            [one] => v["criterion"] = json!(one),
            _ => v["criterion"] = json!(ids),
        }
        v
    };
    let mut out = front["evidence"].as_array().cloned().unwrap_or_default();
    out.push(with(json!({"commit": commit}), by_commit));
    out.extend(of.into_iter().map(|(v, ids)| with(v, ids)));
    out.extend(unmet);
    out
}

/// A piece of evidence in Syscribe's form, if it is there now.
fn target(root: &Path, model: &str, e: &str) -> Option<Value> {
    let id = e.split('#').next().unwrap_or(e);
    if crate::ids::exists(&root.join(model), id) {
        return Some(json!({"ref": id}));
    }
    if let Some(file) = file_of_name(root, model, e) {
        return Some(json!({"path": format!("repo:{file}")}));
    }
    // Syscribe reads a bare path from the model's root. What git ignores, such as a build folder, is in no other copy of
    // the product: named here, the model would be wrong in each of them (PI-SMT-121). The commit then stands for it.
    let ignored = std::process::Command::new("git").arg("-C").arg(root).args(["check-ignore", "--quiet", "--", path_of(e)]).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
    (!ignored && exists(root, model, e)).then(|| json!({"path": format!("repo:{}", path_of(e))}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_git_ignores_is_no_evidence_of_record() {
        let t = tempfile::tempdir().unwrap();
        assert!(std::process::Command::new("git").args(["init", "-q"]).current_dir(t.path()).status().unwrap().success());
        std::fs::create_dir_all(t.path().join("build/stack")).unwrap();
        std::fs::write(t.path().join(".gitignore"), "build/\n").unwrap();
        std::fs::write(t.path().join("a.c"), "").unwrap();
        let front = json!({"acceptance": [{"id": "A1", "text": "tests pass"}, {"id": "A2", "text": "it is there"}]});
        let given = answers(Some(&json!({"acceptance": [{"id": "A1", "met": true, "evidence": ["build/stack"]}, {"id": "A2", "met": true, "evidence": ["a.c", "build/stack"]}]})));
        let out = settle(&front, &trailer(&given), "abc1234", t.path(), "model", true);
        assert_eq!(out, [json!({"commit": "abc1234", "criterion": "A1"}), json!({"path": "repo:a.c", "criterion": "A2"})], "the commit stands for A1");
    }

    #[test]
    fn criteria_are_read_from_the_text_and_every_one_needs_an_answer_that_holds() {
        let mut fields = json!({});
        put(&mut fields, &["Each service has\n a test case".into(), " ".into(), "The page lists all".into(), "It is fast".into()]);
        let body = item_text(&json!({"doc": "Do it.\n\nProposed by Hobsmith.\n", "frontmatter": fields}));
        assert!(body.starts_with("Do it.\n\nProposed by Hobsmith.\n\nAcceptance:\n\n- A1: Each"), "{body}");
        let mut none = json!({});
        put(&mut none, &[]);
        assert_eq!((none, item_text(&json!({"doc": " x\n", "frontmatter": {"acceptance": null}}))), (json!({}), "x".to_string()));
        let c = criteria(&body);
        assert_eq!(c.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["A1", "A2", "A3"]);
        assert_eq!(c[0].text, "Each service has a test case");
        assert_eq!(criteria("## Acceptance\n\n- A1: one\n  and more\n- A2: two\n")[0].text, "one and more");
        assert!(criteria("Nothing here.\n- A1: a list without the heading\n").is_empty());

        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("model/T")).unwrap();
        std::fs::write(t.path().join("model/T/x.md"), "---\nid: TC-DM-001\n---\n").unwrap();
        std::fs::write(t.path().join("a.c"), "").unwrap();
        let p = |r: Value| problems(t.path(), "model", &c, &answers(Some(&r)));
        let good = json!({"acceptance": [{"id": "A1", "met": true, "evidence": ["TC-DM-001", "a.c:12"]}, {"id": "A2", "met": true, "evidence": "a.c"}, {"id": "A3", "met": false, "note": "no clock here"}]});
        assert!(p(good.clone()).is_empty(), "{:?}", p(good.clone()));
        let bad = p(json!({"acceptance": [{"id": "A1", "met": true, "evidence": ["TC-DM-002", "../x"]}, {"id": "A2", "met": true}]}));
        assert_eq!(bad.len(), 4, "{bad:?}");
        assert!(bad[0].contains("TC-DM-002") && bad[2].contains("without `evidence`") && bad[3].contains("A3 has no answer"));
        assert_eq!(p(json!({"status": "finished"})).len(), 3);

        // Words after a path or an id go to the note; words that name nothing are still refused.
        std::fs::create_dir(t.path().join("tests")).unwrap();
        let said = |e: &str| tidy(t.path(), "model", answers(Some(&json!({"acceptance": [{"id": "A1", "met": true, "evidence": [e], "note": "n"}]})))).remove(0);
        assert_eq!((said("a.c test it_works (all)").evidence, said("a.c test it_works (all)").note), (vec!["a.c".to_string()], "n; a.c: test it_works (all)".to_string()));
        assert_eq!(said("TC-DM-001, run by hand").evidence, ["TC-DM-001"]);
        // An element may be given by its qualified name, as the items' texts give it.
        assert_eq!(said("T::x (the design)").evidence, ["T::x"]);
        // A test by its name is in its file.
        std::fs::write(t.path().join("tests/test_a.py"), "").unwrap();
        for name in ["tests.test_a.Case.test_b", "tests/test_a.py::Case::test_b"] {
            let a = said(name);
            assert!(a.evidence == ["tests/test_a.py"] && a.note.contains(name), "{a:?}");
        }
        assert_eq!(said("tests.test_c.Case.test_b").evidence, ["tests.test_c.Case.test_b"], "no such file: it is reported");
        assert_eq!((target(t.path(), "model", "T::x"), target(t.path(), "model", "T::y")), (Some(json!({"path": "repo:model/T/x.md"})), None));
        assert!(!exists(t.path(), "model", "T::y") && !exists(t.path(), "model", "..::a"));
        for e in ["tests it_works, it_stops", "b.c test it_works", "a.c"] {
            assert_eq!((said(e).evidence, said(e).note), (vec![e.to_string()], "n".to_string()));
        }

        let a = answers(Some(&good));
        let message = format!("PI: x\n\n{}\n\n{}Hobsmith-Item: PI\n", report(&c, &a), trailer(&a));
        assert!(message.contains("- A3: not met. no clock here. (It is fast)"), "{message}");
        let front = |acceptance: &Value, evidence: Value| json!({"acceptance": acceptance, "evidence": evidence});
        let settled = |given: bool| settle(&front(&fields["acceptance"], json!([{"path": "old"}])), &message, "abc1234", t.path(), "model", given);
        let unmet = json!({"commit": "abc1234", "criterion": "A3", "rationale": "no clock here"});
        assert_eq!(settled(true), [json!({"path": "old"}), json!({"commit": "abc1234"}), json!({"ref": "TC-DM-001", "criterion": "A1"}), json!({"path": "repo:a.c", "criterion": ["A1", "A2"]}), unmet.clone()]);
        // Where Syscribe refuses what the author gave, the commit stands for it.
        assert_eq!(settled(false), [json!({"path": "old"}), json!({"commit": "abc1234", "criterion": ["A1", "A2"]}), unmet]);
        let silent = settle(&front(&fields["acceptance"], Value::Null), "PI: x\n", "abc1234", t.path(), "model", true);
        assert_eq!(silent.len(), 4);
        assert!(silent[1]["rationale"].as_str().unwrap().contains("no answer"));
    }

    #[test]
    fn a_new_text_withdraws_criteria_and_rewords_none() {
        let front = json!({"acceptance": [{"id": "A1", "text": "one"}, {"id": "A2", "text": "two"}], "evidence": null});
        assert_eq!(rewritten(&front, "Only a text.", "abc1234"), ("Only a text.".to_string(), json!({})));
        let (text, fields) = rewritten(&front, "Do less.\n\nAcceptance:\n\n- A1: one\n- A2: two, but smaller\n\nMind the gap.", "abc1234");
        assert_eq!(text, "Do less.\n\nMind the gap.");
        assert_eq!(fields["acceptance"], json!([{"id": "A1", "text": "one"}, {"id": "A2", "text": "two"}, {"id": "A3", "text": "two, but smaller"}]));
        assert_eq!(fields["evidence"][0]["criterion"], json!(["A2"]));
        let now = item_text(&json!({"doc": text, "frontmatter": fields}));
        assert!(now.ends_with("Acceptance:\n\n- A1: one\n- A3: two, but smaller"), "{now}");
        // Again: the withdrawn one stays withdrawn, and its id is not used again.
        let (_, again) = rewritten(&fields, "Acceptance:\n- A1: one\n- A2: two", "def5678");
        assert_eq!(again["acceptance"][3], json!({"id": "A4", "text": "two"}));
        assert_eq!(active(&again).iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["A1", "A4"]);
    }
}
