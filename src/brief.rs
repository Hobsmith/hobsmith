//! Building a brief from a template (ADR-SMT-016): `{{name}}` placeholders filled from values
//! Hobsmith computes. A placeholder with no value is an error, never left in the brief.

use std::borrow::Borrow;
use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};

/// Keep or drop the `{{#when selector}} ... {{/when}}` sections of a text by the walk's facts
/// (ADR-SMT-029). Sections do not nest. Without facts, every section is dropped.
pub fn sections(text: &str, facts: Option<&serde_json::Value>) -> Result<String> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{#when") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 7..];
        let close = after.find("}}").context("a `{{#when` without its `}}`")?;
        let sel = crate::workflow::parse_section(&after[..close]).map_err(|e| anyhow::anyhow!("a `{{{{#when}}}}` section: {e}"))?;
        let body_start = &after[close + 2..];
        let end = body_start.find("{{/when}}").context("a `{{#when}}` section that does not close with `{{/when}}`")?;
        let body = &body_start[..end];
        if body.contains("{{#when") {
            bail!("`{{{{#when}}}}` sections do not nest");
        }
        if facts.is_some_and(|f| crate::workflow::matches(&sel, f)) {
            out.push_str(body.strip_prefix('\n').unwrap_or(body));
        }
        // A section on lines of its own leaves no empty line behind.
        rest = &body_start[end + 9..];
        if body.ends_with('\n') || body.is_empty() {
            rest = rest.strip_prefix('\n').unwrap_or(rest);
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// The selectors and the `{{out.<name>}}` names a text uses, for `hobsmith check`; an error for a
/// section that does not parse or close.
pub fn uses(text: &str) -> Result<(Vec<crate::workflow::Selector>, Vec<String>)> {
    let mut sels = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{#when") {
        let after = &rest[start + 7..];
        let close = after.find("}}").context("a `{{#when` without its `}}`")?;
        sels.push(crate::workflow::parse_section(&after[..close]).map_err(|e| anyhow::anyhow!("a `{{{{#when}}}}` section: {e}"))?);
        let body = &after[close + 2..];
        let end = body.find("{{/when}}").context("a `{{#when}}` section that does not close with `{{/when}}`")?;
        if body[..end].contains("{{#when") {
            bail!("`{{{{#when}}}}` sections do not nest");
        }
        rest = &body[end + 9..];
    }
    let outs = text.match_indices("{{out.").filter_map(|(i, _)| text[i + 6..].find("}}").map(|e| text[i + 6..i + 6 + e].trim().to_string())).collect();
    Ok((sels, outs))
}

/// Render with the walk's facts: sections first, then placeholders.
pub fn render_with<K: Borrow<str> + Ord>(template: &str, values: &BTreeMap<K, String>, facts: Option<&serde_json::Value>) -> Result<String> {
    render(&sections(template, facts)?, values)
}

pub fn render<K: Borrow<str> + Ord>(template: &str, values: &BTreeMap<K, String>) -> Result<String> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    let mut missing = Vec::new();
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let name = after[..end].trim();
        match values.get(name) {
            Some(v) => out.push_str(v),
            // A node output that does not exist yet is empty (ADR-SMT-029).
            None if name.starts_with("out.") => {}
            None => missing.push(name.to_string()),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    if !missing.is_empty() {
        bail!("the template uses placeholder(s) Hobsmith has no value for: {}", missing.join(", "));
    }
    Ok(out)
}

/// A short, stable fingerprint of a template, recorded with each attempt as its prompt version.
pub fn version(template: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in template.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_and_refuses_unknown() {
        let mut v = BTreeMap::new();
        v.insert("a", "1".to_string());
        assert_eq!(render("x {{a}} y {{ a }}", &v).unwrap(), "x 1 y 1");
        assert!(render("{{b}}", &v).unwrap_err().to_string().contains("b"));
        assert_eq!(render("no close {{a", &v).unwrap(), "no close {{a");
        assert_ne!(version("a"), version("b"));
        assert_eq!(render("[{{out.plan}}]", &v).unwrap(), "[]");
    }

    #[test]
    fn sections_follow_the_facts() {
        let facts = serde_json::json!({"verdict": "revise", "visit": 3, "model": "qwen4-35b", "path": ["author: done", "review: revise"]});
        let t = "a\n{{#when verdict=revise}}\nfix first\n{{/when}}\n{{#when visit>=4}}\nnarrow\n{{/when}}\n{{#when model=qwen* path=review}}\nsmall steps\n{{/when}}\nb";
        assert_eq!(sections(t, Some(&facts)).unwrap(), "a\nfix first\nsmall steps\nb");
        assert_eq!(sections(t, None).unwrap(), "a\nb");
        assert!(sections("{{#when visit>=2}} open", Some(&facts)).is_err());
        assert!(sections("{{#when visit>=2}}{{#when a=b}}{{/when}}{{/when}}", Some(&facts)).is_err());
        assert_eq!(sections("{{#when verdict=pass,revise}}x{{/when}}", Some(&facts)).unwrap(), "x");
        let (sels, outs) = uses("{{#when came_from=review}}x{{/when}} {{out.fix-plan}}").unwrap();
        assert_eq!((sels.len(), outs), (1, vec!["fix-plan".to_string()]));
    }
}
