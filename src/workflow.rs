//! The workflow graph of a kind (ADR-SMT-028): nodes that are agents, commands, groups of
//! commands, built-in actions or the person, joined by the verdicts they give. Hobsmith walks the
//! graph and judges nothing itself. Every driven kind writes its graph in `[kind.X.workflow]`;
//! `default_graph` turns the older settings (`step`, `gate`, `review`) into the graph that does
//! what Hobsmith did before, for `hobsmith graph` to print.

use crate::config::{CheckSort, Config, Kind};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The name of the node that asks the owner. Every graph has it; it is not written.
pub const PERSON: &str = "person";

/// Built-in actions (ADR-SMT-028 §2). Each does one mechanical thing and decides nothing.
pub const ACTIONS: &[&str] = &[
    "hobsmith:hold",    // publish the commit of record on hobsmith/<id> for a person to merge
    "hobsmith:merge",   // publish and merge into the product's branch
    "hobsmith:drop",    // end the item: blocked, with the reason in its text
    "hobsmith:replan",  // add the items of a `split` verdict and end this item
    "hobsmith:restart", // discard the workspace's changes, then follow `on.done`
    "hobsmith:pause",   // end this run; the item stays to do and the next run starts again
    "hobsmith:rewrite", // the last verdict's `text` becomes the item's text, then `on.done`
    "hobsmith:prove",   // prove a script for a mistake that came back: `pass`, or `fail` with what is wrong
    "hobsmith:plant-faults", // test the tests: `pass`, or once `weak` when they miss faults planted in the result
    "hobsmith:check-sources", // compare the elements a result changes with what they cite: `covered`, or once `gaps`
    "hobsmith:approve-plan", // planning: write the proposed plan, approved unless the owner reserves that
    "hobsmith:propose-plan", // planning: write the proposed plan and leave its approval to the owner
];

/// The actions of a planning graph (a planned kind, ADR-SMT-028 §6); a driven kind uses the others.
pub const PLAN_ACTIONS: &[&str] = &["hobsmith:approve-plan", "hobsmith:propose-plan", "hobsmith:pause"];

/// Verdicts every node may receive from Hobsmith rather than give itself.
/// `unfinished` (an author ran out of time) and `incomplete` (its result file is missing or leaves out an
/// acceptance criterion) go back to its node, and `conflict` (a result that
/// passed conflicts with what was merged meanwhile) to the lead author, unless an edge says otherwise.
pub const RESERVED_VERDICTS: &[&str] = &["defer", "failed", "unfinished", "incomplete", "conflict"];

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Workflow {
    pub start: String,
    #[serde(default)]
    pub node: BTreeMap<String, Node>,
}

/// One node. Which fields are set says what it is: `role` an agent, `command` a command, `all` or
/// `any` a group, `action` a built-in action.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// Whether an agent node may change files; a reviewer or a triage agent may not. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changes: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// In a task: a command line, where `command` names a check of components.toml.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<String>,
    /// In a task: another task to run; its last verdict is this node's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<String>,
    /// In a task: the work item that `hobsmith:write-item` writes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write: Option<crate::config::GapWrite>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub all: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub any: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
    /// In a task: the input of a plugin's action (`plugin:<plugin>/<action>`), each field as text with
    /// `{{event.<field>}}` and `{{answer.<field>}}` (ADR-SMT-048).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub with: BTreeMap<String, String>,
    /// The verdicts an agent that may not change files gives, when not a review's (`pass`,
    /// `revise`, `owner`). `owner` and `defer` are always allowed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub verdicts: Vec<String>,
    /// Commands whose output goes into an agent's brief as evidence; they decide nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidence: Vec<String>,
    /// Named outputs this node writes to `.hobsmith/out/<name>.md` (ADR-SMT-029).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<String>,
    /// A command node's standard output kept as this named output (ADR-SMT-029).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// Content chosen by the walk's facts (ADR-SMT-029): the first matching variant applies.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on: BTreeMap<String, Edge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<Limit>,
}

/// A selector (ADR-SMT-029): facts that must all match. A value may be a list (any of them), a
/// glob for text, or a comparison such as `">=3"` for numbers; `path` matches when it holds the node.
pub type Selector = BTreeMap<String, toml::Value>;

/// The facts a selector may name.
pub const FACTS: &[&str] = &["item", "kind", "node", "visit", "came_from", "verdict", "path", "attempts", "profile", "model", "paths", "labels"];

/// Content of an agent node chosen by the walk's facts (ADR-SMT-029).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Variant {
    #[serde(default)]
    pub when: Selector,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub add: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub skills: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// Whether this variant's `add` combines with those of other matching variants.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub combine: bool,
    /// `rotate`: variants with the same `when` take turns, by item.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<String>,
}

