//! Skills (ADR-SMT-024): Markdown files of the product under `hobsmith/skills/`, chosen by Hobsmith
//! for each step and given to every agent the same way, in the brief. Lessons an agent learned are
//! judged by the reviewer and appended to a skill by Hobsmith, in the commit of record.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::Value;

use crate::workflow::Selector;

/// Where a product's skills are, relative to the repository.
pub const DIR: &str = "hobsmith/skills";

/// Where the skills an agent may read are copied in its workspace; never committed.
pub const WORKSPACE_DIR: &str = ".hobsmith/skills";

/// The heading of the lessons of a skill.
const LESSONS: &str = "## Lessons";
/// What only an author gets, and what only a judge gets.
const STEPS: &str = "## Steps";
const JUDGE_BY: &str = "## Judge by";

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct For {
    #[serde(default)]
    kinds: Vec<String>,
    #[serde(default)]
    roles: Vec<String>,
    /// Roles that write with it, and roles that judge by it (ADR-SMT-052 §4).
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    judges: Vec<String>,
    #[serde(default)]
    paths: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Front {
    name: String,
    description: String,
    #[serde(default, rename = "for")]
    for_: For,
    #[serde(default)]
    when: serde_yaml_ng::Mapping,
    #[serde(default)]
    load: Load,
    #[serde(default)]
    sources: Vec<String>,
    /// A check of components.toml that what was made with this skill has to pass (ADR-SMT-052 §5).
    check: Option<String>,
}

/// How a skill reaches the brief: its text, or only its name and where to read it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Load {
    #[default]
    Full,
    Listed,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub description: String,
    pub kinds: Vec<String>,
    /// Every role it is for, those of `authors` and `judges` among them.
    pub roles: Vec<String>,
    pub authors: Vec<String>,
    pub judges: Vec<String>,
    pub paths: Vec<String>,
    pub when: Selector,
    pub load: Load,
    pub sources: Vec<String>,
    pub check: Option<String>,
    /// Everything after the front matter.
    pub body: String,
    /// The whole file, as it is.
    pub text: String,
}

impl Skill {
    /// Read a skill from the text of the file `<file_name>.md`.
    pub fn parse(file_name: &str, text: &str) -> Result<Skill> {
        let rest = text.strip_prefix("---\n").with_context(|| format!("{file_name}.md has no front matter (it must start with `---`)"))?;
        let (front, body) = rest.split_once("\n---").with_context(|| format!("{file_name}.md: the front matter does not end with `---`"))?;
        let front: Front = serde_yaml_ng::from_str(front).with_context(|| format!("{file_name}.md: front matter"))?;
        if front.name != file_name {
            bail!("{file_name}.md: `name` is `{}`; it must equal the file name", front.name);
        }
        if front.description.trim().is_empty() || front.description.contains('\n') {
            bail!("{file_name}.md: `description` must be one line");
        }
        let mut when = Selector::new();
        for (k, v) in front.when {
            let key = k.as_str().with_context(|| format!("{file_name}.md: `when` has a key that is not text"))?.to_string();
            let value: toml::Value = serde_yaml_ng::from_value(v).with_context(|| format!("{file_name}.md: `when.{key}`"))?;
            when.insert(key, value);
        }
        Ok(Skill {
            name: front.name,
            description: front.description.trim().to_string(),
            kinds: front.for_.kinds,
            roles: [front.for_.roles, front.for_.authors.clone(), front.for_.judges.clone()].concat(),
            authors: front.for_.authors,
            judges: front.for_.judges,
            paths: front.for_.paths,
            when,
            load: front.load,
            sources: front.sources,
            check: front.check,
            body: body.trim_start_matches(['\n', '-']).trim_start().to_string(),
            text: text.to_string(),
        })
    }

