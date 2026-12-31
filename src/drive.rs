//! Driving agents for work items: the planning round (PI-SMT-032). The run loop for one work
//! item (PI-SMT-033) builds on the same pieces.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use serde_json::{Value, json};

use crate::agent::{Adapter, ClaudeCode, RunOutcome, RunRequest};
use crate::brief;
use crate::config::{Config, Profile, parse_duration};
use crate::journal::{Journal, NewAttempt, Verdict};
pub use crate::merge::{MergeConflict, merge_into_product};
pub use crate::run::run_item;
use crate::local::Local;
use crate::model::ModelClient;
use crate::plan;
use crate::priority::Priority;
use crate::workspace::{HOBSMITH_DIR, Workspace, git};

pub const RESULT_FILE: &str = ".hobsmith/result.json";
pub const MAX_PLAN_ITEMS: usize = 8;

/// The adapter of a profile, and the program it starts (the ecosystem's `program`, or the
/// adapter's default), for its version.
pub fn adapter_for(cfg: &Config, profile: &str) -> Result<(Box<dyn Adapter>, String)> {
    let p = &cfg.profiles.profile[profile];
    let eco = &cfg.profiles.ecosystem[&p.ecosystem];
    let own = eco.program_path().map(|p| p.display().to_string());
    match eco.adapter.as_str() {
        "claude-code" => Ok((Box::new(ClaudeCode), own.unwrap_or_else(|| "claude".into()))),
        "opencode" => Ok((Box::new(crate::agent::OpenCode), own.unwrap_or_else(|| crate::agent::OpenCode::program().display().to_string()))),
        "pi" => Ok((Box::new(crate::agent::Pi), own.unwrap_or_else(|| "pi".into()))),
        "antigravity" => Ok((Box::new(crate::agent::Antigravity), own.unwrap_or_else(|| "agy".into()))),
        "muse" => Ok((Box::new(crate::agent::Muse), own.unwrap_or_else(|| "muse".into()))),
        "copilot" => Ok((Box::new(crate::agent::Copilot), own.unwrap_or_else(|| "copilot".into()))),
        other => bail!("profile `{profile}`: no adapter `{other}`"),
    }
}

/// The reference text for briefs and the folders an agent may read.
pub fn references(cfg: &Config, local: &Local) -> (String, Vec<PathBuf>) {
    let mut text = Vec::new();
    let mut dirs = Vec::new();
    for (name, r) in &cfg.project.references {
        match local.reference(&cfg.project.product.name, name) {
            Some(d) => {
                text.push(format!("{name} ({}) in `{}`", r.description, d.display()));
                dirs.push(d);
            }
            None => text.push(format!("{name} ({}): not available on this machine", r.description)),
        }
    }
    if text.is_empty() {
        text.push("none".into());
    }
    (text.join("; "), dirs)
}

pub(crate) fn run_request(cfg: &Config, profile: &Profile, ws: &Workspace, brief: String, log: PathBuf, read_only_dirs: Vec<PathBuf>) -> RunRequest {
    RunRequest {
        workdir: ws.dir.clone(),
        brief,
        model: profile.model.clone(),
        time_limit: parse_duration(&profile.attempt_time).unwrap_or(std::time::Duration::from_secs(1800)),
        silence_limit: parse_duration(&profile.silence).unwrap_or(std::time::Duration::from_secs(600)),
        result_path: ws.dir.join(RESULT_FILE),
        log_path: log,
        model_dir: cfg.project.product.model.clone(),
        read_only_dirs: read_only_dirs.into_iter().chain(ws.shared_git()).collect(),
        endpoint: endpoint_of(cfg, profile),
        sandbox: cfg.profiles.containment.get(&profile.containment).map(|c| c.sandbox.clone()).unwrap_or_default(),
        program: cfg.profiles.ecosystem.get(&profile.ecosystem).and_then(|e| e.program_path()),
        session: None,
        write_by: None,
        hand_over_at: None,
        judges: false,
        answers: false,
        author_of: None,
    }
}

/// The work items directly under a goal.
pub fn children_of(client: &mut ModelClient, goal: &str) -> Result<Vec<crate::model::WorkItem>> {
    let marked = client.call("list_by_type", json!({"type": "PlanningItem", "metadata": ["Hobsmith::WorkItem"], "limit": 10000}))?;
    let mut out = Vec::new();
    for e in marked.get("items").and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = e.get("id").and_then(Value::as_str) else { continue };
        let d = client.call("get_element", json!({"ref": id, "detail": true}))?;
        if d.pointer("/frontmatter/parent").and_then(Value::as_str) == Some(goal) {
            out.push(client.work_item(id)?);
        }
    }
    Ok(out)
}

/// Check an adapter can run under its profile's containment, and say so when it runs unconfined.
pub(crate) fn ready(cfg: &Config, profile: &str, adapter: &dyn Adapter, progress: &mut dyn FnMut(&str)) -> Result<()> {
    let p = &cfg.profiles.profile[profile];
    let sandbox = cfg.profiles.containment.get(&p.containment).map(|c| c.sandbox.as_str()).unwrap_or("");
    if sandbox == "none" {
        progress(&format!("warning: profile `{profile}` runs {} unconfined (containment `{}` has sandbox = \"none\")", adapter.name(), p.containment));
        return Ok(());
    }
    adapter.ready()
}

/// Run an agent. When the run fails and the service behind it is down (a model server that does not
/// answer, a provider's limit), the drive waits for it and runs the same brief again inside the
/// same attempt, so the outage costs time and not attempts (ADR-SMT-031). After
/// `[drive] outage_wait` it gives up: the attempt ends as `infra_error`, the owner is alarmed, and
/// the run fails.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_agent(
    cfg: &Config,
    journal: &Journal,
    adapter: &dyn Adapter,
    profile_name: &str,
    profile: &Profile,
    item: &str,
    attempt: &crate::journal::Attempt,
    role: &str,
    req: &RunRequest,
    progress: &mut dyn FnMut(&str),
) -> Result<RunOutcome> {
    use crate::agent::ExitClass;
    let policy = crate::health::Policy::new(parse_duration(&cfg.project.drive.outage_wait).unwrap_or(std::time::Duration::from_secs(12 * 3600)));
    let endpoint = endpoint_of(cfg, profile);
    let mut spent = std::time::Duration::ZERO;
    loop {
        let watch = journal.events_path().map(|e| crate::events::LogWatch::start(e, item, attempt.number, role, &req.log_path, &req.workdir));
        let out = adapter.run(req)?;
        drop(watch);
        let failed = out.exit == ExitClass::AgentError || (out.exit == ExitClass::LimitReached && out.detail.contains("silence"));
        if !failed {
            return Ok(out);
        }
        if out.exit == ExitClass::AgentError
            && let Some(said) = crate::agent::no_such_model(&req.log_path)
        {
            journal.end_attempt(attempt.id, "infra_error", None, None, None, Some(&req.log_path.display().to_string()))?;
            bail!("{} does not know the model `{}` of profile `{profile_name}` ({said}); set `model` in hobsmith/profiles.toml to one it offers", adapter.name(), profile.model);
        }
        let Some(down) = crate::health::down(endpoint.as_deref(), &req.log_path) else { return Ok(out) };
        progress(&format!("{item}: {} ({profile_name}); waiting for it", down.what()));
        journal.event("outage", Some(item), json!({"profile": profile_name, "what": down.what(), "until": down.until(), "waited_s": spent.as_secs()}));
        let left = crate::health::Policy { give_up: policy.give_up.saturating_sub(spent), ..policy };
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        let still_down = || endpoint.as_deref().is_some_and(|a| crate::health::probe(a).is_err());
        match crate::health::wait_out(&down, &left, still_down, now, std::thread::sleep) {
            crate::health::Waited::Back(w) => {
                spent += w;
                progress(&format!("{item}: the service of {profile_name} is back after {} s; running {role} again", w.as_secs()));
                journal.event("outage_end", Some(item), json!({"profile": profile_name, "waited_s": w.as_secs(), "gave_up": false}));
            }
            crate::health::Waited::GaveUp(w) => {
                let why = format!("{} ({profile_name}); waited {} s of the {} allowed", down.what(), (spent + w).as_secs(), cfg.project.drive.outage_wait);
                journal.event("outage_end", Some(item), json!({"profile": profile_name, "waited_s": w.as_secs(), "gave_up": true}));
                journal.end_attempt(attempt.id, "infra_error", None, None, None, Some(&req.log_path.display().to_string()))?;
                if let Ok(local) = crate::local::load() {
                    crate::notify::alarm(&local, &cfg.project.product.name, "person", item, &format!("{item} is not run: {why}"));
                }
                bail!("{why}");
            }
        }
    }
}

/// The skills a step gets, ready for its brief (ADR-SMT-024): those whose `for` matches the kind, the
/// role or the paths the item may write, whose `when` matches the walk's facts, and those a node
/// variant names, as many in full as the profile's share of the brief allows.
pub(crate) fn skills_for(cfg: &Config, profile: &Profile, step: crate::skills::Step, named: &[String], progress: &mut dyn FnMut(&str)) -> Result<crate::skills::Given> {
    let all = cfg.skills()?;
    // `{{#when}}` sections of a skill are kept or dropped by the walk's facts (ADR-SMT-029 §5).
    let chosen: Vec<crate::skills::Skill> = crate::skills::choose(&all, &step, named)
        .into_iter()
        .map(|sk| {
            let mut sk = sk.read_by(&step);
            sk.body = brief::sections(&sk.body, step.facts).with_context(|| format!("skill `{}`", sk.name))?;
            sk.text = brief::sections(&sk.text, step.facts).with_context(|| format!("skill `{}`", sk.name))?;
            Ok(sk)
        })
        .collect::<Result<_>>()?;
    let chosen: Vec<&crate::skills::Skill> = chosen.iter().collect();
    let given = crate::skills::give(&chosen, crate::skills::budget_chars(profile.context_budget, profile.brief_share));
    if let Some(n) = &given.notice {
        progress(&format!("{}: {n}", step.role));
    }
    Ok(given)
}

/// The version of a brief: its template and the text of every skill given (ADR-SMT-024 §2).
pub(crate) fn prompt_version(template: &str, given: &crate::skills::Given) -> String {
    if given.text.is_empty() { brief::version(template) } else { brief::version(&format!("{template}\n{}", given.version_text())) }
}

/// The single host:port a profile's containment allows, if it names exactly one.
fn endpoint_of(cfg: &Config, profile: &Profile) -> Option<String> {
    match &cfg.profiles.containment.get(&profile.containment)?.network {
        crate::config::Network::Hosts(h) if h.len() == 1 => Some(h[0].clone()),
        _ => None,
    }
}

#[derive(Debug, Serialize)]
pub struct PlanOutcome {
    pub goal: String,
    pub items: Vec<String>,
    pub question: String,
    pub commit: String,
    pub attempts: u32,
    /// Whether the workflow approved the plan itself (ADR-SMT-028 §7).
    pub approved: bool,
}

/// The end of a planning walk at a writing node: its exit event, then the outcome.
fn finish_plan(journal: &Journal, goal: &str, kind: &str, node: &str, visit: u32, entered: std::time::Instant, out: PlanOutcome) -> Result<PlanOutcome> {
    journal.event("node_exit", Some(goal), json!({"kind": kind, "node": node, "verdict": if out.approved { "approved" } else { "written" }, "visit": visit, "duration_ms": entered.elapsed().as_millis() as u64}));
    Ok(out)
}

/// A planning step for `goal`: what the gap rules find is written first (ADR-SMT-035), and only when
/// they find nothing new does the planner propose.
pub fn plan_round(cfg: &Config, local: &Local, journal: &Journal, goal: &str, progress: &mut dyn FnMut(&str)) -> Result<PlanOutcome> {
    let ids = crate::gaps::write(cfg, journal, &mut ModelClient::start(&cfg.model_dir())?, goal, None, progress)?;
    if ids.is_empty() {
        let done = done_items(&mut ModelClient::start(&cfg.model_dir())?, goal)?;
        let out = plan_goal(cfg, local, journal, goal, None, progress);
        // Whatever came of it: beside open items the planner is not asked again before more is done.
        crate::gaps::note_scouted(cfg, &planned_key(goal), done)?;
        return out;
    }
    Ok(PlanOutcome { goal: goal.into(), items: ids, question: String::new(), commit: git(&cfg.root, &["rev-parse", "--short", "HEAD"])?, attempts: 0, approved: true })
}

/// A scouting of `goal` (ADR-SMT-035): a planning round whose proposing agent is the scout. What it
/// proposes goes through the same checks, review and approval as a plan.
pub fn scout_goal(cfg: &Config, local: &Local, journal: &Journal, goal: &str, progress: &mut dyn FnMut(&str)) -> Result<PlanOutcome> {
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let kind = client.work_item(goal)?.kind.with_context(|| format!("{goal} names no task kind"))?;
    let scout = cfg.kinds.kind.get(&kind).and_then(|k| k.scout.clone()).with_context(|| format!("kind `{kind}` has no scout"))?;
    let done = done_items(&mut client, goal)?;
    drop(client);
    let out = plan_goal(cfg, local, journal, goal, Some(&scout), progress);
    // Noted also when it failed, so that a scout that cannot work does not keep the rest waiting.
    crate::gaps::note_scouted(cfg, goal, done)?;
    out
}

/// Under which name the planner's last turn for a goal is noted, beside the scout's.
fn planned_key(goal: &str) -> String {
    format!("{goal} plan")
}

/// How many more items of a goal have to be done before its planner is asked again while small items are open. One is
/// enough when all that is open waits for a person.
const PLAN_EVERY: usize = 3;

/// Whether a goal with open items is due for planning all the same: none of them brings it further, as each only tidies
/// up after other work or waits for a person. Without this the small items that reviews, rules and the scout keep adding
/// would hold the planner back for good, and a question to a person would stop everything.
fn plan_due(cfg: &Config, all: &[crate::gaps::Element], goal: &str) -> bool {
    use crate::gaps::Element;
    let asks = |e: &Element| e.front["questions"].as_array().into_iter().flatten().any(|q| q["status"] == "open");
    let items: BTreeMap<&str, &Element> = all.iter().filter(|e| e.text("type") == "PlanningItem").map(|e| (e.id.as_str(), e)).collect();
    if items.get(goal).is_none_or(|g| asks(g)) {
        return false;
    }
    // What waits for a person, by itself or by what it waits on. `known` holds what was found; a circle stands too.
    fn stands(id: &str, items: &BTreeMap<&str, &Element>, waits: &dyn Fn(&Element) -> bool, known: &mut BTreeMap<String, bool>) -> bool {
        if let Some(k) = known.get(id) {
            return *k;
        }
        let Some(e) = items.get(id).filter(|e| e.text("status") != "done") else { return false };
        known.insert(id.into(), true);
        let it = waits(e) || e.list("blockedBy").iter().any(|b| stands(b, items, waits, known));
        known.insert(id.into(), it);
        it
    }
    let waits = |e: &Element| asks(e) || review_pending(&cfg.root, &e.id).is_some();
    let tidies = |e: &Element| matches!(crate::outer::origin(&e.body), "review" | "gap" | "task" | "scout");
    let children: Vec<&&Element> = items.values().filter(|e| e.text("parent") == goal).collect();
    let done = children.iter().filter(|e| e.text("status") == "done").count();
    let mut known = BTreeMap::new();
    let moving: Vec<&&&Element> = children.iter().filter(|e| e.text("status") != "done" && !stands(&e.id, &items, &waits, &mut known)).collect();
    let after = if moving.is_empty() { 1 } else { PLAN_EVERY };
    moving.iter().all(|e| tidies(e)) && crate::gaps::noted(cfg, &planned_key(goal)).is_none_or(|n| done >= n + after)
}

/// How many of a goal's items are done.
fn done_items(client: &mut ModelClient, goal: &str) -> Result<usize> {
    Ok(children_of(client, goal)?.iter().filter(|c| c.status == "done").count())
}

