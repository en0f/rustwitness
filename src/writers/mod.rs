use crate::models::ScanResult;
use anyhow::Result;
use async_trait::async_trait;

pub mod csv_writer;
pub mod db;
pub mod jsonl;
pub mod stdout;

pub use csv_writer::CsvWriter;
pub use db::DbWriter;
pub use jsonl::JsonlWriter;
pub use stdout::StdoutWriter;

#[async_trait]
pub trait Writer: Send + Sync {
    async fn write(&mut self, result: &ScanResult) -> Result<()>;
    async fn flush(&mut self) -> Result<()>;
}

pub struct FanoutWriter {
    writers: Vec<Box<dyn Writer>>,
}

impl FanoutWriter {
    pub fn new(writers: Vec<Box<dyn Writer>>) -> Self {
        Self { writers }
    }

    pub async fn write(&mut self, result: &ScanResult) {
        for writer in &mut self.writers {
            if let Err(e) = writer.write(result).await {
                tracing::error!("writer error: {}", e);
            }
        }
    }

    pub async fn flush(&mut self) {
        for writer in &mut self.writers {
            if let Err(e) = writer.flush().await {
                tracing::error!("writer flush error: {}", e);
            }
        }
    }
}
