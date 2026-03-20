use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;

pub struct NessusParser;

impl NessusParser {
    /// Parses a Nessus XML file and extracts URLs for web services.
    ///
    /// Looks for ReportItems whose service name or plugin output indicates
    /// a web server (contains "www", "https", or "web server").
    pub fn parse(path: &str) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(path)?;
        let mut reader = Reader::from_str(&content);

        let mut urls = Vec::new();
        let mut current_host: Option<String> = None;

        // Current ReportItem state
        let mut item_port: Option<u16> = None;
        let mut item_svc: Option<String> = None;
        let mut in_report_item = false;
        let mut in_plugin_output = false;
        let mut plugin_output_text = String::new();
        let mut is_web_by_attrs = false;

        loop {
            match reader.read_event() {
                Ok(Event::Start(ref e)) => match e.name().as_ref() {
                    b"ReportHost" => {
                        current_host = None;
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"name" {
                                current_host =
                                    Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                        }
                    }
                    b"ReportItem" => {
                        in_report_item = true;
                        item_port = None;
                        item_svc = None;
                        is_web_by_attrs = false;
                        plugin_output_text.clear();

                        for attr in e.attributes().flatten() {
                            match attr.key.as_ref() {
                                b"port" => {
                                    let val = String::from_utf8_lossy(&attr.value);
                                    item_port = val.parse().ok();
                                }
                                b"svc_name" => {
                                    let svc =
                                        String::from_utf8_lossy(&attr.value).to_lowercase();
                                    if svc.contains("www") || svc.contains("https") {
                                        is_web_by_attrs = true;
                                    }
                                    item_svc = Some(svc);
                                }
                                _ => {}
                            }
                        }
                    }
                    b"plugin_output" if in_report_item => {
                        in_plugin_output = true;
                        plugin_output_text.clear();
                    }
                    _ => {}
                },
                Ok(Event::Text(ref e)) => {
                    if in_plugin_output {
                        if let Ok(text) = e.unescape() {
                            plugin_output_text.push_str(&text);
                        }
                    }
                }
                Ok(Event::End(ref e)) => match e.name().as_ref() {
                    b"plugin_output" => {
                        in_plugin_output = false;
                    }
                    b"ReportItem" => {
                        if let (Some(ref host), Some(port)) = (&current_host, item_port) {
                            let output_lower = plugin_output_text.to_lowercase();
                            let is_web = is_web_by_attrs
                                || output_lower.contains("www")
                                || output_lower.contains("https")
                                || output_lower.contains("web server");

                            if is_web {
                                let svc = item_svc.as_deref().unwrap_or("");
                                let is_ssl = svc.contains("https")
                                    || port == 443
                                    || port == 8443
                                    || output_lower.contains("https");
                                let scheme = if is_ssl { "https" } else { "http" };
                                urls.push(format!("{}://{}:{}", scheme, host, port));
                            }
                        }
                        in_report_item = false;
                        item_port = None;
                        item_svc = None;
                        plugin_output_text.clear();
                    }
                    _ => {}
                },
                Ok(Event::Eof) => break,
                Err(e) => return Err(e.into()),
                _ => {}
            }
        }

        Ok(urls)
    }
}