/// One planning round for `goal`, walked over the kind's planning graph (ADR-SMT-028 §6): the
/// planner proposes, a refused proposal goes back to it with the reasons, judges review it, and an
/// action writes the plan, approved by the workflow or left for the owner. With `scout`, that agent
/// proposes in the planner's place, and may propose nothing.
pub fn plan_goal(cfg: &Config, local: &Local, journal: &Journal, goal: &str, scout: Option<&crate::config::Scout>, progress: &mut dyn FnMut(&str)) -> Result<PlanOutcome> {
    let root = cfg.root.clone();
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let w = client.work_item(goal)?;
    let kind_name = w.kind.clone().with_context(|| format!("{goal} names no task kind"))?;
    let kind = cfg.kinds.kind.get(&kind_name).with_context(|| format!("kind `{kind_name}` is not defined"))?;
    let planner = kind.planner.clone().with_context(|| format!("{goal} is of kind `{kind_name}`, which is not planned"))?;
    let planner = scout.and_then(|s| s.profile.clone()).unwrap_or(planner);
    let (who, step) = if scout.is_some() { ("scout", "scout") } else { ("planner", "plan") };
    let max_items = scout.map(|s| s.max_items as usize).unwrap_or(MAX_PLAN_ITEMS);
    let plan_started = std::time::Instant::now();
    journal.event("item_start", Some(goal), json!({"kind": kind_name, "planning": true, "scouting": scout.is_some(), "planner": planner}));
    let g = client.call("get_element", json!({"ref": goal, "detail": true}))?;
    let waiting_round = g
        .pointer("/frontmatter/questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|q| q.get("status").and_then(Value::as_str) == Some("open") && q.get("text").and_then(Value::as_str).is_some_and(|t| t.starts_with("Approve the plan proposed by Hobsmith")));
    if waiting_round {
        bail!("an earlier plan of {goal} still waits for approval; answer it before planning again");
    }
    let existing = children_of(&mut client, goal)?;
    let existing_text = if existing.is_empty() {
        "nothing yet".to_string()
    } else {
        existing.iter().map(|w| format!("- {} {} (kind {}, status {})", w.id, w.name, w.kind.as_deref().unwrap_or("none"), w.status)).collect::<Vec<_>>().join("\n")
    };
    let mut body = g.get("doc").and_then(Value::as_str).unwrap_or_default().trim().to_string();
    if let Some((false, words)) = plan::said_reached(&g["frontmatter"]) {
        body.push_str(&format!("\n\nAn earlier plan said that this goal is reached. A person answered: {words}"));
    }
    // Fail before any claim when the planner's agent cannot run here.
    let (adapter, _) = adapter_for(cfg, &planner)?;
    ready(cfg, &planner, adapter.as_ref(), progress)?;
    let (refs, ref_dirs) = references(cfg, local);
    let kinds = kinds_text(cfg);
    let base = git(&root, &["rev-parse", "HEAD"])?;
    let _mark = crate::lock::mark_run(goal, &planner);
    {
        let _checkout = checkout(&mut client)?;
        client.claim(goal)?;
        commit_model_files(&root, &mut client, goal, &[], &format!("{goal}: claimed by Hobsmith for planning"))?;
    }
    let graph = crate::workflow::plan_graph(cfg, kind).with_context(|| format!("kind `{kind_name}` has no planning graph"))?;
    let result = (|| -> Result<PlanOutcome> {
        use crate::workflow::{PERSON, Sort};
        let mut digest = String::new();
        let mut earlier_reviews = String::new();
        let mut visits: BTreeMap<String, u32> = BTreeMap::new();
        let mut node_name = graph.start.clone();
        let (mut path, mut verdict_in, mut reason_in) = (Vec::<String>::new(), String::new(), String::new());
        // The proposal being judged (items, and the planner's whole result file), the planner's
        // attempts, and the last note of each judge for the approval question.
        let mut proposal: Option<(Vec<plan::Proposed>, Value)> = None;
        let (mut attempts, mut last_attempt) = (0u32, 0i64);
        let mut notes: BTreeMap<String, String> = BTreeMap::new();
        // A session whose proposal was refused by the checks goes on: the profile, the session, what to tell it.
        let mut go_on: Option<(String, String, String)> = None;
        loop {
            let visit = {
                let v = visits.entry(node_name.clone()).or_insert(0);
                *v += 1;
                *v
            };
            let node_owned = if node_name == PERSON { None } else { Some(graph.node(&node_name).with_context(|| format!("the planning graph has no node `{node_name}`"))?) };
            let node = node_owned.as_ref();
            if let Some(l) = node.and_then(|n| n.limit.as_ref())
                && visit > l.visits
            {
                progress(&format!("{goal}: `{node_name}` reached its limit of {} visit(s); going to `{}`", l.visits, l.on));
                journal.event("limit", Some(goal), json!({"kind": kind_name, "node": node_name, "visits": l.visits, "to": l.on}));
                path.push(format!("{node_name}: limit"));
                (verdict_in, reason_in) = ("limit".into(), format!("`{node_name}` reached its limit of {} visit(s)", l.visits));
                node_name = l.on.clone();
                continue;
            }
            let came_from = path.last().and_then(|p| p.split(':').next()).unwrap_or("").to_string();
            let sort = match node {
                Some(n) => n.sort().map_err(|e| anyhow::anyhow!("planning node `{node_name}`: {e}"))?,
                None => Sort::Person,
            };
            let node_model = node.and_then(|n| n.profile.as_deref()).and_then(|p| cfg.profiles.profile.get(p)).map(|p| p.model.clone());
            journal.event(
                "node_enter",
                Some(goal),
                json!({"kind": kind_name, "node": node_name, "sort": format!("{sort:?}").to_lowercase(), "visit": visit, "came_from": came_from, "verdict_in": verdict_in, "profile": node.and_then(|n| n.profile.clone()), "model": node_model}),
            );
            let entered = std::time::Instant::now();
            // Writing the plan ends the walk: `approved` says by what the plan counts as approved.
            let mut write = |approved: Option<String>, attempts: u32, last_attempt: i64, proposal: &Option<(Vec<plan::Proposed>, Value)>, notes: &BTreeMap<String, String>| -> Result<PlanOutcome> {
                let Some((items, _)) = proposal else { bail!("there is no proposal to write: {reason_in}") };
                progress(&format!("{goal}: proposal of {} item(s) passed its checks; writing it", items.len()));
                let pi = format!("PI-{}", cfg.project.product.id_prefix);
                let highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix).get(&pi).copied().unwrap_or(0);
                let block = journal.reserve(goal, &pi, highest, items.len() as u64)?;
                let new_ids: Vec<String> = (block.first..=block.last).map(|k| format!("{pi}-{k:03}")).collect();
                let approved = approved.filter(|_| !cfg.project.owner.reserves("plan.approve"));
                let note: String = notes.values().cloned().collect::<Vec<_>>().join("");
                let (ids, q) = {
                    let _checkout = checkout(&mut client)?;
                    plan::write_plan(&mut client, goal, items, &new_ids, &format!("{} for {goal} (attempt {last_attempt})", if scout.is_some() { plan::SCOUT_MARKER } else { plan::PLAN_MARKER }), &note, approved.as_deref())?
                };
                Ok(PlanOutcome { goal: goal.into(), items: ids, question: q, commit: String::new(), attempts, approved: approved.is_some() })
            };
            let (verdict, reason): (String, String) = match sort {
                Sort::Agent if node.is_some_and(|n| n.changes != Some(false)) => {
                    let node = node.unwrap_or_else(|| unreachable!("an agent node"));
                    let pname = if scout.is_some() { planner.clone() } else { node.profile.clone().unwrap_or_else(|| planner.clone()) };
                    let pprofile = cfg.profiles.profile.get(&pname).with_context(|| format!("no profile `{pname}`"))?;
                    let (adapter, program) = adapter_for(cfg, &pname)?;
                    ready(cfg, &pname, adapter.as_ref(), progress)?;
                    let template_path = scout.map(|s| s.template.clone()).or_else(|| node.template.clone()).or_else(|| kind.template.clone()).context("the planning node names no template")?;
                    let template = cfg.text_of(&template_path)?;
                    attempts += 1;
                    let ws = Workspace::open(cfg, &root, &base, goal)?;
                    let mut values: BTreeMap<&str, String> = BTreeMap::new();
                    values.insert("item_id", goal.into());
                    values.insert("item_name", w.name.clone());
                    values.insert("item_body", body.clone());
                    values.insert("model", cfg.project.product.model.clone());
                    values.insert("references", refs.clone());
                    values.insert("kinds", kinds.clone());
                    values.insert("max_items", max_items.to_string());
                    values.insert("gaps", if scout.is_some() { crate::gaps::overview(cfg)? } else { "not looked for in this step".into() });
                    values.insert("result_path", RESULT_FILE.into());
                    values.insert("digest", digest.clone());
                    values.insert("existing", existing_text.clone());
                    values.insert("attempt_time", author_time(cfg));
                    values.insert("sizes", sizes_text(journal, &mut client)?);
                    let given = skills_for(cfg, pprofile, crate::skills::Step { kind: &kind_name, role: if scout.is_some() { who } else { node.role.as_deref().unwrap_or(who) }, judges: Some(false), ..Default::default() }, &[], progress)?;
                    values.insert("skills", given.text.clone());
                    given.write_to(&ws.dir)?;
                    let text = brief::render(&template, &values)?;
                    std::fs::write(ws.dir.join(HOBSMITH_DIR).join("brief.md"), &text)?;
                    let attempt = journal.start_attempt(&NewAttempt {
                        item: goal.into(),
                        step: step.into(),
                        profile: pname.clone(),
                        ecosystem: pprofile.ecosystem.clone(),
                        model: pprofile.model_word().into(),
                        prompt_version: prompt_version(&template, &given),
                        base_commit: base.clone(),
                    })?;
                    last_attempt = attempt.number;
                    let log = cfg.state_dir().join("logs").join(format!("{goal}-{step}-{}.jsonl", attempt.number));
                    progress(&format!("{goal}: {} attempt {} with {} ({})", if scout.is_some() { "scouting" } else { "planning" }, attempt.number, pname, pprofile.model_word()));
                    let mut req = run_request(cfg, pprofile, &ws, text, log.clone(), ref_dirs.clone());
                    req.answers = true;
                    if let Some((p, s, message)) = go_on.take()
                        && p == pname
                        && adapter.keeps_sessions(&req.sandbox)
                    {
                        progress(&format!("{goal}: goes on with the session of its last attempt"));
                        req.session = Some(s);
                        req.brief = message;
                    }
                    req.write_by = pprofile.write_by().filter(|_| adapter.keeps_sessions(&req.sandbox));
                    let out = run_agent(cfg, journal, adapter.as_ref(), &pname, pprofile, goal, &attempt, who, &req, progress)?;
                    journal.record_usage(attempt.id, &out.usage)?;
                    if out.nudged {
                        progress(&format!("{goal}: attempt {} had written nothing after three fifths of its time; it was told to begin writing", attempt.number));
                        journal.event("nudge", Some(goal), json!({"attempt": attempt.number, "wrote": out.result.is_some()}));
                    }
                    let changed = ws.changed_paths()?;
                    let mut problems = Vec::new();
                    if !changed.is_empty() {
                        problems.push(format!("the planning step may write only its result file, but it changed: {}", changed.join(", ")));
                    }
                    // Nothing is left to do for the goal: a person has the last word on that.
                    let reached = out.result.as_ref().filter(|r| scout.is_none() && r["status"] == "reached").map(|r| r["summary"].as_str().unwrap_or("").trim().to_string());
                    if let Some(why) = &reached {
                        if why.is_empty() {
                            problems.push("it says that the goal is reached, and not why (`summary`)".into());
                        }
                        let open: Vec<&str> = existing.iter().filter(|w| w.status != "done").map(|w| w.id.as_str()).collect();
                        if !open.is_empty() {
                            problems.push(format!("it says that the goal is reached, and these items of it are open: {}", open.join(", ")));
                        }
                    }
                    let read = match &out.result {
                        Some(_) if reached.is_some() => Ok(vec![]),
                        Some(r) => plan::read_proposal(r),
                        None => Err(anyhow::anyhow!("no readable result file at {RESULT_FILE} ({})", out.detail)),
                    };
                    let items = match read {
                        // A scout that finds nothing worth doing has done its work.
                        // So has a planner that finds the rest of the way planned already.
                        Ok(items) if (scout.is_some() || reached.is_some() || existing.iter().any(|w| w.status != "done")) && items.is_empty() => items,
                        Ok(items) => {
                            let names: Vec<String> = existing.iter().map(|w| w.name.clone()).collect();
                            let ids: Vec<String> = existing.iter().map(|w| w.id.clone()).collect();
                            problems.extend(plan::check_proposal(cfg, &items, &names, &ids, max_items));
                            items
                        }
                        Err(e) => {
                            problems.push(format!("{e:#}"));
                            vec![]
                        }
                    };
                    let blocked = out.result.as_ref().and_then(|r| r.get("status")).and_then(Value::as_str) == Some("blocked");
                    journal.end_attempt(attempt.id, out.exit.as_str(), out.result.as_ref().and_then(|r| r.get("status")).and_then(Value::as_str), None, program_version(&program).as_deref(), Some(&log.display().to_string()))?;
                    journal.record_verdict(
                        Some(attempt.id),
                        &Verdict {
                            item: goal.into(),
                            check: "plan-proposal".into(),
                            sort: "command".into(),
                            verdict: if problems.is_empty() { "pass".into() } else { "fail".into() },
                            judged: format!("attempt {}", attempt.id),
                            evidence: problems.join("\n"),
                        },
                    )?;
                    ws.remove();
                    if blocked {
                        proposal = None;
                        ("blocked".into(), format!("the planning step is blocked: {}", problems.join("; ")))
                    } else if let Some(why) = reached.filter(|_| problems.is_empty()) {
                        progress(&format!("{goal}: the planner says that the goal is reached; a person is asked"));
                        let question = {
                            let _checkout = checkout(&mut client)?;
                            plan::ask_reached(&mut client, goal, &why)?
                        };
                        let out = PlanOutcome { goal: goal.into(), items: vec![], question, commit: String::new(), attempts, approved: false };
                        return finish_plan(journal, goal, &kind_name, node_name.as_str(), visit, entered, out);
                    } else if problems.is_empty() && items.is_empty() {
                        progress(&format!("{goal}: the {who} found nothing {} now", if scout.is_some() { "worth doing" } else { "more to plan" }));
                        let out = PlanOutcome { goal: goal.into(), items: vec![], question: String::new(), commit: String::new(), attempts, approved: true };
                        return finish_plan(journal, goal, &kind_name, node_name.as_str(), visit, entered, out);
                    } else if problems.is_empty() {
                        proposal = Some((items, out.result.clone().unwrap_or(Value::Null)));
                        digest.clear();
                        ("proposed".into(), String::new())
                    } else {
                        progress(&format!("{goal}: attempt {} failed its checks: {}", attempt.number, problems.join("; ")));
                        proposal = None;
                        let list = problems.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n");
                        // What it looked up is in its session; a fresh one would look it all up again.
                        go_on = out.session.clone().map(|s| {
                            let message = format!("Your result was refused:\n{list}\n\nThe file {RESULT_FILE} is not there any more. Write it again, whole and in the form your brief gives, with these put right and the rest as it was. Look nothing up that you know.");
                            (pname.clone(), s, message)
                        });
                        let was = out.result.as_ref().map(|r| format!("\nIts proposal was this. Keep what is right in it:\n\n```json\n{r}\n```\n")).unwrap_or_default();
                        digest = format!("\nA previous attempt at this planning step was refused for these reasons; avoid them:\n{list}\n{was}");
                        ("invalid".into(), problems.join("; "))
                    }
                }
                Sort::Agent => {
                    let node = node.unwrap_or_else(|| unreachable!("an agent node"));
                    let Some((items, raw)) = &proposal else { bail!("`{node_name}` has no proposal to judge: {reason_in}") };
                    let review = crate::config::Review {
                        role: node.role.clone().unwrap_or_else(|| "reviewer".into()),
                        profile: node.profile.clone().context("an agent node without a profile")?,
                        template: node.template.clone().context("an agent node without a template")?,
                        checks: node.evidence.clone(),
                        rounds: None,
                        verdicts: node.verdicts.clone(),
                    };
                    let subject = ReviewSubject {
                        item: goal,
                        item_name: &w.name,
                        item_body: &body,
                        repo: &root,
                        commit: &base,
                        base: &base,
                        author_report: format!("{} {} item(s), in `{HOBSMITH_DIR}/proposal.json`. The goal's existing items:\n{existing_text}", if scout.is_some() { "A scout looked for work that nobody had asked for, beside the plan. For each item, open the places it names: refuse one whose problem is not real, is covered by an existing item, or does not serve the goal. It proposes" } else { "A plan of" }, items.len()),
                        gate: "- the proposal passed Hobsmith's own checks of a plan (size, kinds, dependencies, write paths)".into(),
                        earlier: earlier_reviews.clone(),
                        files: vec![("proposal.json", serde_json::to_string_pretty(raw)?)],
                        facts: None,
                        outputs: BTreeMap::new(),
                        added: String::new(),
                        skills: skills_for(cfg, cfg.profiles.profile.get(&review.profile).with_context(|| format!("no profile `{}`", review.profile))?, crate::skills::Step { kind: &kind_name, role: &review.role, judges: Some(true), ..Default::default() }, &[], progress)?,
                        lessons: "none".into(),
                    };
                    let r = run_review(cfg, journal, &review, &subject, &refs, &ref_dirs, progress)?;
                    notes.insert(node_name.clone(), format!(" {} by {}: {}. {} {}", node_name, review.profile, r.verdict, r.summary, r.findings_text().replace('\n', " ")));
                    if r.verdict == "revise" {
                        earlier_reviews.push_str(&format!("Review round {visit}: {}\n{}\n\n", r.summary, r.findings_text()));
                        digest = format!("\nThe reviewer sent your previous proposal back. Propose again, fixing these findings; where you disagree, say why in the item bodies.\n{}\n", r.findings_text());
                        progress(&format!("{goal}: the review sent the proposal back (round {visit})"));
                    }
                    (r.verdict.clone(), r.summary.clone())
                }
                Sort::Action => {
                    let action = node.and_then(|n| n.action.clone()).unwrap_or_default();
                    match action.as_str() {
                        "hobsmith:approve-plan" => {
                            let out = write(Some(format!("The workflow approved the plan (it went {}); the owner does not reserve the approval of plans (ADR-SMT-028 §7).", path.join(" → "))), attempts, last_attempt, &proposal, &notes)?;
                            return finish_plan(journal, goal, &kind_name, node_name.as_str(), visit, entered, out);
                        }
                        "hobsmith:propose-plan" => {
                            let out = write(None, attempts, last_attempt, &proposal, &notes)?;
                            return finish_plan(journal, goal, &kind_name, node_name.as_str(), visit, entered, out);
                        }
                        "hobsmith:pause" => bail!("no acceptable plan after {attempts} attempt(s): {}", if reason_in.is_empty() { "see the journal".to_string() } else { reason_in.clone() }),
                        other => bail!("planning node `{node_name}`: `{other}` is not an action of planning"),
                    }
                }
                _ => {
                    // The owner: the plan, if there is one, is written for them to approve.
                    if proposal.is_none() {
                        bail!("{goal} needs the owner: {reason_in}");
                    }
                    let out = write(None, attempts, last_attempt, &proposal, &notes)?;
                    return finish_plan(journal, goal, &kind_name, node_name.as_str(), visit, entered, out);
                }
            };
            let (to, _) = graph.next(&node_name, &verdict);
            journal.event("node_exit", Some(goal), json!({"kind": kind_name, "node": node_name, "verdict": verdict, "reason": reason.chars().take(300).collect::<String>(), "to": to, "duration_ms": entered.elapsed().as_millis() as u64}));
            path.push(format!("{node_name} {verdict}"));
            (verdict_in, reason_in) = (verdict, reason);
            node_name = to;
        }
    })();
    // Release before committing, so the commit does not record Hobsmith's claim.
    let _checkout = checkout(&mut client)?;
    let _ = client.release(goal);
    client.reload()?;
    let mut out = match result {
        Ok(o) => o,
        Err(e) => {
            commit_model_files(&root, &mut client, goal, &[], &format!("{goal}: released by Hobsmith after a failed planning round"))?;
            journal.event("item_end", Some(goal), json!({"kind": kind_name, "planning": true, "outcome": "error", "reason": format!("{e:#}"), "duration_ms": plan_started.elapsed().as_millis() as u64}));
            return Err(e);
        }
    };
    // It proposed nothing and asks: the goal may be reached.
    let reached = out.items.is_empty() && !out.approved;
    let message = if reached {
        format!("{goal}: reached, says the planner; a person is asked ({goal}#{})", out.question)
    } else if out.items.is_empty() {
        format!("{goal}: looked over by Hobsmith; nothing proposed")
    } else if out.approved {
        format!("{goal}: plan proposed by Hobsmith, approved by the workflow ({goal}#{})", out.question)
    } else {
        format!("{goal}: plan proposed by Hobsmith, awaiting approval ({goal}#{})", out.question)
    };
    out.commit = commit_model_files(&root, &mut client, goal, &out.items, &message)?;
    journal.event("item_end", Some(goal), json!({"kind": kind_name, "planning": true, "outcome": if out.approved { "approved" } else if reached { "reached" } else { "planned" }, "items": out.items, "attempts": out.attempts, "commit": out.commit, "duration_ms": plan_started.elapsed().as_millis() as u64}));
    if !out.approved {
        journal.event("waiting", Some(goal), json!({"who": "owner", "question": format!("{}: {goal}#{}", if reached { "is the goal reached" } else { "approve the plan" }, out.question)}));
    }
    Ok(out)
}