/// What a visit to an agent node uses, after its variants.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Chosen {
    pub template: Option<String>,
    pub profile: Option<String>,
    pub add: Vec<String>,
    pub skills: Vec<String>,
    /// Which variants applied, for the record: `default` or `variant 2`, `variant 2+4`.
    pub label: String,
}

fn number_matches(want: &str, have: f64) -> Option<bool> {
    let (op, rest) = [">=", "<=", "!=", ">", "<", "="].iter().find_map(|op| want.strip_prefix(op).map(|r| (*op, r)))?;
    let n: f64 = rest.trim().parse().ok()?;
    Some(match op {
        ">=" => have >= n,
        "<=" => have <= n,
        ">" => have > n,
        "<" => have < n,
        "!=" => have != n,
        _ => have == n,
    })
}

fn value_matches(want: &toml::Value, have: &serde_json::Value) -> bool {
    match want {
        toml::Value::Array(any) => any.iter().any(|w| value_matches(w, have)),
        toml::Value::Integer(i) => have.as_f64() == Some(*i as f64),
        toml::Value::Boolean(b) => have.as_bool() == Some(*b),
        toml::Value::String(w) => match have {
            serde_json::Value::Array(items) => items.iter().any(|h| value_matches(want, h)),
            serde_json::Value::Number(n) => match number_matches(w, n.as_f64().unwrap_or(0.0)) {
                Some(b) => b,
                None => w.parse::<f64>().ok() == n.as_f64(),
            },
            serde_json::Value::String(h) => globset::Glob::new(w).map(|g| g.compile_matcher().is_match(h)).unwrap_or(false) || w == h,
            serde_json::Value::Null => w.is_empty(),
            _ => false,
        },
        _ => false,
    }
}

/// Whether every fact of the selector matches. `path` matches when it holds the node named.
pub fn matches(sel: &Selector, facts: &serde_json::Value) -> bool {
    sel.iter().all(|(k, want)| {
        let have = facts.get(k).unwrap_or(&serde_json::Value::Null);
        if k == "path" {
            let nodes: Vec<serde_json::Value> = have.as_array().into_iter().flatten().filter_map(|p| p.as_str()).map(|p| serde_json::Value::String(p.split(':').next().unwrap_or(p).to_string())).collect();
            return value_matches(want, &serde_json::Value::Array(nodes));
        }
        value_matches(want, have)
    })
}

/// Parse the selector of a template section, `fact=value fact>=3`, into a selector.
pub fn parse_section(text: &str) -> Result<Selector, String> {
    let mut sel = Selector::new();
    for tok in text.split_whitespace() {
        let at = tok.find(['=', '>', '<', '!']).ok_or_else(|| format!("`{tok}` is not `fact=value` or a comparison"))?;
        let (fact, rest) = tok.split_at(at);
        let value = match rest.strip_prefix('=') {
            Some(v) if !v.starts_with('=') => v.to_string(),
            _ => rest.to_string(),
        };
        let value = if value.contains(',') { toml::Value::Array(value.split(',').map(|v| toml::Value::String(v.into())).collect()) } else { toml::Value::String(value) };
        sel.insert(fact.to_string(), value);
    }
    Ok(sel)
}

/// A selector in words, as in `visit >=3 and verdict revise`.
pub fn words(s: &Selector) -> String {
    let word = |v: &toml::Value| v.as_str().map_or_else(|| v.to_string(), str::to_string);
    s.iter()
        .map(|(k, v)| match v {
            toml::Value::Array(l) => format!("`{k}` is {}", l.iter().map(word).collect::<Vec<_>>().join(" or ")),
            v => format!("`{k}` is {}", word(v)),
        })
        .collect::<Vec<_>>()
        .join(" and ")
}

