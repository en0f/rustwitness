pub mod finder;
pub mod manager;
pub mod screenshot;

pub use finder::find_chrome;
pub use manager::{BrowserConfig, BrowserManager};
pub use screenshot::{capture_screenshot, ScreenshotData};

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires Chrome installed
    async fn test_browser_launches() {
        let config = BrowserConfig::default();
        let manager = BrowserManager::launch(config).await.unwrap();
        assert!(manager.health_check().await);
        manager.shutdown().await;
    }
}
