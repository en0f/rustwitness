use std::process::Command;

fn main() {
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output();
    let sha = output
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=GIT_SHA={}", sha.trim());

    let tech_path = std::path::Path::new("data/technologies.json");
    let tech_date = if tech_path.exists() {
        let meta = std::fs::metadata(tech_path).unwrap();
        let modified: chrono::DateTime<chrono::Utc> = meta.modified().unwrap().into();
        modified.format("%Y-%m-%d").to_string()
    } else {
        "unknown".to_string()
    };
    println!("cargo:rustc-env=WAPPALYZER_DATE={tech_date}");
    println!("cargo:rerun-if-changed=data/technologies.json");
}
