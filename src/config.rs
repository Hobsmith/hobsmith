//! The factory configuration of a product: the `hobsmith/` folder of its top-level repository,
//! in the format of layout version 1 (model: `Architecture::ConfigFormat`).
//!
//! Nothing here names a task kind, role or stage: they are all data (ADR-SMT-004).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

/// The layout version this build of Hobsmith understands.
pub const LAYOUT_VERSION: u32 = 1;

/// Named queries available to entry conditions and gap rules in layout version 1.
pub const NAMED_QUERIES: &[&str] = &[
    "achieved-approved",
    "adrs-accepted",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub layout: Layout,
    pub product: Product,
    /// What the project says of itself for its templates and skills, as `{{facts.<name>}}` (ADR-SMT-052 §3).
    #[serde(default)]
    pub facts: BTreeMap<String, String>,
    #[serde(default)]
    pub references: BTreeMap<String, Reference>,
    #[serde(default)]
    pub drive: DriveSettings,
    #[serde(default)]
    pub owner: OwnerSettings,
    #[serde(default)]
    pub review: ReviewSettings,
    /// The plugins the project uses (ADR-SMT-048).
    #[serde(default)]
    pub plugin: BTreeMap<String, crate::plugin::Enabled>,
}

/// The decisions a product keeps for a person (ADR-SMT-028 §7). What is not reserved is decided
/// by the workflow: a plan the plan review passes is approved, and the ADRs a reviewed and merged
/// result proposes are accepted.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnerSettings {
    #[serde(default = "OwnerSettings::all")]
    pub reserved: Vec<String>,
}

/// What a product asks of those who judge (REQ-SMT-018).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewSettings {
    /// No step may judge with a model that an author of the same kind uses.
    #[serde(default)]
    pub other_model: bool,
    /// A result with changes that no check looks at goes back to its author, unless it says why (REQ-SMT-017).
    #[serde(default)]
    pub every_change_checked: bool,
}

impl OwnerSettings {
    /// The decisions a product may reserve.
    pub const DECISIONS: [&'static str; 2] = ["plan.approve", "adr.accept"];

    fn all() -> Vec<String> {
        Self::DECISIONS.iter().map(|d| d.to_string()).collect()
    }

    /// Whether `decision` waits for a person.
    pub fn reserves(&self, decision: &str) -> bool {
        self.reserved.iter().any(|d| d == decision)
    }
}

impl Default for OwnerSettings {
    fn default() -> Self {
        OwnerSettings { reserved: Self::all() }
    }
}

/// How the one Hobsmith process of a product drives its items (ADR-SMT-022).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DriveSettings {
    /// Where the work on an item is done (ADR-SMT-053).
    #[serde(default)]
    pub workspace: Place,
    /// How many items may run at once, if the machine and the profiles allow it.
    #[serde(default = "one")]
    pub parallel: u32,
    /// Paths that items running at once may both write (conflicts appear at merge).
    #[serde(default)]
    pub shared: Vec<String>,
    /// How long to wait for a service that is down (a model server, a provider's limit) before the
    /// run fails with an alarm (ADR-SMT-031).
    #[serde(default = "default_outage_wait")]
    pub outage_wait: String,
}

/// Where the work on an item is done.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    /// A clone for each item and each judge.
    #[default]
    Clone,
    /// A worktree of the product's repository for each; they share its `.git`.
    Worktree,
    /// One tree for all, one after the other, where what was built stays.
    Tree,
}

impl DriveSettings {
    /// How many items may run at once: in one tree only one can.
    pub fn at_once(&self) -> u32 {
        if self.workspace == Place::Tree { 1 } else { self.parallel }
    }
}

impl Default for DriveSettings {
    fn default() -> Self {
        DriveSettings { workspace: Place::default(), parallel: 1, shared: Vec::new(), outage_wait: default_outage_wait() }
    }
}

fn default_outage_wait() -> String {
    "12h".into()
}

pub fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Product {
    pub name: String,
    pub model: String,
    pub id_prefix: String,
}

