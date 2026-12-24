//! Talking to a running Hobsmith (ADR-SMT-034): an inbox of small files in the product's state
//! folder for the owner's decisions, and one file that says whether to pause or stop. The driving
//! process applies the inbox within a second or so, while agents work; without one, the command
//! applies the decision itself. Every front end writes here, so the rules are in one place.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::Config;
use crate::drive::{REVIEWER_ASKS, accept_merged_adrs, checkout, commit_model_files, follow_up_findings, record_merged, review_pending};
use crate::journal::Journal;
use crate::model::{ModelClient, Op};
use crate::priority::Priority;
use crate::walk::{Walk, result_ref};
use crate::workspace::git;

/// A decision of the owner's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
pub enum Decision {
    /// Answer an open question of an element.
    Answer { item: String, question: String, text: String, by: String },
    /// Merge an item's held result and mark the item done.
    Accept { item: String, by: String },
    /// Start a task now (ADR-SMT-036).
    Task { task: String, by: String },
    /// Say how pressing an item is.
    Priority { item: String, priority: Priority, by: String },
    /// Give a held result back to its author with notes.
    SendBack { item: String, text: String, by: String },
    /// Add a note to an item's text; a run that is under way takes it up after its current step.
    Note { item: String, text: String, by: String },
}

/// What the driving process was told to do with its runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Finish the current step of each run, start nothing, and wait to be resumed.
    Pause,
    /// Finish the current step of each run, then end.
    Stop,
}

/// What became of a decision, for the command that sent it.
#[derive(Debug, Serialize, Deserialize)]
pub struct Reply {
    pub ok: bool,
    pub text: String,
}

fn mode_path(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("control.json")
}

pub fn mode(cfg: &Config) -> Option<Mode> {
    serde_json::from_slice(&std::fs::read(mode_path(cfg)).ok()?).ok()
}

pub fn set_mode(cfg: &Config, m: Option<Mode>) -> Result<()> {
    let p = mode_path(cfg);
    match m {
        Some(m) => write_whole(&p, &serde_json::to_vec(&m)?),
        None => match std::fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        },
    }
}

/// Whether runs are to stop at the next step.
pub fn halted(cfg: &Config) -> bool {
    mode(cfg).is_some()
}

/// Write a file so that a reader never sees part of it.
fn write_whole(p: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::create_dir_all(p.parent().context("no folder")?)?;
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, p).with_context(|| format!("writing {}", p.display()))
}

fn inbox(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("inbox")
}

fn waiting(cfg: &Config) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(inbox(cfg)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    v.sort();
    v
}

/// How many decisions wait to be applied.
pub fn pending(cfg: &Config) -> usize {
    waiting(cfg).len()
}

/// Put a decision in the inbox. Returns where its reply will be.
pub fn send(cfg: &Config, d: &Decision) -> Result<PathBuf> {
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
    let p = inbox(cfg).join(format!("{at:024}-{}.json", std::process::id()));
    write_whole(&p, &serde_json::to_vec_pretty(d)?)?;
    Ok(p.with_extension("reply"))
}