fn spread(item: &str, node: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in item.bytes().chain(b"/".iter().copied()).chain(node.bytes()) {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

impl Node {
    /// The content of a visit: the first matching variant, combined with later ones that set
    /// `combine`; among variants with the same `when` and `pick = "rotate"`, one by the item.
    pub fn choose(&self, facts: &serde_json::Value, item: &str, node: &str) -> Chosen {
        let mut c = Chosen { template: self.template.clone(), profile: self.profile.clone(), label: "default".into(), ..Chosen::default() };
        let mut used: Vec<usize> = Vec::new();
        let mut i = 0;
        while i < self.variants.len() {
            let v = &self.variants[i];
            // A rotation group: consecutive variants with the same `when` and pick = rotate.
            let mut group = vec![i];
            if v.pick.as_deref() == Some("rotate") {
                while let Some(next) = self.variants.get(group.len() + i)
                    && next.pick.as_deref() == Some("rotate")
                    && next.when == v.when
                {
                    group.push(group.len() + i);
                }
            }
            let end = i + group.len();
            if matches(&v.when, facts) {
                let k = group[(spread(item, node) % group.len() as u64) as usize];
                let chosen = &self.variants[k];
                if used.is_empty() {
                    if chosen.template.is_some() {
                        c.template = chosen.template.clone();
                    }
                    if chosen.profile.is_some() {
                        c.profile = chosen.profile.clone();
                    }
                    c.add.extend(chosen.add.iter().cloned());
                    c.skills.extend(chosen.skills.iter().cloned());
                    used.push(k);
                } else if chosen.combine {
                    c.add.extend(chosen.add.iter().cloned());
                    c.skills.extend(chosen.skills.iter().cloned());
                    used.push(k);
                }
                if !self.variants[end..].iter().any(|v| v.combine) {
                    break;
                }
            }
            i = end;
        }
        if !used.is_empty() {
            c.label = format!("variant {}", used.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join("+"));
        }
        c
    }
}

/// An edge: the node to go to, and fragments to add to its brief (ADR-SMT-029).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Edge {
    To(String),
    Full {
        to: String,
        #[serde(default)]
        add: Vec<String>,
    },
}

impl Edge {
    pub fn to(&self) -> &str {
        match self {
            Edge::To(t) => t,
            Edge::Full { to, .. } => to,
        }
    }

    pub fn add(&self) -> &[String] {
        match self {
            Edge::To(_) => &[],
            Edge::Full { add, .. } => add,
        }
    }
}

/// On the node's `visits + 1`st visit the walk goes to `on` instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    pub visits: u32,
    pub on: String,
}

/// What a node is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Agent,
    Command,
    All,
    Any,
    Action,
    Person,
}

impl Node {
    /// What the node is, or why its fields do not say.
    pub fn sort(&self) -> Result<Sort, String> {
        let mut sorts = Vec::new();
        if self.role.is_some() {
            sorts.push(Sort::Agent);
        }
        if self.command.is_some() || self.run.is_some() {
            sorts.push(Sort::Command);
        }
        if !self.all.is_empty() {
            sorts.push(Sort::All);
        }
        if !self.any.is_empty() {
            sorts.push(Sort::Any);
        }
        if self.action.is_some() {
            sorts.push(Sort::Action);
        }
        match sorts.as_slice() {
            [one] => Ok(*one),
            [] => Err("it sets none of `role`, `command`, `all`, `any` or `action`".into()),
            _ => Err("it sets more than one of `role`, `command`, `all`, `any` and `action`".into()),
        }
    }

    pub fn agent(role: &str, profile: &str, template: &str) -> Node {
        Node { role: Some(role.into()), profile: Some(profile.into()), template: Some(template.into()), ..Node::default() }
    }

    pub fn action(name: &str) -> Node {
        Node { action: Some(name.into()), ..Node::default() }
    }

    fn edge(mut self, verdict: &str, to: &str) -> Node {
        self.on.insert(verdict.into(), Edge::To(to.into()));
        self
    }
}

impl Workflow {
    /// The node of this name; `person` is a node of every graph.
    pub fn node(&self, name: &str) -> Option<Node> {
        if name == PERSON && !self.node.contains_key(PERSON) {
            return Some(Node { action: None, ..Node::default() });
        }
        self.node.get(name).cloned()
    }

    /// Where `verdict` of node `from` leads: its edge, `on.defer` for `defer`, or the person.
    pub fn next(&self, from: &str, verdict: &str) -> (String, Vec<String>) {
        match self.node.get(from).and_then(|n| n.on.get(verdict)) {
            Some(e) => (e.to().to_string(), e.add().to_vec()),
            None => (PERSON.into(), vec![]),
        }
    }
}

