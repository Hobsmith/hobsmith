//! `hobsmith init`: lay down the minimum top-level repository layout (ADR-SMT-019, REQ-SMT-040).
//! Never overwrites or removes a file; reports what it added and what it left alone.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

#[derive(Debug, Default, Serialize)]
pub struct InitReport {
    pub added: Vec<String>,
    pub unchanged: Vec<String>,
}

/// The files of a new layout, with their default content. `{{name}}` and `{{prefix}}` are
/// filled in from the arguments.
pub const FILES: &[(&str, &str)] = &[
    ("hobsmith/project.toml", include_str!("../defaults/project.toml")),
    ("hobsmith/components.toml", include_str!("../defaults/components.toml")),
    ("hobsmith/kinds.toml", include_str!("../defaults/kinds.toml")),
    ("hobsmith/profiles.toml", include_str!("../defaults/profiles.toml")),
    ("hobsmith/templates/plan.md", include_str!("../defaults/templates/plan.md")),
    ("hobsmith/templates/task.md", include_str!("../defaults/templates/task.md")),
    ("hobsmith/templates/sources.md", include_str!("../defaults/templates/sources.md")),
    ("hobsmith/templates/repeated.md", include_str!("../defaults/templates/repeated.md")),
    ("hobsmith/templates/check.md", include_str!("../defaults/templates/check.md")),
    ("hobsmith/templates/scout.md", include_str!("../defaults/templates/scout.md")),
    ("hobsmith/templates/model-work.md", include_str!("../defaults/templates/model-work.md")),
    ("hobsmith/templates/code.md", include_str!("../defaults/templates/code.md")),
    ("hobsmith/templates/text.md", include_str!("../defaults/templates/text.md")),
    ("hobsmith/templates/answer.md", include_str!("../defaults/templates/answer.md")),
    ("hobsmith/templates/review.md", include_str!("../defaults/templates/review.md")),
    ("hobsmith/templates/review-plan.md", include_str!("../defaults/templates/review-plan.md")),
    ("hobsmith/templates/split.md", include_str!("../defaults/templates/split.md")),
    ("hobsmith/templates/arbiter.md", include_str!("../defaults/templates/arbiter.md")),
    ("hobsmith/templates/plan-arbiter.md", include_str!("../defaults/templates/plan-arbiter.md")),
    ("hobsmith/parts/beside.md", include_str!("../defaults/parts/beside.md")),
    ("hobsmith/parts/ending.md", include_str!("../defaults/parts/ending.md")),
    ("hobsmith/skills/syscribe-model.md", include_str!("../defaults/skills/syscribe-model.md")),
    ("hobsmith/skills/result-file.md", include_str!("../defaults/skills/result-file.md")),
    ("hobsmith/skills/small-steps.md", include_str!("../defaults/skills/small-steps.md")),
    ("hobsmith/rules/failure-rules.sh", include_str!("../defaults/rules/failure-rules.sh")),
    ("hobsmith/rules/known-mistakes.sh", include_str!("../defaults/rules/known-mistakes.sh")),
    ("model/.syscribe.toml", include_str!("../defaults/syscribe.toml")),
    ("model/_index.md", "---\ntype: Package\nname: {{name}}\n---\n\nRoot package of the {{name}} model. Id prefix: `{{prefix}}`.\n"),
    ("model/Plan/_index.md", "---\ntype: Package\nname: Plan\n---\n\nGoals and work items (`PI-{{prefix}}-NNN`).\n"),
    ("model/Decisions/_index.md", "---\ntype: Package\nname: Decisions\n---\n\nArchitecture decision records (`ADR-{{prefix}}-NNN`).\n"),
    ("model/Requirements/_index.md", "---\ntype: Package\nname: Requirements\n---\n\nRequirements (`REQ-{{prefix}}-NNN`).\n"),
    ("model/Hobsmith/_index.md", include_str!("../defaults/hobsmith-package.md")),
    ("model/Hobsmith/WorkItem.md", include_str!("../defaults/WorkItem.md")),
    ("AGENTS.md", "# Map for agents\n\n- The Syscribe model in `model/` is the source of truth. Start with\n  `syscribe -m model context <PI-id>` for the work item you were given.\n- Factory configuration is in `hobsmith/`; do not change it.\n"),
];

/// A prefix for ids, made from a project's name: the first letters of its words, or of its one word.
pub fn prefix_of(name: &str) -> String {
    let words: Vec<String> = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_ascii_uppercase).collect();
    let p: String = match words.as_slice() {
        [] => String::new(),
        [one] => one.chars().take(3).collect(),
        many => many.iter().filter_map(|w| w.chars().next()).take(4).collect(),
    };
    if p.is_empty() || p.chars().next().is_some_and(|c| c.is_ascii_digit()) { format!("P{p}") } else { p }
}

