use anyhow::Result;
use regex::Regex;
use std::collections::HashMap;

use crate::models::{Header, Technology};
use crate::tech::rules::{load_bundled, load_from_file, PatternWithVersion, TechRule};

/// Technology detection engine that matches HTTP response data against Wappalyzer-compatible rules.
pub struct TechEngine {
    rules: Vec<TechRule>,
}

impl TechEngine {
    /// Create an engine from pre-loaded rules.
    pub fn from_rules(rules: Vec<TechRule>) -> Self {
        Self { rules }
    }

    /// Create an engine using the bundled `data/technologies.json`.
    pub fn bundled() -> Result<Self> {
        Ok(Self::from_rules(load_bundled()?))
    }

    /// Create an engine from an external JSON file.
    pub fn from_file(path: &str) -> Result<Self> {
        Ok(Self::from_rules(load_from_file(path)?))
    }

    /// Detect technologies from HTTP headers, response body, and cookies.
    ///
    /// Returns a deduplicated list of detected technologies with version info when available.
    pub fn detect(
        &self,
        headers: &[Header],
        body: &str,
        cookies: &[(String, String)],
    ) -> Vec<Technology> {
        let mut found: HashMap<String, Technology> = HashMap::new();

        // Pre-extract script src attributes from body for scriptSrc matching
        let script_srcs = extract_script_srcs(body);

        // Build a lowercase header lookup
        let header_map: Vec<(String, &str)> = headers
            .iter()
            .map(|h| (h.key.to_lowercase(), h.value.as_str()))
            .collect();

        for rule in &self.rules {
            let mut matched = false;
            let mut version: Option<String> = None;

            // 1. Check header rules
            for hr in &rule.headers {
                for (hkey, hval) in &header_map {
                    if hkey == &hr.key {
                        match &hr.pattern {
                            Some(pw) => {
                                if let Some(caps) = pw.regex.captures(hval) {
                                    matched = true;
                                    if version.is_none() {
                                        version = extract_version(pw, &caps);
                                    }
                                }
                            }
                            None => {
                                // No pattern means presence of header is enough
                                matched = true;
                            }
                        }
                    }
                }
            }

            // 2. Check html patterns against body
            if !body.is_empty() {
                for pw in &rule.html {
                    if let Some(caps) = pw.regex.captures(body) {
                        matched = true;
                        if version.is_none() {
                            version = extract_version(pw, &caps);
                        }
                    }
                }
            }

            // 3. Check scriptSrc patterns against extracted script src attributes
            for pw in &rule.scripts {
                for src in &script_srcs {
                    if let Some(caps) = pw.regex.captures(src) {
                        matched = true;
                        if version.is_none() {
                            version = extract_version(pw, &caps);
                        }
                    }
                }
            }

            // 4. Check cookie rules
            for (cookie_name, pw) in &rule.cookies {
                for (cname, cval) in cookies {
                    if cname == cookie_name {
                        if let Some(caps) = pw.regex.captures(cval) {
                            matched = true;
                            if version.is_none() {
                                version = extract_version(pw, &caps);
                            }
                        }
                    }
                }
            }

            if matched {
                found
                    .entry(rule.name.clone())
                    .or_insert_with(|| Technology {
                        id: None,
                        result_id: None,
                        name: rule.name.clone(),
                        version: version.clone(),
                        category: Some(rule.category.clone()),
                    });

                // If we got a version now but didn't before, update it
                if let (Some(ref v), Some(existing)) =
                    (&version, found.get_mut(&rule.name))
                {
                    if existing.version.is_none() {
                        existing.version = Some(v.clone());
                    }
                }
            }
        }

        found.into_values().collect()
    }
}

/// Extract version string from a regex capture using the version_group index.
fn extract_version(pw: &PatternWithVersion, caps: &regex::Captures) -> Option<String> {
    pw.version_group.and_then(|g| {
        caps.get(g)
            .map(|m| m.as_str().to_string())
            .filter(|s| !s.is_empty())
    })
}

/// Extract all `src` attribute values from `<script>` tags in HTML.
fn extract_script_srcs(body: &str) -> Vec<String> {
    lazy_static_regex(body)
}

fn lazy_static_regex(body: &str) -> Vec<String> {
    // Match <script ... src="..." ...> or <script ... src='...' ...>
    let re = Regex::new(r#"(?i)<script[^>]+src\s*=\s*["']([^"']+)["']"#).unwrap();
    re.captures_iter(body)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str().to_string()))
        .collect()
}
