//! Whose state it is. The state of a product lies outside its repository under the product's name (ADR-SMT-019), so a second
//! product of the same name would go on with the attempts, the saved work and the claims of the first (PI-SMT-107).

use std::path::Path;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

use crate::config::Config;
use crate::workspace::git;

const FILE: &str = "product.json";

/// The repository that the state belongs to: where it is, and its first commit, which stays when it is moved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Owner {
    root: String,
    first: String,
}

fn owner(root: &Path) -> Owner {
    let first = git(root, &["rev-list", "--max-parents=0", "HEAD"]).ok().and_then(|t| t.lines().last().map(str::to_string)).unwrap_or_default();
    Owner { root: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()).display().to_string(), first }
}

/// Whether another product that is still in its folder keeps its state under this one's name, and what to do about it. Changes nothing.
pub fn taken(cfg: &Config) -> Option<String> {
    let dir = cfg.state_dir();
    let o: Owner = std::fs::read(dir.join(FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok())?;
    let me = owner(&cfg.root);
    let same = o.root == me.root || (!me.first.is_empty() && o.first == me.first);
    let there = Path::new(&o.root).join("hobsmith/project.toml").is_file();
    (!same && there).then(|| {
        format!("another product named `{}` is at {} and keeps its state in {}; give this one another name in hobsmith/project.toml", cfg.project.product.name, o.root, dir.display())
    })
}

/// Make sure that the state under this product's name is this product's. The state of one that is gone from its folder is put
/// aside, not removed; one that is still there keeps it, and this one needs another name. Returns what was put aside.
pub fn claim(cfg: &Config) -> Result<Option<String>> {
    if let Some(why) = taken(cfg) {
        bail!(why);
    }
    let dir = cfg.state_dir();
    let file = dir.join(FILE);
    let me = owner(&cfg.root);
    let known: Option<Owner> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    let mut aside = None;
    if let Some(o) = known {
        if o == me {
            return Ok(None);
        }
        let moved = !me.first.is_empty() && o.first == me.first;
        let there = Path::new(&o.root).join("hobsmith/project.toml").is_file();
        if moved && there {
            // A clone of the same product, such as a workspace: the state stays with the one it knows.
            return Ok(None);
        }
        if o.root != me.root && !moved {
            let name = &cfg.project.product.name;
            let to = (1..).map(|n| dir.with_file_name(format!("{}.old-{n}", dir.file_name().unwrap_or_default().to_string_lossy()))).find(|p| !p.exists()).expect("a free name");
            std::fs::rename(&dir, &to)?;
            aside = Some(format!("the state of an earlier product named `{name}`, whose folder {} is gone, is put aside in {}", o.root, to.display()));
        }
    }
    std::fs::create_dir_all(&dir)?;
    std::fs::write(&file, serde_json::to_vec_pretty(&me)?)?;
    Ok(aside)
}
