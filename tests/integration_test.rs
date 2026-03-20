use assert_cmd::Command;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;

fn cmd() -> Command {
    Command::cargo_bin("rustwitness").unwrap()
}

#[test]
fn test_version_output() {
    cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("rustwitness"))
        .stdout(predicate::str::contains("Wappalyzer"));
}

#[test]
fn test_scan_single_preflight_only() {
    let dir = TempDir::new().unwrap();
    let db_path = dir.path().join("test.db");
    let db_uri = format!("sqlite://{}?mode=rwc", db_path.display());
    cmd()
        .args([
            "scan",
            "single",
            "--url",
            "https://example.com",
            "--preflight-only",
            "--db-uri",
            &db_uri,
            "--destination",
            dir.path().to_str().unwrap(),
        ])
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();
    assert!(db_path.exists());
}

#[test]
fn test_scan_file_with_jsonl_output() {
    let dir = TempDir::new().unwrap();
    let jsonl = dir.path().join("out.jsonl");
    cmd()
        .args([
            "scan",
            "file",
            "--input-file",
            "testdata/urls.txt",
            "--preflight-only",
            "--no-db",
            "--write-jsonl",
            jsonl.to_str().unwrap(),
        ])
        .timeout(std::time::Duration::from_secs(120))
        .assert()
        .success();
    let content = fs::read_to_string(&jsonl).unwrap();
    assert!(content.lines().count() >= 1);
    // Verify each line is valid JSON
    for line in content.lines() {
        serde_json::from_str::<serde_json::Value>(line).unwrap();
    }
}

#[test]
fn test_scan_cidr_max_safety() {
    // 10.0.0.0/8 has 16M+ IPs, with port 80 that's 16M+ URLs, exceeding cidr-max of 100
    cmd()
        .args([
            "scan",
            "cidr",
            "--cidr",
            "10.0.0.0/8",
            "--ports",
            "80",
            "--cidr-max",
            "100",
            "--preflight-only",
            "--no-db",
        ])
        .assert()
        .failure()
        .stderr(
            predicate::str::contains("exceed")
                .or(predicate::str::contains("limit"))
                .or(predicate::str::contains("max")),
        );
}

#[test]
fn test_scan_nmap_xml() {
    cmd()
        .args([
            "scan",
            "nmap",
            "--input-file",
            "testdata/nmap_sample.xml",
            "--preflight-only",
            "--no-db",
            "--write-stdout",
        ])
        .timeout(std::time::Duration::from_secs(120))
        .assert()
        .success();
}

#[test]
fn test_scan_nessus_xml() {
    cmd()
        .args([
            "scan",
            "nessus",
            "--input-file",
            "testdata/nessus_sample.nessus",
            "--preflight-only",
            "--no-db",
            "--write-stdout",
        ])
        .timeout(std::time::Duration::from_secs(120))
        .assert()
        .success();
}

#[test]
fn test_db_stats_empty() {
    let dir = TempDir::new().unwrap();
    let db_path = dir.path().join("empty.db");
    let db_uri = format!("sqlite://{}?mode=rwc", db_path.display());
    cmd()
        .args(["db", "stats", "--db-uri", &db_uri])
        .assert()
        .success()
        .stdout(predicate::str::contains("0"));
}

#[test]
fn test_db_stats_after_scan() {
    let dir = TempDir::new().unwrap();
    let db_path = dir.path().join("test.db");
    let db_uri = format!("sqlite://{}?mode=rwc", db_path.display());
    // Scan first
    cmd()
        .args([
            "scan",
            "single",
            "--url",
            "https://example.com",
            "--preflight-only",
            "--db-uri",
            &db_uri,
        ])
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();
    // Then check stats
    cmd()
        .args(["db", "stats", "--db-uri", &db_uri])
        .assert()
        .success()
        .stdout(predicate::str::contains("1 total").or(predicate::str::contains("Results:")));
}

#[test]
fn test_scan_csv_output() {
    let dir = TempDir::new().unwrap();
    let csv = dir.path().join("out.csv");
    cmd()
        .args([
            "scan",
            "single",
            "--url",
            "https://example.com",
            "--preflight-only",
            "--no-db",
            "--write-csv",
            csv.to_str().unwrap(),
        ])
        .timeout(std::time::Duration::from_secs(60))
        .assert()
        .success();
    let content = fs::read_to_string(&csv).unwrap();
    // Should have header row + at least 1 data row
    assert!(content.lines().count() >= 2);
    assert!(content.contains("https://example.com"));
}

#[test]
fn test_server_ping() {
    let dir = TempDir::new().unwrap();
    let db_path = dir.path().join("test.db");
    let db_uri = format!("sqlite://{}?mode=rwc", db_path.display());

    // Start server on a high port unlikely to conflict
    let port = 17171u16;
    let mut child = std::process::Command::new(assert_cmd::cargo::cargo_bin("rustwitness"))
        .args(["server", "--port", &port.to_string(), "--db-uri", &db_uri])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();

    // Wait for server to start
    std::thread::sleep(std::time::Duration::from_secs(3));

    // Hit /api/ping
    let resp = reqwest::blocking::get(format!("http://127.0.0.1:{}/api/ping", port));

    // Clean up
    child.kill().ok();
    child.wait().ok();

    let resp = resp.expect("Failed to connect to server");
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.text().unwrap(), "pong");
}
