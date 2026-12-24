//! The manual (ADR-SMT-032): `hobsmith guide` prints what an LLM needs to learn the tool, its files
//! and its commands. Written topics are Markdown files of `defaults/guide/`; the others are built
//! from the command definitions, the constants the code checks configurations against and the
//! shipped default files. Tests compare the manual with the code.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Command;

/// One topic of the manual.
pub struct Topic {
    pub name: &'static str,
    pub summary: &'static str,
    pub text: String,
}

/// The written topics, in reading order: (name, what it is for, text).
const WRITTEN: &[(&str, &str, &str)] = &[
    ("overview", "what Hobsmith is, its concepts, the life of a work item, where everything lives", include_str!("../defaults/guide/overview.md")),
    ("files", "every configuration file with its keys: project, components, kinds, profiles, local", include_str!("../defaults/guide/files.md")),
    ("workflows", "the graph a kind walks: nodes, verdicts, edges, limits, actions, planning graphs", include_str!("../defaults/guide/workflows.md")),
    ("content", "what an agent is told: placeholders, result files, facts, selectors, variants, sections, outputs", include_str!("../defaults/guide/content.md")),
    ("skills", "skill files, how they are chosen, lessons", include_str!("../defaults/guide/skills.md")),
    ("plugins", "events from outside and actions there: writing, enabling and using a plugin", include_str!("../defaults/guide/plugins.md")),
    ("extending", "all the ways to add to Hobsmith from outside: what each is for, what it gets and answers", include_str!("../defaults/guide/extending.md")),
    ("operating", "running, watching and deciding; the state folder; outages; what to do when something stops", include_str!("../defaults/guide/operating.md")),
    ("setup", "a procedure for an LLM that helps a person configure a product", include_str!("../defaults/guide/setup.md")),
];

/// The topics, written and generated, in reading order.
pub fn topics(cli: &Command) -> Vec<Topic> {
    let mut out: Vec<Topic> = WRITTEN.iter().map(|(name, summary, text)| Topic { name, summary, text: text.to_string() }).collect();
    out.push(Topic { name: "cli", summary: "every command and option, from the command definitions", text: cli_topic(cli) });
    out.push(Topic { name: "reference", summary: "the actions, facts, verdicts and decisions the code knows, from its own tables", text: reference_topic() });
    out.push(Topic { name: "examples", summary: "the default files `hobsmith init` writes, in full", text: examples_topic() });
    out
}

/// The list of topics and how to load them.
pub fn index(cli: &Command) -> String {
    let mut s = String::from("# Hobsmith manual\n\nHobsmith orchestrates AI agents that build a product from its Syscribe model. This manual is for a person or an LLM learning it.\n\n");
    s.push_str("Load a topic with `hobsmith guide <topic>`, the whole manual with `hobsmith guide all`, or write files for an LLM with `hobsmith guide --out <dir>`.\n\n| Topic | Holds |\n|---|---|\n");
    for t in topics(cli) {
        s.push_str(&format!("| `{}` | {} |\n", t.name, t.summary));
    }
    s.push_str("\nTo configure a product, read `overview`, `files`, `workflows`, `content` and `examples`, then follow `setup`.\n");
    s
}

/// The whole manual, topics in reading order.
pub fn manual(cli: &Command) -> String {
    let mut s = format!("# Hobsmith manual (version {})\n\n", env!("CARGO_PKG_VERSION"));
    for t in topics(cli) {
        s.push_str(&format!("\n\n---\n\n<!-- topic: {} -->\n\n{}\n", t.name, t.text.trim_end()));
    }
    s
}

/// One topic by name, or an error that lists the names.
pub fn topic(cli: &Command, name: &str) -> Result<String> {
    let all = topics(cli);
    all.iter().find(|t| t.name == name).map(|t| t.text.clone()).with_context(|| format!("no topic `{name}`; topics: {}", all.iter().map(|t| t.name).collect::<Vec<_>>().join(", ")))
}