/// How long one session of a driven kind's author may take, for the planner.
fn author_time(cfg: &Config) -> String {
    let times: std::collections::BTreeSet<String> = cfg.kinds.kind.values().filter(|k| k.planner.is_none()).filter_map(|k| k.author_profile_in(cfg)).filter_map(|p| cfg.profiles.profile.get(&p)).map(|p| p.attempt_time.clone()).collect();
    times.into_iter().collect::<Vec<_>>().join(" or ")
}

/// What recent items took, so that a planner can size new ones by what happened and not by guess.
fn sizes_text(journal: &Journal, client: &mut ModelClient) -> Result<String> {
    let mut lines = Vec::new();
    for (item, attempts, cut_off, minutes) in journal.sizes(15)? {
        let Ok(w) = client.work_item(&item) else { continue };
        let cut = if cut_off > 0 { format!(", {cut_off} of them out of time") } else { String::new() };
        lines.push(format!("- {item} {} ({}): {attempts} session(s){cut}, {minutes} min", w.name, w.kind.as_deref().unwrap_or("?")));
    }
    Ok(if lines.is_empty() { "nothing has run yet".into() } else { lines.join("\n") })
}

fn program_version(program: &str) -> Option<String> {
    crate::agent::version_of(program)
}

/// Commit the files of the given elements, and only those, as Hobsmith.
pub fn commit_model_files(root: &Path, client: &mut ModelClient, goal: &str, ids: &[String], message: &str) -> Result<String> {
    let mut paths = Vec::new();
    for id in std::iter::once(goal.to_string()).chain(ids.iter().cloned()) {
        let e = client.call("get_element", json!({"ref": id}))?;
        let f = e.get("file").and_then(Value::as_str).with_context(|| format!("no file for {id}"))?;
        let p = Path::new(f);
        let rel = p.strip_prefix(root).with_context(|| format!("{} is outside {}", p.display(), root.display()))?;
        paths.push(rel.display().to_string());
    }
    commit_paths(root, &paths, message)
}

/// Commit these files or folders, and only those, as Hobsmith.
pub fn commit_paths(root: &Path, paths: &[String], message: &str) -> Result<String> {
    // Several runs may commit at once; git's index lock makes one of them wait.
    for tries in 0.. {
        let mut args = vec!["add", "--"];
        args.extend(paths.iter().map(String::as_str));
        let added = git(root, &args);
        // Nothing changed in these files: git would say so in words that depend on what else lies about.
        let mut staged = vec!["diff", "--cached", "--quiet", "HEAD", "--"];
        staged.extend(paths.iter().map(String::as_str));
        if added.is_ok() && git(root, &staged).is_ok() {
            break;
        }
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["commit", "--quiet", "-m", message, "--"])
            .args(paths)
            .env("GIT_AUTHOR_NAME", "Hobsmith")
            .env("GIT_AUTHOR_EMAIL", "hobsmith@localhost")
            .env("GIT_COMMITTER_NAME", "Hobsmith")
            .env("GIT_COMMITTER_EMAIL", "hobsmith@localhost")
            .output()?;
        if added.is_ok() && out.status.success() {
            break;
        }
        let err = match &added {
            Err(e) => format!("{e:#}"),
            Ok(_) => format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
        };
        if err.contains("index.lock") && tries < 20 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            continue;
        }
        bail!("committing {}: {}", paths.join(", "), err.trim());
    }
    git(root, &["rev-parse", "--short", "HEAD"])
}

/// Check a kind's entry conditions for an item (named queries of layout 1, or scripts).
/// Returns the reasons it may not start; empty when it may.
pub fn entry_problems(cfg: &Config, client: &mut ModelClient, item: &str, entries: &[crate::config::Entry]) -> Result<Vec<String>> {
    use crate::config::Entry;
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let body = crate::acceptance::item_text(&e);
    let mut out = Vec::new();
    for entry in entries {
        match entry {
            Entry::Named(q) if q == "adrs-accepted" => {
                for adr in named_ids(&body, "ADR-") {
                    match client.call("get_element", json!({"ref": adr})) {
                        Ok(a) if a.get("status").and_then(Value::as_str) == Some("accepted") => {}
                        Ok(a) => out.push(format!("{adr} is `{}`, not accepted", a.get("status").and_then(Value::as_str).unwrap_or("?"))),
                        Err(_) => out.push(format!("{adr} does not exist")),
                    }
                }
            }
            Entry::Named(q) if q == "achieved-approved" => {
                for r in e.pointer("/frontmatter/achieves").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
                    let req = client.call("get_element", json!({"ref": r}))?;
                    if req.get("status").and_then(Value::as_str) != Some("approved") {
                        out.push(format!("{r} is not approved"));
                    }
                }
            }
            Entry::Named(q) => out.push(format!("entry query `{q}` is not available in this Hobsmith")),
            Entry::Script { script } => {
                let mut cmd = std::process::Command::new("sh");
                cmd.arg("-c").arg(script).current_dir(&cfg.root).env("HOBSMITH_ITEM", item);
                match crate::workspace::within(cmd, crate::config::SCRIPT_LIMIT)?.0 {
                    Some(true) => {}
                    Some(false) => out.push(format!("entry script `{script}` refused")),
                    None => out.push(format!("entry script `{script}` was stopped: it had not ended after {}", crate::config::duration_words(crate::config::SCRIPT_LIMIT))),
                }
            }
        }
    }
    Ok(out)
}

/// Ids starting with `prefix` (such as `ADR-`) named in a text, in order, without repeats.
pub fn named_ids(text: &str, prefix: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(prefix) {
        let tail = &rest[i..];
        let end = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).unwrap_or(tail.len());
        let id = tail[..end].trim_end_matches('-');
        let ok = id.rsplit_once('-').is_some_and(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) && id.matches('-').count() >= 2;
        let starts_word = i == 0 || !rest[..i].ends_with(|c: char| c.is_ascii_alphanumeric());
        if ok && starts_word && !out.iter().any(|x| x == id) {
            out.push(id.to_string());
        }
        rest = &tail[prefix.len()..];
    }
    out
}

#[derive(Debug, Serialize)]
pub struct RunOutcomeSummary {
    pub item: String,
    /// `passed`, `waiting` (on a person), `blocked`, `exhausted` or `stopped_early`.
    pub outcome: String,
    pub branch: Option<String>,
    pub base: String,
    pub commit: Option<String>,
    pub checks: Vec<crate::workspace::CheckRun>,
    pub attempts: u32,
    pub reason: String,
    pub usage: Vec<crate::journal::Usage>,
}

/// Whether a commit of record says its review passed, so that the workflow would have merged it
/// (ADR-SMT-033 §1). A disputed, owner or unreviewed result says otherwise.
pub fn review_passed(message: &str) -> bool {
    let message = crate::formerly::now(message);
    message.contains("Hobsmith-Review: pass") || message.contains("Hobsmith-Review: arbitrated")
}

/// The trailer of a commit of record that its workflow gave to `hobsmith:merge`. One that ended in
/// `hobsmith:hold` has none: a person decides on it, whatever its review said.
pub const MERGE_ASKED: &str = "Hobsmith-Merge: asked";

/// Whether a merge that did not go through may be tried again without a person: the workflow asked
/// for the merge, and the review passed.
fn may_retry(message: &str) -> bool {
    message.lines().any(|l| l == MERGE_ASKED) && review_passed(message)
}

/// Tries again the merge of each passed result whose merge was held (ADR-SMT-033): its branch is
/// not in the product's branch yet, its item is not done, its workflow asked for the merge and its
/// review passed. Returns the items
/// merged and the failures not reported before (`told` keeps the branch and commit reported).
/// A result that was refused for what it is, is tried again only once the product's branch changed. The
/// caller does not hold the checkout.
pub fn retry_held_merges(cfg: &Config, client: &mut ModelClient, told: &mut std::collections::BTreeSet<String>, say: &mut dyn FnMut(&str)) -> Result<Vec<(String, Result<(), String>)>> {
    let root = &cfg.root;
    let mut out = Vec::new();
    let branches = git(root, &["for-each-ref", "--format=%(refname:short) %(objectname)", "refs/heads/hobsmith/"])?;
    for line in branches.lines() {
        let Some((branch, commit)) = line.split_once(' ') else { continue };
        let item = branch.trim_start_matches("hobsmith/");
        // An item that is running deals with its own branch.
        if crate::lock::running(item) {
            continue;
        }
        let in_product = std::process::Command::new("git").arg("-C").arg(root).args(["merge-base", "--is-ancestor", commit, "HEAD"]).status()?.success();
        if in_product || !may_retry(&git(root, &["log", "-1", "--format=%B", commit])?) {
            continue;
        }
        let Ok(w) = client.work_item(item) else { continue };
        if w.status == "done" {
            continue;
        }
        // The merge needs a clean checkout; the next pass tries again.
        if !git(root, &["status", "--porcelain", "--untracked-files=no"])?.is_empty() {
            break;
        }
        let key = format!("{branch} {commit} {}", crate::merge::substance(cfg)?);
        if told.contains(&key) {
            continue;
        }
        let fork = git(root, &["merge-base", "HEAD", commit])?;
        let names = w.kind.as_deref().map(|k| crate::merge::checks_of(cfg, k)).unwrap_or_default();
        match crate::merge::merge_checked(cfg, client, item, branch, &fork, &names, say) {
            Ok(()) => {
                if !cfg.project.owner.reserves("adr.accept") {
                    accept_merged_adrs(cfg, client, &fork, branch, item)?;
                }
                out.push((item.to_string(), Ok(())));
            }
            Err(e) => {
                if told.insert(key) {
                    crate::events::append(&cfg.state_dir().join(crate::events::FILE), "merge_retry", Some(item), json!({"branch": branch, "reason": format!("{e:#}")}))?;
                    out.push((item.to_string(), Err(format!("{e:#}"))));
                }
            }
        }
    }
    Ok(out)
}

/// Marks the text of a follow-up item (ADR-SMT-028 §7).
pub const FOLLOW_UP_MARKER: &str = "Follow-up of the review of";

/// After a merge: accept the ADRs the result proposed, when the owner does not reserve
/// `adr.accept` and the review passed (ADR-SMT-028 §7). Returns the ids accepted.
pub fn accept_merged_adrs(cfg: &Config, client: &mut ModelClient, base: &str, branch: &str, item: &str) -> Result<Vec<String>> {
    let _checkout = checkout(client)?;
    accept_merged_adrs_locked(cfg, client, base, branch, item)
}

/// `accept_merged_adrs` for a caller that already holds the checkout: `CHECKOUT` is not reentrant.
fn accept_merged_adrs_locked(cfg: &Config, client: &mut ModelClient, base: &str, branch: &str, item: &str) -> Result<Vec<String>> {
    let root = &cfg.root;
    let model = &cfg.project.product.model;
    let changed = git(root, &["diff", "--name-only", &format!("{base}...{branch}"), "--", model])?;
    let mut accepted = Vec::new();
    for path in changed.lines().filter(|p| p.ends_with(".md")) {
        let Ok(text) = std::fs::read_to_string(root.join(path)) else { continue };
        let front = text.strip_prefix("---\n").and_then(|t| t.split_once("\n---").map(|(f, _)| f)).unwrap_or("");
        let field = |k: &str| front.lines().find_map(|l| l.strip_prefix(&format!("{k}:")).map(|v| v.trim().trim_matches('"').to_string()));
        if field("type").as_deref() != Some("ADR") || !matches!(field("status").as_deref(), Some("proposed" | "draft")) {
            continue;
        }
        let Some(id) = field("id") else { continue };
        client.apply_checked(&[crate::model::Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(id.clone()), fields: json!({"status": "accepted"}), doc: None }])?;
        accepted.push(id);
    }
    if let Some((first, rest)) = accepted.split_first() {
        commit_model_files(root, client, first, rest, &format!("{}: accepted by the workflow: proposed by {item}, whose review passed; the owner does not reserve the acceptance of ADRs (ADR-SMT-028 §7)", accepted.join(", ")))?;
    }
    Ok(accepted)
}

