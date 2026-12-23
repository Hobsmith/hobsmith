//! Element ids (ADR-SMT-021): which prefixes a product uses, the highest number in use, and the
//! ids a result creates. Hobsmith reserves blocks above the highest in use, so that items running
//! at the same time never create the same id.

use std::collections::BTreeMap;
use std::path::Path;

/// Element kinds whose ids a model-work item may create, besides those already in use.
pub const DEFAULT_KINDS: &[&str] = &["ADR", "REQ", "TC", "TP", "PI"];

/// The number at the end of an id, for an order in which 1034 comes after 784.
pub fn number(id: &str) -> u64 {
    id.rsplit('-').next().and_then(|n| n.parse().ok()).unwrap_or(0)
}

/// Split `ADR-EX-012` into (`ADR-EX`, 12), when it is an id of the product prefix `product`.
pub fn split(id: &str, product: &str) -> Option<(String, u64)> {
    let (prefix, num) = id.rsplit_once('-')?;
    if num.is_empty() || !num.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (kind, p) = prefix.rsplit_once('-')?;
    if p != product || kind.is_empty() || !kind.chars().all(|c| c.is_ascii_uppercase()) {
        return None;
    }
    Some((prefix.to_string(), num.parse().ok()?))
}

/// The `id:` of a Markdown element's front matter.
pub fn front_matter_id(text: &str) -> Option<String> {
    let rest = text.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    rest[..end].lines().find_map(|l| l.strip_prefix("id:").map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_string()))
}

/// Whether the model has an element of this id.
pub fn exists(model: &Path, id: &str) -> bool {
    let mut stack = vec![model.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for p in std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md") && std::fs::read_to_string(&p).ok().and_then(|t| front_matter_id(&t)).as_deref() == Some(id) {
                return true;
            }
        }
    }
    false
}

/// Highest number in use for each id prefix of the product, read from the model's files.
pub fn highest_in_use(model: &Path, product: &str) -> BTreeMap<String, u64> {
    let mut out: BTreeMap<String, u64> = DEFAULT_KINDS.iter().map(|k| (format!("{k}-{product}"), 0)).collect();
    let mut stack = vec![model.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "md")
                && let Ok(text) = std::fs::read_to_string(&p)
                && let Some(id) = front_matter_id(&text)
                && let Some((prefix, n)) = split(&id, product)
            {
                let h = out.entry(prefix).or_insert(0);
                *h = (*h).max(n);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_and_reads() {
        assert_eq!(split("ADR-EX-012", "EX"), Some(("ADR-EX".into(), 12)));
        assert_eq!(split("ADR-SMT-012", "EX"), None);
        assert_eq!(split("Crc", "EX"), None);
        assert_eq!(front_matter_id("---\ntype: ADR\nid: \"ADR-EX-003\"\n---\nbody"), Some("ADR-EX-003".into()));
        assert_eq!(front_matter_id("no front matter"), None);
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join("D")).unwrap();
        std::fs::write(t.path().join("D/a.md"), "---\nid: ADR-EX-007\n---\n").unwrap();
        std::fs::write(t.path().join("D/b.md"), "---\nid: IF-EX-002\n---\n").unwrap();
        let h = highest_in_use(t.path(), "EX");
        assert_eq!(h["ADR-EX"], 7);
        assert_eq!(h["IF-EX"], 2);
        assert_eq!(h["REQ-EX"], 0);
    }
}