/// The default graph of a driven kind, from its older settings: the author (the first step),
/// the gate checks, the review, and holding the result for a person (ADR-SMT-028 §6). Edges
/// that the older Hobsmith handled in code are spelled out: a refused attempt continues from its
/// files; one that broke its scope starts again; the run ends after the profile's attempts; the
/// review sends back at most `rounds` times before the result is held as disputed.
pub fn default_graph(cfg: &Config, kind: &Kind) -> Option<Workflow> {
    let step = kind.step.first()?;
    let attempts = cfg.profiles.profile.get(&step.profile).map(|p| p.attempts).unwrap_or(3);
    let review = kind.review_step();
    let after_gate = if review.is_some() { "review" } else { "land" };
    let after_author = if kind.gate.is_empty() { after_gate } else { "gate" };
    let mut node = BTreeMap::new();
    let mut author = Node::agent(&step.role, &step.profile, &step.template)
        .edge("done", after_author)
        .edge("breach", "restart")
        .edge("failed", "author")
        .edge("unchanged", if review.is_some() { "disputed" } else { "end" })
        .edge("nothing", "end")
        .edge("blocked", PERSON)
        .edge("ask", PERSON);
    author.limit = Some(Limit { visits: attempts, on: "end".into() });
    node.insert("author".to_string(), author);
    node.insert("restart".to_string(), Node::action("hobsmith:restart").edge("done", "author"));
    if !kind.gate.is_empty() {
        let gate = Node { all: kind.gate.clone(), ..Node::default() }.edge("pass", after_gate).edge("fail", "author");
        node.insert("gate".to_string(), gate);
    }
    if let Some(r) = review {
        let mut n = Node::agent(&r.role, &r.profile, &r.template).edge("pass", "land").edge("revise", "author").edge("owner", "land");
        n.changes = Some(false);
        n.evidence = r.checks.clone();
        n.limit = Some(Limit { visits: r.rounds.unwrap_or(2) + 1, on: "disputed".into() });
        node.insert("review".to_string(), n);
        node.insert("disputed".to_string(), Node::action("hobsmith:hold"));
    }
    node.insert("land".to_string(), Node::action("hobsmith:hold"));
    node.insert("end".to_string(), Node::action("hobsmith:pause"));
    Some(Workflow { start: "author".into(), node })
}

/// The planning graph of a planned kind: its own `[kind.X.workflow]`, or the one its older settings
/// (`planner`, `template`, `review`) mean: the planner proposes; a proposal the checks refuse goes
/// back to it with the reasons; the review passes it to be approved or sends it back, and after its
/// rounds the plan is written for the owner to approve, as before the graph was written down.
pub fn plan_graph(cfg: &Config, kind: &Kind) -> Option<Workflow> {
    if let Some(g) = &kind.workflow {
        return Some(g.clone());
    }
    let planner = kind.planner.as_deref()?;
    let attempts = cfg.profiles.profile.get(planner).map(|p| p.attempts).unwrap_or(3);
    let review = kind.review_step();
    let mut node = BTreeMap::new();
    let mut plan = Node::agent("planner", planner, kind.template.as_deref().unwrap_or("templates/plan.md"))
        .edge("proposed", if review.is_some() { "review" } else { "ask" })
        .edge("invalid", "plan")
        .edge("blocked", "stuck");
    plan.limit = Some(Limit { visits: attempts, on: "stuck".into() });
    node.insert("plan".to_string(), plan);
    if let Some(r) = review {
        let mut n = Node::agent(&r.role, &r.profile, &r.template).edge("pass", "approve").edge("revise", "plan").edge("owner", "ask");
        n.changes = Some(false);
        n.evidence = r.checks.clone();
        n.limit = Some(Limit { visits: r.rounds.unwrap_or(2) + 1, on: "ask".into() });
        node.insert("review".to_string(), n);
        node.insert("approve".to_string(), Node::action("hobsmith:approve-plan"));
    }
    node.insert("ask".to_string(), Node::action("hobsmith:propose-plan"));
    node.insert("stuck".to_string(), Node::action("hobsmith:pause"));
    Some(Workflow { start: "plan".into(), node })
}

/// What is wrong with a planning graph beyond what any graph may get wrong: only agents and the
/// planning actions, the start an agent that proposes, and every agent after it judging.
pub fn plan_problems(cfg: &Config, kind_name: &str, g: &Workflow) -> Vec<String> {
    let mut out = problems(cfg, kind_name, g);
    let mut add = |m: String| out.push(format!("kind `{kind_name}`: planning workflow {m}"));
    match g.node.get(&g.start) {
        Some(n) if n.sort() == Ok(Sort::Agent) && n.changes != Some(false) => {}
        Some(_) => add(format!("`start` node `{}` must be the agent that proposes the plan (an agent that is not `changes = false`)", g.start)),
        None => {}
    }
    for (name, n) in &g.node {
        match n.sort() {
            Ok(Sort::Agent) if *name != g.start && n.changes != Some(false) => add(format!("node `{name}` is a second proposing agent; only the start proposes, the others judge (`changes = false`)")),
            Ok(Sort::Command | Sort::All | Sort::Any) => add(format!("node `{name}` is a command or a group; a planning graph has agents and actions only")),
            Ok(Sort::Action) if !PLAN_ACTIONS.contains(&n.action.as_deref().unwrap_or_default()) => add(format!("node `{name}`: `{}` is not an action of planning ({})", n.action.as_deref().unwrap_or_default(), PLAN_ACTIONS.join(", "))),
            _ => {}
        }
    }
    out
}

/// The graph Hobsmith walks for a kind: its own. A driven kind without one is refused by
/// `hobsmith check`; `default_graph` turns its older settings into one to write down.
pub fn graph_of(cfg: &Config, kind: &Kind) -> Option<Workflow> {
    if kind.planner.is_some() { plan_graph(cfg, kind) } else { kind.workflow.clone() }
}