/// After a merge: the findings a passed review left open become a new item of the same kind, so
/// that nobody has to carry them by hand (ADR-SMT-028 §7). Nits, and what the review of a follow-up
/// left open, get none: `hobsmith history` shows them. Returns the new item's id.
pub fn follow_up_findings(cfg: &Config, journal: &Journal, client: &mut ModelClient, item: &str, findings: &[Value]) -> Result<Option<String>> {
    let open: Vec<&Value> = findings.iter().filter(|f| f.get("severity").and_then(Value::as_str) != Some("nit")).collect();
    if open.is_empty() {
        return Ok(None);
    }
    let _checkout = checkout(client)?;
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    if e.get("doc").and_then(Value::as_str).unwrap_or_default().contains(FOLLOW_UP_MARKER) {
        return Ok(None);
    }
    let fm = e.get("frontmatter").cloned().unwrap_or(Value::Null);
    // What was left open after a pressing item is not pressing itself: the follow-up gets no priority.
    let work: Vec<Value> = fm.get("metadata").and_then(Value::as_array).into_iter().flatten().filter(|m| m.get("type").and_then(Value::as_str) == Some("Hobsmith::WorkItem")).cloned().collect();
    let pi = format!("PI-{}", cfg.project.product.id_prefix);
    let highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix).get(&pi).copied().unwrap_or(0);
    let block = journal.reserve(item, &pi, highest, 1)?;
    let id = format!("{pi}-{:03}", block.first);
    let mut fields = json!({"id": id, "name": format!("Close the open findings of the review of {item}"), "status": "todo", "itemType": "task", "metadata": work});
    match (fm.get("parent").and_then(Value::as_str), fm.get("achieves").filter(|a| a.as_array().is_some_and(|a| !a.is_empty()))) {
        (Some(p), _) => fields["parent"] = json!(p),
        (None, Some(a)) => fields["achieves"] = a.clone(),
        // A top-level item needs one of the two; under the reviewed item, it is its follow-up.
        (None, None) => fields["parent"] = json!(item),
    }
    let lines: Vec<String> = open.iter().map(|f| finding_line(f)).collect();
    let closed: Vec<String> = open.iter().map(|f| format!("The finding at {} is closed, or the note says why it stays", f["where"].as_str().unwrap_or("(no place given)"))).collect();
    crate::acceptance::put(&mut fields, &closed);
    let doc = format!(
        "The review of {item} passed and its result is merged, with these findings open. Close each one, or say in the result why it should stay as it is:\n\n{}\n\n{FOLLOW_UP_MARKER} {item}, by Hobsmith's workflow.\n",
        lines.join("\n")
    );
    client.apply_checked(&[crate::model::Op { op: "create".into(), r#type: Some("PlanningItem".into()), parent: Some("Plan".into()), r#ref: None, fields, doc: Some(doc) }])?;
    commit_model_files(&cfg.root, client, &id, &[], &format!("{id}: the open findings of the review of {item}, by the workflow"))?;
    Ok(Some(id))
}

/// Where a reviewer writes its verdict (ADR-SMT-025).
pub const REVIEW_FILE: &str = ".hobsmith/review.json";

/// What a review decided: `pass`, `revise` or `owner`, with its findings.
#[derive(Debug, Clone, Serialize, serde::Deserialize)]
pub struct ReviewOutcome {
    pub verdict: String,
    pub findings: Vec<Value>,
    pub summary: String,
    /// The whole verdict file, for the fields a verdict carries (`text`, `items`).
    pub raw: Value,
    /// Named outputs the agent wrote to `.hobsmith/out/` (ADR-SMT-029).
    pub outputs: BTreeMap<String, String>,
}

impl ReviewOutcome {
    /// The findings as Markdown lines, for a digest, a commit message or a question.
    pub fn findings_text(&self) -> String {
        if self.findings.is_empty() {
            return "(no findings)".into();
        }
        self.findings.iter().map(finding_line).collect::<Vec<_>>().join("\n")
    }

    /// The review as a section of a commit message.
    pub fn message_section(&self, profile: &str) -> String {
        format!("Review ({profile}): {}\n{}\n\n{}", self.verdict, self.summary, self.findings_text())
    }
}

/// A finding as one Markdown line.
pub fn finding_line(f: &Value) -> String {
    let s = |k: &str| f.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let mut line = format!("- [{}] {}: {}", if s("severity").is_empty() { "minor".into() } else { s("severity") }, s("where"), s("what"));
    if !s("because").is_empty() {
        line.push_str(&format!(" Because: {}.", s("because").trim_end_matches('.')));
    }
    if !s("check").is_empty() {
        line.push_str(&format!(" Check: {}.", s("check").trim_end_matches('.')));
    }
    line
}

/// Read a reviewer's verdict file. A `pass` with a blocking finding is read as `revise`.
pub fn read_review(v: &Value) -> Option<ReviewOutcome> {
    read_verdict(v, &[])
}

/// Where a reviewer writes each finding as soon as it has it, one JSON object on a line, so that neither a
/// handover nor a session that breaks off loses it (ADR-SMT-044).
const FINDINGS_FILE: &str = ".hobsmith/findings.jsonl";

/// What a reviewer is told of that file.
pub(crate) const FINDINGS_RULE: &str = "\n\n## Write findings down as you go\n\nAppend each finding to `.hobsmith/findings.jsonl` as soon as you are sure of it, as one line of JSON in the form of `findings` in \
    your verdict: {\"severity\": \"...\", \"where\": \"...\", \"what\": \"...\", \"because\": \"...\", \"check\": \"...\"}. If one turns out to be wrong, append {\"withdrawn\": \"<its where>\", \"why\": \"...\"}. \
    Your verdict repeats every finding of that file that you did not withdraw, with the same `where`; Hobsmith adds one that is missing.\n";

/// The findings a reviewer wrote down and did not take back.
fn written_down(text: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for v in text.lines().filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok()) {
        if let Some(w) = v["withdrawn"].as_str() {
            out.retain(|f| f["where"].as_str().map(str::trim) != Some(w.trim()));
        } else if v["where"].is_string() && v["what"].is_string() && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// Add what the reviewer wrote down and its verdict leaves out. A blocking one makes a pass a revise.
fn complete(mut r: ReviewOutcome, written: &[Value]) -> (ReviewOutcome, usize) {
    let at = |f: &Value| f["where"].as_str().unwrap_or_default().trim().to_string();
    let missing: Vec<Value> = written.iter().filter(|w| !r.findings.iter().any(|f| at(f) == at(w) || f["what"] == w["what"])).cloned().collect();
    let n = missing.len();
    if r.verdict == "pass" && missing.iter().any(|f| f["severity"] == "blocking") {
        r.verdict = "revise".into();
        r.summary.push_str(" (A blocking finding that the reviewer wrote down was missing in its verdict; Hobsmith added it.)");
    }
    r.findings.extend(missing);
    (r, n)
}

/// The verdicts of a review when its node names none of its own (ADR-SMT-025).
pub const REVIEW_VERDICTS: &[&str] = &["pass", "revise", "owner"];

/// Read a judging agent's verdict file. `allowed` are the verdicts its node may give (ADR-SMT-028);
/// empty means a review's. `owner` and `defer` are always allowed. A `pass` with a blocking
/// finding counts as `revise` where `revise` is allowed.
pub fn read_verdict(v: &Value, allowed: &[String]) -> Option<ReviewOutcome> {
    let verdict = v.get("verdict").and_then(Value::as_str)?.trim().to_lowercase();
    let ok = if allowed.is_empty() { REVIEW_VERDICTS.contains(&verdict.as_str()) } else { allowed.iter().any(|a| a == &verdict) || verdict == "owner" || verdict == "defer" };
    if !ok {
        return None;
    }
    let findings: Vec<Value> = v.get("findings").and_then(Value::as_array).cloned().unwrap_or_default();
    let blocking = findings.iter().any(|f| f.get("severity").and_then(Value::as_str) == Some("blocking"));
    let may_revise = allowed.is_empty() || allowed.iter().any(|a| a == "revise");
    let verdict = if verdict == "pass" && blocking && may_revise { "revise".to_string() } else { verdict };
    Some(ReviewOutcome { verdict, findings, summary: v.get("summary").and_then(Value::as_str).unwrap_or("").trim().to_string(), raw: v.clone(), outputs: BTreeMap::new() })
}

/// What the review is about: a commit of `repo`, judged against `base`, plus files Hobsmith adds
/// to the reviewer's `.hobsmith/` folder (a plan's proposal, for example).
pub struct ReviewSubject<'a> {
    pub item: &'a str,
    pub item_name: &'a str,
    pub item_body: &'a str,
    pub repo: &'a Path,
    pub commit: &'a str,
    pub base: &'a str,
    pub author_report: String,
    pub gate: String,
    pub earlier: String,
    pub files: Vec<(&'a str, String)>,
    /// The walk's facts for `{{#when}}` sections, the outputs of earlier nodes, and fragments to
    /// append, for a judging node of a workflow (ADR-SMT-029).
    pub facts: Option<Value>,
    pub outputs: BTreeMap<String, String>,
    pub added: String,
    /// The skills the reviewer gets (ADR-SMT-024), and the lessons the author proposes for them,
    /// numbered, for the reviewer to keep or drop.
    pub skills: crate::skills::Given,
    pub lessons: String,
}

/// What a judge's brief is filled with.
pub(crate) fn review_values(cfg: &Config, review: &crate::config::Review, s: &ReviewSubject, refs: &str, diffstat: String, evidence: &str) -> BTreeMap<String, String> {
    let mut values: BTreeMap<String, String> = BTreeMap::new();
    values.insert("role".into(), review.role.clone());
    values.insert("item_id".into(), s.item.into());
    values.insert("item_name".into(), s.item_name.into());
    values.insert("item_body".into(), s.item_body.into());
    values.insert("model".into(), cfg.project.product.model.clone());
    values.insert("references".into(), refs.into());
    values.insert("skills".into(), s.skills.text.clone());
    values.insert("lessons".into(), s.lessons.clone());
    values.insert("base".into(), s.base.into());
    values.insert("commit".into(), s.commit.into());
    values.insert("diffstat".into(), if diffstat.is_empty() { "(no files changed)".into() } else { diffstat });
    values.insert("diff_path".into(), format!("{HOBSMITH_DIR}/diff.patch"));
    values.insert("author_report".into(), s.author_report.clone());
    values.insert("checks".into(), s.gate.clone());
    values.insert("review_checks".into(), evidence.to_string());
    values.insert("earlier".into(), if s.earlier.is_empty() { "none".into() } else { s.earlier.clone() });
    values.insert("result_path".into(), REVIEW_FILE.into());
    values.insert("verdicts".into(), if review.verdicts.is_empty() { REVIEW_VERDICTS.join(", ") } else { format!("{}, owner", review.verdicts.join(", ")) });
    for (k, v) in &s.outputs {
        values.insert(format!("out.{k}"), v.clone());
    }
    values
}

/// Run a kind's review step on a clean checkout of the subject's commit (ADR-SMT-025): the
/// review checks first, in scratch clones, then a fresh read-only session of the reviewer's
/// profile. A review that changes files or gives no readable verdict is tried once more, then
/// goes to the owner.
pub fn run_review(cfg: &Config, journal: &Journal, review: &crate::config::Review, s: &ReviewSubject, refs: &str, ref_dirs: &[PathBuf], progress: &mut dyn FnMut(&str)) -> Result<ReviewOutcome> {
    let profile = cfg.profiles.profile.get(&review.profile).with_context(|| format!("no profile `{}`", review.profile))?;
    let (adapter, program) = adapter_for(cfg, &review.profile)?;
    ready(cfg, &review.profile, adapter.as_ref(), progress)?;
    let template = cfg.text_of(&review.template)?;
    let mut evidence = Vec::new();
    for name in &review.checks {
        let run = cfg.components.check.get(name).and_then(|c| c.run.clone()).unwrap_or_else(|| "false".into());
        let scratch = Workspace::open(cfg, s.repo, s.commit, &format!("{}-review-{name}", s.item))?;
        progress(&format!("{}: review check `{name}`", s.item));
        let (ok, output) = crate::workspace::run_command(cfg, &scratch.dir, &run)?;
        scratch.remove();
        evidence.push(format!("### `{name}` ({}): {}\n```\n{output}\n```", if ok { "passed" } else { "failed" }, run));
    }
    let evidence = if evidence.is_empty() { "none declared".to_string() } else { evidence.join("\n\n") };
    let mut tries = 0;
    // A review proper, and not a judge with verdicts of its own.
    let reviews = review.verdicts.is_empty();
    let mut written = String::new();
    loop {
        tries += 1;
        let ws = Workspace::open(cfg, s.repo, s.commit, &format!("{}-review", s.item))?;
        let diffstat = git(&ws.dir, &["diff", "--stat", s.base, s.commit])?;
        std::fs::write(ws.dir.join(HOBSMITH_DIR).join("diff.patch"), git(&ws.dir, &["diff", s.base, s.commit])?)?;
        for (name, content) in &s.files {
            std::fs::write(ws.dir.join(HOBSMITH_DIR).join(name), content)?;
        }
        let values = review_values(cfg, review, s, refs, diffstat, &evidence);
        s.skills.write_to(&ws.dir)?;
        let mut text = brief::render_with(&template, &values, s.facts.as_ref())? + &s.added + crate::workspace::word_on_place(cfg, true);
        if reviews {
            text.push_str(FINDINGS_RULE);
            std::fs::write(ws.dir.join(FINDINGS_FILE), &written)?;
            if !written.trim().is_empty() {
                text.push_str("\nAn earlier session of this review broke off. What it had written down is in that file already. Look at each of these yourself, and withdraw one that does not hold.\n");
            }
        }
        if let Some(m) = profile.too_long(&review.profile, &text) {
            progress(&format!("{}: {m}", s.item));
        }
        std::fs::write(ws.dir.join(HOBSMITH_DIR).join("brief.md"), &text)?;
        let attempt = journal.start_attempt(&NewAttempt {
            item: s.item.into(),
            step: review.role.clone(),
            profile: review.profile.clone(),
            ecosystem: profile.ecosystem.clone(),
            model: profile.model_word().into(),
            prompt_version: prompt_version(&template, &s.skills),
            base_commit: s.commit.into(),
        })?;
        let log = cfg.state_dir().join("logs").join(format!("{}-{}-{}.jsonl", s.item, review.role, attempt.number));
        progress(&format!("{}: {} {} with {} ({})", s.item, review.role, attempt.number, review.profile, profile.model_word()));
        let mut req = run_request(cfg, profile, &ws, text, log.clone(), ref_dirs.to_vec());
        req.result_path = ws.dir.join(REVIEW_FILE);
        if reviews && adapter.keeps_sessions(&req.sandbox) {
            req.judges = true;
            req.hand_over_at = profile.hand_over_for(s.item);
        }
        let out = run_agent(cfg, journal, adapter.as_ref(), &review.profile, profile, s.item, &attempt, &review.role, &req, progress)?;
        journal.record_usage(attempt.id, &out.usage)?;
        for (held, note) in &out.handovers {
            progress(&format!("{}: {} {} handed over to a fresh session at {held} tokens", s.item, review.role, attempt.number));
            journal.event("handover", Some(s.item), json!({"attempt": attempt.number, "role": review.role, "tokens": held, "text": note}));
        }
        written = std::fs::read_to_string(ws.dir.join(FINDINGS_FILE)).unwrap_or_default();
        let changed = ws.changed_paths()?;
        let read = out.result.as_ref().and_then(|v| read_verdict(v, &review.verdicts));
        let status = read.as_ref().map(|r| r.verdict.clone());
        journal.end_attempt(attempt.id, out.exit.as_str(), status.as_deref(), None, version_of(&program).as_deref(), Some(&log.display().to_string()))?;
        let outputs = read_outputs(&ws.dir);
        ws.remove();
        let problem = if !changed.is_empty() {
            Some(format!("the review changed files ({}), which a review may not", changed.join(", ")))
        } else if read.is_none() {
            Some(format!("no readable verdict in {REVIEW_FILE} ({})", out.detail))
        } else {
            None
        };
        if let Some(p) = problem {
            journal.record_verdict(Some(attempt.id), &Verdict { item: s.item.into(), check: "review".into(), sort: "agent".into(), verdict: "error".into(), judged: s.commit.into(), evidence: p.clone() })?;
            progress(&format!("{}: review {} unusable: {p}", s.item, attempt.number));
            if tries < 2 {
                continue;
            }
            return Ok(ReviewOutcome { verdict: "owner".into(), findings: vec![], summary: format!("The review gave no usable verdict twice: {p}. The owner reviews the result alone."), raw: Value::Null, outputs: BTreeMap::new() });
        }
        let mut r = read.expect("checked above");
        r.outputs = outputs;
        if reviews {
            let (whole, added) = complete(r, &written_down(&written));
            r = whole;
            if added > 0 {
                progress(&format!("{}: {added} finding(s) that the reviewer wrote down were missing in its verdict; added", s.item));
            }
        }
        journal.record_verdict(Some(attempt.id), &Verdict { item: s.item.into(), check: "review".into(), sort: "agent".into(), verdict: r.verdict.clone(), judged: s.commit.into(), evidence: serde_json::to_string(&r.findings)? })?;
        progress(&format!("{}: {} verdict `{}` with {} finding(s)", s.item, review.role, r.verdict, r.findings.len()));
        return Ok(r);
    }
}

/// The named outputs a node wrote to `.hobsmith/out/<name>.md` (ADR-SMT-029).
pub(crate) fn read_outputs(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for e in std::fs::read_dir(dir.join(crate::workflow::OUT_DIR)).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "md")
            && let (Some(name), Ok(text)) = (p.file_stem().and_then(|n| n.to_str()), std::fs::read_to_string(&p))
        {
            out.insert(name.to_string(), text);
        }
    }
    out
}

/// Begins the question a reviewer's `owner` verdict puts to the owner.
pub const REVIEWER_ASKS: &str = "The reviewer of";

/// Begins the question Hobsmith asks when an item's budget is used up (ADR-SMT-023).
pub const BUDGET_MARKER: &str = "Budget used up:";

/// When the owner last answered a budget question on the item, in the journal's time form; the
/// budget counts from there.
pub(crate) fn budget_since(client: &mut ModelClient, item: &str) -> Result<Option<String>> {
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    Ok(e.pointer("/frontmatter/questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|q| q.get("text").and_then(Value::as_str).is_some_and(|t| t.starts_with(BUDGET_MARKER)))
        .filter_map(|q| q.get("answeredAt").and_then(Value::as_str))
        .map(|t| t.replace('T', " ").trim_end_matches('Z').to_string())
        .max())
}

/// Size of the id block reserved per prefix for one item.
pub const ID_BLOCK: u64 = 10;

pub(crate) fn globset_of(patterns: &[String]) -> Result<globset::GlobSet> {
    let mut b = globset::GlobSetBuilder::new();
    for p in patterns {
        b.add(globset::Glob::new(p)?);
    }
    Ok(b.build()?)
}

/// The roles an agent may ask, for the brief.
pub fn roles_text(cfg: &Config) -> String {
    if cfg.kinds.role.is_empty() {
        return "none; questions go to the owner".into();
    }
    cfg.kinds.role.iter().map(|(n, r)| format!("`{n}`: {}", r.description.as_deref().unwrap_or("(no description)"))).collect::<Vec<_>>().join("; ")
}

/// What else is running now, for the brief (ADR-SMT-021).
pub fn board_text(journal: &Journal, client: &mut ModelClient, item: &str) -> Result<String> {
    let mut lines = Vec::new();
    for a in journal.in_flight(item)? {
        let kind = client.work_item(&a.item).ok().and_then(|w| w.kind).unwrap_or_else(|| "?".into());
        let line = format!("- {} ({}, step {}, kind {kind})", a.item, a.profile, a.step);
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    Ok(if lines.is_empty() { "nothing else is running".into() } else { lines.join("\n") })
}

/// Questions in a result file addressed to a role: (role, text).
pub fn role_questions(result: Option<&Value>) -> Vec<(String, String)> {
    result
        .and_then(|r| r.get("questions"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|q| {
            let to = q.get("to").and_then(Value::as_str)?.trim().to_string();
            if to.is_empty() || to == "owner" || to == "person" {
                return None;
            }
            Some((to, q.get("text").and_then(Value::as_str).unwrap_or_default().to_string()))
        })
        .collect()
}

/// The questions of a result that are for a person: those addressed to no role, to `owner` or
/// to `person`, and plain strings.
pub fn person_questions(result: Option<&Value>) -> Vec<String> {
    result
        .and_then(|r| r.get("questions"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|q| match q {
            Value::String(t) => Some(t.clone()),
            other => {
                let to = other.get("to").and_then(Value::as_str).unwrap_or("").trim();
                (to.is_empty() || to == "owner" || to == "person").then(|| other.get("text").and_then(Value::as_str).unwrap_or_default().to_string())
            }
        })
        .filter(|t| !t.trim().is_empty())
        .collect()
}

/// New elements created outside the item's reserved id blocks.
pub fn id_breaches(ws: &Path, model: &str, product: &str, changed: &[String], highest: &BTreeMap<String, u64>, blocks: &[crate::journal::Reservation]) -> Vec<crate::workspace::ScopeBreach> {
    let mut out = Vec::new();
    for path in changed.iter().filter(|p| p.starts_with(&format!("{model}/")) && p.ends_with(".md")) {
        let Ok(text) = std::fs::read_to_string(ws.join(path)) else { continue };
        let Some(id) = crate::ids::front_matter_id(&text) else { continue };
        let Some((prefix, n)) = crate::ids::split(&id, product) else { continue };
        if n <= highest.get(&prefix).copied().unwrap_or(0) {
            continue; // an element that existed at the base
        }
        if !blocks.iter().any(|b| b.prefix == prefix && (b.first..=b.last).contains(&n)) {
            out.push(crate::workspace::ScopeBreach { path: path.clone(), reason: format!("it creates {id}, outside the ids reserved for this item; use only those listed in the brief") });
        }
    }
    out
}

/// The kinds a work item can be given, one line each, for a brief: those that are not planned as goals.
pub fn kinds_text(cfg: &Config) -> String {
    cfg.kinds
        .kind
        .iter()
        .filter(|(_, k)| k.planner.is_none())
        .map(|(n, k)| format!("- `{n}`: {}", k.description.as_deref().unwrap_or("(no description)")))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Work items that a result writes by hand and that the driver could not start (PI-SMT-132): a planning item
/// that is new in the result must name a kind of `kinds` in its `Hobsmith::WorkItem` metadata. An item that
/// `hobsmith plan` writes gets one; one that an agent writes as a file had none, and every such item waited
/// on the owner. `before` gives a file as it was at the base; an item that existed there is left alone.
pub fn work_item_breaches(ws: &Path, model: &str, kinds: &[&str], changed: &[String], before: impl Fn(&str) -> Option<String>) -> Vec<crate::workspace::ScopeBreach> {
    let front = |t: &str| -> Value {
        let yaml = t.strip_prefix("---\n").and_then(|t| t.split_once("\n---")).map(|(f, _)| f).unwrap_or("");
        serde_yaml_ng::from_str(yaml).unwrap_or(Value::Null)
    };
    let mut out = Vec::new();
    for path in changed.iter().filter(|p| p.starts_with(&format!("{model}/")) && p.ends_with(".md")) {
        let Ok(text) = std::fs::read_to_string(ws.join(path)) else { continue };
        let now = front(&text);
        if now["type"] != "PlanningItem" || before(path).is_some_and(|t| front(&t)["type"] == "PlanningItem") {
            continue;
        }
        let kind = now["metadata"].as_array().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem").and_then(|m| m["kind"].as_str());
        let reason = match kind {
            Some(k) if kinds.contains(&k) => continue,
            Some(k) => format!("a work item of the kind `{k}`, which is not a kind of hobsmith/kinds.toml ({})", kinds.join(", ")),
            None => format!(
                "a work item that names no kind, so Hobsmith cannot start it; give it `metadata: [{{type: Hobsmith::WorkItem, kind: <one of {}>, writes: [<paths>]}}]`, and its order in `blockedBy`",
                kinds.join(", ")
            ),
        };
        out.push(crate::workspace::ScopeBreach { path: path.clone(), reason });
    }
    out
}

/// Decisions of a person that a result takes by itself (REQ-SMT-012): Syscribe refuses the command that takes them, and
/// here the files are looked at, as an agent can also write into those. `before` gives a file as it was at the base.
pub fn reserved_breaches(ws: &Path, model: &str, adrs_too: bool, changed: &[String], before: impl Fn(&str) -> Option<String>) -> Vec<crate::workspace::ScopeBreach> {
    let front = |t: &str| -> Value {
        let yaml = t.strip_prefix("---\n").and_then(|t| t.split_once("\n---")).map(|(f, _)| f).unwrap_or("");
        serde_yaml_ng::from_str(yaml).unwrap_or(Value::Null)
    };
    let answered = |f: &Value| -> Vec<Value> { f["questions"].as_array().into_iter().flatten().filter(|q| q["status"] == "answered").map(|q| json!([q["id"], q["answer"]])).collect() };
    let mut out = Vec::new();
    for path in changed.iter().filter(|p| p.starts_with(&format!("{model}/")) && p.ends_with(".md")) {
        let Ok(text) = std::fs::read_to_string(ws.join(path)) else { continue };
        let (now, was) = (front(&text), before(path).map(|t| front(&t)).unwrap_or(Value::Null));
        let mut add = |reason: &str| out.push(crate::workspace::ScopeBreach { path: path.clone(), reason: reason.into() });
        let becomes = |status: &str| now["status"] == status && was["status"] != status;
        if now["type"] == "Requirement" && becomes("approved") {
            add("a requirement that now says `approved`: only a person approves one");
        }
        if adrs_too && now["type"] == "ADR" && becomes("accepted") {
            add("a decision that now says `accepted`: only a person accepts one here");
        }
        let old = answered(&was);
        if answered(&now).iter().any(|q| !old.contains(q)) {
            add("an element whose question is now answered: only a person answers it");
        }
    }
    out
}

/// Ask a role: a fresh, read-only step of the role's profile answers one question.
#[allow(clippy::too_many_arguments)]
pub fn ask_role(cfg: &Config, _local: &Local, journal: &Journal, item: &str, item_name: &str, item_body: &str, role: &str, question: &str, refs: &str, ref_dirs: &[PathBuf], progress: &mut dyn FnMut(&str)) -> Result<crate::journal::Answer> {
    let r = &cfg.kinds.role[role];
    let profile = cfg.profiles.profile.get(&r.profile).with_context(|| format!("no profile `{}`", r.profile))?;
    let (adapter, program) = adapter_for(cfg, &r.profile)?;
    ready(cfg, &r.profile, adapter.as_ref(), progress)?;
    let template = cfg.text_of(&r.template)?;
    let base = git(&cfg.root, &["rev-parse", "HEAD"])?;
    let ws = Workspace::open(cfg, &cfg.root, &base, &format!("{item}-ask-{role}"))?;
    let mut values: BTreeMap<&str, String> = BTreeMap::new();
    values.insert("role", role.into());
    values.insert("item_id", item.into());
    values.insert("item_name", item_name.into());
    values.insert("item_body", item_body.into());
    values.insert("question", question.into());
    values.insert("model", cfg.project.product.model.clone());
    values.insert("references", refs.into());
    values.insert("result_path", RESULT_FILE.into());
    let given = skills_for(cfg, profile, crate::skills::Step { role, ..Default::default() }, &[], progress)?;
    values.insert("skills", given.text.clone());
    given.write_to(&ws.dir)?;
    let text = brief::render(&template, &values)?;
    let attempt = journal.start_attempt(&NewAttempt {
        item: item.into(),
        step: format!("ask-{role}"),
        profile: r.profile.clone(),
        ecosystem: profile.ecosystem.clone(),
        model: profile.model_word().into(),
        prompt_version: prompt_version(&template, &given),
        base_commit: base.clone(),
    })?;
    let log = cfg.state_dir().join("logs").join(format!("{item}-ask-{role}-{}.jsonl", attempt.number));
    let req = run_request(cfg, profile, &ws, text, log.clone(), ref_dirs.to_vec());
    let out = run_agent(cfg, journal, adapter.as_ref(), &r.profile, profile, item, &attempt, &format!("ask-{role}"), &req, progress)?;
        journal.record_usage(attempt.id, &out.usage)?;
    let status = out.result.as_ref().and_then(|r| r.get("status")).and_then(Value::as_str).map(str::to_string);
    journal.end_attempt(attempt.id, out.exit.as_str(), status.as_deref(), None, version_of(&program).as_deref(), Some(&log.display().to_string()))?;
    ws.remove();
    let answer = out.result.as_ref().and_then(|r| r.get("answer")).and_then(Value::as_str).map(str::to_string);
    let needs_owner = out.result.as_ref().and_then(|r| r.get("needs_owner")).and_then(Value::as_bool).unwrap_or(false);
    Ok(match answer {
        Some(a) if !a.trim().is_empty() => crate::journal::Answer { role: role.into(), question: question.into(), answer: a, needs_owner },
        _ => crate::journal::Answer { role: role.into(), question: question.into(), answer: format!("no answer ({})", out.detail), needs_owner: true },
    })
}

pub(crate) fn version_of(program: &str) -> Option<String> {
    crate::agent::version_of(program)
}

pub(crate) fn add_usage(total: &mut Vec<crate::journal::Usage>, more: &[crate::journal::Usage]) {
    for u in more {
        match total.iter_mut().find(|t| t.unit == u.unit) {
            Some(t) => t.value = match (t.value, u.value) { (Some(a), Some(b)) => Some(a + b), _ => None },
            None => total.push(u.clone()),
        }
    }
}

/// Why a blocked work item waits, and on whom: the owner's approval of its plan, or other items.
pub fn explain_blocked(client: &mut ModelClient, item: &str) -> Result<Option<(String, String)>> {
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let doc = e.get("doc").and_then(Value::as_str).unwrap_or_default();
    if let Some((goal, q)) = plan::approval_of(doc) {
        let qs = client.questions(&goal)?;
        let status = qs
            .get("questions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|x| x.get("id").and_then(Value::as_str) == Some(q.as_str()))
            .and_then(|x| x.get("status").and_then(Value::as_str))
            .unwrap_or("missing")
            .to_string();
        if status == "open" {
            return Ok(Some((format!("waits on the owner's approval of the plan ({goal}#{q})"), "person".into())));
        }
    }
    let deps: Vec<String> = e.pointer("/frontmatter/blockedBy").and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(str::to_string)).collect();
    if !deps.is_empty() {
        return Ok(Some((format!("waits on {}", deps.join(", ")), "item".into())));
    }
    Ok(None)
}

/// Writes to the product's checkout are made one at a time within the process (ADR-SMT-022).
static CHECKOUT: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Take the checkout for a write, and reload the client's model so it sees what other runs wrote.
pub fn checkout(client: &mut ModelClient) -> Result<std::sync::MutexGuard<'static, ()>> {
    let g = CHECKOUT.lock().unwrap_or_else(|e| e.into_inner());
    client.reload()?;
    Ok(g)
}

/// Release every claim by Hobsmith and close every unfinished attempt. Call it only while holding
/// the product's lock: no other Hobsmith process can then be running, so each such claim is left
/// over from a run that ended without releasing it (ADR-SMT-022).
pub fn release_stale_claims(cfg: &Config, client: &mut ModelClient, journal: &Journal) -> Result<Vec<String>> {
    let marked = client.call("list_by_type", json!({"type": "PlanningItem", "metadata": ["Hobsmith::WorkItem"], "limit": 10000}))?;
    journal.close_unfinished()?;
    let mut out = Vec::new();
    for e in marked.get("items").and_then(Value::as_array).into_iter().flatten() {
        let Some(id) = e.get("id").and_then(Value::as_str) else { continue };
        let d = client.call("get_element", json!({"ref": id, "detail": true}))?;
        if d.pointer("/frontmatter/claimedBy").and_then(Value::as_str) != Some(crate::model::ACTOR) {
            continue;
        }
        let _checkout = checkout(client)?;
        client.release(id)?;
        client.reload()?;
        commit_model_files(&cfg.root, client, id, &[], &format!("{id}: released by Hobsmith; its run had stopped"))?;
        out.push(id.to_string());
    }
    Ok(out)
}

/// The review branch of an item whose passed result has not been merged yet.
pub fn review_pending(root: &Path, item: &str) -> Option<String> {
    let branch = format!("hobsmith/{item}");
    let commit = git(root, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).ok()?;
    let merged = std::process::Command::new("git").arg("-C").arg(root).args(["merge-base", "--is-ancestor", &commit, "HEAD"]).status().ok()?.success();
    (!merged).then_some(branch)
}

/// An item whose merged result was recorded.
pub struct Recorded {
    pub item: String,
    /// It comes back (`recurs`): this time is done, and the item stays open.
    pub again: bool,
}

impl std::fmt::Display for Recorded {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", if self.again { "done for this time (its review branch is merged); it comes back when it is due" } else { "done (its review branch is merged)" })
    }
}

/// Mark items done whose review branch the owner has merged: their commit of record is on the
/// product's current branch. Evidence is that commit. Computed from the repository and model
/// alone, so it is safe to run at any time. An item that recurs gets a completion instead, once for
/// each result: `done` would end its recurrence (PI-SMT-103).
pub fn record_merged(cfg: &Config, client: &mut ModelClient) -> Result<Vec<Recorded>> {
    let root = &cfg.root;
    let branches = git(root, &["for-each-ref", "--format=%(refname:short) %(objectname)", "refs/heads/hobsmith/"])?;
    let mut done = Vec::new();
    for line in branches.lines() {
        let Some((branch, commit)) = line.split_once(' ') else { continue };
        let item = branch.trim_start_matches("hobsmith/");
        if crate::lock::running(item) {
            continue;
        }
        let merged = std::process::Command::new("git").arg("-C").arg(root).args(["merge-base", "--is-ancestor", commit, "HEAD"]).status()?.success();
        if !merged {
            continue;
        }
        let Ok(w) = client.work_item(item) else { continue };
        if w.status == "done" {
            continue;
        }
        let short = &commit[..12.min(commit.len())];
        // Evidence first, then the status: Syscribe checks a done item's evidence as it stands
        // before the operation, so one operation setting both is refused.
        let update = |fields: Value| crate::model::Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(item.into()), fields, doc: None };
        // The evidence the author gave for its criteria stands beside the commit, as far as it is there still.
        let front = client.call("get_element", json!({"ref": item, "detail": true}))?["frontmatter"].take();
        if front.get("recurs").is_some_and(|r| !r.is_null()) {
            let names = |e: &Value| e["commit"].as_str().is_some_and(|k| commit.starts_with(k) || k.starts_with(short));
            let known = |c: &Value| c["evidence"].as_array().is_some_and(|all| all.iter().any(names));
            if !front["completions"].as_array().is_some_and(|all| all.iter().any(known)) {
                client.complete(item, Some(short), None)?;
                client.reload()?;
                commit_model_files(root, client, item, &[], &format!("{item} done for this time: its review branch is merged ({short})"))?;
                done.push(Recorded { item: item.to_string(), again: true });
            }
            continue;
        }
        let message = git(root, &["log", "-1", "--format=%B", commit])?;
        let evidence = |given: bool| crate::acceptance::settle(&front, &message, short, root, &cfg.project.product.model, given);
        let ops = |e: Value| [update(json!({"evidence": e})), update(json!({"status": "done"}))];
        if let Err(e) = client.apply_checked(&ops(json!(evidence(true)))) {
            eprintln!("{item}: its evidence is only the commit; Syscribe refused what its author gave: {e:#}");
            client.apply_checked(&ops(json!(evidence(false))))?;
        }
        commit_model_files(root, client, item, &[], &format!("{item} done: its review branch is merged ({short})"))?;
        done.push(Recorded { item: item.to_string(), again: false });
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_questions_and_id_blocks() {
        let r = json!({"status": "finished", "questions": [
            {"text": "What does ADR-EX-006 mean by stub?", "to": "architect"},
            {"text": "For the owner", "to": "owner"},
            "plain text question",
            {"text": "no addressee"}]});
        assert_eq!(role_questions(Some(&r)), vec![("architect".to_string(), "What does ADR-EX-006 mean by stub?".to_string())]);
        assert_eq!(person_questions(Some(&r)), vec!["For the owner".to_string(), "plain text question".to_string(), "no addressee".to_string()]);

        // A review's verdict file (ADR-SMT-025): a pass with a blocking finding is a revise.
        let pass = read_review(&json!({"verdict": "pass", "summary": "fine", "findings": [{"severity": "minor", "where": "a.c:3", "what": "w"}]})).unwrap();
        assert_eq!(pass.verdict, "pass");
        assert_eq!(pass.findings_text(), "- [minor] a.c:3: w");
        let blocking = read_review(&json!({"verdict": "pass", "findings": [{"severity": "blocking", "where": "b.c:9", "what": "off by one", "because": "REQ-X-001", "check": "a test at the limit"}]})).unwrap();
        assert_eq!(blocking.verdict, "revise");
        assert_eq!(blocking.findings_text(), "- [blocking] b.c:9: off by one Because: REQ-X-001. Check: a test at the limit.");
        assert!(read_review(&json!({"verdict": "maybe"})).is_none());
        assert!(read_review(&json!({"summary": "no verdict"})).is_none());

        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("model/D")).unwrap();
        std::fs::write(t.path().join("model/D/ADR-EX-020.md"), "---\nid: ADR-EX-020\n---\n").unwrap();
        std::fs::write(t.path().join("model/D/ADR-EX-031.md"), "---\nid: ADR-EX-031\n---\n").unwrap();
        std::fs::write(t.path().join("model/D/ADR-EX-003.md"), "---\nid: ADR-EX-003\n---\n").unwrap();
        let highest: BTreeMap<String, u64> = [("ADR-EX".to_string(), 11u64)].into();
        let blocks = [crate::journal::Reservation { prefix: "ADR-EX".into(), first: 20, last: 29 }];
        let changed: Vec<String> = ["model/D/ADR-EX-020.md", "model/D/ADR-EX-031.md", "model/D/ADR-EX-003.md"].iter().map(|s| s.to_string()).collect();
        let b = id_breaches(t.path(), "model", "EX", &changed, &highest, &blocks);
        assert_eq!(b.len(), 1);
        assert!(b[0].reason.contains("ADR-EX-031"));
    }

    #[test]
    fn a_work_item_written_by_hand_must_name_a_kind() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("model/Plan")).unwrap();
        let item = |id: &str, meta: &str| format!("---\ntype: PlanningItem\nid: {id}\nname: n\nstatus: todo\n{meta}---\n\nText.\n");
        let files = [
            ("PI-EX-010", item("PI-EX-010", "")),
            ("PI-EX-011", item("PI-EX-011", "metadata:\n- type: Hobsmith::WorkItem\n  kind: code\n  writes:\n  - src/**\n")),
            ("PI-EX-012", item("PI-EX-012", "metadata:\n- type: Hobsmith::WorkItem\n  kind: coding\n")),
            ("PI-EX-013", item("PI-EX-013", "metadata:\n- type: Other::Mark\n  kind: code\n")),
            ("PI-EX-001", item("PI-EX-001", "")),
        ];
        for (id, text) in &files {
            std::fs::write(t.path().join(format!("model/Plan/{id}.md")), text).unwrap();
        }
        std::fs::write(t.path().join("model/Plan/ADR-EX-020.md"), "---\ntype: ADR\nid: ADR-EX-020\n---\n").unwrap();
        let mut changed: Vec<String> = files.iter().map(|(id, _)| format!("model/Plan/{id}.md")).collect();
        changed.push("model/Plan/ADR-EX-020.md".into());
        // PI-EX-001 stood at the base without a kind: a result that edits it is not to blame.
        let before = |p: &str| p.ends_with("PI-EX-001.md").then(|| item("PI-EX-001", ""));
        let b = work_item_breaches(t.path(), "model", &["code", "model-work"], &changed, before);
        let paths: Vec<&str> = b.iter().map(|b| b.path.as_str()).collect();
        assert_eq!(paths, ["model/Plan/PI-EX-010.md", "model/Plan/PI-EX-012.md", "model/Plan/PI-EX-013.md"]);
        assert!(b[0].reason.contains("names no kind") && b[0].reason.contains("code, model-work") && b[0].reason.contains("blockedBy"));
        assert!(b[1].reason.contains("`coding`"));
    }

    #[test]
    fn a_finding_that_was_written_down_is_not_lost() {
        let f = |s: &str, w: &str| json!({"severity": s, "where": w, "what": format!("wrong at {w}")});
        let text = format!("{}\nnot json\n{}\n{}\n{}\n", f("minor", "a.c:1"), f("blocking", "b.c:2"), f("blocking", "c.c:3"), json!({"withdrawn": "c.c:3", "why": "it is right"}));
        let w = written_down(&text);
        assert_eq!(w, [f("minor", "a.c:1"), f("blocking", "b.c:2")]);
        let r = |findings: Value| read_review(&json!({"verdict": "pass", "summary": "fine.", "findings": findings})).unwrap();
        let (all, n) = complete(r(json!([f("minor", "a.c:1")])), &w);
        assert_eq!((all.verdict.as_str(), all.findings.len(), n), ("revise", 2, 1));
        let (all, n) = complete(r(json!([{"severity": "minor", "where": "a.c:1", "what": "in other words"}])), &w[..1]);
        assert_eq!((all.verdict.as_str(), n), ("pass", 0));
    }

    #[test]
    fn finds_named_ids() {
        assert_eq!(named_ids("Per ADR-EX-003 and ADR-EX-010, not XADR-EX-1, see ADR-EX-003.", "ADR-"), vec!["ADR-EX-003", "ADR-EX-010"]);
        assert!(named_ids("ADR-EX- and ADR-", "ADR-").is_empty());
    }
}

/// Set the goals to `done` that a person says are reached. The caller holds the checkout.
pub fn close_goals(cfg: &Config, client: &mut ModelClient, progress: &mut dyn FnMut(&str)) -> Result<Vec<String>> {
    let head = git(&cfg.root, &["rev-parse", "HEAD"])?;
    let closed = plan::close_reached(client, &head)?;
    if let Some((first, rest)) = closed.split_first() {
        commit_model_files(&cfg.root, client, first, rest, &format!("Reached, by a person's word: {}", closed.join(", ")))?;
        progress(&format!("{}: done; a person says that it is reached", closed.join(", ")));
    }
    Ok(closed)
}

/// What Hobsmith would do now, with blocked and waiting items explained (`hobsmith next`).
pub fn actions(cfg: &Config, client: &mut ModelClient) -> Result<Vec<crate::decide::Action>> {
    use crate::decide::{Action, decide};
    let next = client.next_items(200)?;
    let mut offered = Vec::new();
    for c in next.get("candidates").and_then(Value::as_array).into_iter().flatten() {
        if let Some(id) = c.get("id").and_then(Value::as_str) {
            let mut w = client.work_item(id)?;
            w.priority = c["effectivePriority"].as_str().and_then(Priority::parse).unwrap_or_default();
            offered.push(w);
        }
    }
    let skipped: Vec<(String, String)> = next
        .get("skipped")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| (s["id"].as_str().unwrap_or_default().to_string(), s["reason"].as_str().unwrap_or_default().to_string()))
        .collect();
    let mut actions = decide(cfg, &offered, &skipped);
    let mut all = None;
    for a in actions.iter_mut() {
        // A goal whose planned steps are all finished gets its next planning round (rolling
        // planning). Syscribe still skips it as a composite with "0 open step(s)".
        // So does one whose open steps do not bring it further.
        if let Action::NotReady { item, reason, .. } = a
            && reason.starts_with("composite: work its ")
            && (reason.starts_with("composite: work its 0 open step") || plan_due(cfg, all.get_or_insert_with(|| crate::gaps::elements(&cfg.model_dir())), item))
        {
            let w = client.work_item(item)?;
            if let Some(planner) = w.kind.as_deref().and_then(|k| cfg.kinds.kind.get(k)).and_then(|k| k.planner.clone())
                && w.status == "todo"
            {
                *a = Action::Plan { item: item.clone(), name: w.name.clone(), planner };
            }
        }
        // A person says it is reached, and it is still not done: planning on would be against their word.
        if let Action::Plan { item, .. } = a
            && let Some((true, _)) = plan::said_reached(&client.call("get_element", json!({"ref": item, "detail": true}))?["frontmatter"])
        {
            *a = Action::NotReady { item: item.clone(), reason: "it is reached, by a person's word, and Syscribe does not let it be set to `done`: see `syscribe validate`, or set it yourself".into(), whose_turn: "person".into() };
            continue;
        }
        if let Action::NotReady { item, reason, whose_turn } = a
            && reason == "status blocked"
            && let Some((r, w)) = explain_blocked(client, item)?
        {
            *reason = r;
            *whose_turn = w;
        }
        // An item with an open question and a held result waits for both.
        if let Action::NotReady { item, reason, whose_turn } = a
            && whose_turn == "person"
            && let Some(b) = review_pending(&cfg.root, item)
        {
            reason.push_str(&format!("; its result is on branch {b} (`hobsmith accept {item}` or `hobsmith send-back {item}`)"));
        }
        if let Action::Drive { item, .. } = a
            && let Some(b) = review_pending(&cfg.root, item)
        {
            *a = Action::NotReady { item: item.clone(), reason: format!("its passed result awaits review on branch {b} (`hobsmith accept {item}` or `hobsmith send-back {item}`)"), whose_turn: "person".into() };
        }
    }
    // The most pressing first; within one priority the older item, by the number of its id and not by its letters
    // (PI-X-1034 came after PI-X-784).
    actions.sort_by_key(|a| match a {
        Action::Drive { item, priority, .. } => (std::cmp::Reverse(*priority), crate::ids::number(item)),
        Action::Plan { .. } => (std::cmp::Reverse(Priority::Medium), 0),
        Action::NotReady { .. } => (std::cmp::Reverse(Priority::Low), 0),
    });
    Ok(actions)
}

