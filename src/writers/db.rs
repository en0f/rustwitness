use super::Writer;
use crate::models::ScanResult;
use crate::storage::Storage;
use anyhow::Result;
use async_trait::async_trait;
use std::sync::Arc;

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
