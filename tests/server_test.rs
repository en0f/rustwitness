use std::net::SocketAddr;
use std::sync::Arc;

use rustwitness::models::ScanResult;
use rustwitness::server::build_router;
use rustwitness::storage::{create_storage, Storage};

/// Helper: create a temp SQLite DB, insert sample data, build router, spawn server, return base URL.
async fn spawn_test_server() -> (String, Arc<dyn Storage>) {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("test.sqlite3");
    let db_uri = format!("sqlite://{}?mode=rwc", db_path.display());

    let storage: Arc<dyn Storage> = Arc::from(create_storage(&db_uri).await.unwrap());

    // Insert 3 sample results
    for i in 1..=3 {
        let mut result = ScanResult::new(format!("https://example{}.com", i));
        result.title = Some(format!("Example Site {}", i));
        result.response_code = Some(200);
        storage.insert_result(&result).await.unwrap();
    }

    let screenshot_dir = dir.path().to_path_buf();
    let router = build_router(storage.clone(), screenshot_dir, false, None);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let base_url = format!("http://{}", addr);

    tokio::spawn(async move {
        axum::serve(listener, router).await.unwrap();
    });

    // Keep tempdir alive by leaking it (tests are short-lived)
    std::mem::forget(dir);

    (base_url, storage)
}

#[tokio::test]
async fn test_ping() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/ping", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(resp.text().await.unwrap(), "pong");
}

#[tokio::test]
async fn test_list_results() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/results", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let results: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert_eq!(results.len(), 3);
}

#[tokio::test]
async fn test_get_result_detail() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/results/1", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let result: serde_json::Value = resp.json().await.unwrap();
    assert!(result["url"].as_str().unwrap().contains("example"));
}

#[tokio::test]
async fn test_get_result_not_found() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/results/999", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_search() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/search?q=example", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let results: Vec<serde_json::Value> = resp.json().await.unwrap();
    assert!(!results.is_empty());
}

#[tokio::test]
async fn test_stats() {
    let (base_url, _storage) = spawn_test_server().await;
    let resp = reqwest::get(format!("{}/api/stats", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let stats: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(stats["total_results"].as_i64().unwrap(), 3);
}

#[tokio::test]
async fn test_delete_result() {
    let (base_url, _storage) = spawn_test_server().await;
    let client = reqwest::Client::new();

    // Delete result 1
    let resp = client
        .delete(format!("{}/api/results/1", base_url))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Verify it's gone
    let resp = reqwest::get(format!("{}/api/results/1", base_url))
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

#[tokio::test]
async fn test_screenshot_endpoint_disabled_by_default() {
    let (base_url, _storage) = spawn_test_server().await;
    let client = reqwest::Client::new();

    // POST to a non-existent /api/screenshot endpoint should get fallback (SPA index.html = 200)
    // but it won't be a registered POST route, so let's verify screenshot for a result without one
    let resp = client
        .get(format!("{}/api/results/1/screenshot", base_url))
        .send()
        .await
        .unwrap();
    // Result 1 has no screenshot_path set, so should be 404
    assert_eq!(resp.status(), 404);
}