/// Everything wrong with a kind's graph: unknown names, unreachable nodes, cycles without a
/// limit, and no way to an end (ADR-SMT-028 §5).
pub fn problems(cfg: &Config, kind_name: &str, g: &Workflow) -> Vec<String> {
    let mut out = Vec::new();
    let mut add = |m: String| out.push(format!("kind `{kind_name}`: workflow {m}"));
    let known = |n: &str| n == PERSON || g.node.contains_key(n);
    if !known(&g.start) {
        add(format!("`start` names node `{}`, which does not exist", g.start));
    }
    for (name, n) in &g.node {
        if name == PERSON {
            add("defines a node `person`; that name is the owner's and is not written".into());
            continue;
        }
        if n.run.is_some() || n.task.is_some() || n.write.is_some() || !n.with.is_empty() {
            add(format!("node `{name}`: `run`, `task`, `write` and `with` belong to a task's workflow, not a kind's"));
        }
        let sort = match n.sort() {
            Ok(s) => s,
            Err(e) => {
                add(format!("node `{name}`: {e}"));
                continue;
            }
        };
        match sort {
            Sort::Agent => {
                match &n.profile {
                    Some(p) if !cfg.profiles.profile.contains_key(p) => add(format!("node `{name}` names profile `{p}`, which is not defined")),
                    None => add(format!("node `{name}` is an agent without a `profile`")),
                    _ => {}
                }
                match &n.template {
                    Some(t) if !cfg.root.join("hobsmith").join(t).is_file() => add(format!("node `{name}`: template `hobsmith/{t}` does not exist")),
                    None => add(format!("node `{name}` is an agent without a `template`")),
                    _ => {}
                }
            }
            Sort::Command | Sort::All | Sort::Any => {
                let members: Vec<&String> = n.command.iter().chain(n.all.iter()).chain(n.any.iter()).collect();
                for c in members {
                    match cfg.components.check.get(c) {
                        None => add(format!("node `{name}` names check `{c}`, which is not defined in components.toml")),
                        Some(ch) if ch.sort != CheckSort::Command => add(format!("node `{name}`: check `{c}` is not a command")),
                        _ => {}
                    }
                }
            }
            Sort::Action => {
                let a = n.action.as_deref().unwrap_or_default();
                if !ACTIONS.contains(&a) {
                    add(format!("node `{name}`: `{a}` is not a built-in action ({})", ACTIONS.join(", ")));
                }
                // The one action that asks an agent.
                if a == "hobsmith:check-sources" {
                    if n.profile.as_ref().is_none_or(|p| !cfg.profiles.profile.contains_key(p)) {
                        add(format!("node `{name}`: `{a}` needs the `profile` of the agent that compares"));
                    }
                    if n.template.as_ref().is_none_or(|t| !cfg.root.join("hobsmith").join(t).is_file()) {
                        add(format!("node `{name}`: `{a}` needs a `template` that exists, such as templates/sources.md"));
                    }
                    if cfg.components.source.is_empty() {
                        add(format!("node `{name}`: `{a}` needs a `[source.<name>]` in components.toml"));
                    }
                }
            }
            Sort::Person => {}
        }
        for c in &n.evidence {
            if !cfg.components.check.contains_key(c) {
                add(format!("node `{name}`: evidence `{c}` is not defined in components.toml"));
            }
        }
        for (verdict, e) in &n.on {
            if !known(e.to()) {
                add(format!("node `{name}`: verdict `{verdict}` leads to `{}`, which does not exist", e.to()));
            }
            for f in e.add() {
                if !cfg.root.join("hobsmith").join(f).is_file() {
                    add(format!("node `{name}`: verdict `{verdict}` adds `hobsmith/{f}`, which does not exist"));
                }
            }
        }
        if let Some(l) = &n.limit {
            if l.visits == 0 {
                add(format!("node `{name}`: `limit.visits` must be at least 1"));
            }
            if !known(&l.on) {
                add(format!("node `{name}`: `limit.on` names `{}`, which does not exist", l.on));
            }
        }
    }
    // Every node is reachable from the start.
    let reach = reachable(g, &g.start);
    for name in g.node.keys() {
        if name != PERSON && !reach.contains(name.as_str()) {
            add(format!("node `{name}` cannot be reached from `{}`", g.start));
        }
    }
    // An end (an action without edges, or the person) is reachable from every reachable node.
    let ends: BTreeSet<String> = g.node.iter().filter(|(_, n)| n.action.is_some() && n.on.is_empty()).map(|(k, _)| k.clone()).chain([PERSON.to_string()]).collect();
    for name in &reach {
        if !reachable(g, name).iter().any(|r| ends.contains(r)) {
            add(format!("from node `{name}` no end can be reached"));
        }
    }
    // Every cycle passes through a node with a limit.
    if let Some(cycle) = unlimited_cycle(g) {
        add(format!("has a cycle without a `limit`: {}", cycle.join(" → ")));
    }
    for m in content_problems(cfg, g) {
        add(m);
    }
    out
}

