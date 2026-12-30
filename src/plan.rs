//! One planning round for a goal (ADR-SMT-012, ADR-SMT-021): a planning agent proposes the next
//! work items; Hobsmith checks the proposal, writes it as one change with every item held at
//! `blocked`, and asks the owner on the goal to approve it. Nothing starts until they do.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::Config;
use crate::model::{ModelClient, Op};

/// The marker Hobsmith puts in a planned item's body, naming the question that holds it.
pub const APPROVAL_MARKER: &str = "Waits on the owner's approval of the plan:";

/// What the text of an item says when the planner or the scout proposed it.
pub const PLAN_MARKER: &str = "Proposed by Hobsmith's planning step";
pub const SCOUT_MARKER: &str = "Proposed by Hobsmith's scout";

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Proposed {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub body: String,
    #[serde(default, deserialize_with = "one_or_more")]
    pub after: Vec<String>,
    /// The paths the item will write, if narrower than its kind's (ADR-SMT-022).
    #[serde(default, deserialize_with = "one_or_more")]
    pub writes: Vec<String>,
    /// What must be there before the item can start: paths of the repository, or ids of model
    /// elements. Checked, so that an item is not planned on something that does not exist.
    #[serde(default, deserialize_with = "one_or_more")]
    pub needs: Vec<String>,
    /// What can be seen to hold when the item is done (ADR-SMT-038).
    #[serde(default, deserialize_with = "one_or_more")]
    pub acceptance: Vec<String>,
    /// What the result has to have: paths or patterns of files it adds or changes, and ids that its files name
    /// (ADR-SMT-047).
    #[serde(default, deserialize_with = "one_or_more")]
    pub makes: Vec<String>,
    /// `low`, `normal` or `high`, if not normal (ADR-SMT-035).
    #[serde(default)]
    pub priority: Option<String>,
}

/// A list, or one text in place of a list with one entry.
fn one_or_more<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Texts {
        One(String),
        More(Vec<String>),
    }
    Ok(match Option::<Texts>::deserialize(d)? {
        None => vec![],
        Some(Texts::One(s)) => vec![s],
        Some(Texts::More(v)) => v,
    })
}

/// Check a proposal (REQ-SMT-022): every item names a work kind that exists and is not itself
/// planned, keys and names are unique and new, dependencies name proposed items, no cycle.
/// `existing_ids` are work items already planned under the goal: an item may depend on them.
pub fn check_proposal(cfg: &Config, items: &[Proposed], existing_names: &[String], existing_ids: &[String], max: usize) -> Vec<String> {
    let mut p = Vec::new();
    for it in items {
        for w in &it.writes {
            if let Err(e) = globset::Glob::new(w) {
                p.push(format!("item `{}`: `writes` pattern `{w}`: {e}", it.key));
            }
        }
        for m in it.makes.iter().filter(|m| crate::complete::is_path(m)) {
            if let Err(e) = globset::Glob::new(m) {
                p.push(format!("item `{}`: `makes` pattern `{m}`: {e}", it.key));
            }
        }
    }
    if items.is_empty() || items.len() > max {
        p.push(format!("propose between 1 and {max} items; got {}", items.len()));
    }
    let keys: BTreeSet<&str> = items.iter().map(|i| i.key.as_str()).collect();
    if keys.len() != items.len() {
        p.push("item keys are not unique".into());
    }
    let mut names = BTreeSet::new();
    for i in items {
        if i.key.trim().is_empty() || i.name.trim().is_empty() || i.body.trim().is_empty() {
            p.push(format!("item `{}` lacks a key, name or body", i.key));
        }
        if !names.insert(i.name.trim().to_lowercase()) || existing_names.iter().any(|n| n.trim().eq_ignore_ascii_case(i.name.trim())) {
            p.push(format!("item `{}` duplicates the name \"{}\"", i.key, i.name));
        }
        match cfg.kinds.kind.get(&i.kind) {
            None => p.push(format!("item `{}` names kind `{}`, which is not defined", i.key, i.kind)),
            Some(k) if k.planner.is_some() => p.push(format!("item `{}` names kind `{}`, which is a goal kind, not work", i.key, i.kind)),
            _ => {}
        }
        if i.acceptance.iter().all(|a| a.trim().is_empty()) {
            p.push(format!("item `{}` has no `acceptance`: list each thing that can be seen to hold when it is done", i.key));
        }
        // What is urgent is for the owner or a rule of theirs to say.
        if let Some(w) = i.priority.as_deref().filter(|w| !["low", "medium", "normal", "high"].contains(w)) {
            p.push(format!("item `{}` has priority `{w}`; use low, medium or high", i.key));
        }
        for n in &i.needs {
            if !is_there(cfg, n) {
                p.push(format!("item `{}` needs `{n}`, which is neither a path of the repository nor the id of a model element; if another item makes it, name that item in `after`", i.key));
            }
        }
        for a in &i.after {
            if !keys.contains(a.as_str()) && !existing_ids.iter().any(|e| e == a) {
                p.push(format!("item `{}` depends on `{a}`, which is neither a proposed item nor an existing one", i.key));
            }
        }
    }
    if p.is_empty() && has_cycle(items) {
        p.push("the dependencies form a cycle".into());
    }
    p
}

