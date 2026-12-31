//! The run of one work item: a walk over its kind's workflow graph (ADR-SMT-028). `Run` holds what
//! stays the same for the whole run, `Walk` what the walk carries from node to node and keeps on
//! disk (ADR-SMT-034). Each sort of node has a method that returns its verdict.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::agent::ExitClass;
use crate::brief;
use crate::config::{Config, Kind};
use crate::drive::*;
use crate::journal::{Journal, NewAttempt, Usage, Verdict};
use crate::local::Local;
use crate::merge::{MergeBreaks, MergeConflict, checks_of, merge_checked};
use crate::model::{ModelClient, Op};
use crate::plan;
use crate::walk::{Arbitrated, Author, How, Walk, result_ref};
use crate::workflow::{Chosen, Node, PERSON, Sort, Workflow};
use crate::workspace::{CheckRun, HOBSMITH_DIR, Workspace, git, scope_breaches};

/// Attempts in a row that may run out of time and be continued, before the checks judge what is there.
const MAX_UNFINISHED: u32 = 2;
/// Times in a row a result is sent back for its result file, before it is judged as it is.
const MAX_INCOMPLETE: u32 = 2;
/// Times a result that conflicts with the moved branch goes back to its author.
const MAX_CONFLICTS: u32 = 2;

/// Stands among the checks for the files that none of them looked at.
const UNLOOKED: &str = "unlooked";

/// What a node did: gave a verdict, or ended the run.
enum Step {
    Verdict(String, String),
    End(RunOutcomeSummary),
}

fn verdict(v: &str, why: impl Into<String>) -> Result<Step> {
    Ok(Step::Verdict(v.into(), why.into()))
}

/// One visit to a node: what every sort of node needs to know of it.
struct Visit<'n> {
    name: String,
    node: &'n Node,
    number: u32,
    chosen: Chosen,
    /// The walk's facts, as the node finds them in `.hobsmith/event.json`.
    facts: Value,
    model: Option<String>,
    /// The text of the fragments added to an agent's brief, and their files.
    added: String,
    fragments: Vec<String>,
}

struct Run<'a> {
    cfg: &'a Config,
    local: &'a Local,
    journal: &'a Journal,
    progress: &'a mut dyn FnMut(&str),
    client: ModelClient,
    root: PathBuf,
    item: String,
    name: String,
    body: String,
    kind_name: String,
    kind: &'a Kind,
    graph: Workflow,
    refs: String,
    ref_dirs: Vec<PathBuf>,
    checks_text: String,
    ids_text: String,
    /// The paths the item may write, for choosing skills, and its labels in the model.
    scope: Vec<String>,
    labels: Vec<String>,
    walk: Walk,
    /// What the item says its result has (ADR-SMT-047).
    makes: Vec<String>,
    ws: Option<Workspace>,
    usage: Vec<Usage>,
    owner_questions: Vec<String>,
    content: Option<i64>,
}

/// Drive one work item through its kind's workflow until it passes, is blocked, or its attempts
/// run out (ADR-SMT-011, 028). A run that was cut short goes on where it stopped (ADR-SMT-034).
pub fn run_item(cfg: &Config, local: &Local, journal: &Journal, item: &str, progress: &mut dyn FnMut(&str)) -> Result<RunOutcomeSummary> {
    let root = cfg.root.clone();
    let mut client = ModelClient::start(&cfg.model_dir())?;
    {
        let _checkout = checkout(&mut client)?;
        let (released, _) = plan::release_approved(&mut client)?;
        if let Some((first, rest)) = released.split_first() {
            commit_model_files(&root, &mut client, first, rest, &format!("Release approved work items: {}", released.join(", ")))?;
        }
    }
    let w = client.work_item(item)?;
    let kind_name = w.kind.clone().with_context(|| format!("{item} names no task kind"))?;
    let kind = cfg.kinds.kind.get(&kind_name).with_context(|| format!("kind `{kind_name}` is not defined"))?;
    if kind.planner.is_some() {
        bail!("{item} is a goal; plan it with `hobsmith plan {item}`");
    }
    let head = git(&root, &["rev-parse", "HEAD"])?;
    let waiting = |reason: String| RunOutcomeSummary { item: item.into(), outcome: "waiting".into(), branch: None, base: head.clone(), commit: None, checks: vec![], attempts: 0, reason, usage: vec![] };
    if w.status != "todo" {
        return Ok(waiting(format!("{item} is `{}`, not todo", w.status)));
    }
    if let Some(b) = review_pending(&root, item) {
        return Ok(waiting(format!("its passed result awaits the owner's review on branch {b}")));
    }
    let entry = entry_problems(cfg, &mut client, item, &kind.entry)?;
    if !entry.is_empty() {
        return Ok(waiting(entry.join("; ")));
    }
    let graph = crate::workflow::graph_of(cfg, kind).with_context(|| format!("kind `{kind_name}` has no workflow and no step"))?;
    let lead = graph.lead().context("the workflow has no agent node")?;
    let (lead_role, lead_profile) = (lead.role.clone().unwrap_or_else(|| "author".into()), lead.profile.clone().context("the workflow's lead agent has no profile")?);
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let body = crate::acceptance::item_text(&e);
    // The drive never offers such an item; a run by hand has to look.
    let open: Vec<&str> = e.pointer("/frontmatter/questions").and_then(Value::as_array).into_iter().flatten().filter(|q| q["status"] == "open").filter_map(|q| q["id"].as_str()).collect();
    if !open.is_empty() {
        return Ok(waiting(format!("a person has to answer {} first", open.iter().map(|q| format!("{item}#{q}")).collect::<Vec<_>>().join(", "))));
    }
    let labels = labels_of(&e);

    let resumed = Walk::resume(cfg, item, &kind_name, &body, &graph.start, |n| graph.node(n).is_some());
    let how = resumed.as_ref().map(|(_, h)| *h);
    // The item's budget across all its runs (ADR-SMT-023). A run that was cut short is still the
    // same run: it had its budget when it started.
    if !matches!(how, Some(How::CutShort | How::SentBack)) && let Some(text) = over_budget(&mut client, journal, item, kind, &lead_role, progress)? {
        let _checkout = checkout(&mut client)?;
        client.ask(item, &text)?;
        commit_model_files(&root, &mut client, item, &[], &format!("{item}: budget used up; Hobsmith asks the owner"))?;
        progress(&format!("{item}: budget used up; question for the owner added"));
        return Ok(RunOutcomeSummary { outcome: "budget".into(), reason: text, ..waiting(String::new()) });
    }
    let was_resumed = resumed.is_some();
    let walk = match resumed {
        Some((mut w, how)) => {
            progress(&match how {
                How::CutShort => format!("{item}: goes on at `{}`, where its last run stopped", w.node),
                How::SentBack => format!("{item}: goes on from the result the owner sent back"),
                How::Again => format!("{item}: goes on from the result of its last run"),
            });
            w.granted = false;
            w
        }
        None => {
            let mut w = Walk::new(item, &kind_name, &body, &head, &graph.start);
            w.highest = crate::ids::highest_in_use(&cfg.model_dir(), &cfg.project.product.id_prefix);
            w
        }
    };
    let _mark = crate::lock::mark_run(item, &lead_profile);
    {
        let _checkout = checkout(&mut client)?;
        client.claim(item)?;
        commit_model_files(&root, &mut client, item, &[], &format!("{item}: claimed by Hobsmith"))?;
    }
    let ids_text = reserve_ids(cfg, journal, item, kind, &walk, was_resumed)?;
    let checks_text = checks_words(cfg, &graph);
    let (refs, ref_dirs) = references(cfg, local);
    let scope = item_paths(cfg, &mut client, item, &kind_name)?;
    let never = crate::drive::never_written(kind, &scope);
    if !never.is_empty() {
        progress(&format!("{item}: warning: it asks to write {}, which its kind `{kind_name}` may not; `hobsmith check` says more", never.join(", ")));
    }
    let started = std::time::Instant::now();
    journal.event("item_start", Some(item), json!({"kind": kind_name, "base": walk.base, "graph_start": graph.start, "resumed_at": was_resumed.then(|| walk.node.clone())}));
    let mut run = Run {
        cfg, local, journal, progress, client, root, item: item.into(), name: w.name, body, kind_name, kind, graph, refs, ref_dirs, checks_text, ids_text, scope, labels, walk, makes: crate::complete::makes(&e["frontmatter"]),
        ws: None, usage: Vec::new(), owner_questions: Vec::new(), content: None,
    };
    match how {
        Some(How::CutShort) => run.salvage(),
        Some(How::SentBack | How::Again) => run.catch_up()?,
        None => {}
    }
    let result = run.go();
    run.finish(result, started)
}

/// Whose session it is. A profile that was given another agent or model meanwhile cannot go on with it.
fn session_of(name: &str, p: &crate::config::Profile) -> String {
    format!("{name} {} {}", p.ecosystem, p.model_word())
}

/// The judge that a visit asks for.
fn review_of(v: &Visit) -> Result<crate::config::Review> {
    Ok(crate::config::Review {
        role: v.node.role.clone().unwrap_or_else(|| "reviewer".into()),
        profile: v.chosen.profile.clone().context("an agent node without a profile")?,
        template: v.chosen.template.clone().context("an agent node without a template")?,
        checks: v.node.evidence.clone(),
        rounds: None,
        verdicts: v.node.verdicts.clone(),
    })
}

/// What a judge looks at: the item (its id, name and text), and the result `commit` with all that the walk knows of it.
fn subject_of<'a>(v: &Visit, names: (&'a str, &'a str, &'a str), root: &'a Path, walk: &'a Walk, commit: &'a str, skills: crate::skills::Given) -> Result<ReviewSubject<'a>> {
    let or_none = |s: &str| if s.is_empty() { "(none)".to_string() } else { s.to_string() };
    let author = walk.author.clone().unwrap_or_default();
    let criteria = crate::acceptance::criteria(names.2);
    let acceptance = if criteria.is_empty() {
        String::new()
    } else {
        format!(
            "\n\nThe item's acceptance criteria, each with the author's answer. Look at the evidence of every one and judge for yourself whether it holds. One that does not hold is a blocking finding that names it (such as A2) in `where`:\n{}",
            crate::acceptance::report(&criteria, &author.acceptance)
        )
    };
    Ok(ReviewSubject {
        item: names.0,
        item_name: names.1,
        item_body: names.2,
        repo: root,
        commit,
        base: &walk.base,
        author_report: format!("Summary: {}\n\nNotes: {}{acceptance}", or_none(&author.summary), or_none(&author.notes)),
        gate: walk.gate_runs.iter().map(|c| format!("- `{}`: {}{}", c.check, c.verdict, if matches!(c.check.as_str(), "proof" | "planted-faults" | "sources" | UNLOOKED) && !c.output.is_empty() { format!(". {}", c.output) } else { String::new() })).collect::<Vec<_>>().join("\n"),
        earlier: walk.earlier_reviews.clone(),
        files: vec![("event.json", serde_json::to_string_pretty(&v.facts)?)],
        facts: Some(v.facts.clone()),
        outputs: walk.outputs.clone(),
        added: v.added.clone(),
        skills,
        lessons: crate::skills::lessons_text(&walk.lessons),
    })
}