    /// The section that this reader does not get (ADR-SMT-052 §4): an author not `Judge by`, a judge not `Steps` if there is a
    /// `Judge by` in its place. What stands under other headings goes to both. The role decides if `for` says so, or else the step.
    pub fn kept_from(&self, c: &Step) -> Option<&'static str> {
        section(&self.body, JUDGE_BY)?;
        let has = |l: &[String]| l.iter().any(|r| r == "*" || r == c.role);
        let judge = match (has(&self.authors), has(&self.judges)) {
            (true, false) => Some(false),
            (false, true) => Some(true),
            _ => c.judges,
        };
        judge.map(|j| if j { STEPS } else { JUDGE_BY })
    }

    /// The skill as this reader gets it.
    pub fn read_by(&self, c: &Step) -> Skill {
        let mut s = self.clone();
        if let Some(h) = self.kept_from(c) {
            s.body = without(&self.body, h);
            s.text = without(&self.text, h);
        }
        s
    }

    /// Where the skill is, relative to the repository.
    pub fn path(&self) -> String {
        format!("{DIR}/{}.md", self.name)
    }
}

/// Where the section with this heading is: its heading and all up to the next of its level. What looks like a heading in a
/// block of code is none.
fn section(text: &str, heading: &str) -> Option<std::ops::Range<usize>> {
    let (mut at, mut code, mut start) = (0, false, None);
    for l in text.split_inclusive('\n') {
        let t = l.trim_end();
        if t.starts_with("```") {
            code = !code;
        } else if !code && t.starts_with("## ") {
            match start {
                Some(s) => return Some(s..at),
                None if t == heading => start = Some(at),
                None => {}
            }
        }
        at += l.len();
    }
    start.map(|s| s..text.len())
}

fn without(text: &str, heading: &str) -> String {
    match section(text, heading) {
        Some(r) => format!("{}{}", &text[..r.start], &text[r.end..]),
        None => text.to_string(),
    }
}

/// Every skill of the product, in name order. A skill that does not parse is an error naming it.
pub fn load(root: &Path) -> Result<Vec<Skill>> {
    let dir = root.join(DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else { return Ok(vec![]) };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "md")).collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let name = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        out.push(Skill::parse(&name, &std::fs::read_to_string(&f)?)?);
    }
    Ok(out)
}

/// What a step is, for choosing its skills.
#[derive(Debug, Clone, Default)]
pub struct Step<'a> {
    pub kind: &'a str,
    pub role: &'a str,
    /// The paths the item may write (its `writes`, or its kind's writable paths).
    pub paths: &'a [String],
    /// The walk's facts (ADR-SMT-029), for a skill's `when`.
    pub facts: Option<&'a Value>,
    /// Whether it judges what another has made; none where neither is so, as for an answer to a question.
    pub judges: Option<bool>,
}

/// The literal front of a glob: `stack/modules/**` is `stack/modules/`.
fn literal_front(glob: &str) -> &str {
    glob.find(['*', '?', '[', '{']).map_or(glob, |i| &glob[..i])
}

/// Whether two path globs can name the same file: one's literal front starts the other's.
pub(crate) fn overlap(a: &str, b: &str) -> bool {
    let (a, b) = (literal_front(a), literal_front(b));
    a.starts_with(b) || b.starts_with(a)
}

impl Skill {
    /// Why a step gets this skill, in words; none when it does not.
    pub fn why(&self, c: &Step, named: &[String]) -> Option<String> {
        if named.contains(&self.name) && !self.applies(c) {
            return Some("a variant of the step names it".into());
        }
        if !self.applies(c) {
            return None;
        }
        let by = if let Some(r) = self.roles.iter().find(|r| *r == "*" || *r == c.role) {
            if r == "*" { "for every role".into() } else { format!("for the role `{r}`") }
        } else if let Some(k) = self.kinds.iter().find(|k| *k == "*" || *k == c.kind) {
            if k == "*" { "for every kind of work".into() } else { format!("for the kind `{k}`") }
        } else {
            let p = self.paths.iter().find(|p| c.paths.iter().any(|q| overlap(p, q))).map(String::as_str).unwrap_or_default();
            format!("for the path `{p}`, which the item may write")
        };
        Some(if self.when.is_empty() { by } else { format!("{by}, as the situation is now") })
    }

    /// Whether Hobsmith gives this skill to a step: any of `for` matches, and `when`, if there is
    /// one, matches the facts.
    pub fn applies(&self, c: &Step) -> bool {
        self.fits(c) && (self.when.is_empty() || c.facts.is_some_and(|f| crate::workflow::matches(&self.when, f)))
    }