#[derive(Debug, Serialize, Default)]
pub struct DriveReport {
    /// (outcome, item, detail) for each item driven or goal planned.
    pub results: Vec<(String, String, String)>,
    /// (item, reason, whose turn) for what is left.
    pub waiting: Vec<(String, String, String)>,
    /// It ended early because the settings were changed.
    #[serde(skip)]
    pub new_settings: bool,
}

/// The paths an item may write, for deciding what may run beside it: the `writes` of its
/// `Hobsmith::WorkItem` metadata if given, otherwise its kind's writable paths; less the project's
/// shared paths (ADR-SMT-022).
pub fn write_scope(cfg: &Config, client: &mut ModelClient, item: &str, kind: &str) -> Result<Vec<String>> {
    let patterns = item_paths(cfg, client, item, kind)?;
    let shared = globset_of(&cfg.project.drive.shared)?;
    Ok(patterns.into_iter().filter(|p| !is_shared(p, &shared)).collect())
}

/// The paths an item may write: the `writes` of its `Hobsmith::WorkItem` metadata if given,
/// otherwise its kind's writable paths.
pub fn item_paths(cfg: &Config, client: &mut ModelClient, item: &str, kind: &str) -> Result<Vec<String>> {
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let given: Option<Vec<String>> = e
        .pointer("/frontmatter/metadata")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|m| m.get("type").and_then(Value::as_str) == Some("Hobsmith::WorkItem"))
        .and_then(|m| m.get("writes"))
        .map(|w| w.as_array().map(|a| a.iter().map(|v| v.as_str().map(str::to_string).with_context(|| format!("{item}: `writes` holds `{v}`, not a path"))).collect::<Result<Vec<_>>>()).unwrap_or_else(|| bail!("{item}: `writes` is not a list of paths")))
        .transpose()?;
    Ok(match given {
        Some(g) => g,
        None => cfg.kinds.kind.get(kind).map(|k| k.writable.clone()).unwrap_or_default(),
    })
}

