use rustwitness::models::*;
use rustwitness::writers::*;
use std::io::Read;
use tempfile::NamedTempFile;

fn sample_result() -> ScanResult {
    let mut r = ScanResult::new("https://example.com".into());
    r.response_code = Some(200);
    r.title = Some("Example".into());
    r.headers.push(Header {
        id: None,
        result_id: None,
        key: "server".into(),
        value: "nginx".into(),
    });
    r.technologies.push(Technology {
        id: None,
        result_id: None,
        name: "Nginx".into(),
        version: Some("1.24".into()),
        category: Some("Web servers".into()),
    });
    r
}

#[tokio::test]
async fn test_jsonl_writer() {
    let file = NamedTempFile::new().unwrap();
    let path = file.path().to_str().unwrap().to_string();
    let mut writer = JsonlWriter::new(&path).unwrap();
    writer.write(&sample_result()).await.unwrap();
    writer.flush().await.unwrap();
    let mut content = String::new();
    std::fs::File::open(&path)
        .unwrap()
        .read_to_string(&mut content)
        .unwrap();
    let parsed: serde_json::Value = serde_json::from_str(content.trim()).unwrap();
    assert_eq!(parsed["url"], "https://example.com");
    assert_eq!(parsed["headers"][0]["key"], "server");
    assert_eq!(parsed["technologies"][0]["name"], "Nginx");
}

#[tokio::test]
async fn test_csv_writer() {
    let file = NamedTempFile::new().unwrap();
    let path = file.path().to_str().unwrap().to_string();
    let mut writer = CsvWriter::new(&path).unwrap();
    writer.write(&sample_result()).await.unwrap();
    writer.flush().await.unwrap();
    let content = std::fs::read_to_string(&path).unwrap();
    assert!(content.contains("https://example.com"));
    assert!(content.contains("Nginx 1.24"));
}

#[tokio::test]
async fn test_stdout_writer() {
    let mut writer = StdoutWriter::new();
    // Should not panic
    writer.write(&sample_result()).await.unwrap();
}
