use rustwitness::parsers::*;

#[test]
fn test_file_parser_basic() {
    let urls = FileParser::parse("testdata/urls.txt").unwrap();
    assert_eq!(urls.len(), 3); // skips comment, blank, invalid
    assert_eq!(urls[0], "https://example.com");
}

#[test]
fn test_file_parser_stdin_dash() {
    assert!(FileParser::is_stdin("-"));
    assert!(!FileParser::is_stdin("file.txt"));
}

#[test]
fn test_cidr_parser_small_range() {
    let urls = CidrParser::expand("192.168.1.0/30", &[80, 443], 65536).unwrap();
    // /30 = 4 IPs * 2 ports = 8 URLs
    assert_eq!(urls.len(), 8);
    assert!(urls.iter().any(|u| u.starts_with("http://192.168.1.0:80")));
    assert!(urls
        .iter()
        .any(|u| u.starts_with("https://192.168.1.1:443")));
}

#[test]
fn test_cidr_parser_max_limit() {
    let result = CidrParser::expand("10.0.0.0/8", &[80], 100);
    assert!(result.is_err());
}

#[test]
fn test_nmap_parser() {
    let urls = NmapParser::parse("testdata/nmap_sample.xml", &[], true).unwrap();
    assert!(!urls.is_empty());
    for url in &urls {
        assert!(url.starts_with("http://") || url.starts_with("https://"));
    }
}

#[test]
fn test_nmap_parser_service_filter() {
    let all_urls = NmapParser::parse("testdata/nmap_sample.xml", &[], true).unwrap();
    let filtered = NmapParser::parse(
        "testdata/nmap_sample.xml",
        &["ssh".to_string()],
        false,
    )
    .unwrap();
    assert!(filtered.len() <= all_urls.len());
}

#[test]
fn test_nessus_parser() {
    let urls = NessusParser::parse("testdata/nessus_sample.nessus").unwrap();
    assert!(!urls.is_empty());
}
