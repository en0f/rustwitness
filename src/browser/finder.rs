use std::path::PathBuf;

use anyhow::Result;

/// Find Chrome/Chromium binary on the system.
///
/// Search order:
/// 1. Explicit path (if provided and exists)
/// 2. Common OS-specific locations
/// 3. PATH lookup via `which`
pub fn find_chrome(explicit_path: Option<&str>) -> Result<PathBuf> {
    // 1. If explicit path provided, verify it exists and return
    if let Some(path) = explicit_path {
        let p = PathBuf::from(path);
        if p.exists() {
            return Ok(p);
        }
        anyhow::bail!("Chrome not found at specified path: {}", path);
    }

    // 2. Search common locations by OS
    let candidates = if cfg!(target_os = "macos") {
        vec![
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary",
        ]
    } else if cfg!(target_os = "linux") {
        vec![
            "google-chrome",
            "google-chrome-stable",
            "chromium",
            "chromium-browser",
        ]
    } else {
        vec!["chrome.exe"]
    };

    // Check each candidate — full paths via exists(), short names via PATH lookup
    for candidate in candidates {
        let path = PathBuf::from(candidate);
        if path.exists() {
            return Ok(path);
        }
        // Check if it's in PATH using `which`
        if let Ok(output) = std::process::Command::new("which").arg(candidate).output() {
            if output.status.success() {
                let found = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !found.is_empty() {
                    return Ok(PathBuf::from(found));
                }
            }
        }
    }

    anyhow::bail!(
        "Chrome/Chromium not found. Install it or use --chrome-path to specify location.\n\
         macOS: brew install --cask google-chrome\n\
         Linux: apt install chromium-browser\n\
         Or use --auto-download to download Chromium automatically."
    )
}

/// Download Chromium to ~/.rustwitness/chromium/ (stub for future implementation).
pub async fn download_chromium() -> Result<PathBuf> {
    let dest = dirs::home_dir()
        .unwrap_or_default()
        .join(".rustwitness")
        .join("chromium");
    std::fs::create_dir_all(&dest)?;
    // Full download implementation is complex — defer to a future task
    anyhow::bail!("Auto-download not yet implemented. Please install Chrome manually.")
}
