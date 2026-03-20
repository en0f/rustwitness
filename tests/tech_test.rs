use rustwitness::models::Header;
use rustwitness::tech::TechEngine;

fn make_header(key: &str, value: &str) -> Header {
    Header {
        id: None,
        result_id: None,
        key: key.to_string(),
        value: value.to_string(),
    }
}

#[test]
fn test_detect_nginx_from_header() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![make_header("Server", "nginx/1.24.0")];
    let techs = engine.detect(&headers, "", &[]);
    assert!(
        techs.iter().any(|t| t.name == "Nginx"),
        "expected Nginx in {:?}",
        techs
    );
    let nginx = techs.iter().find(|t| t.name == "Nginx").unwrap();
    assert_eq!(nginx.version.as_deref(), Some("1.24.0"));
}

#[test]
fn test_detect_apache_with_version() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![make_header("Server", "Apache/2.4.51")];
    let techs = engine.detect(&headers, "", &[]);
    assert!(techs.iter().any(|t| t.name == "Apache"));
    let apache = techs.iter().find(|t| t.name == "Apache").unwrap();
    assert_eq!(apache.version.as_deref(), Some("2.4.51"));
}

#[test]
fn test_detect_jquery_from_body() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let body =
        r#"<html><head><script src="/js/jquery-3.6.0.min.js"></script></head><body></body></html>"#;
    let techs = engine.detect(&[], body, &[]);
    assert!(
        techs.iter().any(|t| t.name == "jQuery"),
        "expected jQuery in {:?}",
        techs
    );
    let jquery = techs.iter().find(|t| t.name == "jQuery").unwrap();
    assert_eq!(jquery.version.as_deref(), Some("3.6.0"));
}

#[test]
fn test_detect_wordpress_from_html() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let body =
        r#"<link rel="stylesheet" href="https://example.com/wp-content/themes/flavor/style.css">"#;
    let techs = engine.detect(&[], body, &[]);
    assert!(
        techs.iter().any(|t| t.name == "WordPress"),
        "expected WordPress in {:?}",
        techs
    );
}

#[test]
fn test_detect_php_from_header() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![make_header("X-Powered-By", "PHP/8.2.1")];
    let techs = engine.detect(&headers, "", &[]);
    assert!(techs.iter().any(|t| t.name == "PHP"));
    let php = techs.iter().find(|t| t.name == "PHP").unwrap();
    assert_eq!(php.version.as_deref(), Some("8.2.1"));
}

#[test]
fn test_detect_cloudflare_from_header() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![make_header("Server", "cloudflare")];
    let techs = engine.detect(&headers, "", &[]);
    assert!(
        techs.iter().any(|t| t.name == "Cloudflare"),
        "expected Cloudflare in {:?}",
        techs
    );
}

#[test]
fn test_detect_multiple_technologies() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![
        make_header("Server", "nginx/1.20.0"),
        make_header("X-Powered-By", "PHP/7.4.3"),
    ];
    let body = r#"<link href="/wp-content/themes/flavor/style.css"><script src="/js/jquery-3.5.1.min.js"></script>"#;
    let techs = engine.detect(&headers, body, &[]);
    let names: Vec<&str> = techs.iter().map(|t| t.name.as_str()).collect();
    assert!(names.contains(&"Nginx"), "missing Nginx in {names:?}");
    assert!(names.contains(&"PHP"), "missing PHP in {names:?}");
    assert!(
        names.contains(&"WordPress"),
        "missing WordPress in {names:?}"
    );
    assert!(names.contains(&"jQuery"), "missing jQuery in {names:?}");
}

#[test]
fn test_no_false_positives_on_empty() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let techs = engine.detect(&[], "", &[]);
    assert!(techs.is_empty(), "expected empty, got {:?}", techs);
}

#[test]
fn test_bundled_rules_load() {
    // Verify the bundled data/technologies.json loads without error
    let engine = TechEngine::bundled().unwrap();
    let headers = vec![make_header("Server", "nginx/1.24.0")];
    let techs = engine.detect(&headers, "", &[]);
    assert!(techs.iter().any(|t| t.name == "Nginx"));
}

#[test]
fn test_category_assigned() {
    let engine = TechEngine::from_file("testdata/technologies_test.json").unwrap();
    let headers = vec![make_header("Server", "nginx")];
    let techs = engine.detect(&headers, "", &[]);
    let nginx = techs.iter().find(|t| t.name == "Nginx").unwrap();
    assert_eq!(nginx.category.as_deref(), Some("Web servers"));
}
