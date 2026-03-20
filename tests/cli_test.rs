use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn test_version_flag() {
    Command::cargo_bin("rustwitness")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("rustwitness"));
}

#[test]
fn test_help_flag() {
    Command::cargo_bin("rustwitness")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("scan"))
        .stdout(predicate::str::contains("server"))
        .stdout(predicate::str::contains("db"));
}

#[test]
fn test_scan_single_requires_url() {
    Command::cargo_bin("rustwitness")
        .unwrap()
        .args(["scan", "single"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--url"));
}

#[test]
fn test_scan_file_requires_input() {
    Command::cargo_bin("rustwitness")
        .unwrap()
        .args(["scan", "file"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("--input-file"));
}
