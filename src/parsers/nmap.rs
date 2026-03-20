use anyhow::Result;
use quick_xml::events::Event;
use quick_xml::Reader;

pub struct NmapParser;

impl NmapParser {
    /// Parses an nmap XML file and extracts URLs from open ports.
    ///
    /// - If `open_only` is true, only open ports are included.
    /// - If `service_filters` is non-empty, only ports whose service name
    ///   contains one of the filter strings are included.
    /// - Port 443 or services containing "ssl"/"https" produce `https://` URLs.
    /// - All other ports produce `http://` URLs.
    pub fn parse(path: &str, service_filters: &[String], open_only: bool) -> Result<Vec<String>> {
        let content = std::fs::read_to_string(path)?;
        let mut reader = Reader::from_str(&content);

        let mut urls = Vec::new();
        let mut current_host: Option<String> = None;
        let mut current_port: Option<u16> = None;
        let mut current_service: Option<String> = None;
        let mut current_state: Option<String> = None;
        let mut in_host = false;

        loop {
            match reader.read_event() {
                Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                    match e.name().as_ref() {
                        b"host" => {
                            in_host = true;
                            current_host = None;
                        }
                        b"address" if in_host => {
                            if current_host.is_none() {
                                let mut addr = None;
                                let mut is_ipv4 = false;
                                for attr in e.attributes().flatten() {
                                    match attr.key.as_ref() {
                                        b"addr" => {
                                            addr = Some(
                                                String::from_utf8_lossy(&attr.value).to_string(),
                                            );
                                        }
                                        b"addrtype" => {
                                            is_ipv4 = attr.value.as_ref() == b"ipv4";
                                        }
                                        _ => {}
                                    }
                                }
                                if is_ipv4 {
                                    current_host = addr;
                                }
                            }
                        }
                        b"port" if in_host => {
                            current_port = None;
                            current_service = None;
                            current_state = None;
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"portid" {
                                    let val = String::from_utf8_lossy(&attr.value);
                                    current_port = val.parse().ok();
                                }
                            }
                        }
                        b"state" if in_host && current_port.is_some() => {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"state" {
                                    current_state = Some(
                                        String::from_utf8_lossy(&attr.value).to_string(),
                                    );
                                }
                            }
                        }
                        b"service" if in_host && current_port.is_some() => {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"name" {
                                    current_service = Some(
                                        String::from_utf8_lossy(&attr.value)
                                            .to_lowercase()
                                            .to_string(),
                                    );
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::End(ref e)) => match e.name().as_ref() {
                    b"host" => {
                        in_host = false;
                        current_host = None;
                    }
                    b"port" if in_host => {
                        if let (Some(ref host), Some(port)) = (&current_host, current_port) {
                            let state = current_state.as_deref().unwrap_or("");
                            let service = current_service.as_deref().unwrap_or("");

                            // Filter by open state
                            if open_only && state != "open" {
                                current_port = None;
                                current_service = None;
                                current_state = None;
                                continue;
                            }

                            // Filter by service name
                            if !service_filters.is_empty() {
                                let matches = service_filters
                                    .iter()
                                    .any(|f| service.contains(&f.to_lowercase()));
                                if !matches {
                                    current_port = None;
                                    current_service = None;
                                    current_state = None;
                                    continue;
                                }
                            }

                            let is_ssl = service.contains("ssl")
                                || service.contains("https")
                                || port == 443;
                            let scheme = if is_ssl { "https" } else { "http" };
                            urls.push(format!("{}://{}:{}", scheme, host, port));
                        }
                        current_port = None;
                        current_service = None;
                        current_state = None;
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
