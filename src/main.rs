use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber::EnvFilter;

use rustwitness::browser::{BrowserConfig, BrowserManager};
use rustwitness::cli::db::{DbCommand, DbSubcommand};
use rustwitness::cli::scan::{ScanCommand, ScanSubcommand};
use rustwitness::cli::{Cli, Commands};
use rustwitness::parsers::{CidrParser, FileParser, NessusParser, NmapParser};
use rustwitness::scanner::Scanner;
use rustwitness::scanner::ScannerConfig;
use rustwitness::server::build_router;
use rustwitness::storage::{create_storage, Storage};
use rustwitness::writers::{CsvWriter, DbWriter, FanoutWriter, JsonlWriter, StdoutWriter, Writer};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize tracing based on -v flags
    let filter = match cli.verbose {
        0 => "warn",
        1 => "info",
        2 => "debug",
        _ => "trace",
    };
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(filter))
        .init();

    match cli.command {
        Commands::Scan(scan) => handle_scan(*scan).await?,
        Commands::Server(args) => {
            let storage = Arc::from(create_storage(&args.db_uri).await?);
            let router = build_router(
                storage,
                PathBuf::from(&args.screenshot_dir),
                args.enable_submit,
                args.base_path.clone(),
            );
            let addr = format!("{}:{}", args.host, args.port);
            println!("Server starting at http://{}", addr);
            let listener = tokio::net::TcpListener::bind(&addr).await?;
            axum::serve(listener, router).await?;
        }
        Commands::Db(db) => handle_db(db).await?,
    }

    Ok(())
}

async fn handle_scan(scan: ScanCommand) -> Result<()> {
    // Extract the scan args and URLs from the subcommand
    let (args, urls) = match scan.command {
        ScanSubcommand::Single(single) => {
            let urls = vec![single.url];
            (single.scan, urls)
        }
        ScanSubcommand::File(file_args) => {
            let urls = if FileParser::is_stdin(&file_args.input_file) {
                FileParser::parse_stdin()?
            } else {
                FileParser::parse(&file_args.input_file)?
            };
            (file_args.scan, urls)
        }
        ScanSubcommand::Cidr(cidr_args) => {
            let ports = parse_ports(&cidr_args.ports)?;
            let urls = CidrParser::expand(&cidr_args.cidr, &ports, cidr_args.cidr_max as usize)?;
            (cidr_args.scan, urls)
        }
        ScanSubcommand::Nmap(nmap_args) => {
            let urls = NmapParser::parse(
                &nmap_args.input_file,
                &nmap_args.service_contains,
                nmap_args.open,
            )?;
            (nmap_args.scan, urls)
        }
        ScanSubcommand::Nessus(nessus_args) => {
            let urls = NessusParser::parse(&nessus_args.input_file)?;
            (nessus_args.scan, urls)
        }
    };

    if urls.is_empty() {
        println!("No URLs to scan.");
        return Ok(());
    }

    // Build storage
    let storage: Option<Arc<dyn Storage>> = if !args.no_db {
        Some(Arc::from(create_storage(&args.db_uri).await?))
    } else {
        None
    };

    // Build writers
    let mut writers: Vec<Box<dyn Writer>> = Vec::new();
    if let Some(ref storage) = storage {
        writers.push(Box::new(DbWriter::new(storage.clone())));
    }
    if let Some(ref jsonl_path) = args.write_jsonl {
        writers.push(Box::new(JsonlWriter::new(jsonl_path)?));
    }
    if let Some(ref csv_path) = args.write_csv {
        writers.push(Box::new(CsvWriter::new(csv_path)?));
    }
    if args.write_stdout {
        writers.push(Box::new(StdoutWriter::new()));
    }
    let mut fanout = FanoutWriter::new(writers);

    // Build browser (unless preflight-only)
    let browser = if !args.preflight_only {
        let resolution = parse_resolution(&args.resolution)?;
        let config = BrowserConfig {
            chrome_path: args.chrome_path.clone(),
            proxy: args.proxy.clone(),
            user_agent: args.user_agent.clone(),
            auto_download: args.auto_download,
            window_width: resolution.0,
            window_height: resolution.1,
            ..BrowserConfig::default()
        };
        if let Some(ref wss_url) = args.chrome_wss {
            Some(BrowserManager::connect_wss(wss_url, config).await?)
        } else {
            Some(BrowserManager::launch(config).await?)
        }
    } else {
        None
    };

    // Parse resolution
    let resolution = parse_resolution(&args.resolution)?;

    // Build scanner config
    let scanner_config = ScannerConfig {
        threads: args.threads,
        timeout: args.timeout,
        delay: args.delay,
        resolution,
        max_redirects: args.max_redirects,
        destination: PathBuf::from(&args.destination),
        user_agent: args.user_agent.clone(),
        headers: parse_headers(&args.header)?,
        proxy: args.proxy.clone(),
        preflight_only: args.preflight_only,
        skip_existing: args.skip_existing,
        retry_failed: args.retry_failed,
        tech_file: args.tech_file.clone(),
    };

    let scanner = Scanner::new(scanner_config, storage, browser)?;
    let summary = scanner.run(urls, &mut fanout).await;

    println!(
        "\nScan complete: {} total, {} success, {} failed in {:.1}s",
        summary.total,
        summary.success,
        summary.failed,
        summary.duration.as_secs_f64()
    );

    Ok(())
}