/// The part of a pattern before its first wildcard, cut back to a whole directory.
fn literal_prefix(p: &str) -> &str {
    match p.find(['*', '?', '[', '{']) {
        None => p.trim_end_matches('/'),
        Some(i) => p[..i].rfind('/').map(|j| &p[..j]).unwrap_or(""),
    }
}

fn is_shared(p: &str, shared: &globset::GlobSet) -> bool {
    let pre = literal_prefix(p);
    if pre.len() == p.trim_end_matches('/').len() {
        shared.is_match(pre)
    } else {
        !pre.is_empty() && shared.is_match(format!("{pre}/x"))
    }
}

/// What of the paths an item asks for its kind may certainly not write: the attempt would be refused.
pub fn never_written(kind: &crate::config::Kind, writes: &[String]) -> Vec<String> {
    let Ok(protected) = globset_of(&kind.protected) else { return vec![] };
    writes.iter().filter(|w| is_shared(w, &protected) || !scopes_overlap(std::slice::from_ref(w), &kind.writable)).cloned().collect()
}

/// Whether two write scopes may touch the same file. Judged on the directories before the first
/// wildcard, so it may say yes when the patterns could in fact never meet; never the other way.
pub fn scopes_overlap(a: &[String], b: &[String]) -> bool {
    let under = |x: &str, y: &str| x.is_empty() || y.is_empty() || x == y || y.starts_with(&format!("{x}/"));
    a.iter().any(|p| b.iter().any(|q| {
        let (x, y) = (literal_prefix(p), literal_prefix(q));
        under(x, y) || under(y, x)
    }))
}

/// What a driving process remembers from pass to pass.
#[derive(Default)]
struct Memory {
    /// The items it has run, each with what it looked like when the run had ended (none until the
    /// next pass looks). One is run again only when that changed, so nothing is retried in a loop.
    tried: BTreeMap<String, Option<String>>,
    told: std::collections::BTreeSet<String>,
    told_merges: std::collections::BTreeSet<String>,
}

