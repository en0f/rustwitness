use std::fs::{File, OpenOptions};
use std::io::Write;
use anyhow::Result;
use async_trait::async_trait;
use crate::models::ScanResult;
use super::Writer;

pub struct JsonlWriter {
    file: File,
}

impl JsonlWriter {
    pub fn new(path: &str) -> Result<Self> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        Ok(Self { file })
    }
}

#[async_trait]
impl Writer for JsonlWriter {
    async fn write(&mut self, result: &ScanResult) -> Result<()> {
        let line = serde_json::to_string(result)?;
        writeln!(self.file, "{}", line)?;
        Ok(())
    }

    async fn flush(&mut self) -> Result<()> {
        self.file.flush()?;
        Ok(())
    }
}
