use rustwitness::models::*;
use rustwitness::storage::{Storage, SqliteStorage};
use tempfile::TempDir;

async fn create_test_store() -> (SqliteStorage, TempDir) {
    let dir = TempDir::new().unwrap();
    let db_path = dir.path().join("test.db");
    let uri = format!("sqlite://{}?mode=rwc", db_path.display());
    let store = SqliteStorage::new(&uri).await.unwrap();
    (store, dir)
}

#[tokio::test]
async fn test_insert_and_get_result() {
    let (store, _dir) = create_test_store().await;
    let mut result = ScanResult::new("https://example.com".into());
    result.response_code = Some(200);
    result.title = Some("Example".into());
    result.headers.push(Header {
        id: None,
        result_id: None,
        key: "Content-Type".into(),
        value: "text/html".into(),
    });

    let id = store.insert_result(&result).await.unwrap();
    assert!(id > 0);

    let fetched = store.get_result(id).await.unwrap().unwrap();
    assert_eq!(fetched.url, "https://example.com");
    assert_eq!(fetched.response_code, Some(200));
    assert_eq!(fetched.title, Some("Example".into()));
    assert_eq!(fetched.headers.len(), 1);
    assert_eq!(fetched.headers[0].key, "Content-Type");
    assert_eq!(fetched.headers[0].value, "text/html");
}

#[tokio::test]
async fn test_list_results_paginated() {
    let (store, _dir) = create_test_store().await;

    for i in 0..15 {
        let result = ScanResult::new(format!("https://example.com/{}", i));
        store.insert_result(&result).await.unwrap();
    }

    let page1 = store.list_results(10, 0).await.unwrap();
    assert_eq!(page1.len(), 10);

    let page2 = store.list_results(10, 10).await.unwrap();
    assert_eq!(page2.len(), 5);
}

#[tokio::test]
async fn test_url_exists() {
    let (store, _dir) = create_test_store().await;
    let result = ScanResult::new("https://example.com".into());
    store.insert_result(&result).await.unwrap();

    assert!(store.url_exists("https://example.com").await.unwrap());
    assert!(!store.url_exists("https://other.com").await.unwrap());
}

#[tokio::test]
async fn test_delete_result() {
    let (store, _dir) = create_test_store().await;
    let result = ScanResult::new("https://example.com".into());
    let id = store.insert_result(&result).await.unwrap();

    assert!(store.get_result(id).await.unwrap().is_some());

    store.delete_result(id).await.unwrap();

    assert!(store.get_result(id).await.unwrap().is_none());
}

#[tokio::test]
async fn test_search_by_title() {
    let (store, _dir) = create_test_store().await;

    let mut r1 = ScanResult::new("https://example.com/login".into());
    r1.title = Some("Login Dashboard".into());
    store.insert_result(&r1).await.unwrap();

    let mut r2 = ScanResult::new("https://example.com/home".into());
    r2.title = Some("Home Page".into());
    store.insert_result(&r2).await.unwrap();

    let results = store.search("title:Dashboard", 10, 0).await.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].title, Some("Login Dashboard".into()));
}

#[tokio::test]
async fn test_search_free_text() {
    let (store, _dir) = create_test_store().await;

    let r1 = ScanResult::new("https://example.com/login".into());
    store.insert_result(&r1).await.unwrap();

    let r2 = ScanResult::new("https://example.com/about".into());
    store.insert_result(&r2).await.unwrap();

    let results = store.search("login", 10, 0).await.unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].url, "https://example.com/login");
}