impl Workflow {
    /// The agent that leads the walk, for the run's budget and its mark: the start node when it is
    /// an agent that may change files, otherwise the first agent that may change files, otherwise any agent.
    pub fn lead(&self) -> Option<&Node> {
        self.node.get(self.lead_name()?)
    }

    /// The name of the node `lead` gives.
    pub fn lead_name(&self) -> Option<&str> {
        let agents = || self.node.iter().filter(|(_, n)| n.sort() == Ok(Sort::Agent));
        let start = agents().find(|(k, n)| **k == self.start && n.changes != Some(false));
        start.or_else(|| agents().find(|(_, n)| n.changes != Some(false))).or_else(|| agents().next()).map(|(k, _)| k.as_str())
    }
}

pub fn unknown_selector_facts(sel: &Selector) -> Vec<&str> {
    sel.keys().map(String::as_str).filter(|k| !FACTS.contains(k)).collect()
}

/// The content checks of ADR-SMT-029 §9: selectors name known facts, files exist, sections close,
/// and every `{{out.<name>}}` is listed in some node's `outputs` or `output`.
fn content_problems(cfg: &Config, g: &Workflow) -> Vec<String> {
    let mut out = Vec::new();
    let produced: BTreeSet<&str> = g.node.values().flat_map(|n| n.outputs.iter().map(String::as_str).chain(n.output.as_deref())).collect();
    let mut texts: BTreeMap<String, String> = BTreeMap::new(); // file → which node uses it
    for (name, n) in &g.node {
        if let Some(t) = &n.template {
            texts.entry(t.clone()).or_insert_with(|| name.clone());
        }
        for e in n.on.values() {
            for f in e.add() {
                texts.entry(f.clone()).or_insert_with(|| name.clone());
            }
        }
        for (i, v) in n.variants.iter().enumerate() {
            let what = format!("node `{name}` variant {}", i + 1);
            if n.sort() != Ok(Sort::Agent) {
                out.push(format!("{what}: only agent nodes have variants"));
            }
            for f in unknown_selector_facts(&v.when) {
                out.push(format!("{what}: `when` names `{f}`, which is not a fact ({})", FACTS.join(", ")));
            }
            for f in v.template.iter().chain(v.add.iter()) {
                if !cfg.root.join("hobsmith").join(f).is_file() {
                    out.push(format!("{what} names `hobsmith/{f}`, which does not exist"));
                }
                texts.entry(f.clone()).or_insert_with(|| name.clone());
            }
            if let Some(p) = &v.profile
                && !cfg.profiles.profile.contains_key(p)
            {
                out.push(format!("{what} names profile `{p}`, which is not defined"));
            }
            for sk in &v.skills {
                if !cfg.root.join(crate::skills::DIR).join(format!("{sk}.md")).is_file() {
                    out.push(format!("{what} gives skill `{sk}`, which is not in `{}/`", crate::skills::DIR));
                }
            }
            if let Some(pick) = &v.pick
                && pick != "rotate"
            {
                out.push(format!("{what}: `pick` is `rotate` or left out, not `{pick}`"));
            }
        }
    }
    for (file, node) in &texts {
        let Ok(text) = std::fs::read_to_string(cfg.root.join("hobsmith").join(file)) else { continue };
        match crate::brief::uses(&text) {
            Err(e) => out.push(format!("`hobsmith/{file}` (used by node `{node}`): {e}")),
            Ok((sels, outs)) => {
                for f in sels.iter().flat_map(|x| unknown_selector_facts(x)) {
                    out.push(format!("`hobsmith/{file}` (used by node `{node}`): a section names `{f}`, which is not a fact"));
                }
                for o in outs {
                    // The text of what is cited, which Hobsmith gives the agent of `hobsmith:check-sources`.
                    let given = o == "source" && g.node.get(node.as_str()).is_some_and(|n| n.action.as_deref() == Some("hobsmith:check-sources"));
                    if !given && !produced.contains(o.as_str()) {
                        out.push(format!("`hobsmith/{file}` (used by node `{node}`) includes `{{{{out.{o}}}}}`, which no node lists in `outputs` or `output`"));
                    }
                }
            }
        }
    }
    out
}

