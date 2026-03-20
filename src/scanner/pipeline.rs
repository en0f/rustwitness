use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use tokio::sync::{mpsc, Mutex, Semaphore};

use crate::browser::{capture_screenshot, BrowserManager};
use crate::models::{ScanError, ScanResult};
use crate::preflight::PreflightClient;
use crate::storage::Storage;
use crate::tech::TechEngine;
use crate::writers::FanoutWriter;

/// Configuration for the scanner pipeline.
pub struct ScannerConfig {
    pub threads: usize,
    pub timeout: u64,
    pub delay: u64,
    pub resolution: (u32, u32),
    pub max_redirects: u32,
    pub destination: PathBuf,
    pub user_agent: Option<String>,
    pub headers: Vec<(String, String)>,
    pub proxy: Option<String>,
    pub preflight_only: bool,
    pub skip_existing: bool,
    pub retry_failed: bool,
    pub tech_file: Option<String>,
}

/// Summary of a completed scan run.
pub struct ScanSummary {
    pub total: usize,
    pub success: usize,
    pub failed: usize,
    pub duration: Duration,
}

/// The main scanner pipeline that orchestrates preflight, tech detection,
/// and browser screenshot capture across multiple URLs concurrently.
pub struct Scanner {
    config: ScannerConfig,
    storage: Option<Arc<dyn Storage>>,
    browser: Option<Arc<Mutex<BrowserManager>>>,
    preflight: Arc<PreflightClient>,
    tech_engine: Arc<TechEngine>,
}

impl Scanner {
    /// Create a new scanner with the given configuration, optional storage, and optional browser.
    pub fn new(
        config: ScannerConfig,
        storage: Option<Arc<dyn Storage>>,
        browser: Option<BrowserManager>,
    ) -> Result<Self> {
        let preflight = PreflightClient::new(
            config.proxy.as_deref(),
            config.user_agent.as_deref(),
            config.headers.clone(),
            config.timeout,
            config.max_redirects,
        )?;

        let tech_engine = match &config.tech_file {
            Some(path) => TechEngine::from_file(path)?,
            None => TechEngine::bundled()?,
        };

        Ok(Self {
            config,
            storage,
            browser: browser.map(|b| Arc::new(Mutex::new(b))),
            preflight: Arc::new(preflight),
            tech_engine: Arc::new(tech_engine),
        })
    }