/// Whether a path of the repository or an element of the model exists.
fn is_there(cfg: &Config, need: &str) -> bool {
    let inside = !need.starts_with('/') && !need.contains("..");
    if inside && !need.trim().is_empty() && cfg.root.join(need).exists() {
        return true;
    }
    crate::ids::exists(&cfg.model_dir(), need)
}

fn has_cycle(items: &[Proposed]) -> bool {
    // Existing items cannot depend on new ones, so only edges among new items can close a cycle.
    let deps: BTreeMap<&str, &Vec<String>> = items.iter().map(|i| (i.key.as_str(), &i.after)).collect();
    let mut state: BTreeMap<&str, u8> = BTreeMap::new(); // 1 visiting, 2 done
    fn visit<'a>(k: &'a str, deps: &BTreeMap<&'a str, &'a Vec<String>>, state: &mut BTreeMap<&'a str, u8>) -> bool {
        match state.get(k) {
            Some(1) => return true,
            Some(2) => return false,
            _ => {}
        }
        state.insert(k, 1);
        for d in deps.get(k).into_iter().flat_map(|v| v.iter()) {
            if visit(d.as_str(), deps, state) {
                return true;
            }
        }
        state.insert(k, 2);
        false
    }
    items.iter().any(|i| visit(i.key.as_str(), &deps, &mut state))
}

/// Ids for `n` new items: the first from Syscribe's `next_id`, the rest following it.
pub fn ids_from(first: &str, n: usize) -> Result<Vec<String>> {
    let (prefix, num) = first.rsplit_once('-').ok_or_else(|| anyhow::anyhow!("unexpected id {first}"))?;
    let width = num.len();
    let start: u64 = num.parse()?;
    Ok((0..n as u64).map(|k| format!("{prefix}-{:0width$}", start + k)).collect())
}

/// Write an accepted proposal as one change: the items under the goal, held at `blocked`, and
/// the approval question on the goal. Returns the new ids and the question id.
/// `by` says who proposed it, beginning with `PLAN_MARKER` or `SCOUT_MARKER`.
/// `review` is the reviewer's verdict on the proposal (ADR-SMT-025), added to the approval
/// question; empty when the kind has no review. With `approved`, the workflow approves the plan
/// itself (the owner does not reserve `plan.approve`, and the plan review passed, ADR-SMT-028 §7):
/// the question is recorded as answered by Hobsmith, with `approved` as the reason.
pub fn write_plan(client: &mut ModelClient, goal: &str, items: &[Proposed], ids: &[String], by: &str, review: &str, approved: Option<&str>) -> Result<(Vec<String>, String)> {
    let g = client.call("get_element", json!({"ref": goal, "detail": true}))?;
    let mut questions: Vec<Value> = g.pointer("/frontmatter/questions").and_then(Value::as_array).cloned().unwrap_or_default();
    let qid = format!("Q{}", questions.len() + 1);
    if ids.len() != items.len() {
        bail!("{} ids for {} items", ids.len(), items.len());
    }
    let ids = ids.to_vec();
    let id_of: BTreeMap<&str, &str> = items.iter().zip(&ids).map(|(i, id)| (i.key.as_str(), id.as_str())).collect();
    let mut ops = Vec::new();
    for (i, id) in items.iter().zip(&ids) {
        let mut fields = json!({
            "id": id, "name": i.name.trim(), "status": "blocked", "itemType": "task", "parent": goal,
            "metadata": [{"type": "Hobsmith::WorkItem", "kind": i.kind}],
        });
        if !i.writes.is_empty() {
            fields["metadata"][0]["writes"] = json!(i.writes);
        }
        if !i.makes.is_empty() {
            fields["metadata"][0]["makes"] = json!(i.makes);
        }
        if let Some(w) = i.priority.as_deref().filter(|w| ["low", "high"].contains(w)) {
            fields["priority"] = json!(w);
        }
        crate::acceptance::put(&mut fields, &i.acceptance);
        let after: Vec<&str> = i.after.iter().map(|a| id_of.get(a.as_str()).copied().unwrap_or(a.as_str())).collect();
        if !after.is_empty() {
            fields["blockedBy"] = json!(after);
        }
        let doc = format!("{}\n\n{by}.\n{APPROVAL_MARKER} {goal}#{qid}.\n", i.body.trim());
        ops.push(Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(doc) });
    }
    let list: Vec<String> = items.iter().zip(&ids).map(|(i, id)| format!("{id} {} ({})", i.name.trim(), i.kind)).collect();
    let text = format!("Approve the plan proposed by Hobsmith: {}? Answer `approve` to let these items start, or say what to change.{review}", list.join("; "));
    questions.push(match approved {
        None => json!({"id": qid, "status": "open", "answerBy": "human", "text": text, "recommended": "approve"}),
        Some(why) => json!({
            "id": qid, "status": "answered", "answerBy": "any", "text": text, "recommended": "approve",
            "answer": format!("approve. {why}"), "answeredBy": crate::model::ACTOR,
            "answeredAt": format!("{}Z", &crate::events::now_rfc3339()[..19]),
        }),
    });
    ops.push(Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(goal.into()), fields: json!({"questions": questions}), doc: None });
    client.apply_checked(&ops)?;
    Ok((ids, qid))
}

