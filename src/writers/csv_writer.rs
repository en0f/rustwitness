use super::Writer;
use crate::models::ScanResult;
use anyhow::Result;
use async_trait::async_trait;
use std::fs::File;

pub struct CsvWriter {
    writer: csv::Writer<File>,
}

impl CsvWriter {
    pub fn new(path: &str) -> Result<Self> {
        let mut writer = csv::Writer::from_path(path)?;
        writer.write_record([
            "url",
            "final_url",
            "response_code",
            "response_reason",
            "proto",
            "content_length",
            "title",
            "perception_hash",
            "screenshot_path",
            "technologies",
            "failed",
            "failed_reason",
            "created_at",
        ])?;
        Ok(Self { writer })
    }
}

#[async_trait]
impl Writer for CsvWriter {
    async fn write(&mut self, result: &ScanResult) -> Result<()> {
        let technologies = result
            .technologies
            .iter()
            .map(|t| {
                if let Some(ref v) = t.version {
                    format!("{} {}", t.name, v)
                } else {
                    t.name.clone()
                }
            })
            .collect::<Vec<_>>()
            .join("|");

        self.writer.write_record([
            &result.url,
            &result.final_url.as_deref().unwrap_or("").to_string(),
            &result
                .response_code
                .map(|c| c.to_string())
                .unwrap_or_default(),
            &result.response_reason.as_deref().unwrap_or("").to_string(),
            &result.proto.as_deref().unwrap_or("").to_string(),
            &result
                .content_length
                .map(|c| c.to_string())
                .unwrap_or_default(),
            &result.title.as_deref().unwrap_or("").to_string(),
            &result.perception_hash.as_deref().unwrap_or("").to_string(),
            &result.screenshot_path.as_deref().unwrap_or("").to_string(),
            &technologies,
            &result.failed.to_string(),
            &result.failed_reason.as_deref().unwrap_or("").to_string(),
            &result
                .created_at
                .map(|c| c.to_rfc3339())
                .unwrap_or_default(),
        ])?;
        Ok(())
    }

    async fn flush(&mut self) -> Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}