    /// Run the scan pipeline over a set of URLs, writing results to the given writer.
    pub async fn run(&self, mut urls: Vec<String>, writer: &mut FanoutWriter) -> ScanSummary {
        let start = Instant::now();

        // 1. Dedup URLs
        urls = dedup_urls(urls);

        // 2. Skip existing if enabled
        if self.config.skip_existing {
            if let Some(storage) = &self.storage {
                let storage = Arc::clone(storage);
                let mut keep = Vec::with_capacity(urls.len());
                for url in urls {
                    match storage.url_exists(&url).await {
                        Ok(true) => {} // skip
                        _ => keep.push(url),
                    }
                }
                urls = keep;
            }
        }

        // 3. Add failed URLs if retry_failed
        if self.config.retry_failed {
            if let Some(storage) = &self.storage {
                if let Ok(failed) = storage.get_failed_urls().await {
                    urls.extend(failed);
                    urls = dedup_urls(urls);
                }
            }
        }

        let total = urls.len();

        // 4. Create progress bar
        let pb = ProgressBar::new(total as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template(
                    "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}",
                )
                .unwrap()
                .progress_chars("#>-"),
        );

        // 5. Ensure screenshot directory exists
        if !self.config.preflight_only {
            std::fs::create_dir_all(&self.config.destination).ok();
        }

        // 6. Process URLs concurrently
        let (tx, mut rx) = mpsc::channel::<ScanResult>(self.config.threads * 2);
        let semaphore = Arc::new(Semaphore::new(self.config.threads));

        let preflight = Arc::clone(&self.preflight);
        let tech_engine = Arc::clone(&self.tech_engine);
        let browser = self.browser.clone();
        let preflight_only = self.config.preflight_only;
        let resolution = self.config.resolution;
        let delay = self.config.delay;
        let timeout = self.config.timeout;
        let destination = self.config.destination.clone();

        // Spawn a task that fans out work for all URLs
        tokio::spawn(async move {
            let mut handles = Vec::with_capacity(urls.len());

            for url in urls {
                let permit = semaphore.clone().acquire_owned().await.unwrap();
                let tx = tx.clone();
                let preflight = Arc::clone(&preflight);
                let tech_engine = Arc::clone(&tech_engine);
                let browser = browser.clone();
                let destination = destination.clone();

                let handle = tokio::spawn(async move {
                    let result = process_url(
                        &url,
                        &preflight,
                        &tech_engine,
                        browser.as_ref(),
                        preflight_only,
                        resolution,
                        delay,
                        timeout,
                        &destination,
                    )
                    .await;

                    let _ = tx.send(result).await;
                    drop(permit);
                });

                handles.push(handle);
            }

            // Wait for all tasks to complete
            for handle in handles {
                let _ = handle.await;
            }
            // tx is dropped here when all clones are dropped, closing the channel
        });

        // 7. Collect results and write
        let mut success = 0;
        let mut failed = 0;
        while let Some(result) = rx.recv().await {
            if result.failed {
                failed += 1;
                pb.set_message(format!("FAIL: {}", result.url));
            } else {
                success += 1;
            }
            writer.write(&result).await;
            pb.inc(1);
        }

        pb.finish_with_message(format!("{} success, {} failed", success, failed));
        writer.flush().await;

        ScanSummary {
            total,
            success,
            failed,
            duration: start.elapsed(),
        }
    }
}