/// The skill file for Claude Code that points at the manual.
pub fn skill_file(cli: &Command) -> String {
    let mut s = String::from("---\nname: hobsmith\ndescription: Use when configuring, operating or debugging Hobsmith, the orchestrator that drives AI agents against a product's Syscribe model: its hobsmith/ configuration files, workflow graphs, templates, skills, the hobsmith command, and setting up a new product.\n---\n\n");
    s.push_str("# Hobsmith\n\nThe manual of the installed Hobsmith is built into it. Do not rely on memory: load the topic you need.\n\n");
    s.push_str("- `hobsmith guide` lists the topics. `hobsmith guide <topic>` prints one. `hobsmith guide all` prints everything.\n");
    s.push_str("- `hobsmith check` validates a configuration; run it after every edit.\n- The same text is in `hobsmith-manual.md` and one file for each topic, beside this file.\n\n| Topic | Holds |\n|---|---|\n");
    for t in topics(cli) {
        s.push_str(&format!("| `{}` | {} |\n", t.name, t.summary));
    }
    s.push_str("\nTo help someone set up a product, read `overview`, `files`, `workflows`, `content` and `examples`, then follow `setup` step by step.\n");
    s
}

/// Write the manual as files under `dir`: `SKILL.md`, `hobsmith-manual.md` and `<topic>.md` for each topic.
pub fn write_to(dir: &Path, cli: &Command) -> Result<Vec<PathBuf>> {
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let mut written = Vec::new();
    let mut put = |name: String, text: String| -> Result<()> {
        let p = dir.join(name);
        std::fs::write(&p, text).with_context(|| format!("writing {}", p.display()))?;
        written.push(p);
        Ok(())
    };
    put("SKILL.md".into(), skill_file(cli))?;
    put("hobsmith-manual.md".into(), manual(cli))?;
    for t in topics(cli) {
        put(format!("{}.md", t.name), t.text)?;
    }
    Ok(written)
}