/// The brief of a step as it would be given now, and why it is so (ADR-SMT-052 §1).
#[derive(Debug, serde::Serialize)]
pub struct Preview {
    pub item: String,
    pub kind: String,
    pub step: String,
    pub role: String,
    pub profile: String,
    pub template: String,
    /// `default`, or the variants that applied.
    pub variant: String,
    pub fragments: Vec<String>,
    /// The facts of the walk that the choices were made by.
    pub facts: Value,
    pub skills: Vec<PreviewSkill>,
    /// The conditional sections of the template and of the skills given: where, the condition, and whether it is in.
    pub sections: Vec<PreviewSection>,
    pub skills_chars: usize,
    pub skills_room: usize,
    /// What the profile allows a whole brief.
    pub room: usize,
    pub chars: usize,
    /// What is only known when the step runs, and stands in the brief as a remark.
    pub open: Vec<String>,
    pub brief: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PreviewSkill {
    pub name: String,
    /// `in full`, `by name` or `left out`.
    pub given: String,
    pub why: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PreviewSection {
    pub file: String,
    pub when: String,
    pub kept: bool,
}

/// The brief that `step` of an item would get now; without a step, the one its walk comes to next, or its lead agent's.
/// Nothing runs, and neither the model nor the walk nor a workspace is touched.
pub fn preview(cfg: &Config, local: &Local, journal: &Journal, item: &str, step: Option<&str>) -> Result<Preview> {
    let root = cfg.root.clone();
    let mut client = ModelClient::start(&cfg.model_dir())?;
    let w = client.work_item(item)?;
    let kind_name = w.kind.clone().with_context(|| format!("{item} names no task kind"))?;
    let kind = cfg.kinds.kind.get(&kind_name).with_context(|| format!("kind `{kind_name}` is not defined"))?;
    if kind.planner.is_some() {
        bail!("{item} is a goal: the brief of a planning step cannot be shown before it runs");
    }
    let graph = crate::workflow::graph_of(cfg, kind).with_context(|| format!("kind `{kind_name}` has no workflow and no step"))?;
    let e = client.call("get_element", json!({"ref": item, "detail": true}))?;
    let body = crate::acceptance::item_text(&e);
    let head = git(&root, &["rev-parse", "HEAD"])?;
    let walk = Walk::peek(cfg, item, &kind_name, &body, &graph.start, |n| graph.node(n).is_some()).map(|(w, _)| w).unwrap_or_else(|| Walk::new(item, &kind_name, &body, &head, &graph.start));
    let is_agent = |n: &str| graph.node(n).is_some_and(|n| n.role.is_some());
    let agents = || graph.node.iter().filter(|(_, n)| n.role.is_some()).map(|(n, _)| format!("`{n}`")).collect::<Vec<_>>().join(", ");
    let name = match step {
        Some(s) if is_agent(s) => s.to_string(),
        Some(s) if graph.node(s).is_some() => bail!("`{s}` is no step of an agent and has no brief; those of `{kind_name}` are {}", agents()),
        Some(s) => bail!("the workflow of `{kind_name}` has no step `{s}`; its agents are {}", agents()),
        None if is_agent(&walk.node) => walk.node.clone(),
        None => graph.lead_name().context("the workflow has no agent node")?.to_string(),
    };
    let mut open = Vec::new();
    let ids = journal.reservations(item)?;
    let ids_text = if !globset_of(&kind.writable)?.is_match(format!("{}/x.md", cfg.project.product.model)) {
        "none: this kind does not create model elements".into()
    } else if ids.is_empty() {
        open.push("the new ids it may use".to_string());
        "(set aside when the item starts)".into()
    } else {
        ids_words(&ids)
    };
    let (refs, ref_dirs) = references(cfg, local);
    let scope = item_paths(cfg, &mut client, item, &kind_name)?;
    let node = graph.node(&name).context("the step went missing")?;
    let mut quiet = |_: &str| {};
    let mut run = Run {
        cfg, local, journal, progress: &mut quiet, client, root, item: item.into(), name: w.name, body, kind_name: kind_name.clone(), kind, checks_text: checks_words(cfg, &graph), graph, refs, ref_dirs, ids_text, scope, labels: labels_of(&e), walk,
        makes: crate::complete::makes(&e["frontmatter"]), ws: None, usage: Vec::new(), owner_questions: Vec::new(), content: None,
    };
    let number = run.walk.visits.get(&name).copied().unwrap_or(0) + 1;
    let v = run.look(name.clone(), &node, Sort::Agent, number)?;
    let profile_name = v.chosen.profile.clone().context("an agent node without a profile")?;
    let profile = cfg.profiles.profile.get(&profile_name).with_context(|| format!("no profile `{profile_name}`"))?;
    let template_name = v.chosen.template.clone().context("an agent node without a template")?;
    let template = cfg.text_of(&template_name)?;
    let judges = v.node.changes == Some(false);
    let role = v.node.role.clone().unwrap_or_default();
    let at = crate::skills::Step { kind: &kind_name, role: &role, paths: &run.scope, facts: Some(&v.facts), judges: Some(judges) };
    let given = skills_for(cfg, profile, at, &v.chosen.skills, &mut |_| {})?;

    let mut sections: Vec<PreviewSection> = Vec::new();
    let mut note_sections = |file: &str, text: &str| -> Result<()> {
        for s in brief::uses(text)?.0 {
            sections.push(PreviewSection { file: file.into(), when: crate::workflow::words(&s), kept: crate::workflow::matches(&s, &v.facts) });
        }
        Ok(())
    };
    note_sections(&template_name, &template)?;
    let shown = template.contains("{{skills}}");
    let mut skills = Vec::new();
    for s in cfg.skills()? {
        let step = crate::skills::Step { kind: &kind_name, role: &role, paths: &run.scope, facts: Some(&v.facts), judges: Some(judges) };
        let (how, why) = match s.why(&step, &v.chosen.skills) {
            Some(why) if !shown => ("left out", format!("{why}; the template has no `{{{{skills}}}}`")),
            Some(why) if !given.files.iter().any(|(n, _)| *n == s.name) => ("in full", why),
            Some(why) if s.load == crate::skills::Load::Listed => ("by name", format!("{why}; it says `load: listed`")),
            Some(why) => ("by name", format!("{why}; there is no room for all of it")),
            None if s.fits(&step) => ("left out", format!("only when {}", crate::workflow::words(&s.when))),
            // Meant for other steps: nothing to explain.
            None => continue,
        };
        let why = match s.kept_from(&step) {
            Some(h) if how != "left out" => format!("{why}; without `{h}`, which is for {}", if h.contains("Judge") { "who judges" } else { "who writes" }),
            _ => why,
        };
        if how != "left out" {
            note_sections(&format!("skills/{}.md", s.name), &s.read_by(&step).body)?;
        }
        skills.push(PreviewSkill { name: s.name.clone(), given: how.into(), why });
    }
    let skills_chars = given.text.len();
    let brief = if judges {
        let review = review_of(&v)?;
        let commit = run.walk.current.clone();
        let diffstat = match &commit {
            Some(c) => git(&run.root, &["diff", "--stat", &run.walk.base, c])?,
            None => {
                open.push("the result it judges".into());
                "(there is no result yet)".into()
            }
        };
        let evidence = if review.checks.is_empty() {
            "none declared".to_string()
        } else {
            open.push("what the review checks say".into());
            review.checks.iter().map(|c| format!("### `{c}`: (it runs before the review)")).collect::<Vec<_>>().join("\n\n")
        };
        let subject = subject_of(&v, (&run.item, &run.name, &run.body), &run.root, &run.walk, commit.as_deref().unwrap_or("(none yet)"), given)?;
        let values = review_values(cfg, &review, &subject, &run.refs, diffstat, &evidence);
        brief::render_with(&template, &values, Some(&v.facts))? + &v.added + crate::workspace::word_on_place(cfg, true) + if review.verdicts.is_empty() { FINDINGS_RULE } else { "" }
    } else {
        let (values, _) = run.author_values(&v, &role, &profile.attempt_time, &given)?;
        brief::render_with(&template, &values, Some(&v.facts))? + crate::workspace::word_on_place(cfg, false)
    };
    Ok(Preview {
        item: item.into(), kind: kind_name, step: name, role, profile: profile_name, template: template_name, variant: v.chosen.label.clone(), fragments: v.fragments.clone(), facts: v.facts.clone(), skills, sections, skills_chars,
        skills_room: crate::skills::budget_chars(profile.context_budget, profile.brief_share), room: profile.brief_chars(), chars: brief.chars().count(), open, brief,
    })
}

impl Preview {
    /// Why the brief is as it is, in lines for a terminal.
    pub fn explained(&self) -> String {
        let mut o = format!("{}: the brief of `{}` (role {}, profile {}), as it would be now\n", self.item, self.step, self.role, self.profile);
        o.push_str(&format!("  situation   visit {}, came from {}, verdict {}\n", self.facts["visit"], self.facts["came_from"].as_str().filter(|s| !s.is_empty()).unwrap_or("nowhere yet"), self.facts["verdict"].as_str().unwrap_or("none")));
        o.push_str(&format!("  template    {} ({})\n", self.template, if self.variant == "default" { "no variant applies" } else { &self.variant }));
        for f in &self.fragments {
            o.push_str(&format!("  added       {f}\n"));
        }
        for s in &self.sections {
            o.push_str(&format!("  section     {} when {}: {}\n", s.file, s.when, if s.kept { "in" } else { "out" }));
        }
        for s in &self.skills {
            o.push_str(&format!("  skill       {}, {}: {}\n", s.name, s.given, s.why));
        }
        o.push_str(&format!("  size        {} characters of {}{}; {} of them skills, for which there is room for {}\n", self.chars, self.room, if self.chars > self.room { ", TOO LONG" } else { "" }, self.skills_chars, self.skills_room));
        if !self.open.is_empty() {
            o.push_str(&format!("  not yet     {}\n", self.open.join("; ")));
        }
        o
    }
}

/// The gate's checks for a brief, each with the command that the agent may run.
fn checks_words(cfg: &Config, graph: &Workflow) -> String {
    let names = graph.node.values().flat_map(|n| n.all.iter().chain(n.any.iter()).chain(n.command.iter()));
    names.map(|g| check_words(cfg, g)).collect::<Vec<_>>().join(", ")
}

fn check_words(cfg: &Config, g: &str) -> String {
    match cfg.components.check.get(g).and_then(|c| c.run.as_deref()) {
        Some(r) => format!("`{g}` (`{r}`)"),
        None => format!("`{g}`"),
    }
}

fn ids_words(blocks: &[crate::journal::Reservation]) -> String {
    blocks.iter().map(|b| format!("{p}-{:03} to {p}-{:03}", b.first, b.last, p = b.prefix)).collect::<Vec<_>>().join("; ")
}

fn labels_of(e: &Value) -> Vec<String> {
    ["/frontmatter/labels", "/frontmatter/tags"].iter().filter_map(|p| e.pointer(p)).filter_map(Value::as_array).flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

/// The question to the owner when the item has used its budget (ADR-SMT-023).
fn over_budget(client: &mut ModelClient, journal: &Journal, item: &str, kind: &Kind, role: &str, progress: &mut dyn FnMut(&str)) -> Result<Option<String>> {
    let since = budget_since(client, item)?;
    let (attempts, secs) = journal.spent(item, since.as_deref())?;
    let (max_attempts, max_time) = kind.budget();
    if attempts < max_attempts && secs < max_time.as_secs() {
        return Ok(None);
    }
    // Work that comes closer at each review goes on by itself, up to twice the budget.
    let found = journal.blocking(item, since.as_deref())?;
    if comes_closer(&found) && attempts < 2 * max_attempts && secs < 2 * max_time.as_secs() {
        progress(&format!("{item}: its budget is used up; it goes on, as each review finds less (blocking findings: {})", found.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")));
        return Ok(None);
    }
    let last = journal.attempts(item, role)?.into_iter().last().and_then(|a| a.exit_class).unwrap_or_else(|| "unknown".into());
    Ok(Some(format!(
        "{BUDGET_MARKER} {item} has used {attempts} attempt(s) and {} minute(s) without passing (budget: {max_attempts} attempts, {} minutes); the last ended as `{last}`. Go on with a new budget, change the item, or drop it?",
        secs / 60,
        max_time.as_secs() / 60
    )))
}

/// Whether the latest of several reviews had fewer blocking findings than the one before.
fn comes_closer(blocking: &[usize]) -> bool {
    matches!(blocking, [.., before, last] if last < before)
}

/// The ids the item may use, as text for the brief: a new block of each prefix, or the blocks the
/// item already holds when it goes on with its result (ADR-SMT-021).
fn reserve_ids(cfg: &Config, journal: &Journal, item: &str, kind: &Kind, walk: &Walk, resumed: bool) -> Result<String> {
    if !globset_of(&kind.writable)?.is_match(format!("{}/x.md", cfg.project.product.model)) {
        return Ok("none: this kind does not create model elements".into());
    }
    let mut blocks = if resumed { journal.reservations(item)? } else { vec![] };
    if blocks.is_empty() {
        for (prefix, h) in &walk.highest {
            blocks.push(journal.reserve(item, prefix, *h, kind.id_block.unwrap_or(ID_BLOCK))?);
        }
    }
    Ok(ids_words(&blocks))
}

impl Run<'_> {
    fn say(&mut self, m: &str) {
        (self.progress)(&format!("{}: {m}", self.item));
    }

    fn work_dir(&self) -> PathBuf {
        crate::workspace::place(self.cfg, &self.item)
    }

    fn save(&mut self) {
        if let Err(e) = self.walk.save(self.cfg) {
            self.say(&format!("its walk could not be saved ({e:#}); if this run is cut short it starts again"));
        }
    }

    fn summary(&self, outcome: &str, reason: impl Into<String>) -> RunOutcomeSummary {
        RunOutcomeSummary {
            item: self.item.clone(),
            outcome: outcome.into(),
            branch: None,
            base: self.walk.base.clone(),
            commit: None,
            checks: self.walk.gate_runs.clone(),
            attempts: self.walk.attempts,
            reason: reason.into(),
            usage: self.usage.clone(),
        }
    }

    /// The workspace at the current result (or the base), with its changes counted from the base.
    fn open_workspace(&self) -> Result<Workspace> {
        let mut w = Workspace::open(self.cfg, &self.root, self.walk.current.as_deref().unwrap_or(&self.walk.base), &self.item)?;
        w.base = self.walk.base.clone();
        Ok(w)
    }

    /// Commit the workspace as the item's current result and keep it at the item's hidden ref.
    fn keep(&mut self, w: &Workspace, what: &str) -> Result<String> {
        let commit = w.commit(&format!("{}: {what}", self.item))?;
        git(&w.dir, &["push", "--quiet", "--force", &self.root.display().to_string(), &format!("{commit}:{}", result_ref(&self.item))])?;
        self.walk.current = Some(commit.clone());
        Ok(commit)
    }

    /// Whether the workspace, with everything staged, holds exactly the current result.
    fn same_as_current(&self, w: &Workspace) -> Result<bool> {
        let Some(c) = &self.walk.current else { return Ok(false) };
        Ok(git(&w.dir, &["write-tree"])? == git(&self.root, &["rev-parse", &format!("{c}^{{tree}}")])?)
    }

    /// The changed paths that this kind may not change. What stands in the result it goes on from was let through before,
    /// and may be Hobsmith's own: a question of the author is written into the item's file.
    fn breaches(&self, w: &Workspace, changed: &[String]) -> Result<Vec<crate::workspace::ScopeBreach>> {
        let mut out = scope_breaches(self.kind, changed)?;
        if let Some(c) = &self.walk.current {
            let was = |p: &str| git(&self.root, &["rev-parse", "--verify", "--quiet", &format!("{c}:{p}")]).ok();
            let is = |p: &str| git(&w.dir, &["rev-parse", "--verify", "--quiet", &format!(":{p}")]).ok();
            out.retain(|b| was(&b.path) != is(&b.path));
        }
        let before = |p: &str| git(&self.root, &["show", &format!("{}:{p}", self.walk.base)]).ok();
        out.extend(reserved_breaches(&w.dir, &self.cfg.project.product.model, self.cfg.project.owner.reserves("adr.accept"), changed, before));
        let kinds: Vec<&str> = self.cfg.kinds.kind.keys().map(String::as_str).collect();
        let before = |p: &str| git(&self.root, &["show", &format!("{}:{p}", self.walk.base)]).ok();
        out.extend(crate::drive::work_item_breaches(&w.dir, &self.cfg.project.product.model, &kinds, changed, before));
        Ok(out)
    }

    /// Bring the result a run starts again from onto the product's branch as it is now, so that its author
    /// finds there what was decided since: the item's new text, answers, other work. When the two conflict
    /// the result stays where it is, and the conflict is met at the merge.
    fn catch_up(&mut self) -> Result<()> {
        let Some(current) = self.walk.current.clone() else { return Ok(()) };
        let head = git(&self.root, &["rev-parse", "HEAD"])?;
        if self.walk.base == head {
            return Ok(());
        }
        let w = Workspace::open(self.cfg, &self.root, &head, &self.item)?;
        // The result is at a hidden ref, which a clone does not bring.
        git(&w.dir, &["fetch", "--quiet", &self.root.display().to_string(), &result_ref(&self.item)])?;
        if git(&w.dir, &["merge", "--no-commit", "--no-ff", "--quiet", &current]).is_err() && !crate::merge::settle_claims(&w.dir, &self.cfg.project.product.model)? {
            // Left on the old branch its author would miss what was decided since, and try to fetch it by hand.
            let files = self.conflicts_for_the_author(&w)?;
            if !files.is_empty() {
                self.say(&format!("its result conflicts with what was merged since, in {}; its author settles that first", files.join(", ")));
                self.walk.partial = true;
                self.walk.gate_passed = None;
                self.walk.digest.push_str(&format!(
                    "\nOther work was merged since your result was made. Your workspace holds both, merged where git could; do not fetch or rebase anything yourself. They conflict in: {}. Resolve each conflict first (look for `<<<<<<<` markers; a file that one side deleted has none) and keep what both sides meant.\n",
                    files.join(", ")
                ));
            }
        }
        let _ = git(&w.dir, &["merge", "--quit"]);
        self.walk.base = head;
        self.walk.highest = crate::ids::highest_in_use(&self.cfg.model_dir(), &self.cfg.project.product.id_prefix);
        self.keep(&w, "brought up to the product's branch (provisional)")?;
        self.save();
        Ok(())
    }

    /// After a merge that stopped: what is Hobsmith's own to settle is settled, a file that the author may not change is taken as it is on the
    /// product's branch, and the rest is given, staged with its markers, for the author.
    fn conflicts_for_the_author(&self, w: &Workspace) -> Result<Vec<String>> {
        let _ = crate::merge::settle_claims(&w.dir, &self.cfg.project.product.model);
        let mut open = Vec::new();
        for f in git(&w.dir, &["diff", "--name-only", "--diff-filter=U"])?.lines().map(str::to_string) {
            if scope_breaches(self.kind, std::slice::from_ref(&f))?.is_empty() {
                open.push(f);
            } else if git(&w.dir, &["checkout", "--quiet", "--ours", "--", &f]).is_err() {
                // It is not on the branch any more.
                let _ = std::fs::remove_file(w.dir.join(&f));
            }
        }
        git(&w.dir, &["add", "--all"])?;
        Ok(open)
    }

    /// Keep what an author had written when its run was cut short, unless it broke its scope.
    fn salvage(&mut self) {
        let node = self.walk.node.clone();
        if !self.graph.node(&node).is_some_and(|n| n.sort() == Ok(Sort::Agent) && n.changes != Some(false)) {
            return;
        }
        let dir = self.work_dir();
        let facts: Value = std::fs::read(dir.join(crate::workflow::EVENT_FILE)).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or(Value::Null);
        let visit = self.walk.visits.get(&node).copied().unwrap_or(0) as u64 + 1;
        if facts["item"] != json!(self.item) || facts["node"] != json!(node) || facts["visit"] != json!(visit) {
            return;
        }
        let w = Workspace { dir, base: self.walk.base.clone() };
        let kept = (|| -> Result<bool> {
            let changed = w.changed_paths()?;
            if changed.is_empty() || self.same_as_current(&w)? || !self.breaches(&w, &changed)?.is_empty() {
                return Ok(false);
            }
            self.keep(&w, "work of an attempt that was cut short (provisional)")?;
            Ok(true)
        })();
        match kept {
            Ok(true) => {
                self.walk.partial = true;
                self.walk.digest.push_str("\nYour last session on this was cut short. Your files are as you left them: look at what is there, and go on from it.\n");
                self.save();
                self.say("kept the files its cut-short attempt had written");
            }
            Ok(false) => {}
            Err(e) => self.say(&format!("could not keep the files of its cut-short attempt ({e:#})")),
        }
    }

    /// Walk the graph until a node ends the run.
    fn go(&mut self) -> Result<RunOutcomeSummary> {
        for _ in 0..500 {
            self.save();
            if crate::control::halted(self.cfg) {
                return Ok(self.summary("paused", format!("paused before `{}`; it goes on from there", self.walk.node)));
            }
            if crate::lock::makes_way(&self.item) {
                self.say(&format!("makes way before `{}`; it goes on from there later", self.walk.node));
                return Ok(self.summary("paused", "made way after its step"));
            }
            self.take_up_text()?;
            let name = self.walk.node.clone();
            crate::lock::mark_node(&self.item, &name);
            let number = {
                let v = self.walk.visits.entry(name.clone()).or_insert(0);
                *v += 1;
                *v
            };
            let node = self.graph.node(&name).with_context(|| format!("the workflow has no node `{name}`"))?;
            if let Some(l) = node.limit.as_ref().filter(|l| number > l.visits) {
                self.say(&format!("`{name}` reached its limit of {} visit(s); going to `{}`", l.visits, l.on));
                self.journal.event("limit", Some(&self.item), json!({"kind": self.kind_name, "node": name, "visits": l.visits, "to": l.on}));
                self.walk.path.push(format!("{name}: limit"));
                self.walk.verdict_in = "limit".into();
                self.walk.reason_in = format!("`{name}` reached its limit of {} visit(s)", l.visits);
                self.walk.node = l.on.clone();
                continue;
            }
            if name == PERSON {
                return Ok(self.person());
            }
            let sort = node.sort().map_err(|e| anyhow::anyhow!("workflow node `{name}`: {e}"))?;
            let visit = self.enter(name, &node, sort, number)?;
            let started = std::time::Instant::now();
            let (verdict, reason) = match self.visit(&visit, sort)? {
                Step::Verdict(v, r) => (v, r),
                Step::End(out) => {
                    if out.outcome == "passed" && self.new_text()?.is_some() {
                        self.say("its text was changed while its result was being merged: that is not in the result; make it an item of its own");
                    }
                    return Ok(out);
                }
            };
            if let Some(id) = self.content.take() {
                self.journal.content_verdict(id, &verdict)?;
            }
            self.walk.path.push(format!("{}: {verdict}", visit.name));
            let (next, add) = self.next(&visit, &verdict);
            self.journal.event(
                "node_exit",
                Some(&self.item),
                json!({"kind": self.kind_name, "node": visit.name, "verdict": verdict, "reason": reason, "to": next, "add": add, "duration_ms": started.elapsed().as_millis() as u64}),
            );
            self.walk.fragments.extend(add);
            self.walk.verdict_in = verdict;
            self.walk.reason_in = reason;
            self.walk.node = next;
            self.walk.resumed = 0;
        }
        bail!("the walk of {} took 500 steps; the workflow has a loop that its limits do not end", self.item)
    }

    /// The item's text as it is committed now, when it is another than the one that is worked on. An edit
    /// that is not committed yet may be half written, and does not count.
    fn new_text(&mut self) -> Result<Option<String>> {
        let _checkout = checkout(&mut self.client)?;
        let e = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?;
        let text = crate::acceptance::item_text(&e);
        if text == self.body || text.is_empty() || !e["file"].as_str().is_some_and(|f| git(&self.root, &["status", "--porcelain", "--", f]).is_ok_and(|s| s.is_empty())) {
            return Ok(None);
        }
        Ok(Some(text))
    }

    /// When the owner has changed the item's text, or added a note to it (PI-SMT-105), its author goes on
    /// from the result with the new text, wherever the walk is: what is judged is what is asked for now.
    fn take_up_text(&mut self) -> Result<()> {
        let Some(text) = self.new_text()? else { return Ok(()) };
        if crate::live::knew(&self.item, &text) {
            self.journal.event("item_text", Some(&self.item), json!({"before": self.walk.node, "while_working": true}));
            self.say("its author took up the note while it worked");
            self.walk.body = text.clone();
            self.body = text;
            self.save();
            return Ok(());
        }
        let old = std::mem::replace(&mut self.body, text.clone());
        self.walk.body = text;
        let added: Vec<&str> = self.body.lines().filter(|l| !l.trim().is_empty() && !old.lines().any(|o| o == *l)).collect();
        let told = format!("The owner changed the item's text while it was worked on. New in it:\n\n{}\n\nThis comes first.", added.join("\n"));
        self.journal.event("item_text", Some(&self.item), json!({"before": self.walk.node, "added": added}));
        if self.walk.current.is_none() {
            self.walk.digest.push_str(&format!("\n{told}\n"));
            self.save();
            self.say("its text was changed; it goes on with the new one");
            return Ok(());
        }
        let start = self.graph.lead_name().context("the workflow has no agent")?.to_string();
        self.say(&format!("its text was changed; before `{}` it goes back to `{start}` with it", self.walk.node));
        self.walk.restart(&start, &told);
        self.catch_up()?;
        self.save();
        Ok(())
    }

    /// Where a verdict leads. Two verdicts Hobsmith gives have a way on without an edge: an author
    /// that ran out of time goes on, and a result that conflicts goes back to the lead author.
    fn next(&self, visit: &Visit, verdict: &str) -> (String, Vec<String>) {
        if !visit.node.on.contains_key(verdict) {
            match verdict {
                "unfinished" | "incomplete" => return (visit.name.clone(), vec![]),
                "conflict" => return (self.graph.lead_name().unwrap_or(PERSON).to_string(), vec![]),
                _ => {}
            }
        }
        self.graph.next(&visit.name, verdict)
    }

    fn person(&mut self) -> RunOutcomeSummary {
        let w = &self.walk;
        if self.owner_questions.is_empty() {
            self.owner_questions.push(format!("{} needs the owner: {} (verdict `{}`; the workflow went {})", self.item, w.reason_in, w.verdict_in, w.path.join(" → ")));
        }
        let outcome = if self.walk.verdict_in == "blocked" { "blocked" } else { "waiting_owner" };
        self.summary(outcome, self.walk.reason_in.clone())
    }

    /// Gather what a visit needs, and record that the walk enters the node.
    fn enter<'n>(&mut self, name: String, node: &'n Node, sort: Sort, number: u32) -> Result<Visit<'n>> {
        let v = self.look(name, node, sort, number)?;
        self.journal.event(
            "node_enter",
            Some(&self.item),
            json!({"kind": self.kind_name, "node": v.name, "sort": format!("{sort:?}").to_lowercase(), "visit": number, "came_from": v.facts["came_from"], "verdict_in": self.walk.verdict_in, "variant": (sort == Sort::Agent).then(|| v.chosen.label.clone()), "profile": v.chosen.profile, "model": v.model}),
        );
        if sort == Sort::Agent {
            self.walk.fragments.clear();
        }
        Ok(v)
    }

    /// What a visit needs: the walk's facts, the variant they choose, and added fragments.
    fn look<'n>(&self, name: String, node: &'n Node, sort: Sort, number: u32) -> Result<Visit<'n>> {
        let w = &self.walk;
        let came_from = w.path.last().and_then(|p| p.split(':').next()).unwrap_or("").to_string();
        let model = node.profile.as_deref().and_then(|p| self.cfg.profiles.profile.get(p)).map(|p| p.model.clone());
        let facts = crate::workflow::Facts {
            item: &self.item,
            kind: &self.kind_name,
            node: &name,
            visit: number,
            came_from: &came_from,
            verdict: &w.verdict_in,
            reason: &w.reason_in,
            path: &w.path,
            attempts: w.attempts,
            commit: w.current.as_deref(),
            base: &w.base,
            findings: &w.last_findings,
            checks: w.gate_runs.iter().map(|c| (c.check.clone(), c.verdict.clone())).collect(),
            profile: node.profile.as_deref(),
            model: model.as_deref(),
            paths: &self.kind.writable,
            labels: &self.labels,
        }
        .to_json();
        let chosen = node.choose(&facts, &self.item, &name);
        let (mut added, mut fragments) = (String::new(), Vec::new());
        if sort == Sort::Agent {
            for f in self.walk.fragments.iter().chain(&chosen.add).cloned() {
                let text = self.cfg.text_of(&f)?;
                added.push_str(&format!("\n{}\n", brief::sections(&text, Some(&facts))?));
                fragments.push(f);
            }
        }
        Ok(Visit { name, node, number, chosen, facts, model, added, fragments })
    }