/// Variants that can never be chosen: an earlier one has the same `when` and they do not rotate.
pub fn content_warnings(kind_name: &str, g: &Workflow) -> Vec<String> {
    let mut out = Vec::new();
    for (name, n) in &g.node {
        for (j, v) in n.variants.iter().enumerate() {
            if v.pick.as_deref() == Some("rotate") || v.combine {
                continue;
            }
            if let Some(i) = n.variants[..j].iter().position(|e| e.when == v.when || e.when.is_empty()) {
                out.push(format!("kind `{kind_name}`: workflow node `{name}` variant {} is never chosen: variant {} matches whenever it does", j + 1, i + 1));
            }
        }
    }
    out
}

fn successors(g: &Workflow, name: &str) -> Vec<String> {
    let Some(n) = g.node.get(name) else { return vec![] };
    let mut s: Vec<String> = n.on.values().map(|e| e.to().to_string()).collect();
    if let Some(l) = &n.limit {
        s.push(l.on.clone());
    }
    s
}

pub(crate) fn reachable(g: &Workflow, from: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut todo = vec![from.to_string()];
    while let Some(n) = todo.pop() {
        if seen.insert(n.clone()) {
            todo.extend(successors(g, &n));
        }
    }
    seen
}

/// A cycle among nodes none of which sets a limit, if there is one.
pub(crate) fn unlimited_cycle(g: &Workflow) -> Option<Vec<String>> {
    let free: BTreeSet<&String> = g.node.iter().filter(|(_, n)| n.limit.is_none()).map(|(k, _)| k).collect();
    fn visit(g: &Workflow, free: &BTreeSet<&String>, n: &str, stack: &mut Vec<String>, done: &mut BTreeSet<String>) -> Option<Vec<String>> {
        if let Some(i) = stack.iter().position(|s| s == n) {
            let mut c = stack[i..].to_vec();
            c.push(n.to_string());
            return Some(c);
        }
        if done.contains(n) {
            return None;
        }
        stack.push(n.to_string());
        for s in g.node.get(n).map(|x| x.on.values().map(|e| e.to().to_string()).collect::<Vec<_>>()).unwrap_or_default() {
            if free.iter().any(|f| f.as_str() == s)
                && let Some(c) = visit(g, free, &s, stack, done)
            {
                return Some(c);
            }
        }
        stack.pop();
        done.insert(n.to_string());
        None
    }
    let mut done = BTreeSet::new();
    for n in &free {
        if let Some(c) = visit(g, &free, n, &mut Vec::new(), &mut done) {
            return Some(c);
        }
    }
    None
}

/// Where every node finds the facts of the walk (ADR-SMT-028 §3, ADR-SMT-029 §1).
/// Where a node writes its named outputs (ADR-SMT-029).
pub const OUT_DIR: &str = ".hobsmith/out";

pub const EVENT_FILE: &str = ".hobsmith/event.json";

/// The facts of the walk at one node, as written to `.hobsmith/event.json`.
pub struct Facts<'a> {
    pub item: &'a str,
    pub kind: &'a str,
    pub node: &'a str,
    pub visit: u32,
    pub came_from: &'a str,
    pub verdict: &'a str,
    pub reason: &'a str,
    pub path: &'a [String],
    pub attempts: u32,
    pub commit: Option<&'a str>,
    pub base: &'a str,
    pub findings: &'a str,
    pub checks: Vec<(String, String)>,
    /// The profile and model of an agent node; none for other nodes.
    pub profile: Option<&'a str>,
    pub model: Option<&'a str>,
    /// The kind's write scope, and the item's labels in the model.
    pub paths: &'a [String],
    pub labels: &'a [String],
}

impl Facts<'_> {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "item": self.item,
            "kind": self.kind,
            "node": self.node,
            "visit": self.visit,
            "came_from": self.came_from,
            "verdict": self.verdict,
            "reason": self.reason,
            "path": self.path,
            "attempts": self.attempts,
            "commit": self.commit,
            "base": self.base,
            "findings": self.findings,
            "checks": self.checks.iter().map(|(c, v)| serde_json::json!({"check": c, "verdict": v})).collect::<Vec<_>>(),
            "profile": self.profile,
            "model": self.model,
            "paths": self.paths,
            "labels": self.labels,
        })
    }
}

