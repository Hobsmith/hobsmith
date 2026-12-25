//! Tasks (ADR-SMT-036): small workflow graphs of scripts, judging agents, actions and other tasks,
//! that belong to no work item. The verdict of each node picks the next. A task changes nothing in
//! the product itself: what it finds becomes a work item, which is built and reviewed like any other.
//!
//! Where a task is, is kept in the state folder. It runs in stretches: one without an agent takes no
//! agent's place, and at an agent's node the task waits until there is one.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::config::{Config, GapWrite, Schedule, Task, parse_duration};
use crate::drive::{ReviewSubject, checkout, commit_model_files, read_outputs, references, run_review, scout_goal, skills_for};
use crate::gaps::elements;
use crate::journal::Journal;
use crate::local::Local;
use crate::message;
use crate::model::{ModelClient, Op};
use crate::priority::Priority;
use crate::workflow::{Edge, Node, PERSON, Sort, Workflow};
use crate::workspace::{Workspace, git};

/// The actions of a task.
pub const ACTIONS: &[&str] = &[
    "hobsmith:write-item", // write the work item of the node's `write`, with what led here
    "hobsmith:gaps",       // apply the gap rules
    "hobsmith:scout",      // send the goal's scout
    "hobsmith:trial",      // try the reviewer on a merged result (`trial.rs`)
    "hobsmith:findings",   // collect what reviews found, as the output `findings`; `nothing` when none is new
    "hobsmith:write-check", // write the item for a script against a mistake that came back, as an agent proposed it
    "hobsmith:record-results", // run the checks that write a report and record the verdict of each test case
    "hobsmith:reply",      // answer the message that started the task, on the channel it came by
    "hobsmith:notify",     // tell the owner, by the alarm command
];

/// What the schedule of a plugin's event does: ask what is new. Not for a task of the project.
const POLL: &str = "hobsmith:poll";

/// Begins the line of a work item that says which task wrote it.
pub const MARKER: &str = "Written by Hobsmith's task";

/// Tasks that call tasks: how deep.
const MAX_DEPTH: usize = 5;

/// One task on its way; the last one of a run's `calls` is the one that is walking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Frame {
    pub task: String,
    pub node: String,
    pub verdict: String,
    pub reason: String,
    pub visits: BTreeMap<String, u32>,
    pub path: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// What was started: a task's name, or `schedule-<name>` for a schedule that is a task by itself.
    pub name: String,
    pub by: String,
    pub calls: Vec<Frame>,
    /// Named outputs of the nodes so far (ADR-SMT-029).
    pub outputs: BTreeMap<String, String>,
    /// The end of the last command's output, or an agent's `text`, summary and findings.
    pub last: String,
    /// The last agent's whole answer.
    pub answer: Value,
    /// The event it was started for (ADR-SMT-048).
    pub incoming: Option<crate::journal::Incoming>,
    /// The action of a plugin it is about to do, or that waits for a person.
    pub deed: Option<i64>,
}

fn folder(cfg: &Config) -> PathBuf {
    cfg.state_dir().join("tasks")
}

impl State {
    fn path(cfg: &Config, name: &str) -> PathBuf {
        folder(cfg).join(format!("{name}.json"))
    }

    fn save(&self, cfg: &Config) -> Result<()> {
        std::fs::create_dir_all(folder(cfg))?;
        let p = State::path(cfg, &self.name);
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, &p).with_context(|| format!("saving {}", p.display()))
    }
}