    fn visit(&mut self, v: &Visit, sort: Sort) -> Result<Step> {
        match sort {
            Sort::Agent if v.node.changes != Some(false) => self.author(v),
            Sort::Agent => self.judge(v),
            Sort::Command => self.command(v),
            Sort::All | Sort::Any => self.group(v, sort),
            Sort::Action => self.act(v),
            Sort::Person => bail!("the person node ends the walk before it is visited"),
        }
    }

    fn record_content(&mut self, v: &Visit, template: &str, skills: &[String], outputs: Vec<String>, brief_hash: String) -> Result<()> {
        self.content = Some(self.journal.record_content(&crate::journal::Content {
            item: self.item.clone(),
            kind: self.kind_name.clone(),
            node: v.name.clone(),
            visit: v.number,
            variant: v.chosen.label.clone(),
            template: template.into(),
            fragments: v.fragments.clone(),
            skills: skills.to_vec(),
            outputs,
            brief_hash,
        })?);
        Ok(())
    }

    /// What an author's brief is filled with, and the outputs of earlier steps among it.
    #[allow(clippy::type_complexity)]
    fn author_values(&mut self, v: &Visit, role: &str, attempt_time: &str, given: &crate::skills::Given) -> Result<(BTreeMap<String, String>, Vec<(String, String)>)> {
        let out_values: Vec<(String, String)> = self.walk.outputs.iter().map(|(k, v)| (format!("out.{k}"), v.clone())).collect();
        let mut values: BTreeMap<String, String> = BTreeMap::new();
        let criteria = crate::acceptance::criteria(&self.body);
        values.insert("role".into(), role.to_string());
        values.insert("item_id".into(), self.item.clone());
        values.insert("item_name".into(), self.name.clone());
        values.insert("item_body".into(), self.body.clone());
        values.insert("model".into(), self.cfg.project.product.model.clone());
        values.insert("references".into(), self.refs.clone());
        values.insert("writable".into(), self.kind.writable.join(", "));
        values.insert("protected".into(), if self.kind.protected.is_empty() { "nothing listed".into() } else { self.kind.protected.join(", ") });
        let more: Vec<String> = given.checks.iter().filter(|c| !self.checks_text.contains(&format!("`{c}`"))).map(|c| check_words(self.cfg, c)).collect();
        values.insert("checks".into(), std::iter::once(self.checks_text.clone()).chain(more).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", "));
        values.insert("digest".into(), format!("{}{}{}{}", crate::acceptance::brief(&criteria), crate::complete::brief(&self.makes), self.walk.digest, v.added));
        values.insert("result_path".into(), RESULT_FILE.into());
        values.insert("attempt_time".into(), attempt_time.to_string());
        values.insert("ids".into(), self.ids_text.clone());
        values.insert("roles".into(), roles_text(self.cfg));
        values.insert("kinds".into(), crate::drive::kinds_text(self.cfg));
        values.insert("board".into(), board_text(self.journal, &mut self.client, &self.item)?);
        values.insert("skills".into(), given.text.clone());
        for (k, v) in &out_values {
            values.insert(k.clone(), v.clone());
        }
        Ok((values, out_values))
    }

    /// An agent that may change files: it works in the workspace, and its result is kept as a commit.
    fn author(&mut self, v: &Visit) -> Result<Step> {
        let role = v.node.role.clone().unwrap_or_default();
        let profile_name = v.chosen.profile.clone().context("an agent node without a profile")?;
        let profile = self.cfg.profiles.profile.get(&profile_name).with_context(|| format!("no profile `{profile_name}`"))?;
        let (adapter, program) = adapter_for(self.cfg, &profile_name)?;
        ready(self.cfg, &profile_name, adapter.as_ref(), self.progress)?;
        let template_name = v.chosen.template.clone().context("an agent node without a template")?;
        let template = self.cfg.text_of(&template_name)?;
        let given = skills_for(self.cfg, profile, crate::skills::Step { kind: &self.kind_name, role: &role, paths: &self.scope, facts: Some(&v.facts), judges: Some(false) }, &v.chosen.skills, self.progress)?;
        for c in &given.checks {
            if !self.walk.skill_checks.contains(c) {
                self.walk.skill_checks.push(c.clone());
            }
        }
        self.walk.attempts += 1;
        let mut question_rounds = 0;
        let criteria = crate::acceptance::criteria(&self.body);
        loop {
            let w = self.open_workspace()?;
            let (values, out_values) = self.author_values(v, &role, &profile.attempt_time, &given)?;
            given.write_to(&w.dir)?;
            let text = brief::render_with(&template, &values, Some(&v.facts))? + crate::workspace::word_on_place(self.cfg, false);
            if let Some(m) = profile.too_long(&profile_name, &text) {
                self.say(&m);
            }
            std::fs::write(w.dir.join(HOBSMITH_DIR).join("brief.md"), &text)?;
            std::fs::write(w.dir.join(crate::workflow::EVENT_FILE), serde_json::to_string_pretty(&v.facts)?)?;
            let used = out_values.iter().filter(|(k, _)| template.contains(&format!("{{{{{k}}}}}"))).map(|(k, _)| k.clone()).collect();
            self.record_content(v, &template_name, &given.names, used, brief::version(&text))?;
            let attempt = self.journal.start_attempt(&NewAttempt {
                item: self.item.clone(),
                step: role.clone(),
                profile: profile_name.clone(),
                ecosystem: profile.ecosystem.clone(),
                model: profile.model_word().into(),
                prompt_version: prompt_version(&template, &given),
                base_commit: self.walk.base.clone(),
            })?;
            let log = self.cfg.state_dir().join("logs").join(format!("{}-{role}-{}.jsonl", self.item, attempt.number));
            self.say(&format!("attempt {} with {profile_name} ({})", attempt.number, profile.model_word()));
            let mut req = run_request(self.cfg, profile, &w, text, log.clone(), self.ref_dirs.clone());
            let keeps = adapter.keeps_sessions(&req.sandbox);
            // Only the lead: a note may ask for what a later author, such as a designer, is not to change.
            req.author_of = (self.graph.lead_name() == Some(v.name.as_str())).then(|| self.item.clone());
            req.write_by = profile.write_by().filter(|_| keeps);
            req.hand_over_at = profile.hand_over_for(&self.item).filter(|_| keeps);
            // The workspace is at the same place, as that session left it.
            if let Some((p, s, message)) = self.walk.session.take()
                && p == session_of(&profile_name, profile)
                && keeps
            {
                self.say("goes on with the session of its last attempt");
                req.session = Some(s);
                req.brief = message;
            }
            let gone_on = req.session.is_some();
            let out = run_agent(self.cfg, self.journal, adapter.as_ref(), &profile_name, profile, &self.item, &attempt, &role, &req, self.progress)?;
            if out.nudged {
                self.say(&format!("attempt {} had changed no file after {}; it was told to begin writing", attempt.number, profile.write_by().map(|d| format!("{} min", d.as_secs() / 60)).unwrap_or_default()));
                self.journal.event("nudge", Some(&self.item), json!({"attempt": attempt.number, "wrote": !w.changed_paths()?.is_empty()}));
            }
            for (held, note) in &out.handovers {
                self.say(&format!("attempt {} handed over to a fresh session at {held} tokens", attempt.number));
                self.journal.event("handover", Some(&self.item), json!({"attempt": attempt.number, "role": role, "tokens": held, "text": note}));
            }
            self.journal.record_usage(attempt.id, &out.usage)?;
            add_usage(&mut self.usage, &out.usage);
            self.walk.outputs.extend(read_outputs(&w.dir));
            let lessons = out.result.as_ref().map(crate::skills::read_lessons).unwrap_or_default();
            if !lessons.is_empty() {
                self.walk.lessons = lessons;
            }
            let status = out.result.as_ref().and_then(|r| r.get("status")).and_then(Value::as_str).map(str::to_string);
            let journal = self.journal;
            let end = |exit: &str, commit: Option<&str>| journal.end_attempt(attempt.id, exit, status.as_deref(), commit, version_of(&program).as_deref(), Some(&log.display().to_string()));
            if out.exit == ExitClass::Blocked {
                // What it did before it met the obstacle stays: once that is out of the way it goes on from there.
                let changed = w.changed_paths()?;
                let kept = if changed.is_empty() || self.same_as_current(&w)? || !self.breaches(&w, &changed)?.is_empty() { None } else { Some(self.keep(&w, &format!("attempt {} (blocked)", attempt.number))?) };
                self.walk.partial |= kept.is_some();
                end("blocked", kept.as_deref())?;
                return verdict("blocked", format!("the agent declared the item blocked: {}", out.detail));
            }
            // Questions addressed to a role are answered by a fresh step of that role, and the visit
            // starts again with the answers (ADR-SMT-021).
            let asked = role_questions(out.result.as_ref());
            if !asked.is_empty() {
                end("asked", None)?;
                question_rounds += 1;
                if question_rounds > 2 {
                    self.owner_questions.extend(asked.into_iter().map(|(_, q)| q));
                    return verdict("ask", "it kept asking other roles; its questions go to the owner");
                }
                if self.ask_roles(asked)? {
                    continue;
                }
                return verdict("ask", "a question needs the owner");
            }
            self.delete_as_asked(&w, out.result.as_ref());
            let changed = w.changed_paths()?;
            let cut_off = out.result.is_none();
            if cut_off && (changed.is_empty() || self.same_as_current(&w)?) {
                // The agent broke off: nothing written, not even its result file.
                end("agent_error", None)?;
                // A session that ended with nothing written is gone on with, once: what it found out is only there.
                if out.exit == ExitClass::LimitReached && !gone_on {
                    let message = format!(
                        "Your time was up before you had written any file. You have a new session of {}, and what you found out so far is above. \
                         Do not begin the search again: write the files now, the first one in your next step. Your brief is in {HOBSMITH_DIR}/brief.md, and the result file is still {RESULT_FILE}.",
                        profile.attempt_time
                    );
                    self.walk.session = out.session.clone().map(|s| (session_of(&profile_name, profile), s, message));
                }
                self.say(&format!("attempt {} ended without changing anything or writing its result file ({})", attempt.number, out.detail));
                self.walk.digest = format!(
                    "\nAn earlier attempt at this item ended without writing any file or its result file ({}). A session has {}: \
                     write the first file within your first few steps, then go on in small steps, and write the result file at the end.\n",
                    out.detail, profile.attempt_time
                );
                self.walk.add_findings();
                return verdict("failed", format!("the agent ended without a result ({})", out.detail));
            }
            if changed.is_empty() {
                end(out.exit.as_str(), None)?;
                let asked = person_questions(out.result.as_ref());
                if !asked.is_empty() {
                    self.owner_questions.extend(asked);
                    return verdict("ask", "it stopped to ask the owner before changing anything");
                }
                // A look that comes back and finds nothing to do is done for this time.
                let finished = out.result.as_ref().filter(|r| r["status"] == "finished");
                if let Some(r) = finished
                    && self.client.call("get_element", json!({"ref": self.item, "detail": true}))?.pointer("/frontmatter/recurs").is_some_and(|r| !r.is_null())
                {
                    let said = r["summary"].as_str().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" ");
                    let _checkout = checkout(&mut self.client)?;
                    self.client.complete(&self.item, None, Some(&format!("Nothing had to be changed. {said}")))?;
                    self.client.reload()?;
                    commit_model_files(&self.root, &mut self.client, &self.item, &[], &format!("{} done for this time: nothing had to be changed", self.item))?;
                    self.say("done for this time: nothing had to be changed; it comes back when it is due");
                }
                if let Some(r) = finished
                    && self.answered_only(r, &criteria, &w.dir)?
                {
                    self.say("done: the author answered every finding, and nothing had to be changed");
                }
                return verdict("nothing", format!("attempt {} changed nothing ({})", attempt.number, out.detail));
            }
            // Leaving a finished result as it was is a dispute; finding unfinished work complete is not.
            if !self.walk.partial && self.same_as_current(&w)? {
                end(out.exit.as_str(), None)?;
                self.say(&format!("attempt {} made no change to the result it continued from", attempt.number));
                return verdict("unchanged", "the author made no change to the result it continued from");
            }
            let mut breaches = self.breaches(&w, &changed)?;
            breaches.extend(id_breaches(&w.dir, &self.cfg.project.product.model, &self.cfg.project.product.id_prefix, &changed, &self.walk.highest, &self.journal.reservations(&self.item)?));
            if !breaches.is_empty() {
                end(out.exit.as_str(), None)?;
                return self.refuse_breaches(attempt.number, &breaches);
            }
            if out.exit == ExitClass::LimitReached && cut_off && self.walk.unfinished < MAX_UNFINISHED {
                let commit = self.keep(&w, &format!("attempt {} (unfinished)", attempt.number))?;
                end(out.exit.as_str(), Some(&commit))?;
                self.walk.unfinished += 1;
                self.uncount(&v.name);
                self.walk.partial = true;
                self.walk.gate_passed = None;
                self.say(&format!("attempt {} ran out of time before it finished; it goes on from its files", attempt.number));
                self.walk.digest = format!(
                    "\nYour last session on this item ran out of time ({}) before you wrote the result file. Your files are as you left them. \
                     Look at what is there, finish what is missing, and write the result file. Do not redo work that is done.\n",
                    out.detail
                );
                self.walk.add_findings();
                return verdict("unfinished", out.detail);
            }
            // The result file is the author's word on its work: without it, or with a criterion left out,
            // nobody can judge what is there.
            let answers = crate::acceptance::tidy(&w.dir, &self.cfg.project.product.model, crate::acceptance::answers(out.result.as_ref()));
            let mut missing = match &out.result {
                None => vec![format!("there is no readable result file at {RESULT_FILE}")],
                Some(_) => crate::acceptance::problems(&w.dir, &self.cfg.project.product.model, &criteria, &answers),
            };
            // And all that the item makes is there, or the author says why not.
            let left = crate::complete::left_out(out.result.as_ref());
            self.walk.excused.extend(left.iter().cloned());
            let lacks: Vec<String> = crate::complete::missing(self.cfg, &w, &self.makes, &self.kind.complete)?.into_iter().filter(|(what, _)| !left.iter().any(|(l, _)| l == what)).map(|(what, how)| format!("`{what}`: {how}")).collect();
            if !lacks.is_empty() {
                missing.extend(lacks.iter().map(|l| format!("{l}. Add it, or name it in `left_out` with the reason")));
            }
            if !missing.is_empty() && out.exit == ExitClass::Finished && self.walk.incomplete < MAX_INCOMPLETE {
                let commit = self.keep(&w, &format!("attempt {} (incomplete)", attempt.number))?;
                end(out.exit.as_str(), Some(&commit))?;
                self.walk.incomplete += 1;
                self.walk.partial = true;
                self.walk.gate_passed = None;
                self.uncount(&v.name);
                self.say(&format!("attempt {} is sent back, as something is missing: {}", attempt.number, missing.join("; ")));
                let list = missing.iter().map(|m| format!("- {m}")).collect::<Vec<_>>().join("\n");
                let message = format!(
                    "Your result cannot be judged yet:\n{list}\n\nYour files are as you left them. Do what is missing, if it is, and write {RESULT_FILE} again, whole. \
                     Say only what is so: a criterion that is not met is answered with \"met\": false and the reason.\n{}{}",
                    crate::acceptance::brief(&criteria),
                    crate::complete::brief(&self.makes)
                );
                self.walk.session = out.session.clone().map(|s| (session_of(&profile_name, profile), s, message));
                self.walk.digest = format!("\nYour previous attempt could not be judged:\n{list}\nYour files are as you left them: do what is missing, and write the result file again, whole.\n");
                self.walk.add_findings();
                return verdict("incomplete", missing.join("; "));
            }
            self.record_questions(&w, out.result.as_ref())?;
            let field = |k: &str| out.result.as_ref().and_then(|r| r.get(k)).and_then(Value::as_str).unwrap_or("").trim().to_string();
            // The reviewer reads what was left out, and what is missing without a word.
            let mut notes = vec![field("notes")];
            notes.extend(left.iter().map(|(what, why)| format!("Left out: {what}. {why}")));
            notes.extend(lacks.iter().map(|l| format!("Missing, says Hobsmith, and the author gives no reason: {l}.")));
            let notes = notes.into_iter().filter(|n| !n.is_empty()).collect::<Vec<_>>().join("\n");
            let author = Author { summary: field("summary"), notes, attempt: attempt.number as u32, profile: profile_name.clone(), model: profile.model_word().into(), prompt: brief::version(&template), acceptance: answers };
            let commit = self.keep(&w, &format!("attempt {} (provisional)", attempt.number))?;
            end(out.exit.as_str(), Some(&commit))?;
            self.walk.author = Some(author);
            self.walk.partial = false;
            self.walk.unfinished = 0;
            self.walk.incomplete = 0;
            self.ws = Some(w);
            return verdict("done", "");
        }
    }

    /// The findings that a passed review left open may be right to stay as they are. When the author changes
    /// nothing and answers every criterion of such a follow-up, the item is done, with its answers as evidence.
    fn answered_only(&mut self, result: &Value, criteria: &[crate::acceptance::Criterion], dir: &Path) -> Result<bool> {
        let model = &self.cfg.project.product.model;
        let element = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?;
        if criteria.is_empty() || !element["doc"].as_str().unwrap_or_default().contains(crate::drive::FOLLOW_UP_MARKER) || element["frontmatter"]["recurs"].is_string() {
            return Ok(false);
        }
        let answers = crate::acceptance::tidy(dir, model, crate::acceptance::answers(Some(result)));
        if !crate::acceptance::problems(dir, model, criteria, &answers).is_empty() {
            return Ok(false);
        }
        // What it looked at is the state it began from: that commit stands in the evidence.
        let base = &self.walk.base[..12.min(self.walk.base.len())];
        let evidence = crate::acceptance::settle(&element["frontmatter"], &crate::acceptance::trailer(&answers), base, dir, model, true);
        let said = crate::acceptance::report(criteria, &answers);
        let update = |fields: Value| crate::model::Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(self.item.clone()), fields, doc: None };
        let ops = [update(json!({"evidence": evidence})), update(json!({"status": "done"}))];
        let _checkout = checkout(&mut self.client)?;
        self.client.apply_checked(&ops)?;
        self.client.reload()?;
        commit_model_files(&self.root, &mut self.client, &self.item, &[], &format!("{} done: every finding is answered, and nothing had to be changed\n\n{said}", self.item))?;
        Ok(true)
    }

    /// Going on with the same try is not another one: the visit does not count towards the node's limit.
    /// How often in a row this may happen is bounded by itself.
    fn uncount(&mut self, node: &str) {
        if let Some(n) = self.walk.visits.get_mut(node) {
            *n = n.saturating_sub(1);
        }
    }

    /// Put an author's questions to the roles it asked. False when one of them needs the owner.
    fn ask_roles(&mut self, asked: Vec<(String, String)>) -> Result<bool> {
        let most = self.cfg.kinds.max_role_questions.unwrap_or(3) as usize;
        let mut answered = Vec::new();
        for (r, q) in asked.into_iter().take(most) {
            if !self.cfg.kinds.role.contains_key(&r) {
                self.owner_questions.push(format!("{q} (asked of `{r}`, which is not a configured role)"));
                continue;
            }
            self.say(&format!("asking the {r}: {q}"));
            let a = ask_role(self.cfg, self.local, self.journal, &self.item, &self.name, &self.body, &r, &q, &self.refs, &self.ref_dirs, self.progress)?;
            self.journal.record_answer(&self.item, &a)?;
            if a.needs_owner {
                self.owner_questions.push(format!("{q} (the {r} says this needs the owner: {})", a.answer));
            } else {
                answered.push(a);
            }
        }
        if !self.owner_questions.is_empty() {
            return Ok(false);
        }
        self.walk.digest.push_str("\nAnswers to the questions you asked:\n");
        for a in &answered {
            self.walk.digest.push_str(&format!("- You asked the {}: {}\n  Answer: {}\n", a.role, a.question, a.answer));
        }
        Ok(true)
    }

    /// An agent without a tool that deletes files may ask Hobsmith to; the scope check judges the
    /// deletion like any other change.
    fn delete_as_asked(&mut self, w: &Workspace, result: Option<&Value>) {
        for d in result.and_then(|r| r.get("delete")).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
            if d.contains("..") || d.starts_with('/') || d.starts_with(".git") {
                self.say(&format!("refused to delete `{d}`"));
                continue;
            }
            let target = w.dir.join(d);
            let _ = if target.is_dir() { std::fs::remove_dir_all(&target) } else { std::fs::remove_file(&target) };
        }
    }

    fn refuse_breaches(&mut self, attempt: i64, breaches: &[crate::workspace::ScopeBreach]) -> Result<Step> {
        let problems: Vec<String> = breaches.iter().map(|b| format!("- you changed `{}`, which is {}; leave it as it was", b.path, b.reason)).collect();
        let sig = breaches.iter().map(|b| format!("scope:{}", b.path)).collect::<Vec<_>>().join(",");
        self.say(&format!("attempt {attempt} refused: {sig}"));
        self.walk.digest = format!(
            "\nAn earlier attempt at this item was refused. The files are back to {}; do the work again and avoid these failures:\n{}\n",
            if self.walk.current.is_some() { "the last result you are continuing from" } else { "where the item started" },
            problems.join("\n")
        );
        self.walk.add_findings();
        verdict("breach", sig)
    }

    /// Questions the agent returned for a person go on the item, inside the result, so they reach
    /// the model with it.
    fn record_questions(&mut self, w: &Workspace, result: Option<&Value>) -> Result<()> {
        for q in result.and_then(|r| r.get("questions")).and_then(Value::as_array).into_iter().flatten() {
            let text = match q {
                Value::String(t) => t.clone(),
                other => other.get("text").and_then(Value::as_str).map(str::to_string).unwrap_or_else(|| other.to_string()),
            };
            let mut args = vec!["-m".to_string(), self.cfg.project.product.model.clone(), "set".into(), self.item.clone(), "question.add".into(), format!("text={text}"), "--by".into(), crate::model::ACTOR.into()];
            if let Some(r) = q.get("recommended").and_then(Value::as_str) {
                args.push(format!("recommended={r}"));
            }
            let st = std::process::Command::new("syscribe").args(&args).current_dir(&w.dir).output()?;
            if !st.status.success() {
                self.say(&format!("could not record a question: {}", String::from_utf8_lossy(&st.stderr).trim()));
            }
        }
        Ok(())
    }

    /// An agent that may not change files judges the current result (ADR-SMT-025).
    fn judge(&mut self, v: &Visit) -> Result<Step> {
        let Some(commit) = self.walk.current.clone() else {
            return verdict("failed", "there is no result to judge yet");
        };
        let review = review_of(v)?;
        let profile = self.cfg.profiles.profile.get(&review.profile).with_context(|| format!("no profile `{}`", review.profile))?;
        let skills = skills_for(self.cfg, profile, crate::skills::Step { kind: &self.kind_name, role: &review.role, paths: &self.scope, facts: Some(&v.facts), judges: Some(true) }, &v.chosen.skills, self.progress)?;
        self.record_content(v, &review.template, &skills.names, self.walk.outputs.keys().cloned().collect(), String::new())?;
        let subject = subject_of(v, (&self.item, &self.name, &self.body), &self.root, &self.walk, &commit, skills)?;
        let r = run_review(self.cfg, self.journal, &review, &subject, &self.refs, &self.ref_dirs, self.progress)?;
        self.walk.outputs.extend(r.outputs.clone());
        if r.verdict == "revise" {
            self.walk.rounds += 1;
            let (n, findings) = (self.walk.rounds, r.findings_text());
            self.walk.earlier_reviews.push_str(&format!("Review round {n}: {}\n{findings}\n\n", r.summary));
            self.walk.digest = format!(
                "\nYour previous attempt passed the checks, but the reviewer sent it back. Your files are as you left them: continue from them and fix these findings, blocking ones first. Where you disagree with a finding, say why in your notes.\n{findings}\n"
            );
            self.walk.last_findings = findings;
            self.say(&format!("the review sent the result back (round {n})"));
        }
        let (given, why) = (r.verdict.clone(), r.summary.clone());
        self.walk.last_raw = r.raw.clone();
        // Only a review's verdicts make the result's review record (ADR-SMT-025).
        if v.node.verdicts.is_empty() {
            self.walk.last_review = Some((r, review.profile));
        } else if given == "accept" {
            self.walk.arbitrated = Some(Arbitrated { node: v.name.clone(), profile: review.profile, reason: why.clone() });
        }
        verdict(&given, why)
    }

    fn take_workspace(&mut self) -> Result<Workspace> {
        match self.ws.take() {
            Some(w) => Ok(w),
            None => self.open_workspace(),
        }
    }

    /// A command decides: it gets the walk's facts and answers with a verdict of its own on its
    /// last line, or pass or fail by its exit code (ADR-SMT-028).
    fn command(&mut self, v: &Visit) -> Result<Step> {
        let name = v.node.command.clone().unwrap_or_default();
        let run = self.cfg.components.check.get(&name).and_then(|c| c.run.clone()).unwrap_or_else(|| "false".into());
        let w = self.take_workspace()?;
        let event_path = w.dir.join(crate::workflow::EVENT_FILE);
        std::fs::write(&event_path, serde_json::to_string_pretty(&v.facts)?)?;
        let _ = std::fs::remove_dir_all(w.dir.join(crate::workflow::OUT_DIR));
        self.say(&format!("`{}` runs `{name}`", v.name));
        let (ok, output) = crate::workspace::run_command_with(self.cfg, &w.dir, &run, &[("HOBSMITH_EVENT", event_path.display().to_string())])?;
        let (given, why) = crate::workflow::command_verdict(ok, &output);
        self.walk.outputs.extend(read_outputs(&w.dir));
        if let Some(o) = &v.node.output {
            // The verdict line is not part of the output.
            let mut text: Vec<&str> = output.lines().collect();
            if text.last().is_some_and(|l| serde_json::from_str::<Value>(l.trim()).is_ok_and(|v| v.get("verdict").is_some())) {
                text.pop();
            }
            self.walk.outputs.insert(o.clone(), text.join("\n"));
        }
        let judged = self.walk.current.clone().unwrap_or_else(|| self.walk.base.clone());
        self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: name, sort: "command".into(), verdict: given.clone(), judged, evidence: output })?;
        self.say(&format!("`{}` answered `{given}`", v.name));
        self.ws = Some(w);
        verdict(&given, why)
    }

    /// Checks run together on the current result.
    fn group(&mut self, v: &Visit, sort: Sort) -> Result<Step> {
        let mut names: Vec<String> = v.node.all.iter().chain(v.node.any.iter()).cloned().collect();
        // What the skills bring is asked of the result beside the group, whatever kind of group it is.
        let brought: Vec<String> = self.walk.skill_checks.iter().filter(|c| !names.contains(c)).cloned().collect();
        names.extend(brought.iter().cloned());
        let w = self.take_workspace()?;
        let changed = w.changed_paths()?;
        let scratch = self.cfg.state_dir().join("work").join(format!("{}-checks", self.item));
        let checks = crate::workspace::run_named_checks(self.cfg, &names, &w, &changed, &scratch)?;
        self.tell_broken(&checks);
        let judged = format!("tree {}", git(&w.dir, &["write-tree"])?);
        for c in &checks {
            self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: c.check.clone(), sort: "command".into(), verdict: c.verdict.clone(), judged: judged.clone(), evidence: c.output.clone() })?;
        }
        self.ws = Some(w);
        let failing: Vec<&CheckRun> = checks.iter().filter(|c| c.verdict == "fail").collect();
        let passed = if sort == Sort::Any { checks.iter().any(|c| c.verdict != "fail" && !brought.contains(&c.check)) && !failing.iter().any(|c| brought.contains(&c.check)) } else { failing.is_empty() };
        if passed {
            let unlooked = crate::workspace::unlooked(self.cfg, &self.checks(), &changed)?;
            let open: Vec<&String> = unlooked.iter().filter(|p| !self.walk.excused.contains_key(*p)).collect();
            if self.cfg.project.review.every_change_checked && !open.is_empty() {
                let list = open.iter().map(|p| format!("- `{p}`")).collect::<Vec<_>>().join("\n");
                self.say(&format!("attempt {} is sent back: no check looks at {} of the files it changes", self.walk.attempts, open.len()));
                self.walk.digest = format!(
                    "\nYour result passed its checks, but none of them looks at these files, which it changes:\n{list}\n\nThis project wants every change looked at. Take back what the item does not need. For the rest say in your result file why it is right without a check: \"left_out\": [{{\"what\": \"<the file as written above>\", \"why\": \"...\"}}]. The reviewer judges the reason. Your files are as you left them.\n"
                );
                self.walk.add_findings();
                self.walk.gate_runs = checks;
                return verdict("fail", format!("no check looks at {}", open.iter().map(|p| p.as_str()).collect::<Vec<_>>().join(", ")));
            }
            self.walk.gate_passed = self.walk.current.clone();
            self.walk.gate_runs = checks;
            if !unlooked.is_empty() {
                let list = unlooked.iter().map(|p| self.walk.excused.get(p).map_or_else(|| p.clone(), |why| format!("{p} ({why})"))).collect::<Vec<_>>().join("; ");
                self.walk.gate_runs.push(CheckRun { check: UNLOOKED.into(), verdict: format!("{} changed file(s) that no check looked at; look at them yourself", unlooked.len()), runs: 0, output: list });
            }
            return verdict("pass", "");
        }
        let sig = failing.iter().map(|c| format!("check:{}", c.check)).collect::<Vec<_>>().join(",");
        let problems: Vec<String> = failing.iter().map(|c| format!("- check `{}` failed. The end of its output:\n```\n{}\n```", c.check, c.output)).collect();
        self.say(&format!("attempt {} refused: {sig}", self.walk.attempts));
        self.walk.digest = format!("\nYour previous attempt at this item was refused by its checks. Your files are as you left them: continue from them and fix these failures:\n{}\n", problems.join("\n"));
        self.walk.add_findings();
        self.walk.gate_runs = checks;
        verdict("fail", sig)
    }

    /// The owner hears of a check that fails on the product's branch itself (REQ-SMT-016).
    fn tell_broken(&mut self, runs: &[CheckRun]) {
        if let Some(what) = crate::broken::note(self.cfg, &self.walk.base, runs) {
            self.say(&what);
            crate::notify::alarm(self.local, &self.cfg.project.product.name, "failed", "", &what);
        }
    }

    /// Whether the tests notice faults planted in the result (ADR-SMT-043). The author hears once of those
    /// they miss; after that they are looked at again, and what is left goes to the reviewer.
    fn plant_faults(&mut self) -> Result<Step> {
        let Some(commit) = self.walk.current.clone() else { return verdict("pass", "") };
        let w = self.take_workspace()?;
        let before = self.walk.missed.take();
        let most = self.kind.plant_faults.unwrap_or(crate::plant::FAULTS);
        let time = self.kind.plant_time.as_deref().and_then(crate::config::parse_duration).unwrap_or(crate::plant::TIME);
        // Without a survivor there is nothing to look at again.
        let o = if before.as_ref().is_some_and(|b| b.is_empty()) {
            crate::plant::Outcome { planted: 0, missed: vec![], note: "the tests noticed every fault planted before".into() }
        } else {
            self.say(if before.is_none() { "plants faults in its result, to test its tests" } else { "plants the faults again that its tests missed" });
            crate::plant::plant(self.cfg, &self.kind_name, &self.item, &w, &commit, before.as_deref(), most, time)?
        };
        self.ws = Some(w);
        let said = format!("{} planted, {} not noticed{}", o.planted, o.missed.len(), if o.note.is_empty() { String::new() } else { format!(" ({})", o.note) });
        self.say(&format!("faults: {said}"));
        let output = if o.missed.is_empty() { said.clone() } else { format!("{said}. The tests pass with each of these changes:\n{}", crate::plant::list(&o.missed)) };
        self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: "planted-faults".into(), sort: "command".into(), verdict: if o.missed.is_empty() { "pass" } else { "weak" }.into(), judged: commit, evidence: output.clone() })?;
        self.walk.gate_runs.retain(|c| c.check != "planted-faults");
        self.walk.gate_runs.push(CheckRun { check: "planted-faults".into(), verdict: if o.missed.is_empty() { "pass" } else { "some were not noticed" }.into(), runs: 1, output });
        let weak = before.is_none() && !o.missed.is_empty();
        if weak {
            self.walk.digest = format!(
                "\nYour result passed its checks. To test your tests, Hobsmith changed one line of your code at a time and ran them. They still passed with each of these changes:\n{}\n\nFor each one: add or sharpen a test that fails with the change, where the behaviour matters. Where the change does no harm, leave it, and say why in `notes`, naming the file and the line. Do not write a test that only repeats the code. Your files are as you left them.\n",
                crate::plant::list(&o.missed)
            );
            self.walk.add_findings();
        }
        self.walk.missed = Some(o.missed);
        verdict(if weak { "weak" } else { "pass" }, "")
    }

    /// Whether the elements that the result adds or changes say what they cite (ADR-SMT-046). The author hears
    /// of the gaps once; those that are left go to the reviewer.
    fn check_sources(&mut self, v: &Visit) -> Result<Step> {
        let Some(commit) = self.walk.current.clone() else { return verdict("covered", "") };
        let judge = crate::sources::Judge {
            profile: v.node.profile.as_deref().context("`hobsmith:check-sources` without a profile")?,
            template: v.node.template.as_deref().context("`hobsmith:check-sources` without a template")?,
        };
        let first = self.walk.sources.is_none();
        let before = self.walk.sources.clone().unwrap_or_default();
        let o = crate::sources::check(self.cfg, self.local, self.journal, &self.item, &self.root, &self.walk.base, &commit, &judge, &before, self.progress)?;
        let (said, gaps) = (crate::sources::line(&o), o.gaps());
        self.say(&format!("sources: {said}"));
        let output = if gaps.is_empty() { said } else { format!("{said}:\n{}", crate::sources::list(&gaps)) };
        let word = if gaps.is_empty() { "covered" } else { "gaps" };
        self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: "sources".into(), sort: "agent".into(), verdict: word.into(), judged: commit, evidence: output.clone() })?;
        self.walk.gate_runs.retain(|c| c.check != "sources");
        self.walk.gate_runs.push(CheckRun { check: "sources".into(), verdict: if gaps.is_empty() { "covered" } else { "some gaps are left" }.into(), runs: 1, output });
        self.walk.sources = Some(o.checked);
        if !first || gaps.is_empty() {
            return verdict("covered", "");
        }
        self.walk.digest = format!(
            "\nYour result passed its checks. Each element you added or changed was then compared with the text of what it cites, item by item. These places seem to say less than the source, or something else:\n{}\n\nOpen each item and judge for yourself. Where the source has a condition, a case or an order that yours leaves out, add it, with its test case. Where it is left out on purpose, the element says so and why. Where the finding is wrong, change nothing and say why in `notes`, naming the element and the item. Your files are as you left them.\n",
            crate::sources::list(&gaps)
        );
        self.walk.add_findings();
        verdict("gaps", "")
    }

    /// Whether the script this item adds finds the mistake it is for, and nothing else (ADR-SMT-042).
    fn prove(&mut self) -> Result<Step> {
        let front = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?["frontmatter"].take();
        let w = self.take_workspace()?;
        let changed = w.changed_paths()?;
        let judged = format!("tree {}", git(&w.dir, &["write-tree"])?);
        let proof = crate::mistakes::prove(self.cfg, self.journal, &self.item, &w, &changed, &crate::mistakes::cases_of(&front))?;
        self.ws = Some(w);
        let (word, text) = match &proof {
            Ok(shown) => ("pass", shown.clone()),
            Err(wrong) => ("fail", wrong.iter().map(|p| format!("- {p}")).collect::<Vec<_>>().join("\n")),
        };
        self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: "proof".into(), sort: "command".into(), verdict: word.into(), judged, evidence: text.clone() })?;
        self.walk.gate_runs.retain(|c| c.check != "proof");
        self.walk.gate_runs.push(CheckRun { check: "proof".into(), verdict: word.into(), runs: 1, output: text.clone() });
        self.say(&format!("the proof of its script: {word}"));
        if proof.is_ok() {
            return verdict("pass", "");
        }
        self.walk.digest = format!("\nYour script was not proved. Your files are as you left them: continue from them.\n{text}\n");
        self.walk.add_findings();
        verdict("fail", "the script is not proved")
    }

    fn act(&mut self, v: &Visit) -> Result<Step> {
        let action = v.node.action.as_deref().unwrap_or_default();
        match action {
            // The next visit starts again from the last kept result, or the base.
            "hobsmith:restart" => {
                self.ws = None;
                verdict("done", "")
            }
            "hobsmith:pause" => {
                let why = if self.walk.reason_in.is_empty() { format!("{} attempt(s) without a pass", self.walk.attempts) } else { self.walk.reason_in.clone() };
                Ok(Step::End(self.summary(if self.walk.rewritten { "rewritten" } else { "exhausted" }, why)))
            }
            "hobsmith:prove" => self.prove(),
            "hobsmith:plant-faults" => self.plant_faults(),
            "hobsmith:check-sources" => self.check_sources(v),
            "hobsmith:hold" => self.land(false),
            "hobsmith:merge" => self.land(true),
            "hobsmith:drop" => self.drop_item(v),
            "hobsmith:rewrite" => self.rewrite(),
            "hobsmith:replan" => self.replan(),
            other => bail!("the workflow action `{other}` is not built yet (PI-SMT-064)"),
        }
    }

    /// The commit of record's message, and why the result is published.
    fn record_message(&mut self) -> (String, String) {
        let w = &self.walk;
        let a = w.author.clone().unwrap_or_default();
        let criteria = crate::acceptance::criteria(&self.body);
        let acceptance = if criteria.is_empty() { String::new() } else { format!("\n\nAcceptance:\n{}", crate::acceptance::report(&criteria, &a.acceptance)) };
        let head = format!("{}: {}\n\n{}{acceptance}", self.item, self.name, if a.summary.is_empty() { "(no summary)" } else { a.summary.as_str() });
        let unlooked = w.gate_runs.iter().find(|c| c.check == UNLOOKED).map(|c| format!("Hobsmith-Unchecked: {}\n", c.output)).unwrap_or_default();
        let checks_line = w.gate_runs.iter().filter(|c| c.check != UNLOOKED).map(|c| format!("{}={}", c.check, c.verdict)).collect::<Vec<_>>().join(", ");
        let trailers = format!("Hobsmith-Item: {}\nHobsmith-Attempt: {}\nHobsmith-Profile: {} ({})\nHobsmith-Prompt: {}\nHobsmith-Checks: {checks_line}\n{unlooked}{}", self.item, a.attempt, a.profile, a.model, a.prompt, crate::acceptance::trailer(&a.acceptance));
        let still = format!("the review still asks for changes after {} round(s); disputed, for the owner", w.rounds);
        let earlier = &w.earlier_reviews;
        let Some((r, by)) = &w.last_review else {
            return (format!("{head}\n\n{earlier}{trailers}"), "every gate check passed".into());
        };
        if matches!(w.verdict_in.as_str(), "limit" | "unchanged") {
            let why = if w.verdict_in == "unchanged" { "the review is disputed: the author kept its result".into() } else { still };
            return (format!("{head}\n\n{earlier}\n{trailers}Hobsmith-Review: disputed\n"), why);
        }
        let mut section = r.message_section(by);
        let label = match (&w.arbitrated, r.verdict.as_str()) {
            (Some(a), _) => {
                section.push_str(&format!("\n\nArbiter `{}` ({}): accept\n{}", a.node, a.profile, a.reason));
                "arbitrated"
            }
            (None, "revise") => "disputed",
            (None, v) => v,
        };
        let why = match (&w.arbitrated, r.verdict.as_str()) {
            (Some(a), _) => format!("the review asked for changes, and the arbiter accepted the result: {}", a.reason),
            (None, "owner") => "the reviewer asks the owner".into(),
            (None, "pass") => "every gate check passed, and the review passed".into(),
            _ => still,
        };
        let message = crate::model::without_home(&format!("{head}\n\n{earlier}{section}\n\n{trailers}Hobsmith-Review: {label}\n"), std::env::var("HOME").ok().as_deref());
        if r.verdict == "owner" {
            self.owner_questions.push(format!("{} {} asks the owner: {} Findings: {}", REVIEWER_ASKS, self.item, r.summary, r.findings_text().replace('\n', " ")));
        }
        (message, why)
    }

    /// Publish the commit of record on the item's branch and, with `merge`, merge it into the
    /// product's branch. A result that conflicts with what was merged meanwhile goes back to its
    /// author on top of the moved branch (ADR-SMT-034).
    fn land(&mut self, merge: bool) -> Result<Step> {
        let Some(current) = self.walk.current.clone() else {
            return Ok(Step::End(self.summary("stopped_early", "there is no result to publish")));
        };
        let has_gate = self.graph.node.values().any(|n| matches!(n.sort(), Ok(Sort::All | Sort::Any)));
        if has_gate && self.walk.gate_passed.as_deref() != Some(current.as_str()) {
            return Ok(Step::End(self.summary("stopped_early", format!("the result did not pass its checks; not published ({})", self.walk.reason_in))));
        }
        let (mut message, mut why) = self.record_message();
        let w = self.take_workspace()?;
        // The lessons the review kept go into their skills, in the commit of record (ADR-SMT-024
        // §3); one for a skill that does not exist is named in the message.
        let kept = self.walk.last_review.as_ref().map(|(r, _)| crate::skills::kept(&self.walk.lessons, &r.raw)).unwrap_or_default();
        let unplaced = crate::skills::append_lessons(&w.dir, &self.item, &kept)?;
        let placed: Vec<String> = kept.iter().filter(|l| !unplaced.contains(l)).map(|l| l.skill.clone()).collect();
        if !placed.is_empty() {
            message.push_str(&format!("Hobsmith-Lessons: {} kept, in {}\n", placed.len(), placed.join(", ")));
        }
        for l in &unplaced {
            message.push_str(&format!("Hobsmith-Lesson-Unplaced: [{}] {}\n", l.skill, l.text));
        }
        if merge {
            message.push_str(&format!("{}\n", crate::drive::MERGE_ASKED));
        }
        let commit = w.commit(&message)?;
        if has_gate && let Some(failed) = self.checked_clean(&w, &commit)? {
            return self.not_on_a_clean_copy(failed);
        }
        let branch = format!("hobsmith/{}", self.item);
        w.publish(&self.root, &commit, &branch)?;
        if merge {
            match self.merge(&branch)? {
                Ok(()) => why = self.after_merge(&branch, why),
                Err(e) => {
                    if self.walk.conflicts < MAX_CONFLICTS
                        && let Some(told) = told_of(&e)
                    {
                        return self.onto_moved_branch(&branch, &commit, &format!("{e:#}"), &told);
                    }
                    why = format!("{why}; not merged ({e:#}), held for the owner");
                }
            }
        }
        self.say(&format!("passed; result on branch {branch} ({why})"));
        Ok(Step::End(RunOutcomeSummary { branch: Some(branch), commit: Some(commit), ..self.summary("passed", why) }))
    }

    /// Run the checks of the gate once more, on a clean copy of the commit of record (REQ-SMT-014): what git ignores, such as the
    /// output of an old build, stays in the author's folder and may be all that a check passes for. Gives those that fail.
    fn checked_clean(&mut self, w: &Workspace, commit: &str) -> Result<Option<Vec<CheckRun>>> {
        // Where all work is done in one tree there is no copy: what was built stays there on purpose.
        if self.cfg.project.drive.workspace == crate::config::Place::Tree {
            return Ok(None);
        }
        let names = self.checks();
        self.say("runs its checks once more, on a clean copy of its result");
        let work = self.cfg.state_dir().join("work");
        let mut clean = Workspace::open(self.cfg, &w.dir, commit, &format!("{}-clean", self.item))?;
        clean.base = self.walk.base.clone();
        let changed = clean.changed_paths()?;
        let runs = crate::workspace::run_named_checks(self.cfg, &names, &clean, &changed, &work.join(format!("{}-clean-checks", self.item)))?;
        clean.remove();
        self.tell_broken(&runs);
        for c in &runs {
            self.journal.record_verdict(None, &Verdict { item: self.item.clone(), check: c.check.clone(), sort: "command".into(), verdict: c.verdict.clone(), judged: commit.to_string(), evidence: c.output.clone() })?;
        }
        let fails = |n: &String| runs.iter().any(|r| r.check == *n && r.verdict == "fail");
        // Of an `any` group one that passes is enough.
        let holds = !self.walk.skill_checks.iter().any(fails) && self.graph.node.values().all(|n| !n.all.iter().any(fails) && (n.any.is_empty() || !n.any.iter().all(fails)));
        Ok((!holds).then(|| runs.into_iter().filter(|r| r.verdict == "fail").collect()))
    }

    /// A result whose checks passed only in its author's folder goes back to it, a limited number of times.
    fn not_on_a_clean_copy(&mut self, failed: Vec<CheckRun>) -> Result<Step> {
        let names = failed.iter().map(|c| format!("`{}`", c.check)).collect::<Vec<_>>().join(", ");
        let why = format!("{names} passed in its author's folder and fails on a clean copy of the result");
        self.owner_questions.clear();
        self.walk.gate_passed = None;
        self.walk.partial = true;
        if self.walk.conflicts >= MAX_CONFLICTS {
            return Ok(Step::End(self.summary("stopped_early", format!("{why}; not published"))));
        }
        self.walk.conflicts += 1;
        self.walk.last_review = None;
        self.walk.last_findings.clear();
        self.walk.arbitrated = None;
        self.walk.visits.clear();
        let list: Vec<String> = failed.iter().map(|c| format!("- check `{}` failed. The end of its output:\n```\n{}\n```", c.check, c.output)).collect();
        self.walk.digest = format!(
            "\nYour result passed its checks in your folder, but not on a clean copy of it. So they need something that is not part of the result: a file that git ignores, or one that was left from an earlier build. \
             Your folder is a clean copy now. Make the result pass there:\n{}\n",
            list.join("\n")
        );
        self.say(&format!("{why}; it goes back to its author"));
        verdict("conflict", why)
    }

    /// All that a result of this walk has to pass: the checks of its kind, and those that came with skills.
    fn checks(&self) -> Vec<String> {
        let mut names = checks_of(self.cfg, &self.kind_name);
        for c in &self.walk.skill_checks {
            if !names.contains(c) {
                names.push(c.clone());
            }
        }
        names
    }

    /// Merge with the item's claim released first: the claim is a line in the item's file on the
    /// product's branch, so a result that edits its own item would always conflict with it.
    fn merge(&mut self, branch: &str) -> Result<Result<()>> {
        {
            let _checkout = checkout(&mut self.client)?;
            let _ = self.client.release(&self.item);
            self.client.reload()?;
            commit_model_files(&self.root, &mut self.client, &self.item, &[], &format!("{}: released by Hobsmith before its merge", self.item))?;
        }
        let names = self.checks();
        Ok(merge_checked(self.cfg, &mut self.client, &self.item, branch, &self.walk.base, &names, self.progress))
    }

    /// What follows a merge whose review passed or whose arbiter accepted: its ADRs, and one item
    /// for its open findings (ADR-SMT-028 §7).
    fn after_merge(&mut self, branch: &str, why: String) -> String {
        let mut notes = vec![format!("{why}; merged by the workflow")];
        let arbitrated = self.walk.arbitrated.is_some();
        let Some((r, _)) = self.walk.last_review.clone().filter(|(r, _)| r.verdict == "pass" || arbitrated) else { return notes.remove(0) };
        if !self.cfg.project.owner.reserves("adr.accept") {
            match accept_merged_adrs(self.cfg, &mut self.client, &self.walk.base, branch, &self.item) {
                Ok(ids) if !ids.is_empty() => notes.push(format!("accepted {}", ids.join(", "))),
                Ok(_) => {}
                Err(e) => notes.push(format!("its ADRs are not accepted ({e:#})")),
            }
        }
        match follow_up_findings(self.cfg, self.journal, &mut self.client, &self.item, &r.findings) {
            Ok(Some(id)) => notes.push(format!("its open findings are in {id}")),
            Ok(None) if !r.findings.is_empty() => notes.push(format!("its review left {} finding(s) open: `hobsmith history {}`", r.findings.len(), self.item)),
            Ok(None) => {}
            Err(e) => notes.push(format!("no follow-up item for its findings ({e:#})")),
        }
        notes.join("; ")
    }

    /// Bring a result that conflicts with the moved branch, or breaks it, onto that branch, conflict
    /// markers and all, for its author to mend; the checks and the review then judge it again. The branch it was published on is
    /// taken back, and its commit kept at a hidden ref.
    fn onto_moved_branch(&mut self, branch: &str, commit: &str, why: &str, told: &str) -> Result<Step> {
        let head = git(&self.root, &["rev-parse", "HEAD"])?;
        let w = Workspace::open(self.cfg, &self.root, &head, &self.item)?;
        // It stops at the conflicts, as expected.
        let _ = git(&w.dir, &["merge", "--no-commit", "--no-ff", "--quiet", commit]);
        self.conflicts_for_the_author(&w)?;
        let _ = git(&w.dir, &["merge", "--quit"]);
        self.walk.base = head;
        self.walk.highest = crate::ids::highest_in_use(&self.cfg.model_dir(), &self.cfg.project.product.id_prefix);
        self.keep(&w, "brought onto the moved branch (provisional)")?;
        git(&self.root, &["update-ref", &format!("refs/hobsmith/superseded/{}", self.item), commit])?;
        git(&self.root, &["branch", "--quiet", "-D", branch])?;
        {
            let _checkout = checkout(&mut self.client)?;
            self.client.claim(&self.item)?;
            commit_model_files(&self.root, &mut self.client, &self.item, &[], &format!("{}: claimed again by Hobsmith; its result does not go with the moved branch", self.item))?;
        }
        self.walk.conflicts += 1;
        self.walk.partial = true;
        self.walk.gate_passed = None;
        self.walk.last_review = None;
        self.walk.last_findings.clear();
        self.walk.arbitrated = None;
        self.owner_questions.clear();
        // A new round of work, bounded by the count of conflicts.
        self.walk.visits.clear();
        self.walk.digest = format!("\nYour result passed, but other work was merged meanwhile, and the two do not go together. Your workspace holds both, merged where git could.\n{told}\n");
        self.say(&format!("{why}; it goes back to its author"));
        verdict("conflict", why)
    }

    fn update_item(&mut self, fields: Value, doc: String) -> Result<()> {
        self.client.apply_checked(&[Op { op: "update".into(), r#type: None, parent: None, r#ref: Some(self.item.clone()), fields, doc: Some(doc) }])?;
        Ok(())
    }

    /// Syscribe has no status for dropped work: the item is blocked, with the reason in its text,
    /// so it does not run again.
    fn drop_item(&mut self, v: &Visit) -> Result<Step> {
        let w = &self.walk;
        let why = if w.reason_in.is_empty() { format!("dropped by the workflow after `{}`", w.verdict_in) } else { format!("dropped by the workflow: {}", w.reason_in) };
        let _checkout = checkout(&mut self.client)?;
        let e = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?;
        let doc = e.get("doc").and_then(Value::as_str).unwrap_or_default().trim_end().to_string();
        self.update_item(json!({"status": "blocked"}), format!("{doc}\n\nDropped by Hobsmith's workflow (node `{}`): {}.\n", v.name, why.trim_end_matches('.')))?;
        self.say(&why);
        Ok(Step::End(self.summary("dropped", why)))
    }

    /// The last verdict's `text` becomes the item's text; the walk goes on from `on.done`, back
    /// where the item started.
    fn rewrite(&mut self) -> Result<Step> {
        let text = self.walk.last_raw.get("text").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if text.is_empty() {
            return verdict("failed", "the verdict carries no `text` for the item");
        }
        let came_from = self.walk.path.last().and_then(|p| p.split(':').next()).unwrap_or("").to_string();
        let _checkout = checkout(&mut self.client)?;
        let front = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?["frontmatter"].take();
        let (told, fields) = crate::acceptance::rewritten(&front, &text, &git(&self.root, &["rev-parse", "--short=12", "HEAD"])?);
        self.update_item(fields, format!("{told}\n\nRewritten by Hobsmith's workflow (node `{came_from}`): {}.\n", self.walk.reason_in.trim_end_matches('.')))?;
        commit_model_files(&self.root, &mut self.client, &self.item, &[], &format!("{}: rewritten by the workflow", self.item))?;
        let now = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?;
        self.body = crate::acceptance::item_text(&now);
        self.walk.body = self.body.clone();
        // What was built so far stays: the new text says what to make of it.
        self.walk.partial = self.walk.current.is_some();
        self.walk.rewritten = true;
        self.ws = None;
        self.say("its text was rewritten by the workflow");
        verdict("done", "")
    }

    /// The last verdict's `items` become new items that wait on this one; its `text`, if any,
    /// narrows this item. The item starts again later.
    fn replan(&mut self) -> Result<Step> {
        let raw = &self.walk.last_raw;
        let items: Vec<plan::Proposed> = serde_json::from_value(raw.get("items").cloned().unwrap_or(Value::Null)).unwrap_or_default();
        let text = raw.get("text").and_then(Value::as_str).unwrap_or_default().trim().to_string();
        if items.is_empty() {
            return verdict("failed", "the verdict carries no `items` to add");
        }
        let pi = format!("PI-{}", self.cfg.project.product.id_prefix);
        let highest = crate::ids::highest_in_use(&self.cfg.model_dir(), &self.cfg.project.product.id_prefix).get(&pi).copied().unwrap_or(0);
        let block = self.journal.reserve(&self.item, &pi, highest, items.len() as u64)?;
        let new_ids: Vec<String> = (block.first..=block.last).map(|k| format!("{pi}-{k:03}")).collect();
        let parent = self.client.call("get_element", json!({"ref": self.item, "detail": true}))?.pointer("/frontmatter/parent").and_then(Value::as_str).map(str::to_string);
        let _checkout = checkout(&mut self.client)?;
        let created = plan::write_split(&mut self.client, &self.item, parent.as_deref(), &items, &new_ids, (!text.is_empty()).then_some(text.as_str()), &git(&self.root, &["rev-parse", "--short=12", "HEAD"])?)?;
        commit_model_files(&self.root, &mut self.client, &self.item, &created, &format!("{}: split by the workflow into {}", self.item, created.join(", ")))?;
        let why = format!("split by the workflow: {} added after it", created.join(", "));
        self.say(&why);
        Ok(Step::End(self.summary("replanned", why)))
    }

    /// Release the item, ask what is left to ask, and keep or forget the walk.
    fn finish(mut self, result: Result<RunOutcomeSummary>, started: std::time::Instant) -> Result<RunOutcomeSummary> {
        match &result {
            // Goes on where it is.
            Err(_) => {}
            Ok(o) if o.outcome == "paused" => {
                self.walk.resumed = 0;
                self.save();
            }
            // Stopped on its own with a result: the next run goes on from that.
            Ok(o) if self.walk.current.is_some() && matches!(o.outcome.as_str(), "exhausted" | "blocked" | "waiting_owner" | "stopped_early" | "replanned" | "rewritten") => {
                self.walk.stopped = format!("{}: {}", o.outcome, o.reason);
                self.save();
            }
            Ok(_) => Walk::clear(self.cfg, &self.item),
        }
        let item = self.item.clone();
        let _checkout = checkout(&mut self.client)?;
        let _ = self.client.release(&item);
        self.client.reload()?;
        for q in &self.owner_questions {
            self.client.ask(&item, q)?;
        }
        let what = if self.owner_questions.is_empty() { "released by Hobsmith" } else { "released by Hobsmith, with questions for the owner" };
        commit_model_files(&self.root, &mut self.client, &item, &[], &format!("{item}: {what}"))?;
        for q in &self.owner_questions {
            self.journal.event("waiting", Some(&item), json!({"who": "owner", "question": q}));
        }
        let took = started.elapsed().as_millis() as u64;
        self.journal.event(
            "item_end",
            Some(&item),
            match &result {
                Ok(o) => {
                    let cost: f64 = o.usage.iter().filter(|u| u.unit == "cost_usd_estimate").filter_map(|u| u.value).sum();
                    json!({"kind": self.kind_name, "outcome": o.outcome, "reason": o.reason, "branch": o.branch, "commit": o.commit, "attempts": o.attempts, "cost_usd": cost, "duration_ms": took})
                }
                Err(e) => json!({"kind": self.kind_name, "outcome": "error", "reason": format!("{e:#}"), "duration_ms": took}),
            },
        );
        result
    }
}

/// What an author is told of a merge that failed for what the result is; none when it failed otherwise.
fn told_of(e: &anyhow::Error) -> Option<String> {
    if let Some(MergeConflict(files)) = e.downcast_ref::<MergeConflict>() {
        return Some(format!(
            "They conflict in: {}. Resolve each conflict (look for `<<<<<<<` markers; a file that one side deleted has none), keep what both sides meant, and change nothing else.",
            files.join(", ")
        ));
    }
    let MergeBreaks(failed) = e.downcast_ref::<MergeBreaks>()?;
    let list: Vec<String> = failed.iter().map(|c| format!("- check `{}` failed. The end of its output:\n```\n{}\n```", c.check, c.output)).collect();
    Some(format!("Each passed its checks alone; together they fail. Find what your result and the other work assume of each other, and make them go together. The other work is on the branch already and stays:\n{}", list.join("\n")))
}

#[cfg(test)]
mod budget_tests {
    use super::*;

    #[test]
    fn work_comes_closer_when_the_last_review_found_less() {
        assert!(comes_closer(&[5, 2]) && comes_closer(&[1, 3, 2]));
        assert!(!comes_closer(&[]) && !comes_closer(&[1]) && !comes_closer(&[2, 2]) && !comes_closer(&[3, 1, 2]));
    }
}
