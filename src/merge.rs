//! Merging a result into the product's branch (ADR-SMT-039). When the branch moved since the result was
//! checked, the merge is made in a workspace first and the checks run on it, so that two results that
//! are each right cannot break the branch together.

use std::path::Path;

use anyhow::{Result, bail};

use crate::config::Config;
use crate::drive::checkout;
use crate::model::ModelClient;
use crate::workspace::{CheckRun, Workspace, git, run_named_checks};

/// Times the merge is made anew because the branch moved while the checks ran.
const MAX_TRIES: u32 = 3;

/// A merge that git could not make: the files in conflict.
#[derive(Debug)]
pub struct MergeConflict(pub Vec<String>);

impl std::fmt::Display for MergeConflict {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "it conflicts with the product's branch in {}", self.0.join(", "))
    }
}

impl std::error::Error for MergeConflict {}

/// A merge that git could make and that breaks the product: what failed on it.
#[derive(Debug)]
pub struct MergeBreaks(pub Vec<CheckRun>);

impl std::fmt::Display for MergeBreaks {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "together with what was merged meanwhile it fails {}", self.0.iter().map(|c| format!("`{}`", c.check)).collect::<Vec<_>>().join(", "))
    }
}

impl std::error::Error for MergeBreaks {}

/// Whether a path is Hobsmith's own bookkeeping, which no check of the product depends on: the plan's
/// items (claims, questions, statuses), and the factory's configuration with its lessons.
fn bookkeeping(cfg: &Config, path: &str) -> bool {
    let model = &cfg.project.product.model;
    path.starts_with(&format!("{model}/Plan/")) || path.starts_with(&format!("{model}/.syscribe/")) || path.starts_with("hobsmith/")
}

/// The files, bookkeeping aside, that differ between two commits.
fn moved(cfg: &Config, from: &str, to: &str) -> Result<Vec<String>> {
    Ok(git(&cfg.root, &["diff", "--name-only", "--no-renames", from, to])?.lines().filter(|p| !p.is_empty() && !bookkeeping(cfg, p)).map(str::to_string).collect())
}

/// What the product's branch holds, bookkeeping aside: the same text for the same files.
pub fn substance(cfg: &Config) -> Result<String> {
    substance_at(cfg, "HEAD")
}

/// The same for a commit.
pub fn substance_at(cfg: &Config, commit: &str) -> Result<String> {
    let all = git(&cfg.root, &["ls-tree", "-r", commit])?;
    let kept: Vec<&str> = all.lines().filter(|l| l.split_once('\t').is_none_or(|(_, p)| !bookkeeping(cfg, p))).collect();
    Ok(crate::brief::version(&kept.join("\n")))
}

/// The checks a result of this kind has to pass before it is merged: those of every group of its graph.
pub fn checks_of(cfg: &Config, kind: &str) -> Vec<String> {
    let graph = cfg.kinds.kind.get(kind).and_then(|k| crate::workflow::graph_of(cfg, k));
    let mut names: Vec<String> = Vec::new();
    for c in graph.iter().flat_map(|g| g.node.values()).flat_map(|n| n.all.iter().chain(&n.any)) {
        if !names.contains(c) {
            names.push(c.clone());
        }
    }
    names
}

fn message(branch: &str) -> String {
    format!("Merge {branch} (Hobsmith, by the workflow)")
}

fn conflicts(dir: &Path) -> Result<Vec<String>> {
    Ok(git(dir, &["diff", "--name-only", "--diff-filter=U"])?.lines().map(str::to_string).collect())
}