/// The settings a drive works with, and whether they were changed on disk since (ADR-SMT-034 §3).
struct Settings<'a> {
    load: &'a dyn Fn() -> Result<Config>,
    root: PathBuf,
    /// The files as they were read last.
    used: String,
    /// The files as they stood at the last look.
    seen: String,
    /// Changed files that cannot be used, so that this is said once.
    refused: String,
}

impl<'a> Settings<'a> {
    fn new(load: &'a dyn Fn() -> Result<Config>) -> Result<(Settings<'a>, Config)> {
        let cfg = load()?;
        let used = Config::text(&cfg.root);
        Ok((Settings { load, root: cfg.root.clone(), seen: used.clone(), used, refused: String::new() }, cfg))
    }

    /// Whether there are new settings that can be used. A change counts once it has held from one look to
    /// the next, as an edit may be half written; one with a mistake in it is named and left alone.
    fn changed(&mut self, progress: &(dyn Fn(&str) + Sync)) -> bool {
        let now = Config::text(&self.root);
        let held = now == self.seen;
        self.seen.clone_from(&now);
        if !held || now == self.used || now == self.refused {
            return false;
        }
        match (self.load)() {
            Ok(_) => true,
            Err(e) => {
                self.refuse(now, &e, progress);
                false
            }
        }
    }

    fn refuse(&mut self, text: String, e: &anyhow::Error, progress: &(dyn Fn(&str) + Sync)) {
        if self.refused != text {
            progress(&format!("the changed settings are not used, and the drive goes on with those from before: {e:#}"));
            self.refused = text;
        }
    }

    /// Read the settings again, and keep the present ones when that cannot be done.
    fn take(&mut self, cfg: &mut Config, progress: &(dyn Fn(&str) + Sync)) {
        let now = Config::text(&self.root);
        match (self.load)() {
            Ok(c) => {
                *cfg = c;
                self.refused.clear();
                if now != self.used {
                    progress("the settings were changed; the new ones are used from here on");
                    drive_event(cfg, "drive_settings", json!({"pid": std::process::id()}));
                    self.used = now;
                }
            }
            Err(e) => self.refuse(now, &e, progress),
        }
    }
}

/// Begins the label of a task among what runs.
const TASK: &str = "task ";

/// Everything about an item that could make running it again worthwhile: the element, its held
/// result, its saved walk, the factory's configuration, and for a goal the state of its items.
fn fingerprint(cfg: &Config, client: &mut ModelClient, item: &str) -> Result<String> {
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let mut s = format!("{e}\n{:?}\n{}\n", review_pending(&cfg.root, item), crate::walk::Walk::text(cfg, item));
    // An item that recurs is looked at afresh each day: Syscribe offers it when it is due.
    if e.pointer("/frontmatter/recurs").is_some_and(|r| !r.is_null()) {
        s.push_str(&crate::events::today());
    }
    // Lessons change the skills at every merge; they are no reason to run a stopped item again.
    let config = git(&cfg.root, &["ls-tree", "-r", "HEAD", "hobsmith/"]).unwrap_or_default();
    s.extend(config.lines().filter(|l| !l.contains(crate::skills::DIR)));
    if client.work_item(item)?.kind.and_then(|k| cfg.kinds.kind.get(&k)).is_some_and(|k| k.planner.is_some()) {
        s.extend(children_of(client, item)?.iter().map(|c| format!("{} {}\n", c.id, c.status)));
    }
    Ok(brief::version(&s))
}

/// Drive everything that can start until nothing can, running up to `parallel` items at once
/// (ADR-SMT-022). Call it while holding the product's lock.
pub fn drive(load: &dyn Fn() -> Result<Config>, local: &Local, progress: &(dyn Fn(&str) + Sync)) -> Result<DriveReport> {
    let (mut settings, mut cfg) = Settings::new(load)?;
    begin(&cfg, local, false, progress)?;
    let mut memory = Memory::default();
    let mut results = Vec::new();
    let mut report = loop {
        let mut r = pass(&cfg, local, &mut memory, &mut settings, progress)?;
        results.append(&mut r.results);
        if !r.new_settings {
            break r;
        }
        settings.take(&mut cfg, progress);
    };
    report.results = results;
    let cfg = &cfg;
    let why = ended_by(cfg)?;
    let passed = report.results.iter().filter(|r| r.0 == "passed").count();
    let person = report.waiting.iter().filter(|w| w.2 == "person").count();
    crate::notify::alarm(local, &cfg.project.product.name, "ended", "", &format!("{} run(s), {passed} passed; {person} item(s) wait on a person", report.results.len()));
    drive_event(cfg, "drive_end", json!({"pid": std::process::id(), "reason": why, "runs": report.results.len(), "passed": passed, "waiting": waiting_json(&report)}));
    Ok(report)
}

fn begin(cfg: &Config, local: &Local, stay: bool, progress: &(dyn Fn(&str) + Sync)) -> Result<()> {
    std::fs::create_dir_all(cfg.state_dir())?;
    // An earlier `stop` was for an earlier process; a pause holds until it is lifted.
    match crate::control::mode(cfg) {
        Some(crate::control::Mode::Stop) => crate::control::set_mode(cfg, None)?,
        Some(crate::control::Mode::Pause) => progress("Hobsmith is paused; `hobsmith resume` lets it start items"),
        None => {}
    }
    let parallel = cfg.project.drive.at_once().min(local.machine.parallel).max(1);
    drive_event(cfg, "drive_start", json!({"command": "drive", "pid": std::process::id(), "parallel": parallel, "stay": stay}));
    Ok(())
}

/// Why a drive ends; a `stop` is used up by it.
fn ended_by(cfg: &Config) -> Result<&'static str> {
    Ok(match crate::control::mode(cfg) {
        Some(crate::control::Mode::Stop) => {
            crate::control::set_mode(cfg, None)?;
            "stopped by the owner"
        }
        Some(crate::control::Mode::Pause) => "paused by the owner",
        None => "nothing more can start",
    })
}

fn drive_event(cfg: &Config, kind: &str, fields: Value) {
    let _ = crate::events::append(&cfg.state_dir().join(crate::events::FILE), kind, None, fields);
}

fn waiting_json(report: &DriveReport) -> Vec<Value> {
    report.waiting.iter().map(|w| json!({"item": w.0, "reason": w.1, "turn": w.2})).collect()
}

/// What outside a pass could give the drive something to do: the product's commits, result
/// branches and uncommitted edits, and a pause or its end.
pub fn world(cfg: &Config) -> String {
    let g = |a: &[&str]| git(&cfg.root, a).unwrap_or_default();
    brief::version(&format!(
        "{}\n{}\n{}\n{}\n{}\n{:?}",
        // An item that recurs becomes due with the day.
        crate::events::today(),
        g(&["rev-parse", "HEAD"]),
        g(&["for-each-ref", "--format=%(refname) %(objectname)", "refs/heads/hobsmith/"]),
        g(&["status", "--porcelain"]),
        g(&["diff", "HEAD"]),
        crate::control::mode(cfg)
    ))
}

/// Drive, and when nothing can start stay and wait for a decision or a change of the product
/// instead of ending (ADR-SMT-034). `load` reads the settings; an edit of them counts while items
/// run and while it waits. Ends on `hobsmith stop`.
pub fn stay(load: &dyn Fn() -> Result<Config>, local: &Local, progress: &(dyn Fn(&str) + Sync)) -> Result<()> {
    const POLL: std::time::Duration = std::time::Duration::from_secs(1);
    let (mut settings, mut cfg) = Settings::new(load)?;
    begin(&cfg, local, true, progress)?;
    let mut memory = Memory::default();
    let mut told = String::new();
    loop {
        let before = world(&cfg);
        let mut again = false;
        let (state, person) = match pass(&cfg, local, &mut memory, &mut settings, progress) {
            Ok(r) if r.new_settings => {
                again = true;
                (Value::Null, 0)
            }
            Ok(r) => (json!(waiting_json(&r)), r.waiting.iter().filter(|w| w.2 == "person").count()),
            Err(e) => {
                progress(&format!("this pass failed: {e:#}"));
                (json!(format!("{e:#}")), 1)
            }
        };
        if crate::control::mode(&cfg) == Some(crate::control::Mode::Stop) {
            let why = ended_by(&cfg)?;
            drive_event(&cfg, "drive_end", json!({"pid": std::process::id(), "reason": why}));
            return Ok(());
        }
        // A pass that changed something is followed by another; one that did not has nothing to do.
        if !again && world(&cfg) == before {
            let paused = crate::control::halted(&cfg);
            // The day alone is no news.
            let now = format!("{paused} {state}").replace(&format!(" as of {}", crate::events::today()), "");
            if now != told {
                progress(if paused { "paused; waiting for `hobsmith resume`" } else { "nothing can start; waiting for a decision or a change" });
                drive_event(&cfg, "drive_idle", json!({"pid": std::process::id(), "paused": paused, "waiting": state}));
                if !paused {
                    crate::notify::alarm(local, &cfg.project.product.name, "idle", "", &format!("nothing can start; {person} item(s) wait on a person"));
                }
                told = now;
            }
            let mut seen = before.clone();
            loop {
                std::thread::sleep(POLL);
                let now = world(&cfg);
                // A change counts once it has held for a moment: an edit may be half written.
                if crate::control::pending(&cfg) > 0 || (!crate::control::halted(&cfg) && (!crate::schedule::due(&cfg).is_empty() || crate::plugin::answered(&cfg))) || (now != before && now == seen) {
                    break;
                }
                seen = now;
            }
        }
        settings.take(&mut cfg, progress);
    }
}

/// Start what can start and see it through, until nothing runs and nothing more can start, or the
/// owner paused or stopped the drive. Decisions in the inbox are applied while items run. When the
/// settings are changed, what runs ends after its current step and nothing more starts: the caller
/// takes the new ones, and the items go on from there.
fn pass(cfg: &Config, local: &Local, memory: &mut Memory, settings: &mut Settings, progress: &(dyn Fn(&str) + Sync)) -> Result<DriveReport> {
    use crate::decide::Action;
    struct Running {
        item: String,
        profile: String,
        scope: Vec<String>,
        priority: Priority,
        /// The task that holds this, when it is not the item itself.
        beside: Option<String>,
    }
    let limit = cfg.project.drive.at_once().min(local.machine.parallel).max(1) as usize;
    let journal = Journal::open(&cfg.journal_path())?;
    let mut report = DriveReport::default();
    let mut running: Vec<Running> = Vec::new();
    let (tx, rx) = std::sync::mpsc::channel::<(String, (String, String))>();
    std::thread::scope(|scope| -> Result<DriveReport> {
        loop {
            crate::control::apply_inbox(cfg, &journal, progress)?;
            let mut client = ModelClient::start(&cfg.model_dir())?;
            for (item, outcome) in retry_held_merges(cfg, &mut client, &mut memory.told_merges, &mut |m| progress(m))? {
                match outcome {
                    Ok(()) => progress(&format!("{item}: its held merge went through on a new pass (hobsmith/{item})")),
                    Err(e) => progress(&format!("{item}: its held merge is still refused; it stays held ({e})")),
                }
            }
            let gone = crate::workspace::sweep(cfg);
            if gone > 0 {
                progress(&format!("removed {gone} workspace(s) of finished items"));
            }
            let mut actions = {
                let _checkout = checkout(&mut client)?;
                for m in record_merged(cfg, &mut client)? {
                    progress(&format!("{}: {m}", m.item));
                }
                let (released, _) = plan::release_approved(&mut client)?;
                if let Some((first, rest)) = released.split_first() {
                    commit_model_files(&cfg.root, &mut client, first, rest, &format!("Release approved work items: {}", released.join(", ")))?;
                }
                close_goals(cfg, &mut client, &mut |m| progress(m))?;
                for (item, seen) in memory.tried.iter_mut().filter(|(i, s)| s.is_none() && !crate::lock::running(i)) {
                    *seen = Some(fingerprint(cfg, &mut client, item)?);
                }
                actions(cfg, &mut client)?
            };
            let halted = crate::control::halted(cfg) || report.new_settings;
            if !halted && apply_due_rules(cfg, &journal, &mut client, &actions, progress)? {
                actions = self::actions(cfg, &mut client)?;
            }
            // Looking for more work waits while something pressing can start.
            let pressing = actions.iter().any(|a| matches!(a, Action::Drive { item, priority, .. } if *priority >= Priority::High && !memory.tried.contains_key(item)));
            // A goal that is due for scouting is scouted before more of its items start.
            for (goal, profile) in if halted || pressing || running.iter().filter(|r| !r.profile.is_empty()).count() >= limit { vec![] } else { scouts_due(cfg, &mut client, &actions)? } {
                let per_profile = cfg.profiles.profile.get(&profile).map(|p| p.parallel).unwrap_or(1) as usize;
                if running.len() >= limit || running.iter().any(|r| r.item == goal) || running.iter().filter(|r| r.profile == profile).count() >= per_profile {
                    continue;
                }
                running.push(Running { item: goal.clone(), profile, scope: vec![], priority: Priority::Medium, beside: None });
                let tx = tx.clone();
                scope.spawn(move || {
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_one(cfg, local, &goal, Job::Scout, progress)))
                        .unwrap_or_else(|_| ("failed".into(), "Hobsmith's scouting of this goal panicked".into()));
                    let _ = tx.send((goal, outcome));
                });
            }
            for name in if halted { vec![] } else { crate::schedule::due(cfg) } {
                let task = crate::schedule::task_of(&name, &cfg.kinds.schedule[&name]);
                crate::schedule::note(cfg, &name, crate::lock::epoch_now() as i64)?;
                match crate::task::start(cfg, &task, &format!("schedule {name}")) {
                    // Asking a plugin what is new is worth a word only when something is.
                    Ok(_) if cfg.kinds.schedule[&name].event.is_some() => {}
                    Ok(true) => progress(&format!("schedule `{name}`: starts task `{task}`")),
                    Ok(false) => progress(&format!("schedule `{name}`: task `{task}` is still on its way from before; not started again")),
                    Err(e) => progress(&format!("schedule `{name}`: failed: {e:#}")),
                }
            }
            if !halted && !cfg.plugins.is_empty() {
                crate::plugin::start_waiting(cfg, &journal, &mut |m| progress(m))?;
            }
            for s in if halted { vec![] } else { crate::task::under_way(cfg) } {
                let label = format!("{TASK}{}", s.name);
                let have = crate::task::needs(cfg, &s);
                if running.iter().any(|r| r.item == label || r.beside.as_deref() == Some(&label)) {
                    continue;
                }
                // A stretch with an agent takes a place like an item, and waits for one; the rest does not.
                let (item, profile, beside) = match &have {
                    crate::task::Needs::Nothing => (label.clone(), String::new(), None),
                    // Until a person has answered, it stands still and holds nothing.
                    crate::task::Needs::Deed(id) if journal.deed(*id)?.is_some_and(|d| d.status == "waiting") => continue,
                    crate::task::Needs::Deed(_) => (label.clone(), String::new(), None),
                    crate::task::Needs::Place { profile, goal } => {
                        let per_profile = cfg.profiles.profile.get(profile).map(|p| p.parallel).unwrap_or(1) as usize;
                        let full = running.iter().filter(|r| !r.profile.is_empty()).count() >= limit || running.iter().filter(|r| &r.profile == profile).count() >= per_profile;
                        if full || goal.as_ref().is_some_and(|g| running.iter().any(|r| &r.item == g)) {
                            // A task is short, and often somebody waits for it: one item in its way makes way after its
                            // current step, and goes on from there afterwards (PI-SMT-106).
                            let of_profile = running.iter().filter(|r| &r.profile == profile).count() >= per_profile;
                            let holds = |r: &&Running| r.beside.is_none() && !r.profile.is_empty() && r.priority < Priority::Urgent && (!of_profile || &r.profile == profile);
                            if full
                                && let Some(r) = running.iter().find(holds)
                                && !running.iter().any(|r| crate::lock::makes_way(&r.item))
                                && crate::lock::make_way(&r.item)
                            {
                                progress(&format!("task `{}` waits for an agent: {} makes way after its current step", s.name, r.item));
                            }
                            continue;
                        }
                        // A scouting holds its goal, so that nothing else plans it meanwhile.
                        (goal.clone().unwrap_or_else(|| label.clone()), profile.clone(), Some(label.clone()))
                    }
                };
                running.push(Running { item: item.clone(), profile, scope: vec![], priority: Priority::Urgent, beside });
                let tx = tx.clone();
                scope.spawn(move || {
                    let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<crate::task::Stretch> {
                        crate::task::walk(cfg, local, &Journal::open(&cfg.journal_path())?, &s.name, &have, &mut |m| progress(m))
                    }));
                    let text = match done {
                        Ok(Ok(crate::task::Stretch::Later)) => String::new(),
                        Ok(Ok(crate::task::Stretch::Over(t))) => format!("task `{}` is over: {t}", s.name),
                        Ok(Err(e)) => format!("task `{}` failed: {e:#}", s.name),
                        Err(_) => format!("task `{}` failed: Hobsmith panicked", s.name),
                    };
                    let _ = tx.send((item, ("task".into(), text)));
                });
            }
            // Places are for agents; a task's stretch without one does not take any.
            let taken = |running: &[Running]| running.iter().filter(|r| !r.profile.is_empty()).count();
            for a in &actions {
                let urgent = matches!(a, Action::Drive { priority: Priority::Urgent, .. });
                if halted || (taken(&running) >= limit && !urgent) {
                    break;
                }
                let (item, profile, kind, planning) = match a {
                    Action::Plan { item, planner, .. } => {
                        let kind = client.work_item(item)?.kind.unwrap_or_default();
                        (item, planner.clone(), kind, true)
                    }
                    Action::Drive { item, kind, .. } => {
                        let Some(profile) = cfg.kinds.kind.get(kind).and_then(|k| k.author_profile_in(cfg)) else { continue };
                        (item, profile, kind.clone(), false)
                    }
                    Action::NotReady { .. } => continue,
                };
                if running.iter().any(|r| &r.item == item) {
                    continue;
                }
                if let Some(seen) = memory.tried.get(item)
                    && seen.as_ref().is_none_or(|s| fingerprint(cfg, &mut client, item).is_ok_and(|now| now == *s))
                {
                    continue;
                }
                let per_profile = cfg.profiles.profile.get(&profile).map(|p| p.parallel).unwrap_or(1) as usize;
                let scope_of = write_scope(cfg, &mut client, item, &kind)?;
                let no_slot = running.iter().filter(|r| r.profile == profile).count() >= per_profile;
                if urgent && (no_slot || taken(&running) >= limit || running.iter().any(|r| scopes_overlap(&r.scope, &scope_of))) {
                    // Those in its way make way after their current step, unless they are urgent too. One
                    // is enough for a slot; every one that writes where it writes must.
                    let mut slots = usize::from(no_slot || taken(&running) >= limit);
                    for r in &running {
                        let holds = slots > 0 && (r.profile == profile || !no_slot);
                        if r.priority < Priority::Urgent && (holds || scopes_overlap(&r.scope, &scope_of)) {
                            slots -= usize::from(holds);
                            if crate::lock::make_way(&r.item) {
                                progress(&format!("{item} is urgent: {} makes way after its current step", r.item));
                            }
                        }
                    }
                    break;
                }
                if no_slot {
                    continue;
                }
                if let Some(r) = running.iter().find(|r| scopes_overlap(&r.scope, &scope_of)) {
                    if memory.told.insert(item.clone()) {
                        progress(&format!("{item}: waits; it may write where {} is writing", r.item));
                    }
                    continue;
                }
                memory.tried.insert(item.clone(), None);
                let priority = if let Action::Drive { priority, .. } = a { *priority } else { Priority::Medium };
                running.push(Running { item: item.clone(), profile, scope: scope_of, priority, beside: None });
                let (tx, item) = (tx.clone(), item.clone());
                scope.spawn(move || {
                    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_one(cfg, local, &item, if planning { Job::Plan } else { Job::Item }, progress)))
                        .unwrap_or_else(|_| ("failed".into(), "Hobsmith's run of this item panicked".into()));
                    let _ = tx.send((item, outcome));
                });
            }
            if running.is_empty() {
                for a in actions {
                    if let Action::NotReady { item, reason, whose_turn } = a {
                        report.waiting.push((item, reason, whose_turn));
                    }
                }
                return Ok(std::mem::take(&mut report));
            }
            drop(client);
            let ended = loop {
                match rx.recv_timeout(std::time::Duration::from_secs(1)) {
                    Ok(r) => break Some(r),
                    // A decision may let something start beside what is running.
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) if crate::control::pending(cfg) > 0 || (!crate::control::halted(cfg) && !report.new_settings && (!crate::schedule::due(cfg).is_empty() || crate::plugin::answered(cfg))) => break None,
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        if !report.new_settings && settings.changed(progress) {
                            report.new_settings = true;
                            progress("the settings were changed: what runs finishes its current step first, then goes on with the new ones");
                        }
                        // Asked at each look: an item that has only just been started does not hear it before.
                        for r in running.iter().filter(|r| report.new_settings && r.beside.is_none() && crate::lock::running(&r.item)) {
                            crate::lock::make_way(&r.item);
                        }
                    }
                    Err(e) => return Err(e).context("a run ended without reporting"),
                }
            };
            let Some((item, (outcome, detail))) = ended else { continue };
            running.retain(|r| r.item != item);
            if outcome == "task" {
                // Asking a plugin what is new says nothing when nothing is.
                if !detail.is_empty() && !detail.ends_with("is over: ") {
                    progress(&detail);
                }
                continue;
            }
            if outcome == "failed" {
                progress(&format!("{item}: failed: {detail}"));
            }
            if let Some(event) = crate::notify::event_of(&outcome) {
                let message = if outcome == "passed" { format!("passed; review branch {detail}") } else { format!("{outcome}: {detail}") };
                crate::notify::alarm(local, &cfg.project.product.name, event, &item, &message);
            }
            // A replanned or rewritten item (the workflow split it or changed its text) and a paused one are due to run
            // again; the others only once something about them changes.
            if matches!(outcome.as_str(), "replanned" | "rewritten" | "paused") {
                memory.tried.remove(&item);
            }
            report.results.push((outcome, item, detail));
        }
    })
}

