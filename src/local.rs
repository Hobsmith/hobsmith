//! Machine-local settings (ADR-SMT-019): where reference material lives on this machine.
//! Kept in `~/.config/hobsmith/local.toml`, never in the repository.

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Local {
    /// Product name → reference name → folder.
    #[serde(default)]
    pub product: BTreeMap<String, LocalProduct>,
    #[serde(default)]
    pub machine: Machine,
    #[serde(default)]
    pub notify: Notify,
    /// Those whose plugins this machine trusts, by name (ADR-SMT-049).
    #[serde(default)]
    pub publisher: BTreeMap<String, Publisher>,
    #[serde(default)]
    pub plugins: PluginRules,
}

/// Someone who signs plugins. Taking a key away takes the trust away.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publisher {
    /// Public keys as OpenSSH writes them, `ssh-ed25519 AAAA...`.
    pub keys: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PluginRules {
    /// Run only plugins that a publisher above has signed, whatever a project says.
    #[serde(default)]
    pub signed_only: bool,
}

/// Where alarms go (ADR-SMT-023): a command run with a title and a message.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Notify {
    #[serde(default)]
    pub command: Vec<String>,
    /// The events wanted; all when not given.
    #[serde(default)]
    pub events: Option<Vec<String>>,
}

/// What this machine can carry (ADR-SMT-022).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    /// How many agents may run at once on this machine.
    #[serde(default = "crate::config::one")]
    pub parallel: u32,
}

impl Default for Machine {
    fn default() -> Self {
        Machine { parallel: 1 }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalProduct {
    #[serde(default)]
    pub references: BTreeMap<String, PathBuf>,
    /// What this machine has for a plugin (ADR-SMT-048).
    #[serde(default)]
    pub plugin: BTreeMap<String, LocalPlugin>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalPlugin {
    /// Who may have work done without asking a person, as the channel names them (ADR-SMT-051). It counts only for a
    /// channel that proves who writes.
    #[serde(default)]
    pub trusted: Vec<String>,
    /// Settings over those of project.toml.
    #[serde(default)]
    pub settings: toml::Table,
    /// A secret's name and the command that prints it.
    #[serde(default)]
    pub secrets: BTreeMap<String, String>,
}

pub fn path() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|d| d.join("hobsmith/local.toml"))
}

pub fn load() -> Result<Local> {
    let Some(p) = path() else { return Ok(Local::default()) };
    match std::fs::read_to_string(&p) {
        Ok(text) => toml::from_str(&text).with_context(|| format!("reading {}", p.display())),
        Err(_) => Ok(Local::default()),
    }
}

impl Local {
    /// The folder of a product's reference on this machine, if set and present.
    pub fn reference(&self, product: &str, name: &str) -> Option<PathBuf> {
        self.product.get(product)?.references.get(name).filter(|p| p.is_dir()).cloned()
    }
}