    /// Whether it is meant for such a step, whatever the situation.
    pub fn fits(&self, c: &Step) -> bool {
        self.kinds.iter().any(|k| k == "*" || k == c.kind) || self.roles.iter().any(|r| r == "*" || r == c.role) || self.paths.iter().any(|p| c.paths.iter().any(|q| overlap(p, q)))
    }
}

/// The skills for a step, in name order, with those a node variant names.
pub fn choose<'a>(all: &'a [Skill], c: &Step, named: &[String]) -> Vec<&'a Skill> {
    let mut out: Vec<&Skill> = all.iter().filter(|s| s.applies(c) || named.contains(&s.name)).collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

/// The skills a step gets, ready for its brief.
#[derive(Debug, Clone, Default)]
pub struct Given {
    /// The text of the `{{skills}}` placeholder; empty when there are none.
    pub text: String,
    /// The names of every skill given, in full or listed.
    pub names: Vec<String>,
    /// Skills to copy into the workspace under [`WORKSPACE_DIR`]: (name, whole file).
    pub files: Vec<(String, String)>,
    /// What was left out of the text for want of room.
    pub notice: Option<String>,
    /// The checks that the skills bring, for what is made with them.
    pub checks: Vec<String>,
}

/// Put `skills` into the text of a brief of at most `budget` characters for skills: `full` skills
/// whole while they fit, the others by name, description and path.
pub fn give(skills: &[&Skill], budget: usize) -> Given {
    if skills.is_empty() {
        return Given::default();
    }
    let (mut full, mut listed, mut used) = (Vec::new(), Vec::new(), 0usize);
    let mut squeezed = Vec::new();
    for s in skills {
        if s.load == Load::Full && used + s.body.len() <= budget {
            used += s.body.len();
            full.push(*s);
        } else {
            if s.load == Load::Full {
                squeezed.push(s.name.clone());
            }
            listed.push(*s);
        }
    }
    let mut text = String::from("## Skills of this product\n\nThese condense how the product does things, and point to the model's elements they come from. Where one disagrees with the model, the model wins.\n");
    for s in &full {
        text.push_str(&format!("\n### {}: {}\n\n{}\n", s.name, s.description, s.body.trim_end()));
    }
    if !listed.is_empty() {
        text.push_str(&format!("\nSkills to read when you need them, copied into `{WORKSPACE_DIR}/`:\n"));
        for s in &listed {
            text.push_str(&format!("- `{}`: {} (`{WORKSPACE_DIR}/{}.md`)\n", s.name, s.description, s.name));
        }
    }
    Given {
        text,
        names: skills.iter().map(|s| s.name.clone()).collect(),
        files: listed.iter().map(|s| (s.name.clone(), s.text.clone())).collect(),
        checks: skills.iter().filter_map(|s| s.check.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect(),
        notice: (!squeezed.is_empty()).then(|| format!("skills listed instead of written out, for want of room in the brief: {}", squeezed.join(", "))),
    }
}

impl Given {
    /// Copy the skills the agent may read into its workspace.
    pub fn write_to(&self, workspace: &Path) -> Result<()> {
        if self.files.is_empty() {
            return Ok(());
        }
        let dir = workspace.join(WORKSPACE_DIR);
        std::fs::create_dir_all(&dir)?;
        for (name, text) in &self.files {
            std::fs::write(dir.join(format!("{name}.md")), text)?;
        }
        Ok(())
    }

    /// What a brief's version covers beside its template: the text of every skill given (ADR-SMT-024 §2).
    pub fn version_text(&self) -> &str {
        &self.text
    }
}

/// How many characters of skills a profile's brief may hold: half of its share of the context, at
/// four characters a token, since the template, the item and the findings need the rest.
pub fn budget_chars(context_budget: u64, brief_share: f64) -> usize {
    (context_budget as f64 * brief_share * 4.0 / 2.0) as usize
}

/// A lesson an agent proposes for a skill.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Lesson {
    pub skill: String,
    pub text: String,
}

/// The `lessons` of a result file: `[{"skill": "...", "text": "..."}]`; entries without both are left out.
pub fn read_lessons(result: &Value) -> Vec<Lesson> {
    result
        .get("lessons")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|l| {
            let (skill, text) = (l.get("skill")?.as_str()?.trim(), l.get("text")?.as_str()?.trim());
            (!skill.is_empty() && !text.is_empty()).then(|| Lesson { skill: skill.into(), text: text.split_whitespace().collect::<Vec<_>>().join(" ") })
        })
        .collect()
}

