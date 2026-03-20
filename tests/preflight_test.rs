use rustwitness::preflight::PreflightClient;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_preflight_captures_status_and_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .append_header("X-Custom", "test-value")
                .append_header("Server", "nginx/1.24")
                .set_body_string("<html><head><title>Test Page</title></head></html>"),
        )
        .mount(&server)
        .await;

    let client = PreflightClient::new(None, None, vec![], 10, 10).unwrap();
    let result = client.execute(&server.uri()).await.unwrap();

    assert_eq!(result.response_code, Some(200));
    assert!(result
        .headers
        .iter()
        .any(|h| h.key == "x-custom" && h.value == "test-value"));
    assert_eq!(result.title, Some("Test Page".into()));
}

#[tokio::test]
async fn test_preflight_captures_redirect() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<title>Final</title>"))
        .mount(&server)
        .await;

    let client = PreflightClient::new(None, None, vec![], 10, 10).unwrap();
    let result = client.execute(&server.uri()).await.unwrap();

    assert!(result.final_url.is_some());
}

#[tokio::test]
async fn test_preflight_timeout() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200).set_delay(std::time::Duration::from_secs(5)),
        )
        .mount(&server)
        .await;

    let client = PreflightClient::new(None, None, vec![], 1, 10).unwrap();
    let result = client.execute(&server.uri()).await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_preflight_custom_headers() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;

    let headers = vec![("Authorization".to_string(), "Bearer token123".to_string())];
    let client = PreflightClient::new(None, Some("CustomBot/1.0"), headers, 10, 10).unwrap();
    let result = client.execute(&server.uri()).await.unwrap();

    assert_eq!(result.response_code, Some(200));
}
