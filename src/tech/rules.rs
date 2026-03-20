use anyhow::{Context, Result};
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;

/// A compiled technology detection rule parsed from Wappalyzer-format JSON.
pub struct TechRule {
    pub name: String,
    pub category: String,
    pub headers: Vec<HeaderRule>,
    pub html: Vec<PatternWithVersion>,
    pub scripts: Vec<PatternWithVersion>,
    pub cookies: Vec<(String, PatternWithVersion)>,
    pub meta: Vec<(String, PatternWithVersion)>,
}

pub struct HeaderRule {
    pub key: String,
    pub pattern: Option<PatternWithVersion>,
}

pub struct PatternWithVersion {
    pub regex: Regex,
    pub version_group: Option<usize>,
}

fn categories_map() -> HashMap<u64, &'static str> {
    let mut m = HashMap::new();
    m.insert(1, "CMS");
    m.insert(2, "Message boards");
    m.insert(12, "JavaScript libraries");
    m.insert(18, "Web frameworks");
    m.insert(22, "Web servers");
    m.insert(27, "Programming languages");
    m.insert(31, "CDN");
    m.insert(47, "Static site generator");
    m.insert(62, "PaaS");
    m
}

/// Parse a Wappalyzer pattern string, stripping the `\;version:\N` suffix if present.
fn parse_pattern(raw: &str) -> Result<PatternWithVersion> {
    let (pattern_str, version_group) = if let Some(idx) = raw.find("\\;version:\\") {
        let after = &raw[idx + "\\;version:\\".len()..];
        let group: usize = after
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(1);
        (&raw[..idx], Some(group))
    } else {
        (raw, None)
    };

    // If the pattern is empty, match anything
    let regex = if pattern_str.is_empty() {
        Regex::new("").context("failed to compile empty regex")?
    } else {
        Regex::new(pattern_str)
            .with_context(|| format!("failed to compile regex: {pattern_str}"))?
    };

    Ok(PatternWithVersion {
        regex,
        version_group,
    })
}

/// Load rules from a JSON string in Wappalyzer format.
pub fn load_rules_from_str(json: &str) -> Result<Vec<TechRule>> {
    let root: HashMap<String, Value> =
        serde_json::from_str(json).context("failed to parse technologies JSON")?;
    let cats = categories_map();
    let mut rules = Vec::new();

    for (name, entry) in &root {
        let obj = match entry.as_object() {
            Some(o) => o,
            None => continue,
        };

        // Determine category from first cats entry
        let category = obj
            .get("cats")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_u64())
            .and_then(|n| cats.get(&n).copied())
            .unwrap_or("Other")
            .to_string();

        // Parse headers
        let mut headers = Vec::new();
        if let Some(Value::Object(hmap)) = obj.get("headers") {
            for (hkey, hval) in hmap {
                let key = hkey.to_lowercase();
                let pattern = match hval.as_str() {
                    Some(s) if !s.is_empty() => Some(parse_pattern(s)?),
                    _ => None,
                };
                headers.push(HeaderRule { key, pattern });
            }
        }

        // Parse html patterns
        let mut html = Vec::new();
        match obj.get("html") {
            Some(Value::String(s)) => {
                html.push(parse_pattern(s)?);
            }
            Some(Value::Array(arr)) => {
                for v in arr {
                    if let Some(s) = v.as_str() {
                        html.push(parse_pattern(s)?);
                    }
                }
            }
            _ => {}
        }

        // Parse scriptSrc
        let mut scripts = Vec::new();
        match obj.get("scriptSrc") {
            Some(Value::String(s)) => {
                scripts.push(parse_pattern(s)?);
            }
            Some(Value::Array(arr)) => {
                for v in arr {
                    if let Some(s) = v.as_str() {
                        scripts.push(parse_pattern(s)?);
                    }
                }
            }
            _ => {}
        }

        // Parse cookies
        let mut cookies = Vec::new();
        if let Some(Value::Object(cmap)) = obj.get("cookies") {
            for (ckey, cval) in cmap {
                let pattern = match cval.as_str() {
                    Some(s) => parse_pattern(s)?,
                    None => parse_pattern("")?,
                };
                cookies.push((ckey.clone(), pattern));
            }
        }

        // Parse meta
        let mut meta = Vec::new();
        if let Some(Value::Object(mmap)) = obj.get("meta") {
            for (mkey, mval) in mmap {
                let pattern = match mval.as_str() {
                    Some(s) => parse_pattern(s)?,
                    None => parse_pattern("")?,
                };
                meta.push((mkey.to_lowercase(), pattern));
            }
        }

        rules.push(TechRule {
            name: name.clone(),
            category,
            headers,
            html,
            scripts,
            cookies,
            meta,
        });
    }

    Ok(rules)
}

/// Load the bundled technologies rules compiled into the binary.
pub fn load_bundled() -> Result<Vec<TechRule>> {
    load_rules_from_str(include_str!("../../data/technologies.json"))
}

/// Load technologies rules from an external file path.
pub fn load_from_file(path: &str) -> Result<Vec<TechRule>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read technologies file: {path}"))?;
    load_rules_from_str(&content)
}
