//! External tools Hobsmith relies on, checked at start-up (ADR-SMT-001, ADR-SMT-008).

use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct ToolStatus {
    pub name: String,
    pub required: String,
    pub found: Option<String>,
    pub ok: bool,
}

/// Minimum versions of the tools every command needs.
pub const REQUIRED: &[(&str, &str)] = &[("syscribe", "0.66.0"), ("git", "2.40.0")];

/// Parse the first `a.b.c` (or `a.b`) version number found in `text`.
pub fn parse_version(text: &str) -> Option<Vec<u64>> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter(|w| w.contains('.'))
        .find_map(|w| {
            let parts: Option<Vec<u64>> = w.trim_matches('.').split('.').map(|p| p.parse().ok()).collect();
            parts.filter(|p| p.len() >= 2)
        })
}

pub fn at_least(found: &[u64], required: &[u64]) -> bool {
    let n = found.len().max(required.len());
    let get = |v: &[u64], i| v.get(i).copied().unwrap_or(0);
    for i in 0..n {
        if get(found, i) != get(required, i) {
            return get(found, i) > get(required, i);
        }
    }
    true
}

/// Run `<name> --version` and compare it with the minimum.
pub fn check(name: &str, required: &str) -> ToolStatus {
    let found = Command::new(name)
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| parse_version(&String::from_utf8_lossy(&o.stdout)));
    let req = parse_version(required).unwrap_or_default();
    ToolStatus {
        name: name.into(),
        required: required.into(),
        ok: found.as_ref().is_some_and(|f| at_least(f, &req)),
        found: found.map(|v| v.iter().map(u64::to_string).collect::<Vec<_>>().join(".")),
    }
}

pub fn check_required() -> Vec<ToolStatus> {
    let mut out: Vec<ToolStatus> = REQUIRED.iter().map(|(n, r)| check(n, r)).collect();
    // Priorities and acceptance criteria came to Syscribe after 0.66.0 and before its number changed.
    let has = || Command::new("syscribe").args(["template", "PlanningItem"]).output().is_ok_and(|o| ["priority:", "acceptance:"].iter().all(|f| String::from_utf8_lossy(&o.stdout).contains(f)));
    if let Some(s) = out.iter_mut().find(|t| t.name == "syscribe" && t.ok)
        && !has()
    {
        s.ok = false;
        s.required = "0.66.0 with priorities and acceptance criteria: `cargo install --locked --git https://github.com/sjames/syscribe syscribe`".into();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(parse_version("syscribe 0.66.0"), Some(vec![0, 66, 0]));
        assert_eq!(parse_version("git version 2.56.1"), Some(vec![2, 56, 1]));
        assert_eq!(parse_version("no version"), None);
        assert!(at_least(&[0, 66, 0], &[0, 66, 0]));
        assert!(at_least(&[0, 67], &[0, 66, 0]));
        assert!(!at_least(&[0, 65, 1], &[0, 66, 0]));
        assert!(at_least(&[2, 56, 1], &[2, 40, 0]));
    }
}