/// The front matter's `questions:` of an item, each with its number first and then its other lines, and the text without them. A
/// question's fields may stand in any order: Syscribe writes `id` first, and Hobsmith's own changes sort them.
fn questions_apart(text: &str) -> (Vec<Vec<String>>, String) {
    let (mut found, mut rest) = (Vec::<Vec<String>>::new(), Vec::new());
    let (mut ends, mut within, mut dash) = (0, false, None::<usize>);
    for l in text.lines() {
        ends += usize::from(l == "---");
        if ends == 1 && l == "questions:" {
            within = true;
            continue;
        }
        // The list ends with the next key, or with the front matter.
        within = within && l != "---" && (l.starts_with([' ', '-']) || l.is_empty());
        if !within {
            rest.push(l);
            continue;
        }
        let deep = l.len() - l.trim_start().len();
        let begins = l.trim_start().starts_with("- ") && dash.is_none_or(|d| d == deep);
        let at = *dash.get_or_insert(deep);
        if begins {
            found.push(vec![String::new()]);
        }
        let Some(q) = found.last_mut() else { continue };
        // Fields stand two deeper than the dash; here they get four, whatever they had.
        let field = if begins { &l[at + 2..] } else { l.get(at + 2..).unwrap_or("") };
        match field.strip_prefix("id: ") {
            Some(id) => q[0] = id.trim().to_string(),
            None => q.push(if field.is_empty() { String::new() } else { format!("    {field}") }),
        }
    }
    (found, rest.join("\n") + "\n")
}

/// Settle the conflicts of a merge in `dir` that come only of the books that Hobsmith keeps on an item: its claim, which stands beside
/// what else was added and is new after each restart, and questions, which the product's branch and a result number alike. A
/// question that only the result has gets the next number. So are the lessons that Hobsmith writes into skills. Settles what it can,
/// and gives false when a conflict is left.
pub fn settle_claims(dir: &Path, model: &str) -> Result<bool> {
    let claim = |l: &str| l.starts_with("claimedAt:") || l.starts_with("claimedBy:");
    let mut all = true;
    for f in conflicts(dir)? {
        let skill = f.starts_with(&format!("{}/", crate::skills::DIR)) && f.ends_with(".md");
        let sides = [2, 1, 3].map(|n| git(dir, &["show", &format!(":{n}:{f}")])).into_iter().collect::<Result<Vec<_>>>();
        let Ok(sides) = sides.and_then(|s| if skill || f.starts_with(&format!("{model}/Plan/")) { Ok(s) } else { anyhow::bail!("not a book of Hobsmith's") }) else {
            all = false;
            continue;
        };
        if skill {
            // Two results that were merged each brought a lesson: both stay. Only Hobsmith writes them in, and no author may change the file.
            let Some(both) = lessons_of_both(&sides) else {
                all = false;
                continue;
            };
            std::fs::write(dir.join(&f), both)?;
            git(dir, &["add", "--", &f])?;
            continue;
        }
        let said = |q: &Vec<String>| q.iter().find(|l| l.starts_with("    text:")).cloned();
        let apart: Vec<(Vec<Vec<String>>, String)> = sides.iter().map(|s| questions_apart(s)).collect();
        let mut asked = apart[0].0.clone();
        for q in &apart[2].0 {
            if !apart[0].0.iter().chain(&apart[1].0).any(|o| said(o) == said(q)) {
                let last = asked.iter().filter_map(|a| a[0].strip_prefix('Q')?.parse::<u32>().ok()).max().unwrap_or(0);
                let mut q = q.clone();
                q[0] = format!("Q{}", last + 1);
                asked.push(q);
            }
        }
        let mut list: Vec<String> = Vec::new();
        for q in &asked {
            list.push(format!("  - id: {}", q[0]));
            list.extend(q[1..].iter().cloned());
        }
        if !list.is_empty() {
            list.insert(0, "questions:".into());
        }
        let sides: Vec<String> = apart.into_iter().map(|(_, rest)| rest).collect();
        // On all three sides claim and questions are the same; then git sees the rest.
        let ours: Vec<&str> = sides[0].lines().filter(|l| claim(l)).collect();
        let temp = dir.join(".git/hobsmith-sides");
        std::fs::create_dir_all(&temp)?;
        for (n, s) in sides.iter().enumerate() {
            let mut out: Vec<&str> = Vec::new();
            let mut ends = 0;
            for l in s.lines().filter(|l| !claim(l)) {
                ends += usize::from(l == "---");
                // They stand first, away from what is added at the end.
                out.push(l);
                if ends == 1 && l == "---" {
                    out.extend(&ours);
                    out.extend(list.iter().map(String::as_str));
                }
            }
            std::fs::write(temp.join(n.to_string()), out.join("\n") + "\n")?;
        }
        let merged = git(&temp, &["merge-file", "-p", "--quiet", "0", "1", "2"]);
        let _ = std::fs::remove_dir_all(&temp);
        let Ok(merged) = merged else {
            all = false;
            continue;
        };
        std::fs::write(dir.join(&f), merged + "\n")?;
        git(dir, &["add", "--", &f])?;
    }
    Ok(all)
}