/// The tasks that are on their way, whether a process works on them or not.
pub fn under_way(cfg: &Config) -> Vec<State> {
    let files = std::fs::read_dir(folder(cfg)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json"));
    let mut v: Vec<State> = files.filter_map(|p| serde_json::from_slice(&std::fs::read(p).ok()?).ok()).collect();
    v.sort_by(|a, b| a.name.cmp(&b.name));
    v
}

/// The task of a name: one of `[task]`, or the one a schedule's short form means.
pub fn named(cfg: &Config, name: &str) -> Option<Task> {
    cfg.kinds.task.get(name).cloned().or_else(|| short(cfg.kinds.schedule.get(name.strip_prefix("schedule-")?)?))
}

/// The task a schedule means that does not name one: a node for its `command`, `item`, `gaps` or `scout`.
fn short(s: &Schedule) -> Option<Task> {
    let mut node = BTreeMap::new();
    let write = |w: &GapWrite| Node { action: Some("hobsmith:write-item".into()), write: Some(w.clone()), ..Node::default() };
    let first = if let Some(c) = &s.command {
        let mut n = Node { run: Some(c.clone()), ..Node::default() };
        let then = match &s.on_fail {
            Some(w) => write(w),
            None => Node::action("hobsmith:notify"),
        };
        n.on.insert("fail".into(), Edge::To("fail".into()));
        node.insert("fail".to_string(), then);
        n
    } else if let Some(w) = &s.item {
        write(w)
    } else if s.event.is_some() {
        Node::action(POLL)
    } else if s.gaps {
        Node::action("hobsmith:gaps")
    } else if s.scout {
        Node::action("hobsmith:scout")
    } else {
        return None;
    };
    node.insert("start".to_string(), first);
    Some(Task { description: None, goal: s.goal.clone(), timeout: s.timeout.clone(), workflow: Workflow { start: "start".into(), node } })
}

/// Start the task of an event, once.
pub fn start_for(cfg: &Config, journal: &Journal, e: &crate::journal::Incoming) -> Result<()> {
    let t = cfg.kinds.task.get(&e.task).with_context(|| format!("there is no task `{}`", e.task))?;
    let name = format!("{}-{}", e.task, e.id);
    if !State::path(cfg, &name).exists() {
        let mut outputs = BTreeMap::from([("event".to_string(), crate::plugin::told(e))]);
        if message::channel(e).is_some() {
            outputs.insert("conversation".into(), message::before(cfg, journal, e)?);
        }
        State { name, by: e.source.clone(), calls: vec![frame(&e.task, t)], outputs, incoming: Some(e.clone()), ..State::default() }.save(cfg)?;
    }
    Ok(())
}

/// The agents a task may use, its own and those of the tasks it calls: the node and its profile.
pub fn agents_of(cfg: &Config, task: &str) -> Vec<(String, String)> {
    let (mut stack, mut seen, mut out) = (vec![task.to_string()], std::collections::BTreeSet::new(), Vec::new());
    while let Some(t) = stack.pop() {
        let Some(g) = cfg.kinds.task.get(&t).filter(|_| seen.insert(t.clone())) else { continue };
        for (n, node) in &g.workflow.node {
            stack.extend(node.task.clone());
            if let (Some(_), Some(p)) = (&node.role, &node.profile) {
                out.push((n.clone(), p.clone()));
            }
        }
    }
    out
}

/// Start a task. False when it is still on its way from before.
pub fn start(cfg: &Config, name: &str, by: &str) -> Result<bool> {
    let t = named(cfg, name).with_context(|| format!("there is no task `{name}`{}", if cfg.kinds.task.is_empty() { String::new() } else { format!("; tasks: {}", cfg.kinds.task.keys().cloned().collect::<Vec<_>>().join(", ")) }))?;
    if State::path(cfg, name).exists() {
        return Ok(false);
    }
    State { name: name.into(), by: by.into(), calls: vec![frame(name, &t)], ..State::default() }.save(cfg)?;
    Ok(true)
}

fn frame(name: &str, t: &Task) -> Frame {
    Frame { task: name.into(), node: t.workflow.start.clone(), verdict: "start".into(), ..Frame::default() }
}

/// The goal a task's work belongs to: the one it names, or the product's only open goal.
fn goal(cfg: &Config, t: &Task) -> Result<String> {
    if let Some(g) = &t.goal {
        return Ok(g.clone());
    }
    let open: Vec<(String, String)> = elements(&cfg.model_dir())
        .into_iter()
        .filter(|e| e.front["status"] != "done")
        .filter(|e| e.front["metadata"].as_array().into_iter().flatten().any(|m| m["kind"].as_str().and_then(|k| cfg.kinds.kind.get(k)).is_some_and(|k| k.planner.is_some())))
        .map(|e| (e.id.clone(), e.text("parent").to_string()))
        .collect();
    // A goal below another open one is part of it.
    let open: Vec<String> = open.iter().filter(|(_, p)| !open.iter().any(|(id, _)| id == p)).map(|(id, _)| id.clone()).collect();
    match open.as_slice() {
        [one] => Ok(one.clone()),
        [] => bail!("there is no open goal for its work; name one in `goal`"),
        many => bail!("there are several open goals ({}); name one in `goal`", many.join(", ")),
    }
}

/// What the next node of a task needs before it can run: an agent's place of this profile, and for a
/// scouting the goal to itself.
#[derive(Debug, Clone, PartialEq)]
pub enum Needs {
    Nothing,
    Place { profile: String, goal: Option<String> },
    /// A plugin's action, once it is allowed or refused.
    Deed(i64),
}

pub fn needs(cfg: &Config, s: &State) -> Needs {
    let next = s.calls.last().and_then(|f| Some((named(cfg, &f.task)?, f)));
    let Some((t, f)) = next else { return Needs::Nothing };
    let Some(n) = t.workflow.node.get(&f.node) else { return Needs::Nothing };
    if let Some(d) = s.deed {
        return Needs::Deed(d);
    }
    if n.role.is_some() {
        return Needs::Place { profile: n.profile.clone().unwrap_or_default(), goal: None };
    }
    if n.action.as_deref() == Some("hobsmith:trial")
        && let Some(profile) = crate::trial::profile(cfg)
    {
        return Needs::Place { profile, goal: None };
    }
    if n.action.as_deref() == Some("hobsmith:scout")
        && let Ok(g) = goal(cfg, &t)
        && let Some(e) = elements(&cfg.model_dir()).into_iter().find(|e| e.id == g)
        && let Some(k) = e.front["metadata"].as_array().into_iter().flatten().filter_map(|m| m["kind"].as_str()).find_map(|k| cfg.kinds.kind.get(k))
        && let Some(p) = k.scout.as_ref().and_then(|s| s.profile.clone()).or_else(|| k.planner.clone())
    {
        return Needs::Place { profile: p, goal: Some(g) };
    }
    Needs::Nothing
}

/// How a stretch of a task ended.
pub enum Stretch {
    /// The task is over, with this verdict and a word on it.
    Over(String),
    /// It goes on later: it needs a place it does not hold, or Hobsmith is paused.
    Later,
}

/// What went wrong last when a schedule asked a plugin what is new, so that the same is told once.
static WRONG: std::sync::Mutex<BTreeMap<String, String>> = std::sync::Mutex::new(BTreeMap::new());

/// Walk a task on from where it is, for as long as it needs what it holds (`have`).
pub fn walk(cfg: &Config, local: &Local, journal: &Journal, name: &str, have: &Needs, say: &mut dyn FnMut(&str)) -> Result<Stretch> {
    let mut s: State = serde_json::from_slice(&std::fs::read(State::path(cfg, name))?).with_context(|| format!("reading where task `{name}` is"))?;
    let result = stretch(cfg, local, journal, &mut s, have, say);
    if !matches!(result, Ok(Stretch::Later)) {
        let _ = std::fs::remove_file(State::path(cfg, name));
        let (verdict, text) = match &result {
            Ok(Stretch::Over(t)) => (s.calls.last().map(|f| f.verdict.clone()).unwrap_or_default(), t.clone()),
            Err(e) => ("error".into(), format!("{e:#}")),
            _ => Default::default(),
        };
        if let Some(e) = &s.incoming {
            journal.end_event(e.id, if result.is_ok() { "done" } else { "failed" })?;
        }
        // Asking what is new, every few minutes, is worth no word when nothing is, and one word when it goes wrong.
        if named(cfg, name).is_some_and(|t| t.workflow.node.values().any(|n| n.action.as_deref() == Some(POLL))) {
            let mut wrong = WRONG.lock().unwrap_or_else(|e| e.into_inner());
            match &result {
                Err(_) if wrong.get(name) == Some(&text) => return Ok(Stretch::Over(String::new())),
                Err(_) => {
                    wrong.insert(name.to_string(), text.clone());
                }
                Ok(_) => {
                    if wrong.remove(name).is_some() {
                        say(&format!("task `{name}` works again"));
                    }
                    if matches!(&result, Ok(Stretch::Over(t)) if t.is_empty()) {
                        return result;
                    }
                }
            }
        }
        journal.event("task_end", None, json!({"task": name, "verdict": verdict, "text": text, "path": s.calls.last().map(|f| f.path.clone())}));
        if result.is_err() {
            crate::notify::alarm(local, &cfg.project.product.name, "failed", "", &format!("the task `{name}` failed: {text}"));
        }
    }
    result
}

/// What a node is about to do that is written down first: the action, its input, and whether a person has to allow it.
fn deed_of(cfg: &Config, local: &Local, f: &Frame, node: &Node, s: &State) -> Result<Option<(String, Value, bool)>> {
    let Some(a) = node.action.as_deref() else { return Ok(None) };
    let who = |e: &crate::journal::Incoming| message::trusted(cfg, local, e);
    if a == message::ANSWER {
        let e = s.incoming.as_ref().context("`hobsmith:reply` answers a message, and this task was not started by one")?;
        let (name, input) = message::reply(e, &s.answer).with_context(|| format!("node `{}`", f.node))?;
        let insists = message::channel(e).and_then(|c| cfg.project.plugin.get(c)).is_some_and(|p| p.ask.iter().any(|x| x == message::REPLY));
        let ask = crate::plugin::needs_person(cfg, &name)? && (insists || !who(e));
        return Ok(Some((name, input, ask)));
    }
    if a == message::WRITE
        && let Some(e) = s.incoming.as_ref().filter(|e| message::channel(e).is_some())
    {
        let w = node.write.as_ref().with_context(|| format!("node `{}` has no `write`", f.node))?;
        return Ok(Some((a.into(), message::proposed(e, w, &s.answer).with_context(|| format!("node `{}`", f.node))?, !who(e))));
    }
    if !a.starts_with(crate::plugin::PREFIX) {
        return Ok(None);
    }
    let event = s.incoming.as_ref().map(|e| e.payload.clone()).unwrap_or_default();
    let input = node.with.iter().map(|(k, v)| Ok((k.clone(), json!(crate::plugin::fill(v, &event, &s.answer).with_context(|| format!("`{k}` of node `{}`", f.node))?)))).collect::<Result<serde_json::Map<_, _>>>()?;
    Ok(Some((a.into(), Value::Object(input), crate::plugin::needs_person(cfg, a)?)))
}

fn stretch(cfg: &Config, local: &Local, journal: &Journal, s: &mut State, have: &Needs, say: &mut dyn FnMut(&str)) -> Result<Stretch> {
    for _ in 0..200 {
        s.save(cfg)?;
        if crate::control::halted(cfg) || needs(cfg, s) != *have {
            return Ok(Stretch::Later);
        }
        let depth = s.calls.len();
        let mut f = s.calls.pop().context("the task is nowhere")?;
        let t = named(cfg, &f.task).with_context(|| format!("there is no task `{}` any more", f.task))?;
        let node = t.workflow.node.get(&f.node).with_context(|| format!("task `{}` has no node `{}`", f.task, f.node))?.clone();
        // What reaches outside, or makes work of what somebody outside wrote, is written down whole before it is done, or allowed.
        if s.deed.is_none()
            && let Some((name, input, ask)) = deed_of(cfg, local, &f, &node, s)?
        {
            let id = journal.add_deed(&s.name, &name, &input, ask)?;
            s.deed = Some(id);
            s.calls.push(f);
            s.save(cfg)?;
            if ask {
                say(&format!("task `{}`: action {id} (`{name}`) waits for you: `hobsmith approvals`", s.name));
                journal.event("deed", None, json!({"deed": id, "action": name, "status": "waiting"}));
                crate::notify::alarm(local, &cfg.project.product.name, "person", "", &format!("action {id}, `{}`, waits for your approval", name.trim_start_matches(crate::plugin::PREFIX)));
            }
            return Ok(Stretch::Later);
        }
        if let Some(id) = s.deed {
            let d = journal.deed(id)?.with_context(|| format!("action {id} is not in the journal"))?;
            if d.status == "waiting" {
                s.calls.push(f);
                return Ok(Stretch::Later);
            }
        }
        let visit = {
            let v = f.visits.entry(f.node.clone()).or_insert(0);
            *v += 1;
            *v
        };
        if let Some(l) = node.limit.as_ref().filter(|l| visit > l.visits) {
            f.path.push(format!("{}: limit", f.node));
            (f.verdict, f.reason) = ("limit".into(), format!("`{}` reached its limit of {} visit(s)", f.node, l.visits));
            f.node = l.on.clone();
            if f.node == PERSON {
                return Ok(Stretch::Over(person(cfg, local, journal, s, f)));
            }
            s.calls.push(f);
            continue;
        }
        if let Some(other) = &node.task {
            if depth >= MAX_DEPTH {
                bail!("tasks call each other more than {MAX_DEPTH} deep");
            }
            let o = named(cfg, other).with_context(|| format!("there is no task `{other}`"))?;
            say(&format!("task `{}`: `{}` calls task `{other}`", f.task, f.node));
            s.calls.push(f);
            s.calls.push(frame(other, &o));
            continue;
        }
        let facts = facts(cfg, &f, &node, visit)?;
        let sort = node.sort().map_err(|e| anyhow::anyhow!("node `{}`: {e}", f.node))?;
        let (verdict, reason) = match sort {
            Sort::Command => command(cfg, &t, &f, &node, &facts, s)?,
            Sort::Agent => agent(cfg, local, journal, &t, &f, &node, facts, s, say)?,
            Sort::Action => act(cfg, local, journal, &t, &f, &node, s, say)?,
            _ => bail!("node `{}` is not of a sort a task has", f.node),
        };
        if verdict == ASK_AGAIN {
            // Not a visit: the same action waits for its person once more.
            f.visits.entry(f.node.clone()).and_modify(|v| *v -= 1);
            s.calls.push(f);
            s.save(cfg)?;
            return Ok(Stretch::Later);
        }
        if node.action.as_deref() == Some(POLL) && verdict == "nothing" {
            s.calls.push(f);
            return Ok(Stretch::Over(String::new()));
        }
        say(&format!("task `{}`: `{}` answered `{verdict}`{}", f.task, f.node, if reason.is_empty() { String::new() } else { format!(" ({})", first_line(&reason)) }));
        journal.event("task_node", None, json!({"task": s.name, "in": f.task, "node": f.node, "verdict": verdict, "reason": reason.chars().take(400).collect::<String>()}));
        // An answer goes to its edge; without one it is the task's own answer, to the one that called it.
        let (mut answer, mut why) = (verdict, reason);
        loop {
            let t = named(cfg, &f.task).with_context(|| format!("there is no task `{}` any more", f.task))?;
            f.path.push(format!("{}: {answer}", f.node));
            let edge = t.workflow.node.get(&f.node).and_then(|n| n.on.get(&answer)).map(|e| e.to().to_string());
            (f.verdict, f.reason) = (answer.clone(), why.clone());
            match edge {
                Some(to) if to != PERSON => {
                    f.node = to;
                    s.calls.push(f);
                    break;
                }
                Some(_) => return Ok(Stretch::Over(person(cfg, local, journal, s, f))),
                // What no edge expects of these is for a person, as in every workflow.
                None if matches!(answer.as_str(), "owner" | "defer" | "failed") => return Ok(Stretch::Over(person(cfg, local, journal, s, f))),
                None => {}
            }
            match s.calls.pop() {
                Some(caller) => f = caller,
                None => {
                    let text = format!("`{answer}`{} (it went {})", if why.is_empty() { String::new() } else { format!(": {}", first_line(&why)) }, f.path.join(" → "));
                    s.calls.push(f);
                    return Ok(Stretch::Over(text));
                }
            }
            (answer, why) = (std::mem::take(&mut answer), std::mem::take(&mut why));
        }
    }
    bail!("it took 200 steps; the graph has a loop that its limits do not end")
}

/// Not a verdict of a node: the action it is about waits for a person again.
const ASK_AGAIN: &str = "(asks again)";

fn first_line(s: &str) -> &str {
    s.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim()
}

/// The task ends with the owner, who is told; a task has no item to put a question on.
fn person(cfg: &Config, local: &Local, journal: &Journal, s: &mut State, f: Frame) -> String {
    let text = format!("needs you: {} (verdict `{}`; it went {})", if f.reason.is_empty() { "no reason given" } else { &f.reason }, f.verdict, f.path.join(" → "));
    journal.event("waiting", None, json!({"who": "owner", "question": format!("task `{}` {text}", s.name)}));
    crate::notify::alarm(local, &cfg.project.product.name, "person", "", &format!("task `{}` {text}", s.name));
    s.calls.push(f);
    text
}

fn facts(cfg: &Config, f: &Frame, node: &Node, visit: u32) -> Result<Value> {
    let head = git(&cfg.root, &["rev-parse", "HEAD"])?;
    let came_from = f.path.last().and_then(|p| p.split(':').next()).unwrap_or("");
    let model = node.profile.as_deref().and_then(|p| cfg.profiles.profile.get(p)).map(|p| p.model.clone());
    Ok(crate::workflow::Facts {
        item: &format!("task-{}", f.task), kind: "task", node: &f.node, visit, came_from, verdict: &f.verdict, reason: &f.reason, path: &f.path, attempts: 0,
        commit: Some(&head), base: &head, findings: "", checks: vec![], profile: node.profile.as_deref(), model: model.as_deref(), paths: &[], labels: &[],
    }
    .to_json())
}

/// Run a script on a fresh clone of the product's branch. It finds the walk's facts and the outputs so
/// far there, and answers by its exit code or with a verdict on its last line (ADR-SMT-028).
fn command(cfg: &Config, t: &Task, f: &Frame, node: &Node, facts: &Value, s: &mut State) -> Result<(String, String)> {
    let run = match (&node.run, &node.command) {
        (Some(r), _) => r.clone(),
        (None, Some(c)) => cfg.components.check.get(c).and_then(|c| c.run.clone()).with_context(|| format!("check `{c}` has no command"))?,
        _ => bail!("node `{}` has no command", f.node),
    };
    let w = Workspace::create(&cfg.root, "HEAD", &cfg.state_dir().join("work").join(format!("task-{}", s.name)))?;
    let event = w.dir.join(crate::workflow::EVENT_FILE);
    std::fs::write(&event, serde_json::to_string_pretty(facts)?)?;
    std::fs::create_dir_all(w.dir.join(crate::workflow::OUT_DIR))?;
    for (k, v) in &s.outputs {
        std::fs::write(w.dir.join(crate::workflow::OUT_DIR).join(format!("{k}.md")), v)?;
    }
    let limit = parse_duration(&t.timeout).unwrap_or(std::time::Duration::from_secs(3600));
    let log = cfg.state_dir().join("logs").join(format!("task-{}-{}.log", s.name, f.node));
    let mut cmd = match &node.command {
        Some(c) if node.run.is_none() => crate::workspace::shell_as(cfg, c, &run, &w.dir)?,
        _ => crate::workspace::shell(cfg, &run, &w.dir)?,
    };
    cmd.env("HOBSMITH_EVENT", &event);
    let done = crate::agent::supervise(cmd, "", &log, limit, limit)?;
    s.outputs.extend(read_outputs(&w.dir));
    let _ = std::fs::remove_dir_all(&w.dir);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let tail = |lines: Vec<&str>| lines.iter().rev().take(40).rev().cloned().collect::<Vec<_>>().join("\n");
    let mut all = tail(text.lines().map(|l| l.strip_prefix("#stderr ").unwrap_or(l)).collect());
    // A verdict stands on standard output; what goes to standard error may come after it.
    let (verdict, mut reason) = crate::workflow::command_verdict(done.success, &tail(done.lines.iter().map(String::as_str).collect()));
    if done.timed_out || done.went_silent {
        all.push_str(&format!("\n(stopped after its time limit of {})", t.timeout));
        reason = format!("stopped after its time limit of {}", t.timeout);
    } else if verdict == "fail" && reason.is_empty() {
        reason = all.lines().last().unwrap_or_default().to_string();
    }
    if let Some(o) = &node.output {
        s.outputs.insert(o.clone(), all.clone());
    }
    s.last = format!("The command `{run}` answered `{verdict}`. The end of its output:\n\n{}", fenced(&all));
    Ok((verdict, reason))
}

fn fenced(text: &str) -> String {
    let fence = if text.contains("```") { "````" } else { "```" };
    format!("{fence}\n{text}\n{fence}")
}

/// An agent that judges and changes nothing: it reads the product and what the task found so far, and
/// answers with one of the node's verdicts.
#[allow(clippy::too_many_arguments)]
fn agent(cfg: &Config, local: &Local, journal: &Journal, t: &Task, f: &Frame, node: &Node, facts: Value, s: &mut State, say: &mut dyn FnMut(&str)) -> Result<(String, String)> {
    let head = git(&cfg.root, &["rev-parse", "HEAD"])?;
    let label = format!("task-{}", s.name);
    let review = crate::config::Review {
        role: node.role.clone().unwrap_or_default(),
        profile: node.profile.clone().context("an agent node without a profile")?,
        template: node.template.clone().context("an agent node without a template")?,
        checks: node.evidence.clone(),
        rounds: None,
        verdicts: node.verdicts.clone(),
    };
    let profile = cfg.profiles.profile.get(&review.profile).with_context(|| format!("no profile `{}`", review.profile))?;
    let (refs, ref_dirs) = references(cfg, local);
    let subject = ReviewSubject {
        item: &label,
        item_name: &f.task,
        item_body: t.description.as_deref().unwrap_or("(no description)"),
        repo: &cfg.root,
        commit: &head,
        base: &head,
        author_report: if s.last.is_empty() { "Nothing yet: this is the first step.".into() } else { format!("The task went {}.\n\n{}", f.path.join(" → "), s.last) },
        gate: "none".into(),
        earlier: String::new(),
        files: vec![("event.json", serde_json::to_string_pretty(&facts)?)],
        facts: Some(facts.clone()),
        outputs: s.outputs.clone(),
        added: String::new(),
        skills: skills_for(cfg, profile, crate::skills::Step { kind: "task", role: &review.role, facts: Some(&facts), judges: Some(true), ..Default::default() }, &[], say)?,
        lessons: "none".into(),
    };
    let _mark = crate::lock::mark_run(&label, &review.profile);
    crate::lock::mark_node(&label, &f.node);
    let r = run_review(cfg, journal, &review, &subject, &refs, &ref_dirs, say)?;
    s.outputs.extend(r.outputs.clone());
    s.answer = r.raw.clone();
    let own = r.raw["text"].as_str().unwrap_or_default().trim();
    let findings = if r.findings.is_empty() { String::new() } else { format!("\n\n{}", r.findings_text()) };
    // What the scripts before it said stays below: the one who mends it needs both.
    let before = std::mem::take(&mut s.last);
    s.last = format!("{}{findings}\n\n{before}", if own.is_empty() { r.summary.as_str() } else { own }).trim().to_string();
    Ok((r.verdict, r.summary))
}

#[allow(clippy::too_many_arguments)]
fn act(cfg: &Config, local: &Local, journal: &Journal, t: &Task, f: &Frame, node: &Node, s: &mut State, say: &mut dyn FnMut(&str)) -> Result<(String, String)> {
    let done = |why: String| Ok(("done".to_string(), why));
    // An action that was refused goes back with the reason, whatever it was.
    if let Some(id) = s.deed
        && let Some(d) = journal.deed(id)?.filter(|d| d.status == "refused")
    {
        s.deed = None;
        s.last = format!("The action `{}` was refused by {}: {}", d.action, d.by.as_deref().unwrap_or("a person"), if d.note.is_empty() { "no reason given" } else { &d.note });
        return Ok(("refused".into(), d.note));
    }
    match node.action.as_deref().unwrap_or_default() {
        "hobsmith:write-item" if s.deed.is_some() => {
            let (id, e) = (s.deed.expect("just seen"), s.incoming.clone().context("not a message")?);
            let d = journal.deed(id)?.with_context(|| format!("action {id} is not in the journal"))?;
            let w = node.write.as_ref().with_context(|| format!("node `{}` has no `write`", f.node))?;
            let item = write_asked(cfg, journal, t, w, &e, &d.input)?;
            journal.set_deed(id, "done", None, Some(&format!("wrote {item}")))?;
            s.deed = None;
            s.last = format!("{item} was written: {}", d.input["name"].as_str().unwrap_or_default());
            done(format!("wrote {item}"))
        }
        "hobsmith:write-item" => {
            let w = node.write.as_ref().with_context(|| format!("node `{}` has no `write`", f.node))?;
            match write_item(cfg, journal, t, &f.task, &f.node, w, &s.last, None)? {
                Some(id) => done(format!("wrote {id}")),
                None => Ok(("open".into(), "the last item it wrote is still open; wrote none".into())),
            }
        }
        "hobsmith:gaps" => {
            let ids = crate::gaps::write(cfg, journal, &mut ModelClient::start(&cfg.model_dir())?, &goal(cfg, t)?, None, say)?;
            if ids.is_empty() { Ok(("nothing".into(), "no new gap".into())) } else { done(format!("wrote {}", ids.join(", "))) }
        }
        "hobsmith:scout" => {
            let out = scout_goal(cfg, local, journal, &goal(cfg, t)?, say)?;
            if out.items.is_empty() { Ok(("nothing".into(), "the scout proposed nothing".into())) } else { done(format!("proposed {}", out.items.join(", "))) }
        }
        "hobsmith:trial" => done(crate::trial::run(cfg, local, journal, &Default::default(), say)?),
        "hobsmith:findings" => match crate::mistakes::collect(cfg, journal)? {
            None => Ok(("nothing".into(), "no review found anything new".into())),
            Some(list) => {
                let n = list.lines().count();
                s.outputs.insert("findings".into(), list);
                done(format!("{n} finding(s) to look at"))
            }
        },
        "hobsmith:record-results" => {
            let limit = parse_duration(&t.timeout).unwrap_or(std::time::Duration::from_secs(3600));
            let (verdict, text) = crate::results::record(cfg, journal, limit, say)?;
            s.last = text.clone();
            Ok((verdict, text))
        }
        "hobsmith:write-check" => {
            let w = node.write.as_ref().with_context(|| format!("node `{}` has no `write`", f.node))?;
            let p = match crate::mistakes::proposal(cfg, journal, &s.answer) {
                Ok(p) => p,
                Err(e) => {
                    s.last = format!("Your last answer could not be used: {e:#}");
                    return Ok(("refused".into(), format!("{e:#}")));
                }
            };
            let own = GapWrite {
                name: Some(p.name.clone()),
                body: Some(p.body.clone()),
                acceptance: vec!["The script finds the mistake in every version the item names, and says where".into(), "It passes on the results as they were merged, and on the product as it is".into(), "It decides from the files alone, and leaves to the review what it cannot decide".into()],
                ..w.clone()
            };
            match write_item(cfg, journal, t, &f.task, &f.node, &own, "", Some(crate::mistakes::mark(&p, &w.kind)))? {
                Some(id) => done(format!("wrote {id} for `{}`", p.slug)),
                None => Ok(("open".into(), "the last item it wrote is still open; wrote none".into())),
            }
        }
        POLL => {
            let source = f.task.strip_prefix("schedule-").and_then(|n| cfg.kinds.schedule.get(n)).context("no schedule asks for this")?;
            let (event, task) = (source.event.as_deref().unwrap_or_default(), source.task.as_deref().unwrap_or_default());
            let n = crate::plugin::poll(cfg, local, journal, event, task)?;
            if n == 0 { Ok(("nothing".into(), String::new())) } else { done(format!("{n} new: `{event}`")) }
        }
        a if a == message::ANSWER || a.starts_with(crate::plugin::PREFIX) => {
            let id = s.deed.context("the action was not written down")?;
            let d = journal.deed(id)?.with_context(|| format!("action {id} is not in the journal"))?;
            // It was done, and Hobsmith stopped before it could go on.
            let (verdict, text) = if matches!(d.status.as_str(), "done" | "failed") {
                (if d.status == "done" { "done" } else { "failed" }, d.note.clone())
            } else {
                match crate::plugin::act(cfg, local, journal, &d)? {
                    crate::plugin::Done::Verdict(v, t) => (v, t),
                    crate::plugin::Done::AskAgain(why) => {
                        journal.set_deed(id, "waiting", None, Some(&why))?;
                        say(&format!("task `{}`: action {id} (`{a}`) waits for you again: {why}", s.name));
                        crate::notify::alarm(local, &cfg.project.product.name, "person", "", &format!("action {id} waits for you: {why}"));
                        return Ok((ASK_AGAIN.into(), why));
                    }
                }
            };
            s.deed = None;
            s.last = format!("The action `{a}` answered `{verdict}`: {text}");
            Ok((verdict.into(), text))
        }
        "hobsmith:notify" => {
            let what = if f.reason.is_empty() { first_line(&s.last).to_string() } else { f.reason.clone() };
            crate::notify::alarm(local, &cfg.project.product.name, "task", "", &format!("task `{}`: {} {what}", f.task, f.verdict));
            done("the owner is told".into())
        }
        other => bail!("`{other}` is not an action of a task ({})", ACTIONS.join(", ")),
    }
}

/// Write the item that a message asked for, once.
fn write_asked(cfg: &Config, journal: &Journal, t: &Task, w: &GapWrite, e: &crate::journal::Incoming, input: &Value) -> Result<String> {
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let _checkout = checkout(&mut client)?;
    if let Some(id) = message::written(cfg, e) {
        return Ok(id);
    }
    let goal = goal(cfg, t)?;
    let id = next_item(cfg, journal, &goal)?;
    let mut mark = json!({"type": "Hobsmith::WorkItem", "kind": w.kind});
    if !w.writes.is_empty() {
        mark["writes"] = json!(w.writes);
    }
    let mut fields = json!({"id": id, "status": "todo", "itemType": "task", "parent": goal, "metadata": [mark], "name": input["name"]});
    let acceptance: Vec<String> = input["acceptance"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
    if !acceptance.is_empty() {
        crate::acceptance::put(&mut fields, &acceptance);
    }
    if w.priority != Priority::Medium {
        fields["priority"] = json!(w.priority);
    }
    client.apply_checked(&[Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(message::body(e, input)?) }])?;
    commit_model_files(&cfg.root, &mut client, &id, &[], &format!("{id}: asked for in a message by {}", message::channel(e).unwrap_or_default()))?;
    Ok(id)
}

/// The next free id of a work item, reserved.
fn next_item(cfg: &Config, journal: &Journal, goal: &str) -> Result<String> {
    let pi = format!("PI-{}", cfg.project.product.id_prefix);
    let highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix).get(&pi).copied().unwrap_or(0);
    Ok(format!("{pi}-{:03}", journal.reserve(goal, &pi, highest, 1)?.first))
}

