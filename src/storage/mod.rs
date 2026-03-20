use crate::models::ScanResult;
use anyhow::Result;
use async_trait::async_trait;

pub mod postgres;
pub mod sqlite;
pub use postgres::PostgresStorage;
pub use sqlite::SqliteStorage;

#[async_trait]
pub trait Storage: Send + Sync {
    async fn insert_result(&self, result: &ScanResult) -> Result<i64>;
    async fn get_result(&self, id: i64) -> Result<Option<ScanResult>>;
    async fn list_results(&self, limit: i64, offset: i64) -> Result<Vec<ScanResult>>;
    async fn delete_result(&self, id: i64) -> Result<()>;
    async fn url_exists(&self, url: &str) -> Result<bool>;
    async fn search(&self, query: &str, limit: i64, offset: i64) -> Result<Vec<ScanResult>>;
    async fn get_stats(&self) -> Result<StorageStats>;
    async fn get_failed_urls(&self) -> Result<Vec<String>>;
    async fn clean_older_than(&self, days: i64) -> Result<u64>;
}

#[derive(Debug, serde::Serialize, utoipa::ToSchema)]
pub struct StorageStats {
    pub total_results: i64,
    pub successful: i64,
    pub failed: i64,
    pub total_technologies: i64,
}

pub async fn create_storage(uri: &str) -> Result<Box<dyn Storage>> {
    if uri.starts_with("sqlite://") {
        Ok(Box::new(SqliteStorage::new(uri).await?))
    } else if uri.starts_with("postgres://") || uri.starts_with("postgresql://") {
        Ok(Box::new(PostgresStorage::new(uri).await?))
    } else {
        anyhow::bail!("Unsupported database URI: {}", uri)
    }
}
