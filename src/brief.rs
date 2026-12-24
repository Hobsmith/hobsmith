//! Building a brief from a template (ADR-SMT-016): `{{name}}` placeholders filled from values
//! Hobsmith computes. A placeholder with no value is an error, never left in the brief.

use std::borrow::Borrow;
use std::collections::BTreeMap;

use anyhow::{Context, Result, bail};

/// Where the parts are, relative to the `hobsmith/` folder.
pub const PARTS: &str = "parts";

/// Put a template, a fragment or a skill together before the walk has its say (ADR-SMT-052 §2 and §3): `{{> name}}` becomes the
/// part of that name, and `{{facts.name}}` what the project says of itself. A part holds no other part.
pub fn assemble(text: &str, part: &dyn Fn(&str) -> Result<String>, facts: &BTreeMap<String, String>) -> Result<String> {
    let mut whole = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("{{>") {
        whole.push_str(&rest[..start]);
        let after = &rest[start + 3..];
        let end = after.find("}}").context("a `{{>` without its `}}`")?;
        let name = after[..end].trim();
        if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            bail!("`{{{{> {name}}}}}` is no name of a part");
        }
        let p = part(name)?;
        if p.contains("{{>") {
            bail!("the part `{name}` holds another part; parts do not nest");
        }
        // It ends where the line ends in which it stands.
        whole.push_str(p.strip_suffix('\n').unwrap_or(&p));
        rest = &after[end + 2..];
    }
    whole.push_str(rest);
    let mut out = String::with_capacity(whole.len());
    let mut rest = whole.as_str();
    while let Some(start) = rest.find("{{facts.") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 8..];
        let end = after.find("}}").context("a `{{facts.` without its `}}`")?;
        let name = after[..end].trim();
        let known = || if facts.is_empty() { "it has none".to_string() } else { format!("it has {}", facts.keys().map(String::as_str).collect::<Vec<_>>().join(", ")) };
        out.push_str(facts.get(name).with_context(|| format!("`{{{{facts.{name}}}}}`: no such entry under `[facts]` in project.toml; {}", known()))?);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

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
    fn parts_and_facts_are_put_in_before_the_rest() {
        let part = |n: &str| match n {
            "end" => Ok("Test with {{facts.test}}, item {{item_id}}.\n{{#when verdict=revise}}\nAgain.\n{{/when}}\n".to_string()),
            "deep" => Ok("{{> end}}".to_string()),
            _ => bail!("there is no part `{n}`"),
        };
        let facts = BTreeMap::from([("test".to_string(), "make check".to_string())]);
        let t = assemble("A.\n{{> end}}\nB.\n", &part, &facts).unwrap();
        assert_eq!(t, "A.\nTest with make check, item {{item_id}}.\n{{#when verdict=revise}}\nAgain.\n{{/when}}\nB.\n");
        assert_eq!(render_with(&t, &BTreeMap::from([("item_id", "PI-1".to_string())]), None).unwrap(), "A.\nTest with make check, item PI-1.\nB.\n");
        let bad = |t: &str| assemble(t, &part, &facts).unwrap_err().to_string();
        assert!(bad("{{> deep}}").contains("do not nest") && bad("{{> x}}").contains("no part `x`") && bad("{{> ../a}}").contains("no name of a part"));
        assert!(bad("{{facts.lint}}").contains("no such entry") && bad("{{facts.lint}}").contains("it has test"));
        assert_eq!(assemble("{{other}} {{out.x}}", &part, &facts).unwrap(), "{{other}} {{out.x}}");
    }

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