/// The lessons as the reviewer sees them, numbered from 1.
pub fn lessons_text(lessons: &[Lesson]) -> String {
    if lessons.is_empty() {
        return "none".into();
    }
    lessons.iter().enumerate().map(|(i, l)| format!("{}. [{}] {}", i + 1, l.skill, l.text)).collect::<Vec<_>>().join("\n")
}

/// The lessons the review keeps: its `lessons` lists `{"n": 1, "verdict": "keep" | "drop", "reason": "..."}`
/// by the number of [`lessons_text`]. A lesson it does not list is not kept.
pub fn kept(lessons: &[Lesson], review: &Value) -> Vec<Lesson> {
    let judged: Vec<&Value> = review.get("lessons").and_then(Value::as_array).into_iter().flatten().collect();
    lessons
        .iter()
        .enumerate()
        .filter(|(i, _)| judged.iter().any(|j| j.get("n").and_then(Value::as_u64) == Some(*i as u64 + 1) && j.get("verdict").and_then(Value::as_str).map(str::trim) == Some("keep")))
        .map(|(_, l)| l.clone())
        .collect()
}

/// Append kept lessons to their skills under `root`, each as `- (<item>) <text>` at the end of the
/// skill's `Lessons` section (added if it has none). Returns the lessons whose skill does not exist.
pub fn append_lessons(root: &Path, item: &str, lessons: &[Lesson]) -> Result<Vec<Lesson>> {
    let mut unknown = Vec::new();
    for l in lessons {
        let path = root.join(DIR).join(format!("{}.md", l.skill));
        let Ok(text) = std::fs::read_to_string(&path) else {
            unknown.push(l.clone());
            continue;
        };
        let line = format!("- ({item}) {}", l.text);
        if text.lines().any(|x| x.trim() == line) {
            continue;
        }
        let mut lines: Vec<&str> = text.lines().collect();
        match lines.iter().position(|x| x.trim_end() == LESSONS) {
            Some(i) => {
                let end = lines[i + 1..].iter().position(|x| x.starts_with("## ")).map_or(lines.len(), |p| i + 1 + p);
                let mut at = end;
                while at > i + 1 && lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                lines.insert(at, &line);
                let mut out = lines.join("\n");
                out.push('\n');
                std::fs::write(&path, out)?;
            }
            None => {
                let mut out = text.trim_end().to_string();
                out.push_str(&format!("\n\n{LESSONS}\n\n{line}\n"));
                std::fs::write(&path, out)?;
            }
        }
    }
    Ok(unknown)
}

