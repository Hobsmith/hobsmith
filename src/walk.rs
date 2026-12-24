//! The state of one item's walk over its workflow graph, kept on disk so that a run that is cut
//! short goes on where it stopped (ADR-SMT-034). It is saved at every node; the results it names
//! are commits held by a hidden ref of the product's repository.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::config::Config;
use crate::drive::ReviewOutcome;
use crate::skills::Lesson;
use crate::workspace::{CheckRun, git};

/// What the author of the current result said of it, for the review and the commit of record.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Author {
    pub summary: String,
    pub notes: String,
    pub attempt: u32,
    pub profile: String,
    pub model: String,
    pub prompt: String,
    /// Its answers to the item's acceptance criteria.
    #[serde(default)]
    pub acceptance: Vec<crate::acceptance::Answer>,
}

/// An arbiter's acceptance of a result the review had sent back.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arbitrated {
    pub node: String,
    pub profile: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Walk {
    pub item: String,
    pub kind: String,
    /// The item's text when the walk began, to see whether someone changed it meanwhile.
    pub body: String,
    /// The commit the result is a change to.
    pub base: String,
    /// The highest id in use at `base`, for each prefix.
    pub highest: BTreeMap<String, u64>,
    /// The node to enter next, and what led to it.
    pub node: String,
    pub verdict_in: String,
    pub reason_in: String,
    pub visits: BTreeMap<String, u32>,
    pub path: Vec<String>,
    pub attempts: u32,
    pub digest: String,
    pub fragments: Vec<String>,
    /// The latest kept result, also at the item's hidden ref.
    pub current: Option<String>,
    /// The current result is unfinished work: an attempt was cut off, or a merge left conflicts.
    pub partial: bool,
    /// Attempts in a row that ran out of time before they finished.
    pub unfinished: u32,
    /// How often the result was brought onto a moved branch because of conflicts.
    pub conflicts: u32,
    pub gate_passed: Option<String>,
    pub gate_runs: Vec<CheckRun>,
    /// Files that no check looks at, each with the reason its author gave.
    pub excused: BTreeMap<String, String>,
    /// The checks that came with the skills its authors had (ADR-SMT-052 §5).
    pub skill_checks: Vec<String>,
    pub rounds: u32,
    pub earlier_reviews: String,
    pub last_findings: String,
    pub last_review: Option<(ReviewOutcome, String)>,
    pub last_raw: Value,
    pub outputs: BTreeMap<String, String>,
    /// The session of an author that its next attempt goes on with: the profile, the session, and what it
    /// is told.
    pub session: Option<(String, String, String)>,
    /// Results in a row that were sent back because their result file was missing or left something out.
    pub incomplete: u32,
    pub author: Option<Author>,
    pub lessons: Vec<Lesson>,
    pub arbitrated: Option<Arbitrated>,
    /// Why the walk stopped, when it did so on its own; empty for one that was cut short.
    pub stopped: String,
    /// The owner sent the result back: the run needs no new budget.
    pub granted: bool,
    /// The item got a new text in this run: it is due to run again.
    pub rewritten: bool,
    /// Faults planted in the result that its tests did not notice (ADR-SMT-043); none before they were planted.
    pub missed: Option<Vec<crate::trial::Fault>>,
    /// The elements that were compared with their sources (ADR-SMT-046); none before the first time.
    pub sources: Option<Vec<crate::sources::Checked>>,
    /// Times it was taken up again after being cut short, without reaching another node.
    pub resumed: u32,
}

/// How a saved walk goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// At the node where it was cut short; it is still the same run.
    CutShort,
    /// From the start with a result the owner sent back.
    SentBack,
    /// From the start with the result of a run that ended.
    Again,
}

/// Times a cut-short walk is taken up at the same node before it starts over from its result.
const MAX_RESUMES: u32 = 5;

/// The hidden ref that keeps an item's current result.
pub fn result_ref(item: &str) -> String {
    format!("refs/hobsmith/revise/{item}")
}

fn path(cfg: &Config, item: &str) -> PathBuf {
    cfg.state_dir().join("walks").join(format!("{item}.json"))
}

impl Walk {
    pub fn new(item: &str, kind: &str, body: &str, base: &str, start: &str) -> Walk {
        Walk { item: item.into(), kind: kind.into(), body: body.into(), base: base.into(), node: start.into(), verdict_in: "start".into(), ..Walk::default() }
    }