/// Every command and option, from the command definitions.
fn cli_topic(cli: &Command) -> String {
    let mut root = cli.clone();
    root.build();
    let mut s = String::from("# Command reference\n\nGenerated from the command definitions of this version.\n\n");
    let mut top = root.clone();
    let help = strip_ansi(&top.render_long_help().to_string());
    s.push_str(&format!("## `{}`\n\n```text\n{help}\n```\n", root.get_name()));
    for sub in root.get_subcommands().filter(|c| !c.is_hide_set() && c.get_name() != "help") {
        let name = sub.get_name().to_string();
        let mut sub = sub.clone();
        let help = strip_ansi(&sub.render_long_help().to_string());
        s.push_str(&format!("\n## `{} {name}`\n\n```text\n{help}\n```\n", root.get_name()));
    }
    s.push_str("\nExit codes: 0 success; `hobsmith status` gives 1 when the driver is stalled and 2 when something waits on a person; other failures are non-zero with a message on standard error.\n");
    s
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            for d in chars.by_ref() {
                if d.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out.trim_end().to_string()
}

/// The lists the code checks configurations against.
fn reference_topic() -> String {
    use crate::workflow::{ACTIONS, FACTS, PERSON, PLAN_ACTIONS, RESERVED_VERDICTS};
    let list = |items: &[&str]| items.iter().map(|i| format!("- `{i}`\n")).collect::<String>();
    let mut s = String::from("# Reference tables\n\nGenerated from the tables the code checks configurations against.\n\n");
    s.push_str(&format!("## Built-in actions\n\nA node's `action` names one of these (see `workflows` for what each does):\n\n{}\n", list(ACTIONS)));
    s.push_str(&format!("A planning graph may use only: {}.\n\n", PLAN_ACTIONS.iter().map(|a| format!("`{a}`")).collect::<Vec<_>>().join(", ")));
    s.push_str(&format!("## Facts a selector may name\n\n{}\n", list(FACTS)));
    s.push_str(&format!("## Queries a gap rule may name\n\n{}\n", list(crate::gaps::QUERIES)));
    s.push_str(&format!("## Actions of a task\n\n{}\n", list(crate::task::ACTIONS)));
    s.push_str(&format!("## Verdicts Hobsmith reserves\n\n{}\nEvery graph has a node named `{PERSON}` that asks the owner; an agent that may not change files may always give `owner` and `defer`.\n\n", list(RESERVED_VERDICTS)));
    s.push_str(&format!("## Decisions an owner may reserve\n\n`[owner] reserved` lists any of:\n\n{}\n", list(&crate::config::OwnerSettings::DECISIONS)));
    s.push_str("## Judging verdicts of a review\n\n`pass` (nothing blocking), `revise` (a blocking finding the author can fix), `owner` (the item or an ADR is unclear, or the choice is the owner's). A finding's severity is `blocking`, `minor` or `nit`; a `blocking` finding means the result must not be merged with it.\n");
    s
}

/// The default files `hobsmith init` writes.
fn examples_topic() -> String {
    let mut s = String::from("# Examples: the files `hobsmith init` writes\n\nThese are the defaults, in full, with `{{name}}` and `{{prefix}}` replaced by `init`'s arguments. Start from them.\n");
    for (path, text) in crate::init::FILES {
        let lang = match Path::new(path).extension().and_then(|e| e.to_str()) {
            Some("toml") => "toml",
            Some("md") => "markdown",
            Some("sh") => "sh",
            _ => "text",
        };
        // A fence must be longer than any run of backticks inside the text.
        let fence = "`".repeat((longest_backtick_run(text) + 1).max(3));
        s.push_str(&format!("\n## `{path}`\n\n{fence}{lang}\n{}\n{fence}\n", text.trim_end()));
    }
    s
}

fn longest_backtick_run(s: &str) -> usize {
    let (mut best, mut run) = (0, 0);
    for c in s.chars() {
        if c == '`' {
            run += 1;
            best = best.max(run);
        } else {
            run = 0;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// The command definitions, as `main.rs` has them, for the tests of the library.
    fn cli() -> Command {
        Command::new("hobsmith").subcommand(Command::new("init").about("Create the layout")).subcommand(Command::new("check").about("Check")).subcommand(Command::new("hidden").hide(true))
    }

    /// The words of a text: runs of letters, digits, `_`, `-` and `.`.
    fn words(text: &str) -> BTreeSet<String> {
        text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '.')).filter(|w| !w.is_empty()).map(str::to_string).collect()
    }

    fn written() -> String {
        WRITTEN.iter().map(|t| t.2).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn every_topic_is_listed_and_loadable() {
        let c = cli();
        let all = topics(&c);
        assert_eq!(all.len(), WRITTEN.len() + 3);
        for t in &all {
            assert!(index(&c).contains(&format!("`{}`", t.name)));
            assert!(topic(&c, t.name).unwrap().len() > 200, "{} is nearly empty", t.name);
        }
        assert!(topic(&c, "nope").unwrap_err().to_string().contains("overview"));
        // The generated command reference lists the real commands and leaves out hidden ones.
        let cli_text = topic(&c, "cli").unwrap();
        assert!(cli_text.contains("## `hobsmith init`") && cli_text.contains("## `hobsmith check`") && !cli_text.contains("hidden"));
    }

    #[test]
    fn the_manual_names_everything_the_code_checks_a_configuration_against() {
        let m = manual(&cli());
        for a in crate::workflow::ACTIONS.iter().chain(crate::workflow::PLAN_ACTIONS) {
            assert!(m.contains(a), "the manual does not name the action {a}");
        }
        for f in crate::workflow::FACTS.iter().chain(crate::workflow::RESERVED_VERDICTS) {
            assert!(words(&written()).contains(*f), "the written topics do not describe `{f}`");
        }
        for d in crate::config::OwnerSettings::DECISIONS {
            assert!(written().contains(d), "the written topics do not describe the owner decision {d}");
        }
        for sandbox in ["bwrap", "ecosystem", "none"] {
            assert!(written().contains(&format!("\"{sandbox}\"")), "sandbox {sandbox} is not described");
        }
    }

    /// The names of `values.insert("name", ...)` in a source text.
    fn placeholders_in(src: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let mut rest = src;
        while let Some(i) = rest.find("values.insert(\"") {
            let after = &rest[i + 15..];
            if let Some(end) = after.find('"') {
                out.insert(after[..end].to_string());
            }
            rest = &rest[i + 15..];
        }
        out
    }

    #[test]
    fn every_placeholder_a_brief_may_use_is_described() {
        let found = placeholders_in(&format!("{}{}", include_str!("drive.rs"), include_str!("run.rs")));
        assert!(found.len() > 15, "found too few placeholders: {found:?}");
        let text = written();
        for p in found {
            assert!(text.contains(&format!("`{p}`")) || text.contains(&format!("{{{{{p}}}}}")), "the manual does not describe the placeholder {p}");
        }
    }

    /// The names of the `pub` fields of the structs in a source text.
    fn fields_in(src: &str) -> BTreeSet<String> {
        src.lines()
            .filter_map(|l| l.strip_prefix("    pub "))
            .filter_map(|l| l.split_once(':'))
            .map(|(n, _)| n.trim().trim_start_matches("r#").to_string())
            .filter(|n| !n.contains(' ') && !n.contains('('))
            .collect()
    }

    #[test]
    fn every_configuration_key_is_described() {
        // Fields that are not settings: results of loading, the record of a problem, a record of the variants chosen.
        let not_settings = ["root", "project", "components", "kinds", "profiles", "plugins", "file", "message", "label"];
        let w = words(&written());
        let mut missing = Vec::new();
        for src in [include_str!("config.rs"), include_str!("workflow.rs"), include_str!("local.rs")] {
            for f in fields_in(src) {
                if !not_settings.contains(&f.as_str()) && !w.contains(&f) {
                    missing.push(f);
                }
            }
        }
        assert!(missing.is_empty(), "configuration keys the manual does not describe: {missing:?}");
    }

    /// The fenced blocks of a language in a Markdown text.
    fn blocks<'a>(text: &'a str, lang: &str) -> Vec<&'a str> {
        let open = format!("```{lang}\n");
        let mut out = Vec::new();
        let mut rest = text;
        while let Some(i) = rest.find(&open) {
            let body = &rest[i + open.len()..];
            let end = body.find("\n```").expect("a fenced block that does not close");
            out.push(&body[..end]);
            rest = &body[end + 4..];
        }
        out
    }

    #[test]
    fn every_toml_block_parses_and_a_marked_block_is_read_by_hobsmith_itself() {
        let mut marked = 0;
        for (name, _, text) in WRITTEN {
            for b in blocks(text, "toml") {
                if let Err(e) = toml::from_str::<toml::Value>(b) {
                    panic!("a toml block of `{name}` does not parse: {e}\n{b}");
                }
                match b.lines().next().and_then(|l| l.strip_prefix("# check: ")) {
                    Some("project") => drop(toml::from_str::<crate::config::Project>(b).unwrap_or_else(|e| panic!("project block of `{name}`: {e}"))),
                    Some("components") => drop(toml::from_str::<crate::config::Components>(b).unwrap_or_else(|e| panic!("components block of `{name}`: {e}"))),
                    Some("kinds") => drop(toml::from_str::<crate::config::Kinds>(b).unwrap_or_else(|e| panic!("kinds block of `{name}`: {e}"))),
                    Some("profiles") => drop(toml::from_str::<crate::config::Profiles>(b).unwrap_or_else(|e| panic!("profiles block of `{name}`: {e}"))),
                    Some(other) => panic!("unknown check marker `{other}` in `{name}`"),
                    None => continue,
                }
                marked += 1;
            }
        }
        assert!(marked >= 5, "only {marked} blocks are checked against the real parser");
    }

    #[test]
    fn the_manual_is_written_as_files() {
        let d = tempfile::tempdir().unwrap();
        let files = write_to(&d.path().join("out"), &cli()).unwrap();
        assert_eq!(files.len(), 2 + topics(&cli()).len());
        let skill = std::fs::read_to_string(d.path().join("out/SKILL.md")).unwrap();
        assert!(skill.starts_with("---\nname: hobsmith\ndescription: "), "{skill}");
        assert!(skill.contains("`hobsmith guide <topic>`"));
        assert!(std::fs::read_to_string(d.path().join("out/hobsmith-manual.md")).unwrap().contains("<!-- topic: setup -->"));
    }
}