/// Write a split decided by the workflow (ADR-SMT-026, 028): `items` as new work items under
/// `parent`, each waiting on `item` (and on each other by `after`), and `text`, if given, as the
/// item's new text. Returns the new ids.
pub fn write_split(client: &mut ModelClient, item: &str, parent: Option<&str>, items: &[Proposed], ids: &[String], text: Option<&str>, head: &str) -> Result<Vec<String>> {
    // A new item with no parent achieves what the item it was split from achieves.
    let front = client.call("get_element", json!({"ref": item, "detail": true}))?["frontmatter"].take();
    let achieves = front.get("achieves").filter(|a| !a.is_null()).cloned();
    if ids.len() != items.len() {
        bail!("{} ids for {} items", ids.len(), items.len());
    }
    let id_of: BTreeMap<&str, &str> = items.iter().zip(ids).map(|(i, id)| (i.key.as_str(), id.as_str())).collect();
    let mut ops = Vec::new();
    for (i, id) in items.iter().zip(ids) {
        let mut after: Vec<&str> = i.after.iter().map(|a| id_of.get(a.as_str()).copied().unwrap_or(a.as_str())).collect();
        if !after.contains(&item) {
            after.insert(0, item);
        }
        let mut fields = json!({
            "id": id, "name": i.name.trim(), "status": "blocked", "itemType": "task",
            "metadata": [{"type": "Hobsmith::WorkItem", "kind": i.kind}],
            "blockedBy": after,
        });
        match (parent, &achieves) {
            (Some(p), _) => fields["parent"] = json!(p),
            (None, Some(a)) => fields["achieves"] = a.clone(),
            (None, None) => {}
        }
        if !i.writes.is_empty() {
            fields["metadata"][0]["writes"] = json!(i.writes);
        }
        if !i.makes.is_empty() {
            fields["metadata"][0]["makes"] = json!(i.makes);
        }
        if let Some(w) = i.priority.as_deref().filter(|w| ["low", "high"].contains(w)) {
            fields["priority"] = json!(w);
        }
        crate::acceptance::put(&mut fields, &i.acceptance);
        let doc = format!("{}\n\nSplit from {item} by Hobsmith's workflow.\n", i.body.trim());
        ops.push(Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(doc) });
    }
    if let Some(t) = text {
        let (t, fields) = crate::acceptance::rewritten(&front, t, head);
        ops.push(Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(item.into()), fields, doc: Some(format!("{}\n\nNarrowed by Hobsmith's workflow; the rest is in {}.\n", t.trim(), ids.join(", "))) });
    }
    client.apply_checked(&ops)?;
    Ok(ids.to_vec())
}

/// Begins the question whether a goal is reached (REQ-SMT-032).
const REACHED: &str = "The planner says that this goal is reached:";

/// Ask a person whether `goal` is reached, with the planner's reasons. Returns the question's id.
pub fn ask_reached(client: &mut ModelClient, goal: &str, why: &str) -> Result<String> {
    let front = client.call("get_element", json!({"ref": goal, "detail": true}))?["frontmatter"].take();
    let mut questions: Vec<Value> = front["questions"].as_array().cloned().unwrap_or_default();
    let last = questions.iter().filter_map(|q| q["id"].as_str()?.strip_prefix('Q')?.parse::<u32>().ok()).max().unwrap_or(0);
    let id = format!("Q{}", last + 1);
    let text = format!("{REACHED} {} Answer `yes` to close the goal, or say what is still missing.", why.trim());
    questions.push(json!({"id": id, "status": "open", "answerBy": "human", "text": text}));
    client.apply_checked(&[Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(goal.into()), fields: json!({"questions": questions}), doc: None }])?;
    Ok(id)
}