    pub fn save(&self, cfg: &Config) -> Result<()> {
        let p = path(cfg, &self.item);
        std::fs::create_dir_all(p.parent().context("no folder for the walk")?)?;
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, &p).with_context(|| format!("saving {}", p.display()))
    }

    /// The saved walk of an item, if there is one this Hobsmith can read.
    pub fn load(cfg: &Config, item: &str) -> Option<Walk> {
        serde_json::from_slice(&std::fs::read(path(cfg, item)).ok()?).ok()
    }

    /// The saved walk's file as it stands, to see whether it changed.
    pub fn text(cfg: &Config, item: &str) -> String {
        std::fs::read_to_string(path(cfg, item)).unwrap_or_default()
    }

    /// The items with a saved walk that holds a result: work that the next run goes on from.
    pub fn kept(cfg: &Config) -> Vec<Walk> {
        let files = std::fs::read_dir(cfg.state_dir().join("walks")).into_iter().flatten().flatten();
        let mut v: Vec<Walk> = files.filter_map(|e| Walk::load(cfg, e.path().file_stem()?.to_str()?)).filter(|w| w.current.is_some()).collect();
        v.sort_by(|a, b| a.item.cmp(&b.item));
        v
    }

    /// Forget the walk and let go of its result.
    pub fn clear(cfg: &Config, item: &str) {
        let _ = std::fs::remove_file(path(cfg, item));
        let _ = git(&cfg.root, &["update-ref", "-d", &result_ref(item)]);
    }

    /// Start over from `start`, keeping the result, its findings and what the reviews said. `note`
    /// tells the author why.
    pub fn restart(&mut self, start: &str, note: &str) {
        self.node = start.into();
        self.verdict_in = "start".into();
        self.reason_in = String::new();
        self.visits.clear();
        self.path.clear();
        self.fragments.clear();
        self.gate_passed = None;
        self.gate_runs.clear();
        self.rounds = 0;
        self.unfinished = 0;
        self.conflicts = 0;
        self.resumed = 0;
        self.arbitrated = None;
        self.rewritten = false;
        self.stopped.clear();
        self.partial = true;
        self.digest = format!("\n{note} Your files are the result so far: continue from them, do not start again.\n");
        self.add_findings();
    }

    /// The reviewer's findings on the current result, added to the author's brief.
    pub fn add_findings(&mut self) {
        if !self.last_findings.is_empty() {
            self.digest.push_str(&format!("\nThe reviewer's findings on the result you are continuing from still apply:\n{}\n", self.last_findings));
        }
    }

    /// The saved walk of an item, ready to go on: as it was when it was cut short, or from the
    /// graph's start with its result when it stopped on its own, when the item's text or graph
    /// changed, or when it keeps being cut short at one node. None when there is nothing to go on
    /// from. This only looks.
    pub fn peek(cfg: &Config, item: &str, kind: &str, body: &str, start: &str, has_node: impl Fn(&str) -> bool) -> Option<(Walk, How)> {
        let mut w = Walk::load(cfg, item)?;
        let known = |c: &str| git(&cfg.root, &["cat-file", "-e", &format!("{c}^{{commit}}")]).is_ok();
        if w.kind != kind || !known(&w.base) || w.current.as_deref().is_some_and(|c| !known(c)) || git(&cfg.root, &["merge-base", "--is-ancestor", &w.base, "HEAD"]).is_err() {
            return None;
        }
        w.resumed += 1;
        let note = if !w.stopped.is_empty() {
            format!("An earlier run of this item stopped ({}). Read the item again in the model: questions on it may have been answered since.", w.stopped)
        } else if w.body != body {
            "The item's text was changed since the last run; read it again.".to_string()
        } else if !has_node(&w.node) {
            "The item's workflow was changed since the last run.".to_string()
        } else if w.resumed > MAX_RESUMES {
            format!("The run was cut short {} times at the same step.", w.resumed)
        } else {
            let how = if w.granted { How::SentBack } else { How::CutShort };
            return Some((w, how));
        };
        w.current.as_ref()?;
        w.body = body.into();
        w.restart(start, &note);
        Some((w, How::Again))
    }

    /// As [`Walk::peek`], and forgets a saved walk that nothing can go on from.
    pub fn resume(cfg: &Config, item: &str, kind: &str, body: &str, start: &str, has_node: impl Fn(&str) -> bool) -> Option<(Walk, How)> {
        Walk::load(cfg, item)?;
        let found = Walk::peek(cfg, item, kind, body, start, has_node);
        if found.is_none() {
            Walk::clear(cfg, item);
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_over_keeps_the_result_and_its_findings() {
        let mut w = Walk::new("PI-1", "code", "text", "b", "author");
        w.current = Some("c".into());
        w.last_findings = "- [blocking] a.c:1: wrong".into();
        w.visits.insert("author".into(), 4);
        w.gate_passed = Some("c".into());
        w.restart("author", "The run stopped.");
        assert_eq!((w.current.as_deref(), w.partial, w.visits.len()), (Some("c"), true, 0));
        assert!(w.gate_passed.is_none(), "the checks run again");
        assert!(w.digest.contains("The run stopped.") && w.digest.contains("a.c:1: wrong"));
        let back: Walk = serde_json::from_slice(&serde_json::to_vec(&w).unwrap()).unwrap();
        assert_eq!(back.digest, w.digest);
        // A state written by an older Hobsmith lacks fields; it still reads.
        assert!(serde_json::from_str::<Walk>(r#"{"item": "PI-1", "node": "gate"}"#).is_ok());
    }
}