impl Product {
    /// The model package new work items go in.
    pub fn model_plan_package(&self) -> String {
        "Plan".into()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    pub description: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Components {
    #[serde(default)]
    pub environment: BTreeMap<String, Environment>,
    #[serde(default)]
    pub component: BTreeMap<String, Component>,
    #[serde(default)]
    pub check: BTreeMap<String, Check>,
    #[serde(default)]
    pub rigour: BTreeMap<String, Rigour>,
    /// What elements of the model cite, for `hobsmith:check-sources` (ADR-SMT-046).
    #[serde(default)]
    pub source: BTreeMap<String, Source>,
}

/// A source that elements of the model cite, such as a standard.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Reads an element on its input and prints what it cites: a JSON list of `{"id", "text"}`, without a text
    /// for an item that the source does not have.
    pub run: String,
    /// The types of elements to compare, such as `Requirement`.
    pub types: Vec<String>,
    /// Items laid before the judge at once; default 12.
    #[serde(default)]
    pub batch: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Environment {
    #[serde(default)]
    pub requires: BTreeMap<String, String>,
    #[serde(default)]
    pub setup: Option<String>,
    /// Its checks see their workspace, the system's programs and what stands below, and nothing else (REQ-SMT-015).
    #[serde(default)]
    pub confined: bool,
    /// Folders and files that a confined check may read and run, beside those of the system; `~/` is the home folder.
    #[serde(default)]
    pub read: Vec<String>,
    /// Folders that it may also write to, such as the store of a package manager.
    #[serde(default)]
    pub write: Vec<String>,
    /// TCP ports that it may connect to. Without any it has no network at all.
    #[serde(default)]
    pub ports: Vec<u16>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Component {
    pub paths: Vec<String>,
    #[serde(default)]
    pub rigour: Option<String>,
    #[serde(default)]
    pub implements: Option<String>,
    #[serde(default)]
    pub containment: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckSort {
    #[default]
    Command,
    Agent,
    Person,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Check {
    /// Only commands are checks (REQ-SMT-025). The others are read for files of before, and do nothing.
    #[serde(default)]
    pub sort: CheckSort,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub run: Option<String>,
    #[serde(default)]
    pub environment: Option<String>,
    #[serde(default)]
    pub agent_may_run: bool,
    /// How long it may take, such as `10m`; an hour, if not given. Then it is stopped, and has failed.
    #[serde(default)]
    pub timeout: Option<String>,
    #[serde(default)]
    /// The test reports its command writes: the file, `-` for what it prints, and the format (ADR-SMT-045).
    pub reports: BTreeMap<String, String>,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub template: Option<String>,
}

/// How long a check may take, if it does not say.
pub const CHECK_LIMIT: std::time::Duration = std::time::Duration::from_secs(3600);
/// How long a script may take that decides whether an item starts, or says what is missing.
pub const SCRIPT_LIMIT: std::time::Duration = std::time::Duration::from_secs(600);

pub fn duration_words(d: std::time::Duration) -> String {
    match d.as_secs() {
        s if s >= 3600 && s % 3600 == 0 => format!("{} h", s / 3600),
        s if s >= 60 && s % 60 == 0 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}

impl Check {
    pub fn limit(&self) -> std::time::Duration {
        self.timeout.as_deref().and_then(parse_duration).unwrap_or(CHECK_LIMIT)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rigour {
    pub checks: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kinds {
    #[serde(default)]
    pub kind: BTreeMap<String, Kind>,
    #[serde(default)]
    pub gap: BTreeMap<String, Gap>,
    /// Workflows that belong to no work item (ADR-SMT-036).
    #[serde(default)]
    pub task: BTreeMap<String, Task>,
    /// Work by the clock (ADR-SMT-036).
    #[serde(default)]
    pub schedule: BTreeMap<String, Schedule>,
    /// Roles an agent may address a question to (ADR-SMT-021).
    #[serde(default)]
    pub role: BTreeMap<String, Role>,
    /// Most questions to roles an item may ask in one attempt (ADR-SMT-021); default 3.
    #[serde(default)]
    pub max_role_questions: Option<u32>,
}

/// A role that answers other agents' questions: a fresh, read-only step of `profile`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Role {
    #[serde(default)]
    pub description: Option<String>,
    pub profile: String,
    pub template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kind {
    #[serde(default)]
    pub description: Option<String>,
    /// Attempts an item of this kind may use, across all its runs, before the owner is asked
    /// (ADR-SMT-023). Default 6.
    #[serde(default)]
    pub budget_attempts: Option<u32>,
    /// Time its attempts may take in all, as `2h` or `90m` (ADR-SMT-023). Default 2 hours.
    #[serde(default)]
    pub budget_time: Option<String>,
    /// For `hobsmith:plant-faults` (ADR-SMT-043): the faults planted in one result (default 10), and the time
    /// that may take, as `15m` (the default).
    #[serde(default)]
    pub plant_faults: Option<u32>,
    #[serde(default)]
    pub plant_time: Option<String>,
    /// What every new element of a result has to have before anyone judges it (ADR-SMT-047), by the names of
    /// queries: `requirement-without-testcase`, `requirement-without-element`.
    #[serde(default)]
    pub complete: Vec<String>,
    /// How many new ids of each prefix a run of this kind may use (ADR-SMT-021). Default 10.
    #[serde(default)]
    pub id_block: Option<u64>,
    #[serde(default)]
    pub writable: Vec<String>,
    #[serde(default)]
    pub protected: Vec<String>,
    #[serde(default)]
    pub gate: Vec<String>,
    #[serde(default)]
    pub entry: Vec<Entry>,
    /// For a kind that is planned rather than driven (a goal): the profile of its planning step.
    #[serde(default)]
    pub planner: Option<String>,
    /// For a planned kind: an agent that looks for work from time to time (ADR-SMT-035).
    #[serde(default)]
    pub scout: Option<Scout>,
    #[serde(default)]
    pub template: Option<String>,
    #[serde(default)]
    pub containment: Option<Vec<String>>,
    #[serde(default)]
    pub step: Vec<Step>,
    /// The review of every result of this kind, or of every plan of a planned kind
    /// (ADR-SMT-025). Required: leaving it out is written as `review = "none"`.
    #[serde(default)]
    pub review: Option<ReviewSetting>,
    /// The kind's workflow graph (ADR-SMT-028). Without it, the default graph is built from
    /// `step`, `gate` and `review`.
    #[serde(default)]
    pub workflow: Option<crate::workflow::Workflow>,
}

/// A kind's review: a step of another profile, or `"none"`, written by the owner.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReviewSetting {
    None(String),
    Step(Review),
}

impl Kind {
    /// The kind's review step, if it has one.
    pub fn review_step(&self) -> Option<&Review> {
        match &self.review {
            Some(ReviewSetting::Step(r)) => Some(r),
            _ => None,
        }
    }

    /// The profile whose work this kind's review judges: the planner of a planned kind, or the
    /// first step's.
    pub fn author_profile(&self) -> Option<&str> {
        if let Some(w) = &self.workflow {
            return w.lead().and_then(|n| n.profile.as_deref());
        }
        self.planner.as_deref().or_else(|| self.step.first().map(|s| s.profile.as_str()))
    }

    /// The profile of the node a driven kind's walk starts at, from its own or its default graph.
    pub fn author_profile_in(&self, cfg: &Config) -> Option<String> {
        let g = crate::workflow::graph_of(cfg, self)?;
        g.lead().and_then(|n| n.profile.clone())
    }
}

/// The review step of a kind (ADR-SMT-025): a fresh, read-only session of `profile`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    #[serde(default = "reviewer")]
    pub role: String,
    pub profile: String,
    pub template: String,
    /// Command checks run only for the reviewer: their output is evidence, not a gate.
    #[serde(default)]
    pub checks: Vec<String>,
    /// Most `revise` verdicts in one run before the result goes to the owner as disputed.
    /// Default 2.
    #[serde(default)]
    pub rounds: Option<u32>,
    /// The verdicts the step may give; empty for a review's `pass`, `revise` and `owner`
    /// (ADR-SMT-028). Set by a workflow node.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verdicts: Vec<String>,
}

fn reviewer() -> String {
    "reviewer".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Entry {
    Named(String),
    Script { script: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub role: String,
    pub profile: String,
    pub template: String,
    #[serde(default = "fresh")]
    pub session: String,
}

fn fresh() -> String {
    "fresh".into()
}

/// A gap rule (ADR-SMT-012, ADR-SMT-035): a query over the model, and the work item to write for
/// what it finds.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gap {
    /// A named query, or a script that prints a JSON list of `{"id", "name"}`.
    pub query: Entry,
    /// Only elements whose front matter has these values, such as `{ testLevel = "L1" }`.
    #[serde(default, rename = "where")]
    pub only: BTreeMap<String, toml::Value>,
    /// How many gaps one work item closes.
    #[serde(default = "default_batch")]
    pub batch: u32,
    /// Apply the rule also after this many finished items of a goal, beside its open ones; it is
    /// always applied before a goal is planned.
    #[serde(default)]
    pub every: Option<u32>,
    /// How many open items of the rule there may be at a time.
    #[serde(default = "default_gap_items")]
    pub items: u32,
    pub write: GapWrite,
}

impl Default for Gap {
    fn default() -> Self {
        Gap { query: Entry::Named(String::new()), only: BTreeMap::new(), batch: default_batch(), every: None, items: default_gap_items(), write: GapWrite::default() }
    }
}

fn default_batch() -> u32 {
    4
}

fn default_gap_items() -> u32 {
    2
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GapWrite {
    pub kind: String,
    /// The item's name and text, instead of those Hobsmith has for the query. The gaps follow them.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    /// The paths the item will write, if narrower than its kind's.
    #[serde(default)]
    pub writes: Vec<String>,
    /// The item's acceptance criteria, instead of those Hobsmith has for the case (ADR-SMT-038).
    #[serde(default)]
    pub acceptance: Vec<String>,
    /// `low`, `medium`, `high` or `urgent`.
    #[serde(default)]
    pub priority: crate::priority::Priority,
}

/// Something a driving process does by the clock (ADR-SMT-036): when (`cron`), and one of
/// `task`, `command`, `item`, `gaps` and `scout`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    /// When: a crontab line, `minute hour day-of-month month day-of-week`, by the machine's clock.
    #[serde(default)]
    pub cron: Option<String>,
    /// Or: whenever what the product's branch holds has changed, bookkeeping aside.
    #[serde(default)]
    pub after_merge: bool,
    /// Or: whenever a plugin brings an event, `<plugin>/<event>` (ADR-SMT-048). Each event starts the task once.
    #[serde(default)]
    pub event: Option<String>,
    /// How often to ask for it, in seconds, from the plugin.
    #[serde(skip)]
    pub every: Option<i64>,
    /// The task may use agents that run without a sandbox, although strangers write what they read.
    #[serde(default)]
    pub unconfined: bool,
    /// The task to start; or, for one of a single step, one of the four below.
    #[serde(default)]
    pub task: Option<String>,
    /// A command to run on a fresh clone of the product's branch.
    #[serde(default)]
    pub command: Option<String>,
    /// The work item to write when the command fails.
    #[serde(default)]
    pub on_fail: Option<GapWrite>,
    /// How long the command may take.
    #[serde(default = "default_timeout")]
    pub timeout: String,
    /// A work item to write each time.
    #[serde(default)]
    pub item: Option<GapWrite>,
    /// Apply the gap rules.
    #[serde(default)]
    pub gaps: bool,
    /// Send the goal's scout.
    #[serde(default)]
    pub scout: bool,
    /// The goal its work belongs to; the only open goal if not given.
    #[serde(default)]
    pub goal: Option<String>,
}

/// A small workflow that belongs to no work item (ADR-SMT-036).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    /// What it is for, for its agents.
    #[serde(default)]
    pub description: Option<String>,
    /// The goal its work belongs to; the only open goal if not given.
    #[serde(default)]
    pub goal: Option<String>,
    /// How long each of its commands may take.
    #[serde(default = "default_timeout")]
    pub timeout: String,
    pub workflow: crate::workflow::Workflow,
}

fn default_timeout() -> String {
    "1h".into()
}

/// The scout of a planned kind (ADR-SMT-035): an agent that looks for work nobody asked for.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scout {
    /// Scout again after this many of the goal's items were done.
    pub every: u32,
    /// The most items one scouting may propose.
    #[serde(default = "default_scout_items")]
    pub max_items: u32,
    pub template: String,
    /// The planner's profile if not given.
    #[serde(default)]
    pub profile: Option<String>,
}

fn default_scout_items() -> u32 {
    3
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profiles {
    #[serde(default)]
    pub containment: BTreeMap<String, Containment>,
    #[serde(default)]
    pub ecosystem: BTreeMap<String, Ecosystem>,
    #[serde(default)]
    pub profile: BTreeMap<String, Profile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Network {
    Named(String),
    Hosts(Vec<String>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Containment {
    pub network: Network,
    pub sandbox: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ecosystem {
    pub adapter: String,
    #[serde(default)]
    pub signin: String,
    /// The agent's program: a path (`~/` is the home folder) or a name looked up on PATH. Without
    /// it the adapter's own default is used (`claude`; `~/.opencode/bin/opencode`, else `opencode`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
}

impl Ecosystem {
    /// The program as a path or a name, with `~/` expanded.
    pub fn program_path(&self) -> Option<PathBuf> {
        let p = self.program.as_deref()?;
        Some(match p.strip_prefix("~/") {
            Some(rest) => std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default().join(rest),
            None => PathBuf::from(p),
        })
    }
}

/// Whether a program can be started: a path that is an executable file, or a name found on PATH.
pub fn program_found(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let runnable = |f: &Path| f.metadata().is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0);
    if p.components().count() > 1 {
        return runnable(p);
    }
    std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|d| runnable(&d.join(p))))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub ecosystem: String,
    pub model: String,
    pub containment: String,
    pub context_budget: u64,
    pub brief_share: f64,
    pub attempt_time: String,
    pub silence: String,
    /// When a session that has changed no file is told to begin writing (ADR-SMT-037): a duration, or
    /// `never`. Three fifths of `attempt_time` if not given.
    #[serde(default)]
    pub write_by: Option<String>,
    /// The tokens of context at which a session writes a handover note and a fresh one goes on
    /// (ADR-SMT-044). Not given: never.
    #[serde(default)]
    pub hand_over_at: Option<u64>,
    /// Hand over only on items with an even number, to compare them with the others.
    #[serde(default)]
    pub hand_over_half: bool,
    pub attempts: u32,
    /// How many runs of this profile may go at once (ADR-SMT-022).
    #[serde(default = "one")]
    pub parallel: u32,
}

impl Profile {
    /// The tokens at which a session on this item hands over, if at all. With `hand_over_half` only items
    /// with an even number do.
    pub fn hand_over_for(&self, item: &str) -> Option<u64> {
        self.hand_over_at.filter(|_| !self.hand_over_half || item.ends_with(['0', '2', '4', '6', '8']))
    }

    /// The model in words: its name, or that the agent takes its own.
    pub fn model_word(&self) -> &str {
        if self.model.trim().is_empty() { "its own model" } else { &self.model }
    }

    /// How many characters a brief may have, at four characters a token.
    pub fn brief_chars(&self) -> usize {
        (self.context_budget as f64 * self.brief_share * 4.0) as usize
    }

    /// What is to be said of a brief that is longer than that (REQ-SMT-034).
    pub fn too_long(&self, name: &str, brief: &str) -> Option<String> {
        let (is, may) = (brief.chars().count(), self.brief_chars());
        (is > may).then(|| format!("warning: its brief has {is} characters, and profile `{name}` allows {may} (`context_budget` × `brief_share`): shorten the item's text or the template, or split the item"))
    }

    /// When a session that has changed no file is told to begin writing, if at all.
    pub fn write_by(&self) -> Option<std::time::Duration> {
        match self.write_by.as_deref() {
            Some("never") => None,
            Some(d) => parse_duration(d),
            None => parse_duration(&self.attempt_time).map(|t| t * 3 / 5),
        }
    }
}

/// The whole configuration of one product, as loaded from its top-level repository.
#[derive(Debug, Clone, Serialize)]
pub struct Config {
    /// The product's top-level repository.
    pub root: PathBuf,
    pub project: Project,
    pub components: Components,
    pub kinds: Kinds,
    pub profiles: Profiles,
    /// What the enabled plugins say of themselves; one that cannot be read is a problem of `check`.
    pub plugins: BTreeMap<String, crate::plugin::Manifest>,
}

/// One thing wrong with a configuration, with where it is and what to do about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Problem {
    pub file: String,
    pub message: String,
}

fn read_toml<T: for<'de> Deserialize<'de> + Default>(dir: &Path, name: &str) -> Result<T> {
    let path = dir.join(name);
    if !path.exists() {
        return Ok(T::default());
    }
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

impl Config {
    /// Load the configuration of the top-level repository at `root`. Fails on a file that
    /// cannot be read or parsed, and on a layout this build does not understand.
    pub fn load(root: &Path) -> Result<Config> {
        let dir = root.join("hobsmith");
        let path = dir.join("project.toml");
        let text = std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let project: Project = toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        if project.layout.version > LAYOUT_VERSION {
            anyhow::bail!(
                "{} has layout version {}, newer than this Hobsmith supports ({}); upgrade Hobsmith",
                path.display(),
                project.layout.version,
                LAYOUT_VERSION
            );
        }
        // A plugin counts in the version the project agreed to and in no other; `check` says what is wrong with the rest.
        let plugins: BTreeMap<String, crate::plugin::Manifest> = if project.plugin.is_empty() {
            BTreeMap::new()
        } else {
            crate::plugin::installed(root).into_iter().filter_map(|(n, m)| Some((n, m.ok()?))).filter(|(n, m)| project.plugin.get(n).is_some_and(|p| crate::plugin::agreed(root, n, m, p).is_ok())).collect()
        };
        let mut cfg = Config {
            root: root.to_path_buf(),
            project,
            components: read_toml(&dir, "components.toml")?,
            kinds: read_toml(&dir, "kinds.toml")?,
            profiles: read_toml(&dir, "profiles.toml")?,
            plugins,
        };
        let every: Vec<(String, i64)> = cfg.kinds.schedule.iter().filter_map(|(n, s)| Some((n.clone(), {
                    let every = |e: &str| Some(parse_duration(&crate::plugin::event(&cfg, e).ok()?.every)?.as_secs().max(1) as i64);
                    match s.event.as_deref()? {
                        crate::message::ALL | crate::message::NEWS => crate::message::channels(&cfg).iter().filter_map(|c| every(&format!("{c}/{}", crate::message::EVENT))).min()?,
                        e => every(e)?,
                    }
                }))).collect();
        for (n, e) in every {
            cfg.kinds.schedule.get_mut(&n).expect("just listed").every = Some(e);
        }
        Ok(cfg)
    }

    /// The settings files as they stand on disk, to see whether someone changed them.
    pub fn text(root: &Path) -> String {
        ["project.toml", "components.toml", "kinds.toml", "profiles.toml"].iter().map(|f| std::fs::read_to_string(root.join("hobsmith").join(f)).unwrap_or_default() + "\0").collect()
    }

    /// The Syscribe model folder.
    pub fn model_dir(&self) -> PathBuf {
        self.root.join(&self.project.product.model)
    }

    /// Where this machine keeps the product's journal and logs: outside the repository
    /// (ADR-SMT-019), under `$XDG_STATE_HOME/hobsmith/<product>` or `~/.local/state/hobsmith/<product>`.
    pub fn state_dir(&self) -> PathBuf {
        state_dir_of(&self.project.product.name)
    }

    pub fn journal_path(&self) -> PathBuf {
        self.state_dir().join("journal.sqlite")
    }

    /// What is allowed but probably unwise: a review by the same model as the author's.
    pub fn warnings(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        for e in crate::gaps::elements(&self.model_dir()).iter().filter(|e| e.front["status"] != "done") {
            let Some(mark) = e.front["metadata"].as_array().into_iter().flatten().find(|m| m["type"] == "Hobsmith::WorkItem") else { continue };
            let writes: Vec<String> = mark["writes"].as_array().into_iter().flatten().filter_map(|w| w.as_str().map(str::to_string)).collect();
            let Some((name, kind)) = mark["kind"].as_str().and_then(|k| self.kinds.kind.get_key_value(k)) else { continue };
            let never = crate::drive::never_written(kind, &writes);
            if !never.is_empty() {
                out.push(Problem { file: e.id.clone(), message: format!("asks to write {}, which its kind `{name}` may not: an attempt that does is refused; change `writes`, or `writable` in kinds.toml", never.join(", ")) });
            }
        }
        // What was read and never did anything (REQ-SMT-025). Files of before stay valid.
        let c = &self.components;
        let idle: Vec<String> = c.check.iter().filter(|(_, x)| x.sort != CheckSort::Command).map(|(n, x)| format!("check `{n}` with `sort = \"{}\"`", if x.sort == CheckSort::Agent { "agent" } else { "person" })).collect();
        if !idle.is_empty() {
            out.push(Problem { file: "hobsmith/components.toml".into(), message: format!("{} does nothing: agents and people judge as steps of the workflow; it can go", idle.join(", ")) });
        }
        for (name, _) in c.environment.iter().filter(|(_, e)| e.setup.as_deref().is_some_and(|s| !s.trim().is_empty())) {
            out.push(Problem { file: "hobsmith/components.toml".into(), message: format!("`setup` of environment `{name}` does nothing: put what has to come first into `run` of the check, as in `npm ci && npm test`") });
        }
        if c.check.values().any(|x| x.agent_may_run) {
            out.push(Problem { file: "hobsmith/components.toml".into(), message: "`agent_may_run` does nothing: the brief names every check, and an agent with a shell may run it; the lines can go".into() });
        }
        if c.component.values().any(|x| x.implements.is_some()) {
            out.push(Problem { file: "hobsmith/components.toml".into(), message: "`implements` does nothing; the lines can go".into() });
        }
        if !c.rigour.is_empty() || c.component.values().any(|x| x.rigour.is_some()) {
            out.push(Problem { file: "hobsmith/components.toml".into(), message: "`rigour` does nothing: a step of the workflow names its checks; the lines can go".into() });
        }
        // The steps that judge with the author's model: one line for each model, however many they are.
        let mut same: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for item in crate::priority::misplaced(&crate::gaps::elements(&self.model_dir())) {
            out.push(Problem { file: item.clone(), message: format!("keeps its priority in the `Hobsmith::WorkItem` metadata, where it counts for nothing now; set it with `hobsmith priority {item} <level>`") });
        }
        for (name, k) in &self.kinds.kind {
            if let Some(w) = &k.workflow {
                for m in crate::workflow::content_warnings(name, w) {
                    out.push(Problem { file: "hobsmith/kinds.toml".into(), message: m });
                }
            }
            if let Some(w) = &k.workflow
                && let Some(ap) = k.author_profile().and_then(|a| self.profiles.profile.get(a))
            {
                for (node, n) in &w.node {
                    if n.changes == Some(false)
                        && let Some(rp) = n.profile.as_deref().and_then(|p| self.profiles.profile.get(p))
                        && rp.model == ap.model
                        && !rp.model.trim().is_empty()
                    {
                        same.entry(&rp.model).or_default().push(format!("{name}.{node}"));
                    }
                }
            }
            if let (Some(r), Some(a)) = (k.review_step(), k.author_profile())
                && let (Some(rp), Some(ap)) = (self.profiles.profile.get(&r.profile), self.profiles.profile.get(a))
                && rp.model == ap.model
                && !rp.model.trim().is_empty()
            {
                out.push(Problem { file: "hobsmith/kinds.toml".into(), message: format!("kind `{name}`: the reviewer and the author use the same model `{}`; another model judges more independently (ADR-SMT-025)", rp.model) });
            }
        }
        let open: Vec<String> = self.profiles.profile.iter().filter(|(_, p)| self.profiles.containment.get(&p.containment).is_some_and(|c| c.sandbox == "none")).map(|(n, _)| format!("`{n}`")).collect();
        if !open.is_empty() {
            out.push(Problem { file: "hobsmith/profiles.toml".into(), message: format!("nothing confines the agents of {} (sandbox = \"none\"): they can do whatever you can do on this machine", open.join(", ")) });
        }
        for m in self.stale_skills() {
            out.push(Problem { file: "hobsmith/skills".into(), message: m });
        }
        for (model, steps) in same {
            out.push(Problem { file: "hobsmith/kinds.toml".into(), message: format!("the author's own model `{model}` also judges the results, in {}; it works, and another model judges more independently (ADR-SMT-025)", steps.join(", ")) });
        }
        out
    }

    /// The kinds, and the roles that agents act in: those of the workflows' agent nodes, the
    /// older steps, and the roles that may be asked.
    fn kind_and_role_names(&self) -> (Vec<String>, Vec<String>) {
        let kinds = self.kinds.kind.keys().cloned().collect();
        let mut roles: Vec<String> = self.kinds.role.keys().cloned().collect();
        for k in self.kinds.kind.values() {
            roles.extend(crate::workflow::graph_of(self, k).into_iter().flat_map(|g| g.node.into_values().filter_map(|n| n.role)));
            roles.extend(k.step.iter().map(|s| s.role.clone()));
        }
        roles.sort();
        roles.dedup();
        (kinds, roles)
    }

    /// Skills that do not parse or name what does not exist, and templates that cannot show the
    /// skills their kind or role gets (ADR-SMT-024 §4).
    fn skill_problems(&self, add: &mut impl FnMut(&str, String)) {
        let (kinds, roles) = self.kind_and_role_names();
        for m in crate::skills::problems(&self.root, &kinds, &roles) {
            add("skills", m);
        }
        let Ok(all) = crate::skills::load(&self.root) else { return };
        for s in &all {
            if let Some(c) = &s.check
                && !self.components.check.get(c).is_some_and(|c| c.sort == CheckSort::Command)
            {
                add("skills", format!("{}: `check` names `{c}`, which is no command check of components.toml", s.path()));
            }
        }
        let has_slot = |template: &str| self.text_of(template).map(|t| t.contains("{{skills}}")).unwrap_or(true);
        for s in &all {
            for k in &s.kinds {
                let Some(kind) = self.kinds.kind.get(k) else { continue };
                let Some(g) = crate::workflow::graph_of(self, kind) else { continue };
                for (node, n) in &g.node {
                    if n.sort() == Ok(crate::workflow::Sort::Agent)
                        && n.changes != Some(false)
                        && let Some(t) = &n.template
                        && !has_slot(t)
                    {
                        add("kinds.toml", format!("kind `{k}`: the template `hobsmith/{t}` of node `{node}` has no `{{{{skills}}}}`, so skill `{}` for this kind is never shown", s.name));
                    }
                }
            }
            for r in &s.roles {
                if let Some(role) = self.kinds.role.get(r)
                    && !has_slot(&role.template)
                {
                    add("kinds.toml", format!("role `{r}`: the template `hobsmith/{}` has no `{{{{skills}}}}`, so skill `{}` for this role is never shown", role.template, s.name));
                }
            }
        }
    }

    /// Skills whose `sources` changed after the skill did, as git says (ADR-SMT-024 §4).
    fn stale_skills(&self) -> Vec<String> {
        let Ok(all) = crate::skills::load(&self.root) else { return vec![] };
        let git = |args: &[&str]| crate::workspace::git(&self.root, args).ok();
        let mut out = Vec::new();
        for s in &all {
            let Some(skill_time) = git(&["log", "-1", "--format=%ct", "--", &s.path()]).and_then(|t| t.trim().parse::<i64>().ok()) else { continue };
            for id in &s.sources {
                let Some(file) = model_file_of(&self.model_dir(), id) else { continue };
                let Some(rel) = file.strip_prefix(&self.root).ok().map(|p| p.display().to_string()) else { continue };
                if let Some(t) = git(&["log", "-1", "--format=%ct", "--", &rel]).and_then(|t| t.trim().parse::<i64>().ok())
                    && t > skill_time
                {
                    out.push(format!("{}: its source {id} changed after the skill did; check that the skill still says what the model says", s.path()));
                }
            }
        }
        out
    }

    /// Check every cross-reference in the configuration. An empty list means it is usable.
    pub fn problems(&self) -> Vec<Problem> {
        let mut out = self.problems_of_files();
        let mut add = |file: String, message: String| out.push(Problem { file, message });
        for (k, v) in &self.project.facts {
            if v.contains("{{") || !k.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                add("hobsmith/project.toml".into(), format!("`[facts] {k}`: a name has letters, digits, `-` and `_`, and what it says holds no `{{{{`"));
            }
        }
        for (name, e) in &self.components.environment {
            if !e.confined && !(e.read.is_empty() && e.write.is_empty() && e.ports.is_empty()) {
                add("hobsmith/components.toml".into(), format!("environment `{name}`: `read`, `write` and `ports` say what a confined check may touch, and it is not `confined`"));
            }
            for p in e.read.iter().chain(&e.write).filter(|p| !p.starts_with('/') && !p.starts_with("~/")) {
                add("hobsmith/components.toml".into(), format!("environment `{name}`: `{p}` is no whole path; begin it with `/` or `~/`"));
            }
        }
        for m in self.outside_their_level() {
            add("hobsmith/kinds.toml".into(), m);
        }
        if self.project.review.other_model {
            for m in self.same_models() {
                add("hobsmith/kinds.toml".into(), m);
            }
        }
        // Whatever is put together from parts and facts has to go together, whether a step uses it now or not.
        for (dir, whole) in [("hobsmith/templates", false), ("hobsmith/fragments", false), ("hobsmith/parts", true), (crate::skills::DIR, false)] {
            let mut files: Vec<PathBuf> = std::fs::read_dir(self.root.join(dir)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "md")).collect();
            files.sort();
            for f in files {
                let name = format!("{dir}/{}", f.file_name().unwrap_or_default().to_string_lossy());
                let text = std::fs::read_to_string(&f).unwrap_or_default();
                if whole && text.contains("{{>") {
                    add(name, "a part holds no other part".into());
                } else if let Err(e) = self.assemble(&text) {
                    add(name, format!("{e:#}"));
                }
            }
        }
        out
    }

    /// The agents that a kind, or a component whose files it may change, does not allow by its `containment` (REQ-SMT-019). The roles that
    /// an author may ask count too: a question tells of the work.
    fn outside_their_level(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, k) in &self.kinds.kind {
            let mut limits: Vec<(String, &Vec<String>)> = k.containment.iter().map(|c| (format!("kind `{name}`"), c)).collect();
            for (part, c) in &self.components.component {
                if let Some(l) = &c.containment
                    && c.paths.iter().any(|p| k.writable.iter().any(|w| crate::skills::overlap(p, w)))
                {
                    limits.push((format!("component `{part}`, which kind `{name}` may change,"), l));
                }
            }
            if limits.is_empty() {
                continue;
            }
            let graph = crate::workflow::graph_of(self, k).or_else(|| crate::workflow::plan_graph(self, k));
            let mut agents: Vec<(String, String)> = self.kinds.role.iter().map(|(r, x)| (format!("role `{r}`"), x.profile.clone())).collect();
            for (node, n) in graph.iter().flat_map(|g| &g.node) {
                agents.extend(n.profile.iter().chain(n.variants.iter().filter_map(|v| v.profile.as_ref())).map(|p| (format!("`{node}`"), p.clone())));
            }
            for (what, allowed) in &limits {
                for (who, profile) in &agents {
                    let Some(level) = self.profiles.profile.get(profile).map(|p| &p.containment) else { continue };
                    let said = format!("{what} allows only the containment {}, and {who} runs profile `{profile}` under `{level}`", allowed.iter().map(|a| format!("`{a}`")).collect::<Vec<_>>().join(", "));
                    if !allowed.contains(level) && !out.contains(&said) {
                        out.push(said);
                    }
                }
            }
        }
        out
    }

    /// The steps that break `[review] other_model`: every profile that an author or a judge of a kind may get counts, those of
    /// variants too. Models are compared by the names in profiles.toml.
    fn same_models(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (name, k) in &self.kinds.kind {
            let Some(g) = crate::workflow::graph_of(self, k) else { continue };
            let models = |judges: bool| -> Vec<(String, String)> {
                let mut found = Vec::new();
                for (node, n) in g.node.iter().filter(|(_, n)| n.role.is_some() && (n.changes == Some(false)) == judges) {
                    for p in n.profile.iter().chain(n.variants.iter().filter_map(|v| v.profile.as_ref())).filter_map(|p| self.profiles.profile.get(p)) {
                        found.push((node.clone(), p.model.trim().to_string()));
                    }
                }
                found
            };
            let authors = models(false);
            for (node, m) in models(true) {
                let why = if m.is_empty() {
                    "names no model, so nobody can tell".to_string()
                } else if let Some((a, _)) = authors.iter().find(|(_, theirs)| *theirs == m) {
                    format!("judges with `{m}`, as its author `{a}` does")
                } else {
                    continue;
                };
                let said = format!("kind `{name}`: `{node}` {why}; project.toml asks for another model (`[review] other_model`)");
                if !out.contains(&said) {
                    out.push(said);
                }
            }
        }
        out
    }

    /// A text of the `hobsmith/` folder with its parts and the project's facts in it.
    pub fn assemble(&self, text: &str) -> Result<String> {
        let part = |n: &str| std::fs::read_to_string(self.root.join("hobsmith").join(crate::brief::PARTS).join(format!("{n}.md"))).with_context(|| format!("there is no part `hobsmith/{}/{n}.md`", crate::brief::PARTS));
        crate::brief::assemble(text, &part, &self.project.facts)
    }

    /// A template or a fragment, by its name in the `hobsmith/` folder, put together.
    pub fn text_of(&self, file: &str) -> Result<String> {
        let text = std::fs::read_to_string(self.root.join("hobsmith").join(file)).with_context(|| format!("reading hobsmith/{file}"))?;
        self.assemble(&text).with_context(|| format!("hobsmith/{file}"))
    }

    /// Every skill, put together.
    pub fn skills(&self) -> Result<Vec<crate::skills::Skill>> {
        let mut all = crate::skills::load(&self.root)?;
        for s in &mut all {
            s.body = self.assemble(&s.body).with_context(|| s.path())?;
            s.text = self.assemble(&s.text).with_context(|| s.path())?;
        }
        Ok(all)
    }

    fn problems_of_files(&self) -> Vec<Problem> {
        let mut out = Vec::new();
        let mut add = |file: &str, message: String| out.push(Problem { file: format!("hobsmith/{file}"), message });

        for d in &self.project.owner.reserved {
            if !OwnerSettings::DECISIONS.contains(&d.as_str()) {
                add("project.toml", format!("`[owner] reserved`: unknown decision `{d}`; known: {}", OwnerSettings::DECISIONS.join(", ")));
            }
        }
        // The model's own policy has the last word on who may accept an ADR: delegating it here
        // while Syscribe keeps it for a person would only fail at the first merge.
        if !self.project.owner.reserves("adr.accept") {
            let policy = std::fs::read_to_string(self.model_dir().join(".syscribe.toml")).ok().and_then(|t| t.parse::<toml::Table>().ok());
            let kept = policy
                .as_ref()
                .and_then(|t| t.get("agents")?.get("human_only_status")?.get("ADR")?.as_array().cloned())
                .is_some_and(|a| a.iter().any(|v| v.as_str() == Some("accepted")));
            if kept {
                add(
                    "project.toml",
                    format!("`[owner] reserved` leaves `adr.accept` to the workflow, but {}/.syscribe.toml keeps ADR `accepted` for a person (`[agents] human_only_status`); remove it there, or reserve `adr.accept`", self.project.product.model),
                );
            }
        }
        if parse_duration(&self.project.drive.outage_wait).is_none() {
            add("project.toml", format!("`[drive] outage_wait` = \"{}\" is not a duration such as \"30m\" or \"12h\"", self.project.drive.outage_wait));
        }
        if self.project.drive.parallel == 0 {
            add("project.toml", "`[drive] parallel` must be at least 1".into());
        }
        for p in &self.project.drive.shared {
            if let Err(e) = globset::Glob::new(p) {
                add("project.toml", format!("`[drive] shared` pattern `{p}`: {e}"));
            }
        }
        for (name, k) in &self.kinds.kind {
            if k.planner.is_none() {
                let old: Vec<&str> = [(!k.step.is_empty()).then_some("step"), (!k.gate.is_empty()).then_some("gate"), k.review.is_some().then_some("review")].into_iter().flatten().collect();
                match &k.workflow {
                    Some(g) => {
                        for (node, n) in &g.node {
                            if n.action.as_deref().is_some_and(|a| crate::workflow::PLAN_ACTIONS.contains(&a) && a != "hobsmith:pause") {
                                add("kinds.toml", format!("kind `{name}`: node `{node}` uses a planning action, which only a planned kind (with a `planner`) may"));
                            }
                        }
                        if !old.is_empty() {
                            add("kinds.toml", format!("kind `{name}` has a workflow and also `{}`; the workflow replaces them (ADR-SMT-028): remove them", old.join("`, `")));
                        }
                        for m in crate::workflow::problems(self, name, g) {
                            add("kinds.toml", m);
                        }
                        let start_profile = g.lead().and_then(|n| n.profile.clone());
                        for (node, n) in &g.node {
                            if n.changes == Some(false) && n.profile.is_some() && n.profile == start_profile {
                                add("kinds.toml", format!("kind `{name}`: workflow node `{node}` judges with the author's own profile; it must be another (ADR-SMT-010)"));
                            }
                        }
                    }
                    None if !old.is_empty() => add(
                        "kinds.toml",
                        format!("kind `{name}` uses `{}`, which a workflow graph replaces (ADR-SMT-028): run `hobsmith graph {name}` and put what it prints under `[kind.{name}.workflow]`, then remove `{}`", old.join("`, `"), old.join("`, `")),
                    ),
                    None => {}
                }
            }
            if k.id_block.is_some_and(|b| b == 0 || b > 1000) {
                add("kinds.toml", format!("kind `{name}`: `id_block` must be between 1 and 1000"));
            }
            if let Some(t) = &k.budget_time
                && parse_duration(t).is_none()
            {
                add("kinds.toml", format!("kind `{name}`: `budget_time` `{t}` is not a duration such as 90m or 2h"));
            }
            if let Some(t) = k.plant_time.as_ref().filter(|t| parse_duration(t).is_none()) {
                add("kinds.toml", format!("kind `{name}`: `plant_time` `{t}` is not a duration such as 15m"));
            }
            for q in k.complete.iter().filter(|q| !crate::complete::QUERIES.contains(&q.as_str())) {
                add("kinds.toml", format!("kind `{name}`: `complete` names `{q}`; it takes {}", crate::complete::QUERIES.join(", ")));
            }
            if k.budget_attempts == Some(0) {
                add("kinds.toml", format!("kind `{name}`: `budget_attempts` must be at least 1"));
            }
            if k.planner.is_some()
                && let Some(g) = &k.workflow
            {
                for m in crate::workflow::plan_problems(self, name, g) {
                    add("kinds.toml", m);
                }
                let start_profile = g.node.get(&g.start).and_then(|n| n.profile.clone());
                for (node, n) in &g.node {
                    if n.changes == Some(false) && n.profile.is_some() && n.profile == start_profile {
                        add("kinds.toml", format!("kind `{name}`: planning node `{node}` judges with the planner's own profile; it must be another (ADR-SMT-010)"));
                    }
                }
            }
            match &k.review {
                _ if k.planner.is_none() => {}
                // A written planning graph holds its review as a node.
                _ if k.workflow.is_some() => {}
                None => add("kinds.toml", format!("kind `{name}` has no review (ADR-SMT-025): add `[kind.{name}.review]`, or write `review = \"none\"` to leave it out")),
                Some(ReviewSetting::None(v)) if v != "none" => add("kinds.toml", format!("kind `{name}`: `review` is a table or \"none\", not `{v}`")),
                Some(ReviewSetting::None(_)) => {}
                Some(ReviewSetting::Step(r)) => {
                    if !self.profiles.profile.contains_key(&r.profile) {
                        add("kinds.toml", format!("kind `{name}`: the review names profile `{}`, which is not defined", r.profile));
                    }
                    if k.author_profile() == Some(r.profile.as_str()) {
                        add("kinds.toml", format!("kind `{name}`: the review uses the author's own profile `{}`; it must be another (ADR-SMT-010)", r.profile));
                    }
                    if !self.root.join("hobsmith").join(&r.template).is_file() {
                        add("kinds.toml", format!("kind `{name}`: review template `hobsmith/{}` does not exist", r.template));
                    }
                    if r.rounds == Some(0) {
                        add("kinds.toml", format!("kind `{name}`: review `rounds` must be at least 1"));
                    }
                    for c in &r.checks {
                        match self.components.check.get(c) {
                            None => add("kinds.toml", format!("kind `{name}`: review check `{c}` is not defined in components.toml")),
                            Some(ch) if ch.sort != CheckSort::Command => add("kinds.toml", format!("kind `{name}`: review check `{c}` is not a command")),
                            _ => {}
                        }
                    }
                }
            }
        }
        for (name, pr) in &self.profiles.profile {
            if pr.parallel == 0 {
                add("profiles.toml", format!("profile `{name}`: `parallel` must be at least 1"));
            }
        }
        if self.project.layout.version < LAYOUT_VERSION {
            add("project.toml", format!("layout version {} is older than {}, the oldest that this Hobsmith reads; its release notes say how to go over", self.project.layout.version, LAYOUT_VERSION));
        }
        if !self.model_dir().is_dir() {
            add("project.toml", format!("model folder `{}` does not exist", self.project.product.model));
        }

        let c = &self.components;
        for (name, comp) in &c.component {
            for p in &comp.paths {
                if globset::Glob::new(p).is_err() {
                    add("components.toml", format!("component `{name}` has an invalid path pattern `{p}`"));
                }
            }
            self.check_containment_list(&mut add, "components.toml", &format!("component `{name}`"), comp.containment.as_deref());
        }
        for (name, check) in &c.check {
            if let Some(comp) = &check.component
                && !c.component.contains_key(comp) {
                    add("components.toml", format!("check `{name}` names component `{comp}`, which is not defined"));
                }
            if let Some(env) = &check.environment
                && !c.environment.contains_key(env) {
                    add("components.toml", format!("check `{name}` names environment `{env}`, which is not defined"));
                }
            match check.sort {
                CheckSort::Command if check.run.as_deref().unwrap_or("").trim().is_empty() => {
                    add("components.toml", format!("command check `{name}` has no `run` command"));
                }
                _ if check.timeout.as_deref().is_some_and(|t| parse_duration(t).is_none()) => {
                    add("components.toml", format!("check `{name}`: `timeout` is not a duration such as 10m or 2h"));
                }
                _ => {}
            }
        }
        for (name, role) in &self.kinds.role {
            let what = format!("role `{name}`");
            if !self.profiles.profile.contains_key(&role.profile) {
                add("kinds.toml", format!("{what} names profile `{}`, which is not defined", role.profile));
            }
            if !self.root.join("hobsmith").join(&role.template).is_file() {
                add("kinds.toml", format!("{what} names template `{}`, which does not exist under hobsmith/", role.template));
            }
        }
        for (name, kind) in &self.kinds.kind {
            let what = format!("kind `{name}`");
            for p in kind.writable.iter().chain(&kind.protected) {
                if globset::Glob::new(p).is_err() {
                    add("kinds.toml", format!("{what} has an invalid path pattern `{p}`"));
                }
            }
            for g in &kind.gate {
                if !c.check.contains_key(g) {
                    add("kinds.toml", format!("{what} gate names check `{g}`, which is not defined"));
                }
            }
            for e in &kind.entry {
                match e {
                    Entry::Named(q) if !NAMED_QUERIES.contains(&q.as_str()) => {
                        add("kinds.toml", format!("{what} entry condition `{q}` is not a named query; known: {}", NAMED_QUERIES.join(", ")))
                    }
                    Entry::Script { script } if !self.root.join(script).is_file() => {
                        add("kinds.toml", format!("{what} entry script `{script}` does not exist"))
                    }
                    _ => {}
                }
            }
            self.check_containment_list(&mut add, "kinds.toml", &what, kind.containment.as_deref());
            match (&kind.planner, kind.step.is_empty()) {
                (Some(_), false) => add("kinds.toml", format!("{what} has both a planner and steps; a kind is either planned or driven")),
                (None, _) if kind.workflow.is_none() && kind.step.is_empty() => add("kinds.toml", format!("{what} has neither a planner nor a workflow")),
                _ => {}
            }
            if let Some(p) = &kind.planner {
                self.check_profile_use(&mut add, &what, p, kind.containment.as_deref());
                self.check_template(&mut add, "kinds.toml", &what, kind.template.as_deref(), true);
            }
            for (i, step) in kind.step.iter().enumerate() {
                let w = format!("{what} step {} (`{}`)", i + 1, step.role);
                self.check_profile_use(&mut add, &w, &step.profile, kind.containment.as_deref());
                self.check_template(&mut add, "kinds.toml", &w, Some(&step.template), true);
                if step.session != "fresh" && step.session != "continue" {
                    add("kinds.toml", format!("{w} session must be `fresh` or `continue`, not `{}`", step.session));
                }
            }
        }
        self.skill_problems(&mut add);
        for (name, kind) in &self.kinds.kind {
            let Some(s) = &kind.scout else { continue };
            let what = format!("kind `{name}` scout");
            if kind.planner.is_none() {
                add("kinds.toml", format!("{what}: only a planned kind has a scout"));
            }
            if s.every == 0 || s.max_items == 0 {
                add("kinds.toml", format!("{what}: `every` and `max_items` are at least 1"));
            }
            self.check_template(&mut add, "kinds.toml", &what, Some(&s.template), true);
            if let Some(p) = &s.profile
                && !self.profiles.profile.contains_key(p)
            {
                add("kinds.toml", format!("{what} names profile `{p}`, which is not defined"));
            }
        }
        for (name, t) in &self.kinds.task {
            if name.starts_with("schedule-") || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                add("kinds.toml", format!("task `{name}`: a task's name has letters, digits, `-` and `_`, and does not begin with `schedule-`"));
            }
            for m in crate::task::problems(self, name, t) {
                add("kinds.toml", format!("task `{name}`: {m}"));
            }
        }
        for (name, c) in &self.components.check {
            for f in c.reports.values().filter(|f| !crate::results::FORMATS.contains(&f.as_str())) {
                add("components.toml", format!("check `{name}`: `reports` gives a file and its format, one of {}; not `{f}`", crate::results::FORMATS.join(", ")));
            }
        }
        for m in crate::plugin::problems(self) {
            add("project.toml", m);
        }
        for (name, s) in &self.kinds.schedule {
            let mut bad = |m: String| add("kinds.toml", format!("schedule `{name}`: {m}"));
            match &s.cron {
                Some(c) => {
                    if let Err(e) = crate::schedule::Cron::parse(c) {
                        bad(format!("`cron`: {e}"));
                    }
                }
                None if !s.after_merge && s.event.is_none() => bad("give `cron`, `after_merge = true` or `event`".into()),
                None => {}
            }
            if let Some(e) = &s.event {
                if s.cron.is_some() || s.after_merge {
                    bad("`event` stands alone, without `cron` and `after_merge`".into());
                }
                if let Err(e) = crate::message::event_is_there(self, e) {
                    bad(format!("{e:#}"));
                }
                match &s.task {
                    None => bad("an `event` starts a `task`".into()),
                    Some(t) if !s.unconfined => {
                        for (node, profile) in crate::task::agents_of(self, t) {
                            let open = self.profiles.profile.get(&profile).and_then(|p| self.profiles.containment.get(&p.containment)).is_some_and(|c| c.sandbox == "none");
                            if open {
                                bad(format!("its task `{t}` has an agent (`{node}`) whose profile `{profile}` runs without a sandbox, and anyone may have written what it reads. Give it a profile with a sandbox, or say `unconfined = true` if you accept that"));
                            }
                        }
                    }
                    _ => {}
                }
            }
            if parse_duration(&s.timeout).is_none() {
                bad(format!("`timeout` `{}` is not a duration such as 30m", s.timeout));
            }
            if usize::from(s.command.is_some()) + usize::from(s.item.is_some()) + usize::from(s.gaps) + usize::from(s.scout) + usize::from(s.task.is_some()) != 1 {
                bad("give one of `task`, `command`, `item`, `gaps = true` and `scout = true`".into());
            }
            if let Some(t) = s.task.as_ref().filter(|t| !self.kinds.task.contains_key(*t)) {
                bad(format!("task `{t}` is not defined"));
            }
            if s.on_fail.is_some() && s.command.is_none() {
                bad("`on_fail` goes with `command`".into());
            }
            if s.item.as_ref().is_some_and(|w| w.body.is_none()) {
                bad("its `item` needs a `body` that says what to do".into());
            }
            if s.gaps && self.kinds.gap.is_empty() {
                bad("there is no gap rule to apply".into());
            }
            if s.scout && self.kinds.kind.values().all(|k| k.scout.is_none()) {
                bad("no kind has a scout".into());
            }
            for w in s.item.iter().chain(&s.on_fail) {
                match self.kinds.kind.get(&w.kind) {
                    None => bad(format!("it writes kind `{}`, which is not defined", w.kind)),
                    Some(k) if k.planner.is_some() => bad(format!("it writes kind `{}`, which is a goal kind, not work", w.kind)),
                    _ => {}
                }
            }
        }
        for (name, gap) in &self.kinds.gap {
            if let Entry::Named(q) = &gap.query
                && !crate::gaps::QUERIES.contains(&q.as_str())
            {
                add("kinds.toml", format!("gap rule `{name}` query `{q}` is not one of {}; anything else is a script", crate::gaps::QUERIES.join(", ")));
            }
            if gap.every == Some(0) {
                add("kinds.toml", format!("gap rule `{name}`: `every` is at least 1"));
            }
            if self.kinds.kind.get(&gap.write.kind).is_some_and(|k| k.planner.is_some()) {
                add("kinds.toml", format!("gap rule `{name}` writes kind `{}`, which is a goal kind, not work", gap.write.kind));
            }
            if !self.kinds.kind.contains_key(&gap.write.kind) {
                add("kinds.toml", format!("gap rule `{name}` writes kind `{}`, which is not defined", gap.write.kind));
            }
        }

        for (name, e) in &self.profiles.ecosystem {
            if !crate::agent::ADAPTERS.contains(&e.adapter.as_str()) {
                add("profiles.toml", format!("ecosystem `{name}` has adapter `{}`; use one of {}", e.adapter, crate::agent::ADAPTERS.join(", ")));
            }
            if let Some(p) = e.program_path()
                && !program_found(&p)
            {
                add("profiles.toml", format!("ecosystem `{name}`: program `{}` is not an executable file or a program on PATH", p.display()));
            }
        }
        for (name, p) in &self.profiles.profile {
            let what = format!("profile `{name}`");
            if !self.profiles.ecosystem.contains_key(&p.ecosystem) {
                add("profiles.toml", format!("{what} names ecosystem `{}`, which is not defined", p.ecosystem));
            }
            if let Some(c) = self.profiles.containment.get(&p.containment)
                && !["bwrap", "ecosystem", "none"].contains(&c.sandbox.as_str())
            {
                add("profiles.toml", format!("containment `{}` has sandbox `{}`; use bwrap, ecosystem or none", p.containment, c.sandbox));
            }
            if self.profiles.ecosystem.get(&p.ecosystem).is_some_and(|e| e.adapter == "copilot") && self.profiles.containment.get(&p.containment).is_some_and(|c| c.sandbox == "bwrap") {
                add("profiles.toml", format!("{what} runs Copilot, which does not run in Hobsmith's bubblewrap; give its containment sandbox `ecosystem` (no shell) or `none`"));
            }
            if self.profiles.ecosystem.get(&p.ecosystem).is_some_and(|e| ["pi", "antigravity", "muse"].contains(&e.adapter.as_str())) && self.profiles.containment.get(&p.containment).is_some_and(|c| c.sandbox != "none") {
                add("profiles.toml", format!("{what} runs {}, which does not run in Hobsmith's sandbox yet; give its containment sandbox `none`, if you accept that it can do whatever you can do here", self.profiles.ecosystem[&p.ecosystem].adapter));
            }
            if !self.profiles.containment.contains_key(&p.containment) {
                add("profiles.toml", format!("{what} names containment `{}`, which is not defined", p.containment));
            }
            if p.hand_over_at.is_some_and(|n| n < 30_000) {
                add("profiles.toml", format!("{what} hand_over_at is below 30000 tokens: a session needs room for its brief and its work"));
            }
            if let Some(d) = p.write_by.as_ref().filter(|d| *d != "never" && parse_duration(d).is_none()) {
                add("profiles.toml", format!("{what} write_by `{d}` is not a duration such as 20m, or `never`"));
            }
            if parse_duration(&p.attempt_time).is_none() {
                add("profiles.toml", format!("{what} attempt_time `{}` is not a duration such as 30s, 20m or 1h", p.attempt_time));
            }
            if parse_duration(&p.silence).is_none() {
                add("profiles.toml", format!("{what} silence `{}` is not a duration such as 30s, 20m or 1h", p.silence));
            }
            if !(p.brief_share > 0.0 && p.brief_share <= 1.0) {
                add("profiles.toml", format!("{what} brief_share must be above 0 and at most 1"));
            }
            // Confined to one address, the agent cannot reach whatever else its user has set.
            if p.model.trim().is_empty() && self.profiles.containment.get(&p.containment).is_some_and(|c| c.sandbox == "bwrap") {
                add("profiles.toml", format!("{what} has no model, and runs in Hobsmith's sandbox, where the agent's own settings do not count; name the model"));
            }
            if p.attempts == 0 {
                add("profiles.toml", format!("{what} attempts must be at least 1"));
            }
        }
        out
    }

    fn check_profile_use(&self, add: &mut impl FnMut(&str, String), what: &str, profile: &str, allowed: Option<&[String]>) {
        match self.profiles.profile.get(profile) {
            None => add("kinds.toml", format!("{what} names profile `{profile}`, which is not defined")),
            Some(p) => {
                if let Some(allowed) = allowed
                    && !allowed.iter().any(|a| a == &p.containment) {
                        add("kinds.toml", format!("{what} uses profile `{profile}` at containment `{}`, which this kind does not accept", p.containment));
                    }
            }
        }
    }

    fn check_template(&self, add: &mut impl FnMut(&str, String), file: &str, what: &str, template: Option<&str>, required: bool) {
        match template {
            None if required => add(file, format!("{what} has no template")),
            Some(t) if !self.root.join("hobsmith").join(t).is_file() => add(file, format!("{what} template `hobsmith/{t}` does not exist")),
            _ => {}
        }
    }

    fn check_containment_list(&self, add: &mut impl FnMut(&str, String), file: &str, what: &str, list: Option<&[String]>) {
        for c in list.unwrap_or_default() {
            if !self.profiles.containment.contains_key(c) {
                add(file, format!("{what} accepts containment `{c}`, which is not defined"));
            }
        }
    }
}

impl Kind {
    /// The kind's budget for one item: attempts, and the time of all attempts together.
    pub fn budget(&self) -> (u32, std::time::Duration) {
        (
            self.budget_attempts.unwrap_or(6),
            self.budget_time.as_deref().and_then(parse_duration).unwrap_or(std::time::Duration::from_secs(2 * 3600)),
        )
    }
}

/// Parse a duration written as a number and a unit: `s`, `m` or `h`.
pub fn parse_duration(text: &str) -> Option<std::time::Duration> {
    let text = text.trim();
    let (num, unit) = text.split_at(text.find(|c: char| !c.is_ascii_digit())?);
    let n: u64 = num.parse().ok()?;
    let secs = match unit {
        "s" => n,
        "m" => n * 60,
        "h" => n * 3600,
        _ => return None,
    };
    (secs > 0).then(|| std::time::Duration::from_secs(secs))
}

/// The state directory of the product with this name, under XDG_STATE_HOME.
pub fn state_dir_of(product: &str) -> PathBuf {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from(".hobsmith-state"));
    let name: String = product.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    base.join("hobsmith").join(name)
}

/// The file of the model element `id`, found by the `id` in its front matter.
fn model_file_of(dir: &std::path::Path, id: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = model_file_of(&p, id) {
                return Some(f);
            }
        } else if p.extension().is_some_and(|x| x == "md")
            && let Ok(t) = std::fs::read_to_string(&p)
            && crate::ids::front_matter_id(&t).as_deref() == Some(id)
        {
            return Some(p);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(parse_duration("30s").unwrap().as_secs(), 30);
        assert_eq!(parse_duration("20m").unwrap().as_secs(), 1200);
        assert_eq!(parse_duration("1h").unwrap().as_secs(), 3600);
        assert!(parse_duration("20").is_none());
        assert!(parse_duration("m").is_none());
        assert!(parse_duration("0s").is_none());
        assert!(parse_duration("5d").is_none());
    }
}

