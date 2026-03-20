use std::sync::Arc;
use anyhow::Result;
use async_trait::async_trait;
use crate::models::ScanResult;
use crate::storage::Storage;
use super::Writer;

pub struct DbWriter {
    storage: Arc<dyn Storage>,
}

impl DbWriter {
    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }
}

#[async_trait]
impl Writer for DbWriter {
    async fn write(&mut self, result: &ScanResult) -> Result<()> {
        self.storage.insert_result(result).await?;
        Ok(())
    }

    async fn flush(&mut self) -> Result<()> {
        Ok(())
    }
}
