use anyhow::{Context, Result};
use regex::Regex;
use reqwest::redirect::Policy;
use std::time::Duration;

use crate::models::{Header, ScanResult};

pub struct PreflightClient {
    client: reqwest::Client,
}

impl PreflightClient {
    pub fn new(
        proxy: Option<&str>,
        user_agent: Option<&str>,
        headers: Vec<(String, String)>,
        timeout_secs: u64,
        max_redirects: u32,
    ) -> Result<Self> {
        let ua = user_agent.unwrap_or("rustwitness/0.1.0");

        let mut default_headers = reqwest::header::HeaderMap::new();
        for (key, value) in &headers {
            let header_name = reqwest::header::HeaderName::from_bytes(key.as_bytes())
                .with_context(|| format!("invalid header name: {}", key))?;
            let header_value = reqwest::header::HeaderValue::from_str(value)
                .with_context(|| format!("invalid header value: {}", value))?;
            default_headers.insert(header_name, header_value);
        }

        let mut builder = reqwest::Client::builder()
            .timeout(Duration::from_secs(timeout_secs))
            .redirect(Policy::limited(max_redirects as usize))
            .user_agent(ua)
            .default_headers(default_headers)
            .danger_accept_invalid_certs(true);

        if let Some(proxy_url) = proxy {
            let proxy = reqwest::Proxy::all(proxy_url)
                .with_context(|| format!("invalid proxy URL: {}", proxy_url))?;
            builder = builder.proxy(proxy);
        }

        let client = builder.build().context("failed to build HTTP client")?;

        Ok(Self { client })
    }

    pub async fn execute(&self, url: &str) -> Result<ScanResult> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .context("preflight request failed")?;

        let mut result = ScanResult::new(url.to_string());

        // Capture final URL (after redirects)
        result.final_url = Some(response.url().to_string());

        // Capture status
        let status = response.status();
        result.response_code = Some(status.as_u16() as i32);
        result.response_reason = Some(
            status
                .canonical_reason()
                .unwrap_or("Unknown")
                .to_string(),
        );

        // Capture HTTP version
        result.proto = Some(format!("{:?}", response.version()));

        // Capture content-length from header
        if let Some(cl) = response.content_length() {
            result.content_length = Some(cl as i64);
        }

        // Capture response headers
        result.headers = response
            .headers()
            .iter()
            .map(|(name, value)| Header {
                id: None,
                result_id: None,
                key: name.as_str().to_string(),
                value: value.to_str().unwrap_or("").to_string(),
            })
            .collect();

        // Extract TLS certificate info if HTTPS
        // reqwest does not expose TLS peer certificates directly through its public API,
        // so we leave tls as None. A future enhancement could use rustls callbacks.
        if url.starts_with("https://") || url.starts_with("HTTPS://") {
            // TLS info not directly extractable from reqwest; leave as None.
            result.tls = None;
        }

        // Read body for title extraction
        let body = response
            .text()
            .await
            .unwrap_or_default();

        // Extract title from HTML
        let title_re = Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap();
        if let Some(captures) = title_re.captures(&body) {
            if let Some(title_match) = captures.get(1) {
                let title = title_match.as_str().trim().to_string();
                if !title.is_empty() {
                    result.title = Some(title);
                }
            }
        }

        Ok(result)
    }
}