/// Process a single URL through the scan pipeline: preflight, tech detection,
/// and optionally screenshot capture.
#[allow(clippy::too_many_arguments)]
async fn process_url(
    url: &str,
    preflight: &PreflightClient,
    tech_engine: &TechEngine,
    browser: Option<&Arc<Mutex<BrowserManager>>>,
    preflight_only: bool,
    resolution: (u32, u32),
    delay: u64,
    timeout: u64,
    destination: &Path,
) -> ScanResult {
    // a) Run preflight
    let mut result = match preflight.execute(url).await {
        Ok(r) => r,
        Err(e) => {
            let err = ScanError::Preflight(e.to_string());
            return ScanResult::new(url.to_string()).mark_failed(&err);
        }
    };

    // b) Run tech detection on preflight results
    // Extract cookies from Set-Cookie headers for tech detection
    let cookies: Vec<(String, String)> = result
        .headers
        .iter()
        .filter(|h| h.key.eq_ignore_ascii_case("set-cookie"))
        .filter_map(|h| {
            let parts: Vec<&str> = h.value.splitn(2, '=').collect();
            if parts.len() == 2 {
                let value = parts[1].split(';').next().unwrap_or("").to_string();
                Some((parts[0].to_string(), value))
            } else {
                None
            }
        })
        .collect();

    // Use the DOM if available, otherwise an empty string for body-based detection
    let body = result.dom.as_deref().unwrap_or("");
    let technologies = tech_engine.detect(&result.headers, body, &cookies);
    result.technologies = technologies;

    // c) If not preflight_only, capture screenshot
    if !preflight_only {
        if let Some(browser) = browser {
            let target_url = result.final_url.as_deref().unwrap_or(url);
            let browser_guard = browser.lock().await;
            match browser_guard.new_page("about:blank").await {
                Ok(page) => {
                    drop(browser_guard); // Release lock during screenshot
                    match capture_screenshot(&page, target_url, resolution, delay, timeout).await {
                        Ok(screenshot_data) => {
                            // d) Compute perception hash from screenshot
                            if let Ok(phash) = compute_phash(&screenshot_data.png_bytes) {
                                result.perception_hash = Some(phash);
                            }

                            // Store DOM and logs
                            result.dom = screenshot_data.dom;
                            if !screenshot_data.console_logs.is_empty() {
                                result.console_logs = Some(screenshot_data.console_logs.join("\n"));
                            }
                            if !screenshot_data.network_logs.is_empty() {
                                result.network_logs = Some(screenshot_data.network_logs.join("\n"));
                            }

                            // e) Save screenshot to file
                            let filename = url_to_filename(url);
                            let screenshot_path = destination.join(&filename);
                            if let Ok(()) =
                                tokio::fs::write(&screenshot_path, &screenshot_data.png_bytes).await
                            {
                                result.screenshot_path =
                                    Some(screenshot_path.to_string_lossy().to_string());
                            }
                        }
                        Err(e) => {
                            tracing::warn!("Screenshot failed for {}: {}", url, e);
                            // Not marking as failed — preflight succeeded
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to create browser page for {}: {}", url, e);
                }
            }
        }
    }

    result.created_at = Some(chrono::Utc::now());
    result
}

/// Remove duplicate URLs while preserving order.
pub fn dedup_urls(urls: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    urls.into_iter()
        .filter(|u| seen.insert(u.clone()))
        .collect()
}

/// Compute a perceptual hash (gradient/difference hash) from PNG bytes.
///
/// Returns a 16-character hexadecimal string representing the 64-bit hash.
pub fn compute_phash(png_bytes: &[u8]) -> Result<String> {
    use img_hash::{HashAlg, HasherConfig};
    use std::io::Cursor;

    // Decode with the project's image crate (v0.25) which has PNG support
    let decoded = image::ImageReader::new(Cursor::new(png_bytes))
        .with_guessed_format()?
        .decode()?;

    // Convert to grayscale and get raw bytes
    let gray = decoded.to_luma8();
    let (w, h) = gray.dimensions();

    // Construct an img_hash::image::GrayImage (image v0.23) from raw bytes
    let gray_023 = img_hash::image::GrayImage::from_raw(w, h, gray.into_raw())
        .ok_or_else(|| anyhow::anyhow!("Failed to create GrayImage from raw bytes"))?;

    let hasher = HasherConfig::new()
        .hash_alg(HashAlg::Gradient)
        .hash_size(8, 8)
        .to_hasher();

    let hash = hasher.hash_image(&gray_023);
    let hex: String = hash
        .as_bytes()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect();

    Ok(hex)
}

/// Convert a URL to a safe filesystem filename for screenshot storage.
fn url_to_filename(url: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    let hash = hasher.finish();
    format!("{:016x}.png", hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dedup_urls() {
        let urls = vec![
            "https://example.com".into(),
            "https://example.com".into(),
            "https://other.com".into(),
        ];
        let deduped = dedup_urls(urls);
        assert_eq!(deduped.len(), 2);
    }

    #[test]
    fn test_compute_phash_format() {
        // Create a small test PNG using the project's image crate (v0.25)
        use std::io::Cursor;

        let img = image::RgbImage::new(100, 100);
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();

        let hash = compute_phash(&buf).unwrap();
        // Should be 16 hex chars (64 bits = 8 bytes = 16 hex chars)
        assert_eq!(
            hash.len(),
            16,
            "phash should be 16 hex chars, got: {}",
            hash
        );
        assert!(
            hash.chars().all(|c| c.is_ascii_hexdigit()),
            "phash should be hex: {}",
            hash
        );
    }

    #[test]
    fn test_url_to_filename() {
        let filename = url_to_filename("https://example.com");
        assert!(filename.ends_with(".png"));
        // Should be deterministic
        assert_eq!(filename, url_to_filename("https://example.com"));
        // Different URL should produce different filename
        assert_ne!(filename, url_to_filename("https://other.com"));
    }
}