/// What a person last answered on whether a goal is reached: whether it is, and the words.
pub fn said_reached(front: &Value) -> Option<(bool, String)> {
    let q = front["questions"].as_array()?.iter().rev().find(|q| q["text"].as_str().is_some_and(|t| t.starts_with(REACHED)))?;
    let answer = q["answer"].as_str().filter(|_| q["status"] == "answered")?;
    Some((is_approval(answer), answer.to_string()))
}

/// Close the goals that a person says are reached: `done`, with their word as the evidence of what the goal asks. Returns those
/// closed; one that Syscribe does not let be closed stays as it is, and `actions` says so.
pub fn close_reached(client: &mut ModelClient, head: &str) -> Result<Vec<String>> {
    let marked = client.call("list_by_type", json!({"type": "PlanningItem", "metadata": ["Hobsmith::WorkItem"], "limit": 10000}))?;
    let ids: Vec<String> = marked["items"].as_array().into_iter().flatten().filter(|e| e["status"] != "done").filter_map(|e| e["id"].as_str().map(str::to_string)).collect();
    let mut closed = Vec::new();
    for id in ids {
        let front = client.call("get_element", json!({"ref": id, "detail": true}))?["frontmatter"].take();
        let Some((true, words)) = said_reached(&front).filter(|_| front["status"] == "todo") else { continue };
        let mut evidence = front["evidence"].as_array().cloned().unwrap_or_default();
        let open: Vec<String> = crate::acceptance::unproved(&front);
        let mut entry = json!({"commit": head, "rationale": format!("Reached, by a person's word: {words}")});
        if !open.is_empty() {
            entry["criterion"] = json!(open);
        }
        evidence.push(entry);
        let update = |fields: Value| Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(id.clone()), fields, doc: None };
        if client.apply_checked(&[update(json!({"evidence": evidence})), update(json!({"status": "done"}))]).is_ok() {
            closed.push(id);
        }
    }
    Ok(closed)
}

/// Is this answer an approval?
pub fn is_approval(answer: &str) -> bool {
    let a = answer.trim().to_lowercase();
    a.starts_with("approve") || a == "yes" || a.starts_with("yes,") || a.starts_with("yes ")
}

/// The question a planned item waits on, from its body.
pub fn approval_of(body: &str) -> Option<(String, String)> {
    let line = body.lines().find(|l| l.starts_with(APPROVAL_MARKER))?;
    let r = line[APPROVAL_MARKER.len()..].trim().trim_end_matches('.');
    let (item, q) = r.split_once('#')?;
    Some((item.to_string(), q.to_string()))
}

/// Move waiting items to `todo` once their plan, if they come from one, is approved and every item they wait on is done
/// (ADR-SMT-012: computed from the model, so running it twice changes nothing). Returns the ids
/// it released and those whose plan was answered with something other than an approval.
pub fn release_approved(client: &mut ModelClient) -> Result<(Vec<String>, Vec<String>)> {
    let marked = client.call("list_by_type", json!({"type": "PlanningItem", "metadata": ["Hobsmith::WorkItem"], "limit": 10000}))?;
    let ids: Vec<String> = marked
        .get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|e| e.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    let (mut released, mut refused) = (Vec::new(), Vec::new());
    for id in ids {
        let e = client.call("get_element", json!({"ref": id, "detail": true}))?;
        if e.get("status").and_then(Value::as_str) != Some("blocked") {
            continue;
        }
        let doc = e.get("doc").and_then(Value::as_str).unwrap_or_default();
        // An item from a plan waits for the plan's approval; an item the owner wrote waits only
        // on the items it names in `blockedBy`.
        if let Some((goal, q)) = approval_of(doc) {
            let qs = client.questions(&goal)?;
            let Some(question) = qs.get("questions").and_then(Value::as_array).into_iter().flatten().find(|x| x.get("id").and_then(Value::as_str) == Some(q.as_str())) else {
                continue;
            };
            if question.get("status").and_then(Value::as_str) != Some("answered") {
                continue;
            }
            if !is_approval(question.get("answer").and_then(Value::as_str).unwrap_or_default()) {
                refused.push(id);
                continue;
            }
        }
        let deps: Vec<String> = e.pointer("/frontmatter/blockedBy").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
        // A blocked item outside a plan with nothing named to wait on is blocked for a reason
        // Hobsmith cannot see: it stays as it is.
        if deps.is_empty() && approval_of(doc).is_none() {
            continue;
        }
        let mut all_done = true;
        for d in &deps {
            if client.work_item(d)?.status != "done" {
                all_done = false;
            }
        }
        if all_done {
            let mut fields = json!({"status": "todo"});
            if !deps.is_empty() {
                fields["blockedBy"] = Value::Null;
            }
            client.apply_checked(&[Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(id.clone()), fields, doc: None }])?;
            released.push(id);
        }
    }
    Ok((released, refused))
}