/// Write a node's work item, with what the task found, unless one it wrote before is still open.
#[allow(clippy::too_many_arguments)]
fn write_item(cfg: &Config, journal: &Journal, t: &Task, task: &str, node: &str, w: &GapWrite, found: &str, own_mark: Option<Value>) -> Result<Option<String>> {
    let marker = format!("{MARKER} `{task}` (`{node}`)");
    let goal = goal(cfg, t)?;
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let _checkout = checkout(&mut client)?;
    if elements(&cfg.model_dir()).iter().any(|e| e.front["status"] != "done" && crate::formerly::now(&e.body).contains(&marker)) {
        return Ok(None);
    }
    let id = next_item(cfg, journal, &goal)?;
    let mut mark = own_mark.unwrap_or_else(|| json!({"type": "Hobsmith::WorkItem", "kind": w.kind}));
    if !w.writes.is_empty() {
        mark["writes"] = json!(w.writes);
    }
    let title = w.name.clone().unwrap_or_else(|| format!("Mend what the task {} found", task.trim_start_matches("schedule-")));
    let mut fields = json!({"id": id, "status": "todo", "itemType": "task", "parent": goal, "metadata": [mark], "name": format!("{title} ({})", &crate::events::now_rfc3339()[..10])});
    let body = w.body.as_deref().unwrap_or("Find the cause of what is described below and mend it. Do not weaken a check to make it pass.").trim();
    let head = git(&cfg.root, &["log", "-1", "--format=%h"])?;
    let own = ["What is described above no longer happens".to_string(), "A test or a check would show it if it came back".to_string()];
    if !w.acceptance.is_empty() {
        crate::acceptance::put(&mut fields, &w.acceptance);
    } else if !found.is_empty() {
        // For a recurring chore only its owner can say what is to be seen.
        crate::acceptance::put(&mut fields, &own);
    }
    if w.priority != Priority::Medium {
        fields["priority"] = json!(w.priority);
    }
    let doc = format!("{body}\n{}\n{marker} at {head}.\n", if found.is_empty() { String::new() } else { format!("\n{found}\n") });
    client.apply_checked(&[Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(doc) }])?;
    commit_model_files(&cfg.root, &mut client, &id, &[], &format!("{id}: written by Hobsmith's task `{task}`"))?;
    Ok(Some(id))
}