/// Wait for the reply to a decision; none when the time runs out, and the decision stays queued.
pub fn wait_reply(p: &Path, most: Duration) -> Option<Reply> {
    let start = Instant::now();
    while start.elapsed() < most {
        if let Ok(b) = std::fs::read(p) {
            let _ = std::fs::remove_file(p);
            return serde_json::from_slice(&b).ok();
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}

/// Carry out a decision of the owner's: here when no Hobsmith process works on the product, else through
/// the inbox of the one that does.
pub fn decide(cfg: &Config, d: &Decision, most: Duration) -> Result<Reply> {
    if let Ok(_lock) = crate::lock::acquire(cfg) {
        return Ok(Reply { ok: true, text: apply(cfg, &Journal::open(&cfg.journal_path())?, d)? });
    }
    let at = send(cfg, d)?;
    Ok(wait_reply(&at, most).unwrap_or_else(|| Reply { ok: true, text: "queued: the running Hobsmith has not answered yet; it applies the decision when it can".into() }))
}

/// Apply every decision in the inbox, in order. Only for the process that holds the product's lock.
/// One that fails is answered with the reason and not tried again.
pub fn apply_inbox(cfg: &Config, journal: &Journal, say: &dyn Fn(&str)) -> Result<usize> {
    let all = waiting(cfg);
    for p in &all {
        let reply = match std::fs::read(p).map_err(anyhow::Error::from).and_then(|b| Ok(serde_json::from_slice::<Decision>(&b)?)) {
            Ok(d) => match apply(cfg, journal, &d) {
                Ok(text) => Reply { ok: true, text },
                Err(e) => Reply { ok: false, text: format!("{e:#}") },
            },
            Err(e) => Reply { ok: false, text: format!("this decision cannot be read: {e:#}") },
        };
        say(&format!("owner: {}{}", if reply.ok { "" } else { "not applied: " }, reply.text));
        write_whole(&p.with_extension("reply"), &serde_json::to_vec(&reply)?)?;
        std::fs::remove_file(p)?;
    }
    Ok(all.len())
}

/// Apply one decision, while holding the product's lock. Returns what was done.
pub fn apply(cfg: &Config, journal: &Journal, d: &Decision) -> Result<String> {
    if let Decision::Task { task, by } = d {
        let started = crate::task::start(cfg, task, by)?;
        journal.event("decision", None, json!({"decision": d}));
        return if started { Ok(format!("task `{task}` is started")) } else { bail!("task `{task}` is still on its way") };
    }
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let (item, done) = match d {
        Decision::Task { .. } => unreachable!("handled above"),
        Decision::Answer { item, question, text, by } => (item, answer(cfg, &mut client, item, question, text, by)?),
        Decision::Accept { item, by } => (item, accept(cfg, journal, &mut client, item, by)?),
        Decision::Priority { item, priority, by } => (item, prioritise(cfg, &mut client, item, *priority, by)?),
        Decision::SendBack { item, text, by } => (item, send_back(cfg, &mut client, item, text, by)?),
        Decision::Note { item, text, by } => (item, note(cfg, &mut client, item, text, by)?),
    };
    journal.event("decision", Some(item), json!({"decision": d, "result": done}));
    Ok(done)
}

fn questions(client: &mut ModelClient, item: &str) -> Result<Vec<Value>> {
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    Ok(e.pointer("/frontmatter/questions").and_then(Value::as_array).cloned().unwrap_or_default())
}

fn answer(cfg: &Config, client: &mut ModelClient, item: &str, q: &str, text: &str, by: &str) -> Result<String> {
    let _checkout = checkout(client)?;
    let all = questions(client, item)?;
    let open = |q: &Value| q["status"].as_str() == Some("open");
    let Some(found) = all.iter().find(|x| x["id"].as_str() == Some(q)) else {
        let names: Vec<&str> = all.iter().filter(|x| open(x)).filter_map(|x| x["id"].as_str()).collect();
        bail!("{item} has no question {q}{}", if names.is_empty() { String::new() } else { format!("; open: {}", names.join(", ")) });
    };
    if !open(found) {
        bail!("{item}#{q} is already {}", found["status"].as_str().unwrap_or("closed"));
    }
    write_answer(cfg, item, q, text, by)?;
    client.reload()?;
    commit_model_files(&cfg.root, client, item, &[], &format!("{item}#{q}: answered by {by}"))?;
    Ok(format!("{item}#{q} is answered"))
}

/// Answers for a person are reserved to Syscribe's command-line tool.
fn write_answer(cfg: &Config, item: &str, q: &str, text: &str, by: &str) -> Result<()> {
    let out = std::process::Command::new("syscribe")
        .arg("-m")
        .arg(cfg.model_dir())
        .args(["set", item, "question.answer", q, &format!("text={text}"), &format!("by={by}"), "--as-human"])
        .output()?;
    if !out.status.success() {
        bail!("answering {item}#{q}: {}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

/// The held result of an item: its branch and commit.
fn held(cfg: &Config, item: &str) -> Result<(String, String)> {
    if crate::lock::running(item) {
        bail!("{item} is running; decide on its result when it has one");
    }
    let branch = review_pending(&cfg.root, item).with_context(|| format!("{item} has no result waiting on a branch hobsmith/{item}"))?;
    let commit = git(&cfg.root, &["rev-parse", &branch])?;
    Ok((branch, commit))
}

/// Close what the reviewer asked the owner about a result, now that the owner has decided on it.
fn answer_reviewer(cfg: &Config, client: &mut ModelClient, item: &str, text: &str, by: &str) -> Result<()> {
    let asked = format!("{REVIEWER_ASKS} {item}");
    let open: Vec<String> = questions(client, item)?
        .iter()
        .filter(|q| q["status"].as_str() == Some("open") && q["text"].as_str().is_some_and(|t| t.starts_with(&asked)))
        .filter_map(|q| q["id"].as_str().map(str::to_string))
        .collect();
    for q in &open {
        write_answer(cfg, item, q, text, by)?;
    }
    if !open.is_empty() {
        client.reload()?;
        commit_model_files(&cfg.root, client, item, &[], &format!("{item}: {} answered by {by}'s decision on its result", open.join(", ")))?;
    }
    Ok(())
}

/// The note goes into the item's text, with who gave it and when: the reviewers judge by that text, so they
/// know what was asked for later as well.
fn note(cfg: &Config, client: &mut ModelClient, item: &str, text: &str, by: &str) -> Result<String> {
    let _checkout = checkout(client)?;
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    if e["type"] != "PlanningItem" {
        bail!("{item} is no work item");
    }
    if e["status"] == "done" {
        bail!("{item} is done; what is still to be changed is an item of its own");
    }
    let running = crate::lock::running(item);
    if !running && review_pending(&cfg.root, item).is_some() {
        bail!("{item} has a result that waits for you; `hobsmith send-back {item}` gives it back with your notes");
    }
    let doc = format!("{}\n\n**Note of {by}, {}:** {}\n", e["doc"].as_str().unwrap_or_default().trim_end(), crate::events::today(), text.trim());
    client.apply_checked(&[Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(item.into()), fields: json!({}), doc: Some(doc) }])?;
    client.reload()?;
    commit_model_files(&cfg.root, client, item, &[], &format!("{item}: a note of {by}"))?;
    let whole = crate::acceptance::item_text(&client.call("get_element", json!({"ref": item, "detail": true}))?);
    let told = crate::live::tell(
        item,
        &format!(
            "A note of {by} on the item that you are working on. It stands in the item's text now, and comes first where it differs from what you were asked before:\n\n{}\n\nGo on with your work with it. Bring what you have done already in line with it, and your result file too.",
            text.trim()
        ),
        &whole,
    );
    let when = match (told, running) {
        (true, _) => "its author is told now, and has it with the next step",
        (false, true) => "its author gets it after the current step",
        (false, false) => "it counts when the item runs",
    };
    Ok(format!("the note is in the text of {item}; {when}"))
}

fn prioritise(cfg: &Config, client: &mut ModelClient, item: &str, priority: Priority, by: &str) -> Result<String> {
    let _checkout = checkout(client)?;
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    if e["status"] == "done" {
        bail!("{item} is done");
    }
    let mut metadata = e.pointer("/frontmatter/metadata").cloned().unwrap_or(Value::Null);
    let mark = metadata.as_array_mut().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem").and_then(Value::as_object_mut).with_context(|| format!("{item} is not a work item"))?;
    // Where it stood before Syscribe had a field for it.
    mark.remove("priority");
    client.apply_checked(&[Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(item.into()), fields: json!({"metadata": metadata, "priority": priority}), doc: None }])?;
    commit_model_files(&cfg.root, client, item, &[], &format!("{item}: priority {} by {by}", priority.as_str()))?;
    Ok(format!("{item} has priority {}", priority.as_str()))
}

fn accept(cfg: &Config, journal: &Journal, client: &mut ModelClient, item: &str, by: &str) -> Result<String> {
    let (branch, commit) = held(cfg, item)?;
    let fork = git(&cfg.root, &["merge-base", "HEAD", &commit])?;
    let kind = client.work_item(item)?.kind;
    let names = kind.as_deref().map(|k| crate::merge::checks_of(cfg, k)).unwrap_or_default();
    crate::merge::merge_checked(cfg, client, item, &branch, &fork, &names, &mut |_| {}).with_context(|| format!("{item} is not merged; `hobsmith send-back {item}` gives it to its author to resolve"))?;
    {
        let _checkout = checkout(client)?;
        client.reload()?;
        answer_reviewer(cfg, client, item, "Accepted: the result is merged.", by)?;
    }
    let mut notes = vec![format!("{item} is merged")];
    if !cfg.project.owner.reserves("adr.accept") {
        let adrs = accept_merged_adrs(cfg, client, &fork, &branch, item)?;
        if !adrs.is_empty() {
            notes.push(format!("accepted {}", adrs.join(", ")));
        }
    }
    if let Some(id) = follow_up_findings(cfg, journal, client, item, &journal.last_findings(item)?)? {
        notes.push(format!("its open findings are in {id}"));
    }
    let _checkout = checkout(client)?;
    if let Some(d) = record_merged(cfg, client)?.iter().find(|d| d.item == item) {
        notes.push(if d.again { "it is done for this time" } else { "it is done" }.into());
    }
    Ok(notes.join("; "))
}

fn send_back(cfg: &Config, client: &mut ModelClient, item: &str, text: &str, by: &str) -> Result<String> {
    let (branch, commit) = held(cfg, item)?;
    let w = client.work_item(item)?;
    let kind_name = w.kind.with_context(|| format!("{item} names no task kind"))?;
    let kind = cfg.kinds.kind.get(&kind_name).with_context(|| format!("kind `{kind_name}` is not defined"))?;
    let graph = crate::workflow::graph_of(cfg, kind).context("the kind has no workflow")?;
    let start = graph.lead_name().context("the workflow has no agent")?;
    {
        let _checkout = checkout(client)?;
        answer_reviewer(cfg, client, item, &format!("Sent back: {text}"), by)?;
    }
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let body = crate::acceptance::item_text(&e);
    let base = git(&cfg.root, &["rev-parse", &format!("{commit}^")])?;
    let mut walk = Walk::new(item, &kind_name, &body, &base, start);
    walk.highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix);
    walk.current = Some(commit.clone());
    walk.last_findings = format!("- [blocking] from the owner: {text}");
    walk.restart(start, "The owner sent your result back.");
    walk.granted = true;
    git(&cfg.root, &["update-ref", &result_ref(item), &commit])?;
    git(&cfg.root, &["update-ref", &format!("refs/hobsmith/superseded/{item}"), &commit])?;
    walk.save(cfg)?;
    git(&cfg.root, &["branch", "--quiet", "-D", &branch])?;
    Ok(format!("{item} goes back to its author, on top of its result"))
}

/// Refuse the owner's commands to an agent. It keeps an agent from deciding on its own work by
/// mistake; an agent that runs unconfined as the same user could still get round it.
pub fn refuse_agents() -> Result<()> {
    if std::env::var_os(crate::sandbox::AGENT_ENV).is_some() {
        bail!("this command is the owner's; an agent may not use it");
    }
    Ok(())
}