/// The verdict of a command node: the `verdict` of a JSON object on the last line of its output,
/// with its `reason`; otherwise `pass` or `fail` by its exit code.
pub fn command_verdict(ok: bool, output: &str) -> (String, String) {
    if let Some(last) = output.lines().rev().find(|l| !l.trim().is_empty())
        && let Ok(v) = serde_json::from_str::<serde_json::Value>(last.trim())
        && let Some(verdict) = v.get("verdict").and_then(serde_json::Value::as_str)
    {
        let reason = v.get("reason").and_then(serde_json::Value::as_str).unwrap_or_default();
        return (verdict.to_string(), reason.to_string());
    }
    if ok { ("pass".into(), String::new()) } else { ("fail".into(), output.lines().rev().take(5).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("\n")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(toml_text: &str) -> Workflow {
        toml::from_str(toml_text).unwrap()
    }

    #[test]
    fn a_command_answers_by_its_last_line_or_its_exit_code() {
        assert_eq!(command_verdict(true, "built\n{\"verdict\": \"go_on\", \"reason\": \"infra\"}\n").0, "go_on");
        assert_eq!(command_verdict(false, "{\"verdict\": \"defer\"}"), ("defer".to_string(), String::new()));
        assert_eq!(command_verdict(true, "all good").0, "pass");
        assert_eq!(command_verdict(false, "error: x").0, "fail");
    }

    #[test]
    fn variants_are_chosen_by_the_facts() {
        let node: Node = toml::from_str(r#"
template = "t.md"
profile = "p"
variants = [
  { when = { came_from = "review", verdict = "revise" }, template = "revise.md" },
  { when = { visit = ">=3" }, template = "narrow.md", profile = "strong" },
  { when = { model = "qwen*" }, add = ["small.md"], combine = true },
  { when = { node = "x" }, pick = "rotate", add = ["a.md"] },
  { when = { node = "x" }, pick = "rotate", add = ["b.md"] },
]
"#).unwrap();
        let f = |v: serde_json::Value| node.choose(&v, "PI-1", "author");
        let c = f(serde_json::json!({"came_from": "review", "verdict": "revise", "visit": 2, "model": "claude"}));
        assert_eq!((c.template.as_deref(), c.label.as_str()), (Some("revise.md"), "variant 1"));
        let c = f(serde_json::json!({"came_from": "gate", "verdict": "fail", "visit": 3, "model": "qwen4"}));
        assert_eq!((c.template.as_deref(), c.profile.as_deref(), c.add.clone(), c.label.as_str()), (Some("narrow.md"), Some("strong"), vec!["small.md".to_string()], "variant 2+3"));
        let c = f(serde_json::json!({"visit": 1, "model": "claude"}));
        assert_eq!((c.template.as_deref(), c.label.as_str()), (Some("t.md"), "default"));
        // A rotation gives one item always the same variant, and spreads items over them.
        let picks: std::collections::BTreeSet<Vec<String>> = (0..20).map(|i| node.choose(&serde_json::json!({"node": "x"}), &format!("PI-{i}"), "author").add).collect();
        assert_eq!(picks.len(), 2);
        assert_eq!(node.choose(&serde_json::json!({"node": "x"}), "PI-7", "author"), node.choose(&serde_json::json!({"node": "x"}), "PI-7", "author"));
        let sel: Selector = toml::from_str(r#"path = "review"
visit = "<3""#).unwrap();
        assert!(matches(&sel, &serde_json::json!({"path": ["author: done", "review: revise"], "visit": 2})));
        assert!(!matches(&sel, &serde_json::json!({"path": ["author: done"], "visit": 2})));
    }

    #[test]
    fn a_node_is_one_sort() {
        let w = g(r#"
            start = "a"
            [node.a]
            role = "developer"
            command = "x"
        "#);
        assert!(w.node["a"].sort().is_err());
        assert_eq!(Node::action("hobsmith:hold").sort(), Ok(Sort::Action));
    }

    #[test]
    fn edges_have_a_short_and_a_long_form() {
        let w = g(r#"
            start = "a"
            [node.a]
            action = "hobsmith:restart"
            on = { done = "b", revise = { to = "b", add = ["fragments/x.md"] } }
            [node.b]
            action = "hobsmith:hold"
        "#);
        assert_eq!(w.next("a", "done"), ("b".to_string(), vec![]));
        assert_eq!(w.next("a", "revise"), ("b".to_string(), vec!["fragments/x.md".to_string()]));
        assert_eq!(w.next("a", "other").0, PERSON);
    }

    #[test]
    fn a_cycle_needs_a_limit() {
        let w = g(r#"
            start = "a"
            [node.a]
            action = "hobsmith:restart"
            on = { done = "b" }
            [node.b]
            action = "hobsmith:restart"
            on = { done = "a" }
        "#);
        assert!(unlimited_cycle(&w).is_some());
        let mut w2 = w.clone();
        w2.node.get_mut("b").unwrap().limit = Some(Limit { visits: 2, on: PERSON.into() });
        assert!(unlimited_cycle(&w2).is_none());
    }

    #[test]
    fn unreachable_nodes_and_dead_ends_are_found() {
        let w = g(r#"
            start = "a"
            [node.a]
            action = "hobsmith:restart"
            on = { done = "a" }
            limit = { visits = 2, on = "a" }
            [node.lost]
            action = "hobsmith:hold"
        "#);
        let r = reachable(&w, "a");
        assert!(!r.contains("lost"));
        assert!(!reachable(&w, "a").iter().any(|n| n == PERSON || n == "lost"));
    }
}
