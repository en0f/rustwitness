use anyhow::Result;
use async_trait::async_trait;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;

use super::{Storage, StorageStats};
use crate::models::{Header, ScanResult, Technology, TlsCertificate};

pub struct SqliteStorage {
    pool: SqlitePool,
}

impl SqliteStorage {
    pub async fn new(uri: &str) -> Result<Self> {
        let opts = SqliteConnectOptions::from_str(uri)?
            .create_if_missing(true)
            .foreign_keys(true);

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(opts)
            .await?;

        // Enable WAL mode
        sqlx::query("PRAGMA journal_mode=WAL")
            .execute(&pool)
            .await?;

        // Run migration
        let migration_sql = include_str!("../../migrations/sqlite/001_initial.sql");
        for statement in migration_sql.split(';') {
            let trimmed = statement.trim();
            if !trimmed.is_empty() {
                sqlx::query(trimmed).execute(&pool).await?;
            }
        }

        Ok(Self { pool })
    }

    async fn fetch_headers(&self, result_id: i64) -> Result<Vec<Header>> {
        let rows = sqlx::query("SELECT id, result_id, key, value FROM headers WHERE result_id = ?")
            .bind(result_id)
            .fetch_all(&self.pool)
            .await?;

        Ok(rows
            .iter()
            .map(|r| Header {
                id: Some(r.get("id")),
                result_id: Some(r.get("result_id")),
                key: r.get("key"),
                value: r.get("value"),
            })
            .collect())
    }

    async fn fetch_tls(&self, result_id: i64) -> Result<Option<TlsCertificate>> {
        let row = sqlx::query(
            "SELECT id, result_id, subject_cn, issuer_cn, dns_names, not_before, not_after, serial_number \
             FROM tls_certificates WHERE result_id = ?"
        )
        .bind(result_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| TlsCertificate {
            id: Some(r.get("id")),
            result_id: Some(r.get("result_id")),
            subject_cn: r.get("subject_cn"),
            issuer_cn: r.get("issuer_cn"),
            dns_names: r.get("dns_names"),
            not_before: r.get("not_before"),
            not_after: r.get("not_after"),
            serial_number: r.get("serial_number"),
        }))
    }

    async fn fetch_technologies(&self, result_id: i64) -> Result<Vec<Technology>> {
        let rows = sqlx::query(
            "SELECT id, result_id, name, version, category FROM technologies WHERE result_id = ?",
        )
        .bind(result_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .iter()
            .map(|r| Technology {
                id: Some(r.get("id")),
                result_id: Some(r.get("result_id")),
                name: r.get("name"),
                version: r.get("version"),
                category: r.get("category"),
            })
            .collect())
    }

    fn row_to_scan_result(&self, row: &sqlx::sqlite::SqliteRow) -> ScanResult {
        ScanResult {
            id: Some(row.get("id")),
            url: row.get("url"),
            final_url: row.get("final_url"),
            response_code: row.get("response_code"),
            response_reason: row.get("response_reason"),
            proto: row.get("proto"),
            content_length: row.get("content_length"),
            title: row.get("title"),
            perception_hash: row.get("perception_hash"),
            screenshot_path: row.get("screenshot_path"),
            dom: row.get("dom"),
            console_logs: row.get("console_logs"),
            network_logs: row.get("network_logs"),
            is_pdf: row.get("is_pdf"),
            failed: row.get("failed"),
            failed_reason: row.get("failed_reason"),
            created_at: row.get("created_at"),
            headers: Vec::new(),
            tls: None,
            technologies: Vec::new(),
        }
    }
}