/// A skill's text on the product's branch, with the lessons that the result added at the end; none when the result changed anything else
/// in it. The sides are the branch, what both came from, and the result.
fn lessons_of_both(sides: &[String]) -> Option<String> {
    let [ours, base, theirs] = sides else { return None };
    let (was, is): (Vec<&str>, Vec<&str>) = (base.trim_end().lines().collect(), theirs.trim_end().lines().collect());
    let added: Vec<&str> = is.iter().filter(|l| !was.contains(l)).copied().collect();
    let rest: Vec<&str> = is.iter().filter(|l| !added.contains(l)).copied().collect();
    if rest != was || !added.iter().all(|l| l.starts_with("- (")) {
        return None;
    }
    let at = ours.lines().position(|l| l.trim_end() == "## Lessons")?;
    let lines: Vec<&str> = ours.trim_end().lines().collect();
    let mut end = lines[at + 1..].iter().position(|l| l.starts_with("## ")).map_or(lines.len(), |n| at + 1 + n);
    while end > at + 1 && lines[end - 1].trim().is_empty() {
        end -= 1;
    }
    let new = added.iter().filter(|l| !lines.contains(l));
    Some(lines[..end].iter().chain(new).chain(&lines[end..]).copied().collect::<Vec<_>>().join("\n") + "\n")
}

/// Merge `commit` where `dir` stands, with the message of a merge by the workflow.
fn merge_in(dir: &Path, model: &str, branch: &str, commit: &str) -> Result<()> {
    let Err(e) = git(dir, &["merge", "--quiet", "--no-ff", "--no-edit", "-m", &message(branch), commit]) else { return Ok(()) };
    if !conflicts(dir)?.is_empty() && settle_claims(dir, model)? {
        git(dir, &["commit", "--quiet", "--no-verify", "--no-edit"])?;
        return Ok(());
    }
    Err(e)
}

/// Merge a result into the product's branch as it is, without a check. The merge goes ahead when git
/// merges cleanly, and is undone on a conflict (a `MergeConflict`). The caller holds the checkout.
pub fn merge_into_product(root: &Path, model: &str, branch: &str) -> Result<()> {
    let open = git(root, &["status", "--porcelain", "--untracked-files=no"])?;
    if !open.is_empty() {
        let files: Vec<&str> = open.lines().filter_map(|l| l.trim_start().split_once(' ')).map(|(_, f)| f.trim()).collect();
        let more = files.len().saturating_sub(5);
        bail!("the product's checkout has uncommitted changes: {}{}; commit them or put them aside", files[..files.len() - more].join(", "), if more > 0 { format!(" and {more} more") } else { String::new() });
    }
    if let Err(e) = merge_in(root, model, branch, branch) {
        let files = conflicts(root)?;
        let _ = git(root, &["merge", "--abort"]);
        if !files.is_empty() {
            return Err(MergeConflict(files).into());
        }
        bail!("git could not merge it: {e:#}");
    }
    Ok(())
}

