//! What a skill is worth (ADR-SMT-052 §6): how often it was given, and how often the work made with it had to be done again. It
//! counts, and claims no cause: a skill for hard work goes with more work done again.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use serde::Serialize;

use crate::config::Config;
use crate::journal::Journal;

/// One brief of the journal: what an agent was given, and what came of it.
#[derive(Debug, Clone, Default)]
pub struct Given {
    pub item: String,
    pub kind: String,
    pub node: String,
    pub variant: String,
    pub skills: Vec<String>,
    pub verdict: String,
    /// When, as `YYYY-MM-DD HH:MM:SS` in UTC.
    pub at: String,
}

/// Results, and how many of them had to be done again: the same step of the same item was visited anew.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Count {
    pub results: u32,
    pub again: u32,
}

impl Count {
    fn add(&mut self, again: bool) {
        self.results += 1;
        self.again += u32::from(again);
    }

    pub fn words(&self) -> String {
        match self.results {
            0 => "no result yet".into(),
            n => format!("{n} result(s), {} done again{}", self.again, if n < FEW { " (too few to say anything)" } else { "" }),
        }
    }
}

/// Fewer results than this say nothing.
pub const FEW: u32 = 10;

#[derive(Debug, Clone, Serialize)]
pub struct Skill {
    pub name: String,
    /// Briefs that had it: of authors, and of judges.
    pub to_authors: u32,
    pub to_judges: u32,
    pub made_with: Count,
    /// Each lesson of its list, with the results since it stands there.
    pub lessons: Vec<(String, Count)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Worth {
    /// All results, to compare with.
    pub all: Count,
    pub skills: Vec<Skill>,
    /// For each step that had more than one variant: the variant and its results.
    pub variants: BTreeMap<String, BTreeMap<String, Count>>,
}

/// Whether each brief of an author led to a result, and whether that was done again; none for the others.
fn results(rows: &[Given]) -> Vec<Option<bool>> {
    rows.iter()
        .enumerate()
        .map(|(i, r)| (r.verdict == "done").then(|| rows[i + 1..].iter().any(|n| n.item == r.item && n.node == r.node)))
        .collect()
}

/// `lessons` gives a skill's lessons, each with the time since when it stands there.
pub fn count(rows: &[Given], names: &[String], lessons: &dyn Fn(&str) -> Vec<(String, String)>) -> Worth {
    let made = results(rows);
    let authors: BTreeSet<(&str, &str)> = rows.iter().zip(&made).filter(|(_, m)| m.is_some()).map(|(r, _)| (r.kind.as_str(), r.node.as_str())).collect();
    let mut all = Count::default();
    let mut variants: BTreeMap<String, BTreeMap<String, Count>> = BTreeMap::new();
    for (r, m) in rows.iter().zip(&made) {
        if let Some(again) = m {
            all.add(*again);
            variants.entry(format!("{}.{}", r.kind, r.node)).or_default().entry(r.variant.clone()).or_default().add(*again);
        }
    }
    variants.retain(|_, v| v.len() > 1);
    let skills = names
        .iter()
        .map(|name| {
            let with: Vec<(&Given, &Option<bool>)> = rows.iter().zip(&made).filter(|(r, _)| r.skills.contains(name)).collect();
            let to_authors = with.iter().filter(|(r, _)| authors.contains(&(r.kind.as_str(), r.node.as_str()))).count() as u32;
            let since = |from: &str| {
                let mut c = Count::default();
                with.iter().filter(|(r, _)| r.at.as_str() >= from).filter_map(|(_, m)| **m).for_each(|again| c.add(again));
                c
            };
            Skill { name: name.clone(), to_authors, to_judges: with.len() as u32 - to_authors, made_with: since(""), lessons: lessons(name).into_iter().map(|(at, text)| (text, since(&at))).collect() }
        })
        .collect();
    Worth { all, skills, variants }
}

/// The lessons of a skill's file, each with the time of the commit that brought it.
fn lessons_of(cfg: &Config, name: &str) -> Vec<(String, String)> {
    let file = format!("{}/{name}.md", crate::skills::DIR);
    let Ok(blame) = crate::workspace::git(&cfg.root, &["blame", "--line-porcelain", "--", &file]) else { return vec![] };
    let (mut at, mut out, mut within) = (0i64, Vec::new(), false);
    for l in blame.lines() {
        if let Some(t) = l.strip_prefix("committer-time ") {
            at = t.parse().unwrap_or(0);
        } else if let Some(text) = l.strip_prefix('\t') {
            if text.starts_with("## ") {
                within = text.trim_end() == "## Lessons";
            } else if within && let Some(lesson) = text.strip_prefix("- ") {
                out.push((crate::health::epoch_rfc3339(at)[..19].replace('T', " "), lesson.to_string()));
            }
        }
    }
    out
}

pub fn of(cfg: &Config, journal: &Journal) -> Result<Worth> {
    let names: Vec<String> = crate::skills::load(&cfg.root)?.into_iter().map(|s| s.name).collect();
    Ok(count(&journal.briefs()?, &names, &|n| lessons_of(cfg, n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skill_is_counted_with_what_became_of_the_work() {
        let g = |item: &str, node: &str, variant: &str, skills: &str, verdict: &str, at: &str| Given { item: item.into(), kind: "code".into(), node: node.into(), variant: variant.into(), skills: skills.split(' ').map(str::to_string).collect(), verdict: verdict.into(), at: at.into() };
        let rows = [
            g("PI-1", "author", "variant 1", "tests small", "done", "2026-01-01 10:00:00"),
            g("PI-1", "review", "default", "tests", "revise", "2026-01-01 11:00:00"),
            g("PI-1", "author", "variant 1", "tests small", "done", "2026-01-01 12:00:00"),
            g("PI-1", "review", "default", "tests", "pass", "2026-01-01 13:00:00"),
            g("PI-2", "author", "variant 2", "small", "done", "2026-01-02 10:00:00"),
            g("PI-3", "author", "variant 2", "small", "failed", "2026-01-02 11:00:00"),
        ];
        let names = ["tests", "small", "never"].map(str::to_string);
        let w = count(&rows, &names, &|n| if n == "small" { vec![("2026-01-01 11:30:00".into(), "(PI-1) L.".into())] } else { vec![] });
        assert_eq!(w.all, Count { results: 3, again: 1 });
        assert_eq!((w.skills[0].to_authors, w.skills[0].to_judges, w.skills[0].made_with), (2, 2, Count { results: 2, again: 1 }));
        assert_eq!((w.skills[1].to_authors, w.skills[1].made_with), (4, Count { results: 3, again: 1 }), "a try that failed is no result");
        assert_eq!(w.skills[1].lessons, [("(PI-1) L.".to_string(), Count { results: 2, again: 0 })], "since it stands there");
        assert_eq!((w.skills[2].to_authors, w.skills[2].to_judges), (0, 0));
        assert_eq!(w.variants["code.author"]["variant 1"], Count { results: 2, again: 1 });
        assert!(w.variants.len() == 1 && w.all.words().contains("too few"));
    }
}