/// Read the planning agent's result file.
pub fn read_proposal(result: &Value) -> Result<Vec<Proposed>> {
    match result.get("status").and_then(Value::as_str) {
        Some("finished") => Ok(serde_json::from_value(result.get("items").cloned().unwrap_or(Value::Null))?),
        Some(other) => bail!("the planning step ended `{other}`: {}", result.get("reason").and_then(Value::as_str).unwrap_or("no reason given")),
        None => bail!("the result file has no status"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_text_stands_for_a_list_of_one() {
        let v = json!({"status": "finished", "items": [{"key": "a", "name": "n", "kind": "code", "body": "b", "acceptance": "it is there", "after": null, "needs": ["x", "y"]}]});
        let i = &read_proposal(&v).unwrap()[0];
        assert_eq!((i.acceptance.len(), i.after.len(), i.needs.len(), i.writes.len()), (1, 0, 2, 0));
    }

    fn cfg() -> Config {
        let t = tempfile::tempdir().unwrap();
        crate::init::init(t.path(), "Demo", "DM").unwrap();
        let c = Config::load(t.path()).unwrap();
        std::mem::forget(t);
        c
    }

    fn p(key: &str, kind: &str, after: &[&str]) -> Proposed {
        Proposed { key: key.into(), name: format!("item {key}"), kind: kind.into(), body: "do it".into(), writes: vec![], makes: vec![], needs: vec![], acceptance: vec!["it is there".into()], priority: None, after: after.iter().map(|s| s.to_string()).collect() }
    }

    #[test]
    fn good_proposal_passes() {
        assert!(check_proposal(&cfg(), &[p("a", "model-work", &[]), p("b", "model-work", &["a", "PI-DM-007"])], &[], &["PI-DM-007".into()], 8).is_empty());
    }

    #[test]
    fn bad_proposals_are_named() {
        let c = cfg();
        let msgs = |items: &[Proposed]| check_proposal(&c, items, &["Item A".into()], &[], 2).join(" | ");
        assert!(msgs(&[]).contains("between 1 and 2"));
        assert!(msgs(&[Proposed { acceptance: vec![" ".into()], ..p("x", "model-work", &[]) }]).contains("has no `acceptance`"));
        assert!(msgs(&[p("x", "nope", &[])]).contains("not defined"));
        assert!(msgs(&[p("x", "goal", &[])]).contains("goal kind"));
        assert!(msgs(&[p("x", "model-work", &["y"])]).contains("neither a proposed item"));
        assert!(msgs(&[p("a", "model-work", &[])]).contains("duplicates"));
        assert!(msgs(&[p("x", "model-work", &["z"]), p("z", "model-work", &["x"])]).contains("cycle"));
    }

    #[test]
    fn what_an_item_needs_must_exist() {
        let c = cfg();
        let need = |n: &str| check_proposal(&c, &[Proposed { makes: vec![], needs: vec![n.into()], ..p("x", "model-work", &[]) }], &[], &[], 2);
        assert!(need("hobsmith/kinds.toml").is_empty());
        assert!(need("src/importer.rs").join("").contains("needs `src/importer.rs`"));
        assert!(!need("ADR-DM-404").is_empty() && !need("../x").is_empty());
        std::fs::write(c.model_dir().join("Decisions/ADR-DM-001.md"), "---\nid: ADR-DM-001\n---\n").unwrap();
        assert!(need("ADR-DM-001").is_empty());
    }

    #[test]
    fn ids_follow_the_first() {
        assert_eq!(ids_from("PI-EX-009", 3).unwrap(), vec!["PI-EX-009", "PI-EX-010", "PI-EX-011"]);
    }

    #[test]
    fn approval_marker_and_answers() {
        let body = format!("Text.\n\n{APPROVAL_MARKER} PI-EX-001#Q2.\n");
        assert_eq!(approval_of(&body), Some(("PI-EX-001".into(), "Q2".into())));
        assert!(is_approval("Approved."));
        assert!(is_approval("yes, go"));
        assert!(!is_approval("no, split item 2"));
    }
}