/// Create the layout under `root`. `name` is the product name and `prefix` its id prefix.
pub fn init(root: &Path, name: &str, prefix: &str) -> Result<InitReport> {
    if prefix.is_empty() || !prefix.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
        anyhow::bail!("id prefix must be upper-case letters and digits, such as EX");
    }
    let mut report = InitReport::default();
    for (rel, content) in FILES {
        let path = root.join(rel);
        if path.exists() {
            report.unchanged.push((*rel).into());
            continue;
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let text = content.replace("{{name}}", name).replace("{{prefix}}", prefix);
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
        report.added.push((*rel).into());
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prefix_comes_from_the_name() {
        let of = |n: &str| prefix_of(n);
        assert_eq!([of("Demo"), of("my-web-shop"), of("a"), of("2048"), of("été 24"), of("...")], ["DEM", "MWS", "A", "P204", "T2", "P"]);
    }

    #[test]
    fn creates_layout_then_changes_nothing() {
        let t = tempfile::tempdir().unwrap();
        let r = init(t.path(), "Demo", "DM").unwrap();
        assert!(r.unchanged.is_empty());
        assert!(t.path().join("hobsmith/project.toml").is_file());
        let again = init(t.path(), "Demo", "DM").unwrap();
        assert!(again.added.is_empty());
        assert_eq!(again.unchanged.len(), FILES.len());
    }

    #[test]
    fn never_overwrites() {
        let t = tempfile::tempdir().unwrap();
        std::fs::write(t.path().join("AGENTS.md"), "mine").unwrap();
        let r = init(t.path(), "Demo", "DM").unwrap();
        assert_eq!(std::fs::read_to_string(t.path().join("AGENTS.md")).unwrap(), "mine");
        assert!(r.unchanged.contains(&"AGENTS.md".to_string()));
    }

    #[test]
    fn every_kind_is_reviewed_by_another_profile() {
        let t = tempfile::tempdir().unwrap();
        init(t.path(), "Demo", "DM").unwrap();
        let kinds = t.path().join("hobsmith/kinds.toml");
        let text = std::fs::read_to_string(&kinds).unwrap();
        let problems = |text: &str| {
            std::fs::write(&kinds, text).unwrap();
            crate::config::Config::load(t.path()).unwrap().problems().into_iter().map(|p| p.message).filter(|m| !m.contains("has no model")).collect::<Vec<_>>()
        };
        assert_eq!(problems(&text), Vec::<String>::new());
        // A judging node of the author's own profile is refused (ADR-SMT-010, 028).
        let own = problems(&text.replace("role = \"reviewer\"\nprofile = \"reviewer\"", "role = \"reviewer\"\nprofile = \"author\""));
        assert!(own.iter().any(|m| m.contains("the author's own profile")), "{own:?}");
        // A planning node that judges with the planner's own profile is refused too.
        let own_plan = problems(&text.replace("role = \"reviewer\"\nprofile = \"reviewer\"\ntemplate = \"templates/review-plan.md\"", "role = \"reviewer\"\nprofile = \"author\"\ntemplate = \"templates/review-plan.md\""));
        assert!(own_plan.iter().any(|m| m.contains("judges with the planner's own profile")), "{own_plan:?}");
        // A planned kind without a graph still needs its review (ADR-SMT-025).
        let rest = &text[text.find("[kind.model-work]").unwrap()..];
        let missing = problems(&format!("[kind.goal]\nplanner = \"author\"\ntemplate = \"templates/plan.md\"\n\n{rest}"));
        assert!(missing.iter().any(|m| m.contains("kind `goal` has no review")), "{missing:?}");
        // A driven kind's older settings are refused, with the way to the graph.
        let old = problems(&text.replace("[kind.model-work]\n", "[kind.model-work]\ngate = [\"model-valid\"]\n"));
        assert!(old.iter().any(|m| m.contains("the workflow replaces them")), "{old:?}");
        // The default graph has the failing path of ADR-SMT-026.
        let cfg = crate::config::Config::load(t.path()).unwrap();
        let w = cfg.kinds.kind["model-work"].workflow.clone().unwrap();
        assert_eq!(w.node["author"].limit.as_ref().unwrap().on, "failing");
        assert_eq!(w.next("failing", "defer").0, "split");
    }

    #[test]
    fn rejects_bad_prefix() {
        let t = tempfile::tempdir().unwrap();
        assert!(init(t.path(), "Demo", "dm").is_err());
    }

    #[test]
    fn new_layout_loads_and_only_asks_for_a_model() {
        let t = tempfile::tempdir().unwrap();
        init(t.path(), "Demo", "DM").unwrap();
        let cfg = crate::config::Config::load(t.path()).unwrap();
        let problems = cfg.problems();
        // The author's and the reviewer's models are the only things left to choose.
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems.iter().all(|p| p.message.contains("has no model")));
    }
}
