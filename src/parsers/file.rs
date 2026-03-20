use anyhow::Result;
use std::io::{self, BufRead};
use tracing::warn;
use url::Url;

pub struct FileParser;

impl FileParser {
    /// Returns true if the path indicates stdin ("-").
    pub fn is_stdin(path: &str) -> bool {
        path == "-"
    }

    /// Reads a file line by line, returning only valid URLs.
    /// Skips blank lines, comments (starting with #), and invalid URLs.
    pub fn parse(path: &str) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(path)?;
        Ok(Self::filter_lines(content.lines()))
    }

    /// Reads from stdin line by line with the same filtering as `parse`.
    pub fn parse_stdin() -> Result<Vec<String>> {
        let stdin = io::stdin();
        let lines: Vec<String> = stdin.lock().lines().collect::<Result<Vec<_>, _>>()?;
        Ok(Self::filter_lines(lines.iter().map(|s| s.as_str())))
    }

    fn filter_lines<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<String> {
        let mut urls = Vec::new();
        for line in lines {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            match Url::parse(trimmed) {
                Ok(_) => urls.push(trimmed.to_string()),
                Err(e) => {
                    warn!("skipping invalid URL '{}': {}", trimmed, e);
                }
            }
        }
        urls
    }
}