/// The goals whose scout is due, each with the scout's profile: open goals that nobody holds.
fn scouts_due(cfg: &Config, client: &mut ModelClient, actions: &[crate::decide::Action]) -> Result<Vec<(String, String)>> {
    use crate::decide::Action;
    let mut out = Vec::new();
    if cfg.kinds.kind.values().all(|k| k.scout.is_none()) {
        return Ok(out);
    }
    for a in actions {
        let (Action::Plan { item, .. } | Action::NotReady { item, .. }) = a else { continue };
        let w = client.work_item(item)?;
        let Some(kind) = w.kind.as_ref().and_then(|k| cfg.kinds.kind.get(k)) else { continue };
        let (Some(scout), "todo") = (&kind.scout, w.status.as_str()) else { continue };
        if crate::gaps::scout_due(cfg, item, scout.every, done_items(client, item)?)
            && let Some(profile) = scout.profile.clone().or_else(|| kind.planner.clone())
        {
            out.push((item.clone(), profile));
        }
    }
    Ok(out)
}

/// Apply the gap rules that are due by their `every` to each open goal. True when they wrote items.
fn apply_due_rules(cfg: &Config, journal: &Journal, client: &mut ModelClient, actions: &[crate::decide::Action], progress: &dyn Fn(&str)) -> Result<bool> {
    use crate::decide::Action;
    let mut wrote = false;
    if cfg.kinds.gap.values().all(|g| g.every.is_none()) {
        return Ok(false);
    }
    for a in actions {
        let (Action::Plan { item, .. } | Action::NotReady { item, .. }) = a else { continue };
        let w = client.work_item(item)?;
        if w.status != "todo" || w.kind.as_ref().and_then(|k| cfg.kinds.kind.get(k)).is_none_or(|k| k.planner.is_none()) {
            continue;
        }
        let done = done_items(client, item)?;
        let due = crate::gaps::rules_due(cfg, item, done);
        if !due.is_empty() {
            wrote |= !crate::gaps::write(cfg, journal, client, item, Some(&due), &mut |m| progress(m))?.is_empty();
            crate::gaps::note_applied(cfg, item, &due, done)?;
        }
    }
    Ok(wrote)
}

/// What a run is for.
#[derive(Clone, Copy)]
enum Job {
    Item,
    Plan,
    Scout,
}

/// Run one item, or plan or scout one goal, to its outcome and a word on it.
fn run_one(cfg: &Config, local: &Local, item: &str, job: Job, progress: &(dyn Fn(&str) + Sync)) -> (String, String) {
    let journal = match Journal::open(&cfg.journal_path()) {
        Ok(j) => j,
        Err(e) => return ("failed".into(), format!("{e:#}")),
    };
    let mut say = |m: &str| progress(m);
    let planned = |o: PlanOutcome| match (o.approved, o.question.is_empty()) {
        (true, true) => ("written".to_string(), format!("{} item(s)", o.items.len())),
        (true, false) => ("written".to_string(), format!("{} item(s), approved by the workflow ({}#{})", o.items.len(), o.goal, o.question)),
        (false, _) if o.items.is_empty() => ("planned".to_string(), format!("the goal is reached, says the planner; answer {}#{}", o.goal, o.question)),
        (false, _) => ("planned".to_string(), format!("{} item(s) await approval of {}#{}", o.items.len(), o.goal, o.question)),
    };
    let ran = match job {
        Job::Item => run_item(cfg, local, &journal, item, &mut say).map(|o| (o.outcome, o.branch.unwrap_or(o.reason))),
        Job::Plan => plan_round(cfg, local, &journal, item, &mut say).map(planned),
        Job::Scout => scout_goal(cfg, local, &journal, item, &mut say).map(planned),
    };
    ran.unwrap_or_else(|e| ("failed".into(), format!("{e:#}")))
}

#[cfg(test)]
mod scope_tests {
    use super::*;

    fn v(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn prefixes() {
        assert_eq!(literal_prefix("stack/**"), "stack");
        assert_eq!(literal_prefix("stack/modules/Crc/**"), "stack/modules/Crc");
        assert_eq!(literal_prefix("stack/foo*.c"), "stack");
        assert_eq!(literal_prefix("**/x"), "");
        assert_eq!(literal_prefix("stack/CMakeLists.txt"), "stack/CMakeLists.txt");
    }

    #[test]
    fn what_a_kind_may_never_write_is_known_before() {
        let kind: crate::config::Kind = toml::from_str("description = \"a page\"\nwritable = [\"site/**\", \"facts/**\", \"design/system.md\"]\nprotected = [\"site/private/**\", \"model/**\"]\n").unwrap();
        let v = |p: &[&str]| p.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(never_written(&kind, &v(&["site/content/a.md", "facts/**", "design/system.md", "site/**"])), v(&[]));
        assert_eq!(never_written(&kind, &v(&["material/**", "site/private/x.md", "model/Plan/**", "site/b.md"])), v(&["material/**", "site/private/x.md", "model/Plan/**"]));
    }

    #[test]
    fn overlap() {
        assert!(scopes_overlap(&v(&["stack/**"]), &v(&["stack/modules/Crc/**"])));
        assert!(!scopes_overlap(&v(&["stack/modules/Crc/**"]), &v(&["stack/modules/Log/**"])));
        assert!(!scopes_overlap(&v(&["stack/**"]), &v(&["configurator/**"])));
        assert!(scopes_overlap(&v(&["**/*.c"]), &v(&["configurator/**"])));
        assert!(!scopes_overlap(&v(&["stack/modules/Crc/**"]), &v(&["stack/modules/CrcX/**"])));
        assert!(!scopes_overlap(&v(&[]), &v(&["stack/**"])));
    }

    #[test]
    fn shared_paths() {
        let shared = globset_of(&v(&["model/**"])).unwrap();
        assert!(is_shared("model/**", &shared));
        assert!(is_shared("model/Plan/**", &shared));
        assert!(is_shared("model/Plan/PI-1.md", &shared));
        assert!(!is_shared("stack/**", &shared));
        assert!(!is_shared("**", &shared));
    }
}

/// How a kind's reviews have gone (ADR-SMT-025): verdicts, and misses, which are items whose
/// review passed them and which a later item `fixes`.
#[derive(Debug, Default, Clone, Serialize)]
pub struct ReviewRecord {
    pub kind: String,
    pub pass: u32,
    pub revise: u32,
    pub owner: u32,
    pub missed: Vec<String>,
}

pub fn review_records(cfg: &Config, journal: &Journal, client: &mut ModelClient) -> Result<Vec<ReviewRecord>> {
    let mut by_kind: BTreeMap<String, ReviewRecord> = BTreeMap::new();
    let mut passed: BTreeMap<String, String> = BTreeMap::new();
    for (item, verdict, _) in journal.reviews()?.into_iter().filter(|(i, _, _)| !i.starts_with("task-")) {
        let kind = client.work_item(&item).ok().and_then(|w| w.kind).unwrap_or_else(|| "unknown".into());
        let r = by_kind.entry(kind.clone()).or_insert_with(|| ReviewRecord { kind: kind.clone(), ..Default::default() });
        match verdict.as_str() {
            "pass" => {
                r.pass += 1;
                passed.insert(item, kind);
            }
            "revise" => r.revise += 1,
            _ => r.owner += 1,
        }
    }
    if passed.is_empty() {
        return Ok(by_kind.into_values().collect());
    }
    // Fix items are found by their front matter; Syscribe then reads them properly.
    let mut stack = vec![cfg.model_dir()];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = e.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            if !text.contains("fixes:") {
                continue;
            }
            let Some(id) = text.lines().find_map(|l| l.strip_prefix("id: ")).map(|s| s.trim().to_string()) else { continue };
            let Ok(w) = client.work_item(&id) else { continue };
            for target in &w.fixes {
                if let Some(kind) = passed.get(target)
                    && let Some(r) = by_kind.get_mut(kind)
                    && !r.missed.contains(target)
                {
                    r.missed.push(target.clone());
                }
            }
        }
    }
    Ok(by_kind.into_values().collect())
}

#[cfg(test)]
mod held_merge_tests {
    use super::*;

    fn g(dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A product on `main` with one file, and a result branch `hobsmith/PI-T-1` that changes `on_branch`
    /// while `main` moves to `on_main`.
    fn product(on_branch: &str, on_main: &str) -> tempfile::TempDir {
        let t = tempfile::tempdir().unwrap();
        let d = t.path();
        g(d, &["init", "-q", "-b", "main"]);
        std::fs::write(d.join("a.txt"), "base\n").unwrap();
        g(d, &["add", "."]);
        g(d, &["commit", "-q", "-m", "base"]);
        g(d, &["checkout", "-q", "-b", "hobsmith/PI-T-1"]);
        std::fs::write(d.join("a.txt"), on_branch).unwrap();
        g(d, &["commit", "-qam", "result"]);
        g(d, &["checkout", "-q", "main"]);
        if on_main != "base\n" {
            std::fs::write(d.join("a.txt"), on_main).unwrap();
            g(d, &["commit", "-qam", "main moved"]);
        }
        t
    }

    #[test]
    fn a_review_that_passed_is_recognised() {
        assert!(review_passed("Item: x\n\nHobsmith-Review: pass\n"));
        assert!(review_passed("Hobsmith-Review: arbitrated\n"));
        assert!(!review_passed("Hobsmith-Review: revise\n"));
        assert!(!review_passed("Hobsmith-Review: disputed\n"));
        assert!(!review_passed("Hobsmith-Review: owner\n"));
        assert!(!review_passed("no review at all\n"));
    }

    #[test]
    fn only_a_merge_that_the_workflow_asked_for_is_tried_again() {
        assert!(may_retry("x\n\nHobsmith-Review: pass\nHobsmith-Merge: asked\n"));
        assert!(!may_retry("x\n\nHobsmith-Review: pass\n"));
        assert!(!may_retry("x\n\nHobsmith-Review: owner\nHobsmith-Merge: asked\n"));
    }

    #[test]
    fn a_held_merge_goes_through_once_main_moved_on_a_different_file() {
        let t = product("result\n", "base\n");
        let d = t.path();
        // The conflict is gone: main moved on another file, so the merge is clean now.
        std::fs::write(d.join("b.txt"), "other\n").unwrap();
        g(d, &["add", "b.txt"]);
        g(d, &["commit", "-qm", "another item"]);
        merge_into_product(d, "model", "hobsmith/PI-T-1").unwrap();
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "result\n");
    }

    #[test]
    fn a_conflict_is_undone_and_leaves_the_checkout_clean() {
        let t = product("result\n", "moved\n");
        let d = t.path();
        assert!(merge_into_product(d, "model", "hobsmith/PI-T-1").is_err());
        assert!(g(d, &["status", "--porcelain"]).is_empty());
        assert!(!d.join(".git/MERGE_HEAD").exists());
        assert_eq!(std::fs::read_to_string(d.join("a.txt")).unwrap(), "moved\n");
    }
}
