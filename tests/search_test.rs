use rustwitness::server::search::SearchQuery;

#[test]
fn test_parse_free_text() {
    let q = SearchQuery::parse("example.com");
    assert_eq!(q.free_text, Some("example.com".into()));
    assert!(q.title.is_none());
}

#[test]
fn test_parse_title_operator() {
    let q = SearchQuery::parse("title:Dashboard");
    assert_eq!(q.title, Some("Dashboard".into()));
}

#[test]
fn test_parse_tech_operator() {
    let q = SearchQuery::parse("tech:Nginx");
    assert_eq!(q.tech, Some("Nginx".into()));
}

#[test]
fn test_parse_status_code_operator() {
    let q = SearchQuery::parse("p:200");
    assert_eq!(q.status_code, Some(200));
}

#[test]
fn test_parse_combined() {
    let q = SearchQuery::parse("title:Login tech:WordPress p:200");
    assert_eq!(q.title, Some("Login".into()));
    assert_eq!(q.tech, Some("WordPress".into()));
    assert_eq!(q.status_code, Some(200));
}

#[test]
fn test_parse_header_operator() {
    let q = SearchQuery::parse("header:cloudflare");
    assert_eq!(q.header, Some("cloudflare".into()));
}

#[test]
fn test_parse_body_operator() {
    let q = SearchQuery::parse("body:password");
    assert_eq!(q.body, Some("password".into()));
}
