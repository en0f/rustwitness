use std::time::Duration;

use anyhow::{Context, Result};
use chromiumoxide::browser::{Browser, BrowserConfig as ChromeBrowserConfig};
use chromiumoxide::handler::viewport::Viewport;
use futures::StreamExt;
use tokio::task::JoinHandle;

use super::finder;

/// Configuration for launching or connecting to a Chrome instance.
pub struct BrowserConfig {
    pub chrome_path: Option<String>,
    pub wss_url: Option<String>,
    pub proxy: Option<String>,
    pub user_agent: Option<String>,
    pub auto_download: bool,
    pub window_width: u32,
    pub window_height: u32,
    pub request_timeout_secs: u64,
    pub launch_timeout_secs: u64,
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            chrome_path: None,
            wss_url: None,
            proxy: None,
            user_agent: None,
            auto_download: false,
            window_width: 1440,
            window_height: 900,
            request_timeout_secs: 30,
            launch_timeout_secs: 30,
        }
    }
}

/// Manages the Chrome browser lifecycle — launch, page creation, shutdown.
pub struct BrowserManager {
    browser: Browser,
    _handler_task: JoinHandle<()>,
    #[allow(dead_code)]
    config: BrowserConfig,
}

impl BrowserManager {
    /// Launch a new headless Chrome instance with the given configuration.
    pub async fn launch(config: BrowserConfig) -> Result<Self> {
        // Resolve Chrome binary path
        let chrome_path = if config.auto_download {
            match finder::find_chrome(config.chrome_path.as_deref()) {
                Ok(path) => path,
                Err(_) => finder::download_chromium().await?,
            }
        } else {
            finder::find_chrome(config.chrome_path.as_deref())?
        };

        // Build chromiumoxide BrowserConfig
        let mut builder = ChromeBrowserConfig::builder()
            .chrome_executable(&chrome_path)
            .new_headless_mode()
            .no_sandbox()
            .window_size(config.window_width, config.window_height)
            .viewport(Viewport {
                width: config.window_width,
                height: config.window_height,
                device_scale_factor: None,
                emulating_mobile: false,
                is_landscape: false,
                has_touch: false,
            })
            .request_timeout(Duration::from_secs(config.request_timeout_secs))
            .launch_timeout(Duration::from_secs(config.launch_timeout_secs))
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--disable-background-networking")
            .arg("--disable-extensions")
            .arg("--disable-sync")
            .arg("--metrics-recording-only")
            .arg("--no-first-run");

        // Add proxy arg if configured
        if let Some(ref proxy) = config.proxy {
            builder = builder.arg(format!("--proxy-server={}", proxy));
        }

        // Add user agent arg if configured
        if let Some(ref ua) = config.user_agent {
            builder = builder.arg(format!("--user-agent={}", ua));
        }

        let browser_config = builder
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to build browser config: {}", e))?;

        let (browser, mut handler) = Browser::launch(browser_config)
            .await
            .context("Failed to launch Chrome")?;

        // Spawn the handler as a background task — it drives the CDP connection
        let handler_task = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                if event.is_err() {
                    break;
                }
            }
        });

        Ok(Self {
            browser,
            _handler_task: handler_task,
            config,
        })
    }

    /// Connect to an already-running Chrome instance via WebSocket URL.
    pub async fn connect_wss(url: &str, config: BrowserConfig) -> Result<Self> {
        let (browser, mut handler) = Browser::connect(url)
            .await
            .context("Failed to connect to Chrome via WebSocket")?;

        let handler_task = tokio::spawn(async move {
            while let Some(event) = handler.next().await {
                if event.is_err() {
                    break;
                }
            }
        });

        Ok(Self {
            browser,
            _handler_task: handler_task,
            config,
        })
    }

    /// Create a new browser page (tab).
    pub async fn new_page(&self, url: &str) -> Result<chromiumoxide::Page> {
        let page = self
            .browser
            .new_page(url)
            .await
            .context("Failed to create new page")?;
        Ok(page)
    }

    /// Check if the browser is still alive by attempting to create and navigate a page.
    pub async fn health_check(&self) -> bool {
        self.browser.new_page("about:blank").await.is_ok()
    }

    /// Gracefully shut down the browser. Consumes self.
    pub async fn shutdown(mut self) {
        let _ = self.browser.close().await;
        self._handler_task.abort();
    }
}