/// What is wrong with the product's skills, for `hobsmith check`: files that do not parse, `for` that
/// names a kind or role that does not exist.
pub fn problems(root: &Path, kinds: &[String], roles: &[String]) -> Vec<String> {
    let dir = root.join(DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else { return vec![] };
    let mut files: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "md")).collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let name = f.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        let text = match std::fs::read_to_string(&f) {
            Ok(t) => t,
            Err(e) => {
                out.push(format!("{DIR}/{name}.md: {e}"));
                continue;
            }
        };
        match Skill::parse(&name, &text) {
            Err(e) => out.push(format!("{DIR}/{e:#}")),
            Ok(s) => {
                for k in s.kinds.iter().filter(|k| *k != "*" && !kinds.contains(k)) {
                    out.push(format!("{}: `for.kinds` names `{k}`, which is not a kind", s.path()));
                }
                for r in s.roles.iter().filter(|r| *r != "*" && !roles.contains(r)) {
                    out.push(format!("{}: `for` names `{r}`, which is not a role", s.path()));
                }
                for p in &s.paths {
                    if let Err(e) = globset::Glob::new(p) {
                        out.push(format!("{}: `for.paths` pattern `{p}`: {e}", s.path()));
                    }
                }
                if !s.judges.is_empty() && section(&s.body, JUDGE_BY).is_none() {
                    out.push(format!("{}: `for.judges` names who judges by it, and it has no section `{JUDGE_BY}`", s.path()));
                }
                if s.kinds.is_empty() && s.roles.is_empty() && s.paths.is_empty() {
                    out.push(format!("{}: `for` is empty, so only a node variant can give it", s.path()));
                }
                match crate::brief::uses(&s.text) {
                    Err(e) => out.push(format!("{}: {e:#}", s.path())),
                    Ok((sels, _)) => {
                        for f in sels.iter().flat_map(|x| crate::workflow::unknown_selector_facts(x)) {
                            out.push(format!("{}: a `{{{{#when}}}}` section names `{f}`, which is not a fact of the walk", s.path()));
                        }
                    }
                }
                for f in crate::workflow::unknown_selector_facts(&s.when) {
                    out.push(format!("{}: `when` names `{f}`, which is not a fact of the walk", s.path()));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_author_and_a_judge_read_one_skill_each_for_their_task() {
        let text = "---\nname: two\ndescription: d\nfor:\n  authors: [writer]\n  judges: [editor]\n---\n\n## Rules\n\nR.\n\n## Steps\n\nS.\n\n```\n## Judge by\n```\n\n## Judge by\n\nJ.\n\n## Lessons\n\n- (PI-1) L.\n";
        let s = Skill::parse("two", text).unwrap();
        let read = |role, judges| s.read_by(&Step { role, judges, ..Step::default() }).body;
        let (a, j) = (read("writer", Some(false)), read("editor", Some(true)));
        assert!(a.contains("S.") && a.contains("```\n## Judge by\n```") && !a.contains("J."), "a heading in code is none: {a}");
        assert!(j.contains("J.") && !j.contains("S."), "{j}");
        for r in [&a, &j] {
            assert!(r.contains("R.") && r.contains("(PI-1) L."), "{r}");
        }
        assert_eq!(read("writer", Some(true)), a, "`for` says who is which, whatever the step does");
        assert_eq!(read("tester", Some(true)), j, "or else the step decides");
        assert_eq!(read("tester", None), s.body, "who answers a question gets all of it");
        assert!(s.applies(&Step { role: "editor", ..Step::default() }) && !s.applies(&Step { role: "tester", ..Step::default() }));
        let plain = Skill::parse("p", "---\nname: p\ndescription: d\nfor:\n  roles: [editor]\n---\n\n## Steps\n\nS.\n").unwrap();
        assert_eq!(plain.read_by(&Step { role: "editor", judges: Some(true), ..Step::default() }).body, plain.body, "without `Judge by` all is as before");
    }

    const SKILL: &str = "---\nname: bsw-module\ndescription: How a module is laid out\nfor:\n  kinds: [code]\n  paths: [\"stack/modules/**\"]\nwhen:\n  verdict: revise\nload: full\nsources: [ADR-EX-005]\n---\n\n## Steps\n\nWrite small steps.\n\n## Lessons\n\n- (PI-1) End every file with a newline.\n\n## Other\n";

    #[test]
    fn a_skill_is_read_and_chosen_by_what_the_step_is() {
        let s = Skill::parse("bsw-module", SKILL).unwrap();
        assert_eq!((s.kinds.as_slice(), s.load, s.sources.as_slice()), (&["code".to_string()][..], Load::Full, &["ADR-EX-005".to_string()][..]));
        assert!(s.body.starts_with("## Steps"), "{}", s.body);
        assert!(Skill::parse("other", SKILL).unwrap_err().to_string().contains("must equal the file name"));
        assert!(Skill::parse("x", "no front matter").is_err());
        let facts = json!({"verdict": "revise"});
        let c = |kind, paths: &'static [String], facts| Step { kind, role: "author", paths, facts, judges: None };
        // The kind matches, and `when` matches the facts.
        assert!(s.applies(&c("code", &[], Some(&facts))));
        // `when` does not match, or there are no facts.
        let pass = json!({"verdict": "pass"});
        assert!(!s.applies(&c("code", &[], Some(&pass))));
        assert!(!s.applies(&c("code", &[], None)));
        // A path that meets the skill's paths matches in place of the kind.
        let scope: &'static [String] = Box::leak(vec!["stack/modules/Os/**".to_string()].into_boxed_slice());
        assert!(s.applies(&c("model-work", scope, Some(&facts))));
        let far: &'static [String] = Box::leak(vec!["configurator/**".to_string()].into_boxed_slice());
        assert!(!s.applies(&c("model-work", far, Some(&facts))));
    }

    #[test]
    fn skills_are_written_out_while_they_fit_and_listed_after() {
        let big = format!("---\nname: big\ndescription: Large\nfor:\n  kinds: [code]\n---\n\n{}\n", "x".repeat(300));
        let rare = "---\nname: rare\ndescription: Seldom needed\nfor:\n  kinds: [code]\nload: listed\n---\n\nBody of rare.\n";
        let (a, b, c) = (Skill::parse("bsw-module", &SKILL.replace("when:\n  verdict: revise\n", "")).unwrap(), Skill::parse("big", &big).unwrap(), Skill::parse("rare", rare).unwrap());
        let all = [a, b, c];
        let chosen = choose(&all, &Step { kind: "code", role: "author", paths: &[], facts: None, judges: None }, &[]);
        assert_eq!(chosen.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["big", "bsw-module", "rare"]);
        let g = give(&chosen, 350);
        assert!(g.text.contains("### big: Large") && !g.text.contains("### bsw-module"), "{}", g.text);
        assert!(g.text.contains("- `bsw-module`: How a module is laid out") && g.text.contains("- `rare`: Seldom needed"), "{}", g.text);
        assert!(!g.text.contains("Body of rare"));
        assert_eq!(g.names, ["big", "bsw-module", "rare"]);
        assert_eq!(g.files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["bsw-module", "rare"]);
        assert!(g.notice.unwrap().contains("bsw-module"));
        let roomy = give(&chosen, 100_000);
        assert!(roomy.text.contains("### bsw-module") && roomy.notice.is_none() && roomy.files.len() == 1);
        // A named skill is given though `for` does not match.
        let named = choose(&all, &Step { kind: "other", ..Step::default() }, &["rare".to_string()]);
        assert_eq!(named.len(), 1);
        assert!(give(&[], 100).text.is_empty());
    }

    #[test]
    fn lessons_are_judged_by_number_and_appended_to_the_lessons_section() {
        let result = json!({"lessons": [{"skill": "bsw-module", "text": "Run the tests\n under both compilers."}, {"skill": "missing", "text": "Gone."}, {"skill": "bsw-module", "text": "  "}, {"text": "no skill"}]});
        let ls = read_lessons(&result);
        assert_eq!(ls.len(), 2);
        assert_eq!(ls[0].text, "Run the tests under both compilers.");
        assert_eq!(lessons_text(&ls), "1. [bsw-module] Run the tests under both compilers.\n2. [missing] Gone.");
        let review = json!({"lessons": [{"n": 1, "verdict": "keep", "reason": "true"}, {"n": 2, "verdict": "drop"}]});
        let k = kept(&ls, &review);
        assert_eq!(k, vec![ls[0].clone()]);
        assert!(kept(&ls, &json!({})).is_empty());
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join(DIR)).unwrap();
        std::fs::write(d.path().join(DIR).join("bsw-module.md"), SKILL).unwrap();
        let unknown = append_lessons(d.path(), "PI-9", &[ls[0].clone(), ls[1].clone()]).unwrap();
        assert_eq!(unknown, vec![ls[1].clone()]);
        let after = std::fs::read_to_string(d.path().join(DIR).join("bsw-module.md")).unwrap();
        assert!(after.contains("- (PI-1) End every file with a newline.\n- (PI-9) Run the tests under both compilers.\n\n## Other"), "{after}");
        // Appending the same lesson again changes nothing; a skill without the section gets one.
        append_lessons(d.path(), "PI-9", &[ls[0].clone()]).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join(DIR).join("bsw-module.md")).unwrap(), after);
        std::fs::write(d.path().join(DIR).join("plain.md"), "---\nname: plain\ndescription: d\nfor:\n  kinds: [code]\n---\n\nBody.\n").unwrap();
        append_lessons(d.path(), "PI-9", &[Lesson { skill: "plain".into(), text: "T.".into() }]).unwrap();
        assert!(std::fs::read_to_string(d.path().join(DIR).join("plain.md")).unwrap().ends_with("Body.\n\n## Lessons\n\n- (PI-9) T.\n"));
        // `hobsmith check` finds a skill for a kind that is not there.
        let p = problems(d.path(), &["model-work".to_string()], &[]);
        assert!(p.iter().any(|m| m.contains("`for.kinds` names `code`")), "{p:?}");
    }
}