/// Merge the result on `branch`, which was checked on `base`. If the product's branch has moved since in
/// more than bookkeeping, the merge is made and checked in a workspace first, outside the lock of the
/// checkout, and the branch gets exactly what was checked. Fails with a `MergeConflict`, a `MergeBreaks`,
/// or another reason; the product's branch is then as it was. The caller does not hold the checkout.
pub fn merge_checked(cfg: &Config, client: &mut ModelClient, item: &str, branch: &str, base: &str, names: &[String], say: &mut dyn FnMut(&str)) -> Result<()> {
    let root = &cfg.root;
    let kept = format!("refs/hobsmith/merged/{item}");
    let mut checked: Option<(String, String)> = None; // the branch's commit it was made on, and the merge
    for _ in 0..=MAX_TRIES {
        let head = {
            let _checkout = checkout(client)?;
            let head = git(root, &["rev-parse", "HEAD"])?;
            // Bookkeeping since the checks does not spoil them.
            let from = checked.as_ref().map(|(on, _)| on.as_str()).unwrap_or(base);
            if names.is_empty() || moved(cfg, from, &head)?.is_empty() {
                let done = match &checked {
                    Some((on, merge)) if *on == head => git(root, &["merge", "--quiet", "--ff-only", merge]).map(|_| ()),
                    _ => merge_into_product(root, &cfg.project.product.model, branch),
                };
                let _ = git(root, &["update-ref", "-d", &kept]);
                return done;
            }
            head
        };
        say(&format!("{item}: other work was merged since its checks; checking the two together"));
        let dir = cfg.state_dir().join("work").join(format!("{item}-merged"));
        let w = Workspace::create(root, &head, &dir)?;
        let commit = git(root, &["rev-parse", branch])?;
        if let Err(e) = merge_in(&w.dir, &cfg.project.product.model, branch, &commit) {
            let files = conflicts(&w.dir)?;
            if !files.is_empty() {
                return Err(MergeConflict(files).into());
            }
            bail!("git could not merge it: {e:#}");
        }
        let merge = git(&w.dir, &["rev-parse", "HEAD"])?;
        // Everything either side changed counts as changed. A check that fails on the moved branch too is
        // not this result's doing.
        let changed: Vec<String> = git(&w.dir, &["diff", "--name-only", "--no-renames", base, &merge])?.lines().map(str::to_string).collect();
        let runs = run_named_checks(cfg, names, &w, &changed, &cfg.state_dir().join("work").join(format!("{item}-merged-checks")))?;
        let failed: Vec<CheckRun> = runs.into_iter().filter(|c| c.verdict == "fail").collect();
        if !failed.is_empty() {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(MergeBreaks(failed).into());
        }
        git(&w.dir, &["push", "--quiet", "--force", &root.display().to_string(), &format!("{merge}:{kept}")])?;
        let _ = std::fs::remove_dir_all(&dir);
        checked = Some((head, merge));
    }
    let _ = git(root, &["update-ref", "-d", &kept]);
    bail!("the product's branch moved {MAX_TRIES} times while its checks ran")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lessons_of_two_results_both_stay() {
        let s = |l: &str| format!("---\nname: x\n---\n\n## Steps\n\n- Do.\n\n## Lessons\n{l}\n## Other\n\nO.");
        let both = lessons_of_both(&[s("- (PI-1) A.\n- (PI-3) C.\n"), s("- (PI-1) A.\n"), s("- (PI-1) A.\n- (PI-2) B.\n")]).unwrap();
        assert_eq!(both, s("- (PI-1) A.\n- (PI-3) C.\n- (PI-2) B.\n") + "\n");
        let last = |l: &str| format!("## Lessons\n{l}");
        assert_eq!(lessons_of_both(&[last("- (PI-3) C."), last(""), last("- (PI-2) B.")]).unwrap(), "## Lessons\n- (PI-3) C.\n- (PI-2) B.\n");
        assert!(lessons_of_both(&[s(""), s(""), s("").replace("- Do.", "- Do not.")]).is_none(), "any other change is a conflict");
    }

    #[test]
    fn questions_are_read_in_whatever_order_their_fields_stand() {
        let text = "---\nid: PI-1\nquestions:\n- answer: Yes\n  id: Q1\n  text: |-\n    One\n\n      two\n- id: Q2\n  status: open\nstatus: todo\n---\n\nquestions:\n- none\n";
        let (q, rest) = questions_apart(text);
        assert_eq!(q, [vec!["Q1", "    answer: Yes", "    text: |-", "      One", "", "        two"], vec!["Q2", "    status: open"]]);
        assert_eq!(rest, "---\nid: PI-1\nstatus: todo\n---\n\nquestions:\n- none\n");
        let deeper = questions_apart("---\nquestions:\n  - id: Q1\n    text: One\n---\n");
        assert_eq!(deeper.0, [vec!["Q1", "    text: One"]]);
    }
}
