//! Which coding agents are on this machine, and the profiles that make `hobsmith init` work with one at once.

use std::path::PathBuf;

/// A coding agent that Hobsmith knows, as `hobsmith init` sets it up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agent {
    /// How `init --agent` and the ecosystem name it.
    pub name: &'static str,
    pub title: &'static str,
    pub adapter: &'static str,
    /// Its program, and where its installer puts it below the home folder.
    pub program: &'static str,
    at: &'static [&'static str],
    sandbox: &'static str,
    /// What to know of how it is confined, for the file and for who sets it up.
    pub confined: &'static str,
    pub sign_in: &'static str,
}

/// In the order in which `init` takes them, when more than one is here.
pub const KNOWN: &[Agent] = &[
    Agent {
        name: "claude",
        title: "Claude Code",
        adapter: "claude-code",
        program: "claude",
        at: &[".local/bin/claude"],
        sandbox: "ecosystem",
        confined: "it writes in its workspace only and has no shell: Hobsmith runs the checks. sandbox = \"none\" gives it a shell, and it can then do whatever you can do here",
        sign_in: "start `claude` once and sign in",
    },
    Agent {
        name: "opencode",
        title: "OpenCode",
        adapter: "opencode",
        program: "opencode",
        at: &[".opencode/bin/opencode"],
        sandbox: "none",
        confined: "it can do whatever you can do here. With a model on this machine it can be confined: sandbox = \"bwrap\" and network = [\"127.0.0.1:8080\"], the model's address",
        sign_in: "`opencode auth login`, or a model of your own in its settings",
    },
    Agent {
        name: "copilot",
        title: "GitHub Copilot CLI",
        adapter: "copilot",
        program: "copilot",
        at: &[".local/bin/copilot"],
        sandbox: "ecosystem",
        confined: "it writes in its workspace only and has no shell: Hobsmith runs the checks. sandbox = \"none\" gives it every tool, and it can then do whatever you can do here",
        sign_in: "`copilot login`",
    },
    Agent { name: "pi", title: "Pi", adapter: "pi", program: "pi", at: &["bin/pi", ".local/bin/pi"], sandbox: "none", confined: "it has no sandbox of its own: it can do whatever you can do here", sign_in: "start `pi` once and choose a model" },
    Agent { name: "antigravity", title: "Antigravity", adapter: "antigravity", program: "agy", at: &[".local/bin/agy"], sandbox: "none", confined: "it does not run in a sandbox yet: it can do whatever you can do here", sign_in: "`agy login`" },
    Agent { name: "muse", title: "Muse Code", adapter: "muse", program: "muse", at: &[".local/bin/muse"], sandbox: "none", confined: "it does not run in a sandbox yet: it can do whatever you can do here", sign_in: "`muse login`" },
];

impl Agent {
    pub fn by_name(name: &str) -> Option<Agent> {
        KNOWN.iter().find(|a| a.name == name || a.program == name || a.adapter == name).copied()
    }

    /// Where its program is: on the PATH, or where its installer puts it. The second is given as the file has to name it.
    pub fn found(&self) -> Option<Option<String>> {
        if crate::config::program_found(std::path::Path::new(self.program)) {
            return Some(None);
        }
        let home = std::env::var_os("HOME").map(PathBuf::from)?;
        self.at.iter().find(|p| crate::config::program_found(&home.join(p))).map(|p| Some(format!("~/{p}")))
    }

    /// `hobsmith/profiles.toml` for this agent: it works as it is, with the model that the agent itself would take.
    pub fn profiles(&self, program: Option<&str>) -> String {
        let program = program.map(|p| format!("program = \"{p}\"\n")).unwrap_or_default();
        let profile = |name: &str, attempts: u32| {
            format!(
                "[profile.{name}]\necosystem = \"{}\"\nmodel = \"\"                       # empty: the model that {} itself is set to\ncontainment = \"agent\"\ncontext_budget = 120000\nbrief_share = 0.1\nattempt_time = \"30m\"\nsilence = \"10m\"\nattempts = {attempts}\n",
                self.name, self.title
            )
        };
        format!(
            "# Written by `hobsmith init` for {title}. It works as it is; `hobsmith guide files` says what else can be set.\n\n# {confined}.\n[containment.agent]\nnetwork = \"vendor\"\nsandbox = \"{sandbox}\"\n\n[ecosystem.{name}]\nadapter = \"{adapter}\"\nsignin = \"own\"                    # its own; Hobsmith keeps none\n{program}\n# Who does the work.\n{author}\n# Who judges it, always in a session of its own. Another model than the author's judges more independently: name one here when you have it.\n{reviewer}",
            title = self.title,
            confined = crate::agents::sentence(self.confined),
            sandbox = self.sandbox,
            name = self.name,
            adapter = self.adapter,
            author = profile("author", 3),
            reviewer = profile("reviewer", 2),
        )
    }
}

fn sentence(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

/// The agent that `init` takes: the first of those that are here.
pub fn here() -> Option<(Agent, Option<String>)> {
    KNOWN.iter().find_map(|a| a.found().map(|p| (*a, p)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_init_writes_for_each_agent_is_right_as_it_is() {
        for a in KNOWN {
            let t = tempfile::tempdir().unwrap();
            crate::init::init(t.path(), "Demo", "DM").unwrap();
            let program = t.path().join("agent");
            std::fs::write(&program, "").unwrap();
            assert!(std::process::Command::new("chmod").arg("+x").arg(&program).status().unwrap().success());
            std::fs::write(t.path().join("hobsmith/profiles.toml"), a.profiles(Some(&program.display().to_string()))).unwrap();
            let c = crate::config::Config::load(t.path()).unwrap();
            assert_eq!(c.problems(), [], "{}", a.name);
            assert!(!c.warnings().iter().any(|w| w.message.contains("own model")), "{}: nothing to warn of", a.name);
            assert_eq!(Agent::by_name(a.program), Some(*a));
        }
    }
}