/// What is wrong with a task's graph.
pub fn problems(cfg: &Config, name: &str, t: &Task) -> Vec<String> {
    let mut out = Vec::new();
    let g = &t.workflow;
    let known = |n: &str| n == PERSON || g.node.contains_key(n);
    if !g.node.contains_key(&g.start) {
        out.push(format!("`start` names node `{}`, which does not exist", g.start));
    }
    if parse_duration(&t.timeout).is_none() {
        out.push(format!("`timeout` `{}` is not a duration such as 30m", t.timeout));
    }
    for (n, node) in &g.node {
        let mut bad = |m: String| out.push(format!("node `{n}`: {m}"));
        for (v, e) in &node.on {
            if !known(e.to()) {
                bad(format!("verdict `{v}` leads to `{}`, which does not exist", e.to()));
            }
        }
        if let Some(l) = node.limit.as_ref().filter(|l| l.visits == 0 || !known(&l.on)) {
            bad(format!("`limit` names `{}` after {} visit(s): give a node that exists, and at least 1", l.on, l.visits));
        }
        if let Some(other) = &node.task {
            if !cfg.kinds.task.contains_key(other) {
                bad(format!("task `{other}` is not defined"));
            }
            continue;
        }
        match node.sort() {
            Err(e) => bad(e),
            Ok(Sort::Agent) => {
                if node.changes != Some(false) {
                    bad("an agent of a task judges and does not change files: set `changes = false`; to have something changed, write a work item".into());
                }
                if node.profile.as_ref().is_none_or(|p| !cfg.profiles.profile.contains_key(p)) {
                    bad("its `profile` is missing or not defined".into());
                }
                if node.template.as_ref().is_none_or(|t| !cfg.root.join("hobsmith").join(t).is_file()) {
                    bad("its `template` is missing or not a file of `hobsmith/`".into());
                }
            }
            Ok(Sort::Command) => {
                if let Some(c) = node.command.as_ref().filter(|c| !cfg.components.check.contains_key(*c)) {
                    bad(format!("`command` names check `{c}`, which is not defined in components.toml; a command line goes in `run`"));
                }
            }
            Ok(Sort::Action) => {
                if !node.with.is_empty() && !node.action.as_deref().unwrap_or_default().starts_with(crate::plugin::PREFIX) {
                    bad("`with` goes with an action of a plugin".into());
                }
                let a = node.action.as_deref().unwrap_or_default();
                if a.starts_with(crate::plugin::PREFIX) {
                    match crate::plugin::action(cfg, a) {
                        Err(e) => bad(format!("{e:#}")),
                        Ok(x) => {
                            for m in x.input.iter().filter(|i| !node.with.contains_key(*i)) {
                                bad(format!("`with` gives no `{m}`, which `{a}` takes"));
                            }
                            for m in node.with.keys().filter(|k| !x.input.contains(k)) {
                                bad(format!("`with` gives `{m}`, which `{a}` does not take ({})", x.input.join(", ")));
                            }
                        }
                    }
                } else if !ACTIONS.contains(&a) {
                    bad(format!("`{a}` is not an action of a task ({})", ACTIONS.join(", ")));
                }
                if a == message::ANSWER && !message::starts(cfg, name) {
                    bad(format!("`{a}` answers a message; no schedule with `event = \"{}\"` or `\"{}\"` starts this task", message::ALL, message::NEWS));
                }
                match (&node.write, matches!(a, "hobsmith:write-item" | "hobsmith:write-check")) {
                    (None, true) => bad(format!("`{a}` needs `write`")),
                    (Some(_), false) => bad("`write` goes with `hobsmith:write-item` and `hobsmith:write-check`".into()),
                    (Some(w), true) => match cfg.kinds.kind.get(&w.kind) {
                        None => bad(format!("it writes kind `{}`, which is not defined", w.kind)),
                        Some(k) if k.planner.is_some() && !message::starts(cfg, name) => bad(format!("it writes kind `{}`, which is a goal kind, not work", w.kind)),
                        _ => {}
                    },
                    _ => {}
                }
            }
            Ok(_) => bad("a task has agents, commands, actions and other tasks".into()),
        }
    }
    let reach = crate::workflow::reachable(g, &g.start);
    for n in g.node.keys().filter(|n| !reach.contains(*n)) {
        out.push(format!("node `{n}` cannot be reached from `{}`", g.start));
    }
    if let Some(c) = crate::workflow::unlimited_cycle(g) {
        out.push(format!("has a cycle without a `limit`: {}", c.join(" → ")));
    }
    // A task that calls itself, directly or not, has no end.
    let mut stack: Vec<String> = g.node.values().filter_map(|n| n.task.clone()).collect();
    let mut seen = std::collections::BTreeSet::new();
    while let Some(x) = stack.pop() {
        if x == name {
            out.push("calls itself".into());
            break;
        }
        if seen.insert(x.clone())
            && let Some(o) = cfg.kinds.task.get(&x)
        {
            stack.extend(o.workflow.node.values().filter_map(|n| n.task.clone()));
        }
    }
    out
}