#[async_trait]
impl Storage for SqliteStorage {
    async fn insert_result(&self, result: &ScanResult) -> Result<i64> {
        let mut tx = self.pool.begin().await?;

        let row = sqlx::query(
            "INSERT INTO results (url, final_url, response_code, response_reason, proto, \
             content_length, title, perception_hash, screenshot_path, dom, console_logs, \
             network_logs, is_pdf, failed, failed_reason) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&result.url)
        .bind(&result.final_url)
        .bind(result.response_code)
        .bind(&result.response_reason)
        .bind(&result.proto)
        .bind(result.content_length)
        .bind(&result.title)
        .bind(&result.perception_hash)
        .bind(&result.screenshot_path)
        .bind(&result.dom)
        .bind(&result.console_logs)
        .bind(&result.network_logs)
        .bind(result.is_pdf)
        .bind(result.failed)
        .bind(&result.failed_reason)
        .execute(&mut *tx)
        .await?;

        let result_id = row.last_insert_rowid();

        for header in &result.headers {
            sqlx::query("INSERT INTO headers (result_id, key, value) VALUES (?, ?, ?)")
                .bind(result_id)
                .bind(&header.key)
                .bind(&header.value)
                .execute(&mut *tx)
                .await?;
        }

        if let Some(tls) = &result.tls {
            sqlx::query(
                "INSERT INTO tls_certificates (result_id, subject_cn, issuer_cn, dns_names, \
                 not_before, not_after, serial_number) VALUES (?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(result_id)
            .bind(&tls.subject_cn)
            .bind(&tls.issuer_cn)
            .bind(&tls.dns_names)
            .bind(tls.not_before)
            .bind(tls.not_after)
            .bind(&tls.serial_number)
            .execute(&mut *tx)
            .await?;
        }

        for tech in &result.technologies {
            sqlx::query(
                "INSERT INTO technologies (result_id, name, version, category) VALUES (?, ?, ?, ?)",
            )
            .bind(result_id)
            .bind(&tech.name)
            .bind(&tech.version)
            .bind(&tech.category)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(result_id)
    }

    async fn get_result(&self, id: i64) -> Result<Option<ScanResult>> {
        let row = sqlx::query(
            "SELECT id, url, final_url, response_code, response_reason, proto, content_length, \
             title, perception_hash, screenshot_path, dom, console_logs, network_logs, \
             is_pdf, failed, failed_reason, created_at FROM results WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            None => Ok(None),
            Some(row) => {
                let result_id: i64 = row.get("id");
                let mut scan_result = self.row_to_scan_result(&row);
                scan_result.headers = self.fetch_headers(result_id).await?;
                scan_result.tls = self.fetch_tls(result_id).await?;
                scan_result.technologies = self.fetch_technologies(result_id).await?;
                Ok(Some(scan_result))
            }
        }
    }

    async fn list_results(&self, limit: i64, offset: i64) -> Result<Vec<ScanResult>> {
        let rows = sqlx::query(
            "SELECT id, url, final_url, response_code, response_reason, proto, content_length, \
             title, perception_hash, screenshot_path, dom, console_logs, network_logs, \
             is_pdf, failed, failed_reason, created_at FROM results ORDER BY id DESC LIMIT ? OFFSET ?"
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(&self.pool)
        .await?;

        let mut results = Vec::with_capacity(rows.len());
        for row in &rows {
            let result_id: i64 = row.get("id");
            let mut scan_result = self.row_to_scan_result(row);
            scan_result.headers = self.fetch_headers(result_id).await?;
            scan_result.tls = self.fetch_tls(result_id).await?;
            scan_result.technologies = self.fetch_technologies(result_id).await?;
            results.push(scan_result);
        }
        Ok(results)
    }

    async fn delete_result(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM results WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn url_exists(&self, url: &str) -> Result<bool> {
        let row = sqlx::query("SELECT EXISTS(SELECT 1 FROM results WHERE url = ?) AS e")
            .bind(url)
            .fetch_one(&self.pool)
            .await?;
        let exists: bool = row.get("e");
        Ok(exists)
    }

    async fn search(&self, query: &str, limit: i64, offset: i64) -> Result<Vec<ScanResult>> {
        let mut conditions: Vec<String> = Vec::new();
        let mut bind_values: Vec<String> = Vec::new();
        let mut needs_tech_join = false;
        let mut needs_header_join = false;
        let mut free_text_parts: Vec<String> = Vec::new();

        for token in query.split_whitespace() {
            if let Some(val) = token.strip_prefix("title:") {
                conditions.push("r.title LIKE ?".to_string());
                bind_values.push(format!("%{}%", val));
            } else if let Some(val) = token.strip_prefix("tech:") {
                needs_tech_join = true;
                conditions.push("t.name LIKE ?".to_string());
                bind_values.push(format!("%{}%", val));
            } else if let Some(val) = token.strip_prefix("header:") {
                needs_header_join = true;
                conditions.push("h.value LIKE ?".to_string());
                bind_values.push(format!("%{}%", val));
            } else if let Some(val) = token.strip_prefix("body:") {
                conditions.push("r.dom LIKE ?".to_string());
                bind_values.push(format!("%{}%", val));
            } else if let Some(val) = token.strip_prefix("p:") {
                conditions.push("r.response_code = ?".to_string());
                bind_values.push(val.to_string());
            } else {
                free_text_parts.push(token.to_string());
            }
        }

        if !free_text_parts.is_empty() {
            let text = free_text_parts.join(" ");
            conditions.push("(r.url LIKE ? OR r.final_url LIKE ? OR r.title LIKE ?)".to_string());
            let pattern = format!("%{}%", text);
            bind_values.push(pattern.clone());
            bind_values.push(pattern.clone());
            bind_values.push(pattern);
        }

        let mut sql = String::from(
            "SELECT DISTINCT r.id, r.url, r.final_url, r.response_code, r.response_reason, \
             r.proto, r.content_length, r.title, r.perception_hash, r.screenshot_path, \
             r.dom, r.console_logs, r.network_logs, r.is_pdf, r.failed, r.failed_reason, \
             r.created_at FROM results r",
        );

        if needs_tech_join {
            sql.push_str(" JOIN technologies t ON t.result_id = r.id");
        }
        if needs_header_join {
            sql.push_str(" JOIN headers h ON h.result_id = r.id");
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        sql.push_str(" ORDER BY r.id DESC LIMIT ? OFFSET ?");

        let mut q = sqlx::query(&sql);
        for val in &bind_values {
            q = q.bind(val);
        }
        q = q.bind(limit).bind(offset);

        let rows = q.fetch_all(&self.pool).await?;

        let mut results = Vec::with_capacity(rows.len());
        for row in &rows {
            let result_id: i64 = row.get("id");
            let mut scan_result = self.row_to_scan_result(row);
            scan_result.headers = self.fetch_headers(result_id).await?;
            scan_result.tls = self.fetch_tls(result_id).await?;
            scan_result.technologies = self.fetch_technologies(result_id).await?;
            results.push(scan_result);
        }
        Ok(results)
    }

    async fn get_stats(&self) -> Result<StorageStats> {
        let row = sqlx::query(
            "SELECT \
             (SELECT COUNT(*) FROM results) AS total_results, \
             (SELECT COUNT(*) FROM results WHERE failed = 0) AS successful, \
             (SELECT COUNT(*) FROM results WHERE failed = 1) AS failed, \
             (SELECT COUNT(*) FROM technologies) AS total_technologies",
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(StorageStats {
            total_results: row.get("total_results"),
            successful: row.get("successful"),
            failed: row.get("failed"),
            total_technologies: row.get("total_technologies"),
        })
    }

    async fn get_failed_urls(&self) -> Result<Vec<String>> {
        let rows = sqlx::query("SELECT url FROM results WHERE failed = 1")
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.iter().map(|r| r.get("url")).collect())
    }

    async fn clean_older_than(&self, days: i64) -> Result<u64> {
        let result = sqlx::query(
            "DELETE FROM results WHERE created_at < datetime('now', '-' || ? || ' days')",
        )
        .bind(days)
        .execute(&self.pool)
        .await?;

        Ok(result.rows_affected())
    }
}