async fn handle_db(db: DbCommand) -> Result<()> {
    let db_uri = &db.db_uri;

    match db.command {
        DbSubcommand::Stats => {
            let storage = create_storage(db_uri).await?;
            let stats = storage.get_stats().await?;
            println!(
                "Results: {} total ({} successful, {} failed)",
                stats.total_results, stats.successful, stats.failed
            );
            println!("Technologies: {}", stats.total_technologies);
        }
        DbSubcommand::Export(export_args) => {
            let storage = create_storage(db_uri).await?;
            let results = storage.list_results(100000, 0).await?;
            let output_path = export_args
                .output
                .unwrap_or_else(|| format!("rustwitness_export.{}", export_args.format));
            match export_args.format.as_str() {
                "jsonl" => {
                    let mut writer = JsonlWriter::new(&output_path)?;
                    for result in &results {
                        writer.write(result).await?;
                    }
                    writer.flush().await?;
                }
                "csv" => {
                    let mut writer = CsvWriter::new(&output_path)?;
                    for result in &results {
                        writer.write(result).await?;
                    }
                    writer.flush().await?;
                }
                other => anyhow::bail!("Unsupported format: {}. Use 'jsonl' or 'csv'", other),
            }
            println!("Exported {} results to {}", results.len(), output_path);
        }
        DbSubcommand::Clean(clean_args) => {
            let storage = create_storage(db_uri).await?;
            let deleted = storage
                .clean_older_than(clean_args.older_than as i64)
                .await?;
            println!(
                "Deleted {} results older than {} days",
                deleted, clean_args.older_than
            );
        }
        DbSubcommand::Migrate(migrate_args) => {
            println!(
                "Migration from {} not yet fully implemented",
                migrate_args.from
            );
            println!("This will be completed in a future update.");
        }
    }

    Ok(())
}

/// Parse a resolution string like "1440x900" into (width, height).
fn parse_resolution(s: &str) -> Result<(u32, u32)> {
    let parts: Vec<&str> = s.split(&['x', 'X', ','][..]).collect();
    if parts.len() != 2 {
        anyhow::bail!("Invalid resolution: {}. Use format WxH (e.g., 1440x900)", s);
    }
    Ok((parts[0].parse()?, parts[1].parse()?))
}

/// Parse header strings like "Key:Value" into (key, value) tuples.
fn parse_headers(headers: &[String]) -> Result<Vec<(String, String)>> {
    headers
        .iter()
        .map(|h| {
            let (k, v) = h
                .split_once(':')
                .ok_or_else(|| anyhow::anyhow!("Invalid header: {}. Use format Key:Value", h))?;
            Ok((k.trim().to_string(), v.trim().to_string()))
        })
        .collect()
}

/// Parse a comma-separated port list like "80,443,8080" into Vec<u16>.
fn parse_ports(s: &str) -> Result<Vec<u16>> {
    s.split(',')
        .map(|p| p.trim().parse::<u16>().map_err(Into::into))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_resolution_valid() {
        assert_eq!(parse_resolution("1440x900").unwrap(), (1440, 900));
        assert_eq!(parse_resolution("1920X1080").unwrap(), (1920, 1080));
        assert_eq!(parse_resolution("800,600").unwrap(), (800, 600));
    }

    #[test]
    fn test_parse_resolution_invalid() {
        assert!(parse_resolution("invalid").is_err());
        assert!(parse_resolution("100x200x300").is_err());
    }

    #[test]
    fn test_parse_headers() {
        let headers = vec!["Content-Type: application/json".to_string()];
        let parsed = parse_headers(&headers).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].0, "Content-Type");
        assert_eq!(parsed[0].1, "application/json");
    }

    #[test]
    fn test_parse_headers_invalid() {
        let headers = vec!["no-colon-here".to_string()];
        assert!(parse_headers(&headers).is_err());
    }

    #[test]
    fn test_parse_ports() {
        let ports = parse_ports("80,443,8080").unwrap();
        assert_eq!(ports, vec![80, 443, 8080]);
    }

    #[test]
    fn test_parse_ports_invalid() {
        assert!(parse_ports("80,abc").is_err());
    }
}
