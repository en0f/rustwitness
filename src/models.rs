use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ScanResult {
    pub id: Option<i64>,
    pub url: String,
    pub final_url: Option<String>,
    pub response_code: Option<i32>,
    pub response_reason: Option<String>,
    pub proto: Option<String>,
    pub content_length: Option<i64>,
    pub title: Option<String>,
    pub perception_hash: Option<String>,
    pub screenshot_path: Option<String>,
    pub dom: Option<String>,
    pub console_logs: Option<String>,
    pub network_logs: Option<String>,
    pub is_pdf: bool,
    pub failed: bool,
    pub failed_reason: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub headers: Vec<Header>,
    pub tls: Option<TlsCertificate>,
    pub technologies: Vec<Technology>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Header {
    pub id: Option<i64>,
    pub result_id: Option<i64>,
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct TlsCertificate {
    pub id: Option<i64>,
    pub result_id: Option<i64>,
    pub subject_cn: Option<String>,
    pub issuer_cn: Option<String>,
    pub dns_names: Option<String>,
    pub not_before: Option<DateTime<Utc>>,
    pub not_after: Option<DateTime<Utc>>,
    pub serial_number: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Technology {
    pub id: Option<i64>,
    pub result_id: Option<i64>,
    pub name: String,
    pub version: Option<String>,
    pub category: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("preflight failed: {0}")]
    Preflight(String),
    #[error("browser failed: {0}")]
    Browser(String),
    #[error("timeout after {0}s")]
    Timeout(u64),
    #[error("chrome crashed: {0}")]
    ChromeCrash(String),
    #[error("invalid url: {0}")]
    InvalidUrl(String),
}

impl ScanResult {
    pub fn new(url: String) -> Self {
        Self {
            id: None,
            url,
            final_url: None,
            response_code: None,
            response_reason: None,
            proto: None,
            content_length: None,
            title: None,
            perception_hash: None,
            screenshot_path: None,
            dom: None,
            console_logs: None,
            network_logs: None,
            is_pdf: false,
            failed: false,
            failed_reason: None,
            created_at: None,
            headers: Vec::new(),
            tls: None,
            technologies: Vec::new(),
        }
    }

    pub fn mark_failed(mut self, error: &ScanError) -> Self {
        self.failed = true;
        self.failed_reason = Some(error.to_string());
        self
    }
}
