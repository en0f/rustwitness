use std::time::Duration;

use anyhow::{Context, Result};
use chromiumoxide::page::ScreenshotParams;
use chromiumoxide::Page;
use chromiumoxide_cdp::cdp::browser_protocol::page::CaptureScreenshotFormat;

/// Data captured from a screenshot operation.
pub struct ScreenshotData {
    pub png_bytes: Vec<u8>,
    pub dom: Option<String>,
    pub console_logs: Vec<String>,
    pub network_logs: Vec<String>,
}

/// Capture a screenshot of the given URL on the provided page.
///
/// Steps:
/// 1. Navigate to the URL
/// 2. Wait for page load
/// 3. Optional delay for dynamic content
/// 4. Capture PNG screenshot
/// 5. Extract DOM via JavaScript
///
/// The entire operation is wrapped in a timeout. On timeout, a partial result
/// is not returned — the function returns an error.
pub async fn capture_screenshot(
    page: &Page,
    url: &str,
    _resolution: (u32, u32),
    delay_secs: u64,
    timeout_secs: u64,
) -> Result<ScreenshotData> {
    let result = tokio::time::timeout(
        Duration::from_secs(timeout_secs),
        capture_screenshot_inner(page, url, delay_secs),
    )
    .await;

    match result {
        Ok(inner) => inner,
        Err(_) => anyhow::bail!("Screenshot timed out after {}s for {}", timeout_secs, url),
    }
}

async fn capture_screenshot_inner(
    page: &Page,
    url: &str,
    delay_secs: u64,
) -> Result<ScreenshotData> {
    // 1. Navigate to the URL and wait for load
    page.goto(url)
        .await
        .context(format!("Failed to navigate to {}", url))?;

    // 2. If delay > 0, sleep to allow dynamic content to render
    if delay_secs > 0 {
        tokio::time::sleep(Duration::from_secs(delay_secs)).await;
    }

    // 3. Capture screenshot as PNG bytes
    let png_bytes = page
        .screenshot(
            ScreenshotParams::builder()
                .format(CaptureScreenshotFormat::Png)
                .full_page(false)
                .build(),
        )
        .await
        .context("Failed to capture screenshot")?;

    // 4. Extract DOM via JavaScript
    let dom = match page
        .evaluate("document.documentElement.outerHTML")
        .await
    {
        Ok(result) => result.into_value::<String>().ok(),
        Err(_) => None,
    };

    // Console and network logs require event listeners set up before navigation.
    // For now, return empty vectors — a future enhancement can wire up CDP event
    // subscriptions (Runtime.consoleAPICalled, Network.requestWillBeSent, etc.)
    let console_logs = Vec::new();
    let network_logs = Vec::new();

    Ok(ScreenshotData {
        png_bytes,
        dom,
        console_logs,
        network_logs,
    })
}
