use anyhow::Result;
use async_trait::async_trait;
use crate::models::ScanResult;
use super::Writer;

pub struct StdoutWriter;

impl StdoutWriter {
    pub fn new() -> Self {
        Self
    }
}

impl Default for StdoutWriter {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Writer for StdoutWriter {
    async fn write(&mut self, result: &ScanResult) -> Result<()> {
        if result.failed {
            return Ok(());
        }

        let code = result.response_code.unwrap_or(0);
        let title = result.title.as_deref().unwrap_or("No Title");
        let tech_count = result.technologies.len();

        println!(
            "[{}] {} → \"{}\" ({} technologies)",
            code, result.url, title, tech_count
        );

        Ok(())
    }

    async fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
