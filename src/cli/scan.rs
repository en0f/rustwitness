use clap::{Args, Subcommand};

#[derive(Args, Debug)]
pub struct ScanCommand {
    #[command(subcommand)]
    pub command: ScanSubcommand,
}

#[derive(Subcommand, Debug)]
pub enum ScanSubcommand {
    /// Screenshot a single URL
    Single(SingleArgs),

    /// Screenshot URLs from a file (one per line)
    File(FileArgs),

    /// Screenshot hosts in a CIDR range
    Cidr(CidrArgs),

    /// Screenshot targets from an Nmap XML file
    Nmap(NmapArgs),

    /// Screenshot targets from a Nessus XML file
    Nessus(NessusArgs),
}

/// Shared scan flags that apply to all scan subcommands
#[derive(Args, Debug, Clone)]
pub struct ScanArgs {
    /// Number of concurrent threads
    #[arg(short = 't', long, default_value_t = 6)]
    pub threads: usize,

    /// Timeout in seconds per target
    #[arg(long, default_value_t = 30)]
    pub timeout: u64,

    /// Delay in seconds between targets
    #[arg(long, default_value_t = 0)]
    pub delay: u64,

    /// Browser viewport resolution (WxH)
    #[arg(long, default_value = "1440x900")]
    pub resolution: String,

    /// Maximum number of redirects to follow
    #[arg(long, default_value_t = 10)]
    pub max_redirects: u32,

    /// Directory to save screenshots
    #[arg(long, default_value = "./screenshots")]
    pub destination: String,

    /// Custom User-Agent string
    #[arg(long)]
    pub user_agent: Option<String>,

    /// Extra HTTP header (K:V), repeatable
    #[arg(long)]
    pub header: Vec<String>,

    /// HTTP/SOCKS5 proxy URL
    #[arg(long)]
    pub proxy: Option<String>,

    /// Path to Chrome/Chromium binary
    #[arg(long)]
    pub chrome_path: Option<String>,

    /// Chrome DevTools WebSocket URL
    #[arg(long)]
    pub chrome_wss: Option<String>,

    /// Automatically download resources
    #[arg(long, default_value_t = false)]
    pub auto_download: bool,

    /// Disable database storage
    #[arg(long, default_value_t = false)]
    pub no_db: bool,

    /// Write results to JSONL file (optional path, default: rustwitness.jsonl)
    #[arg(long, num_args = 0..=1, default_missing_value = "rustwitness.jsonl")]
    pub write_jsonl: Option<String>,

    /// Write results to CSV file (optional path, default: rustwitness.csv)
    #[arg(long, num_args = 0..=1, default_missing_value = "rustwitness.csv")]
    pub write_csv: Option<String>,

    /// Write results to stdout
    #[arg(long, default_value_t = false)]
    pub write_stdout: bool,

    /// Database connection URI
    #[arg(long, default_value = "sqlite://rustwitness.sqlite3?mode=rwc")]
    pub db_uri: String,

    /// Skip URLs that already have results
    #[arg(long, default_value_t = false)]
    pub skip_existing: bool,

    /// Retry previously failed URLs
    #[arg(long, default_value_t = false)]
    pub retry_failed: bool,

    /// Only run preflight checks, don't screenshot
    #[arg(long, default_value_t = false)]
    pub preflight_only: bool,

    /// Path to Wappalyzer technologies JSON file
    #[arg(long)]
    pub tech_file: Option<String>,
}

#[derive(Args, Debug)]
pub struct SingleArgs {
    /// URL to screenshot
    #[arg(long)]
    pub url: String,

    #[command(flatten)]
    pub scan: ScanArgs,
}

#[derive(Args, Debug)]
pub struct FileArgs {
    /// Input file with URLs (use "-" for stdin)
    #[arg(short = 'f', long)]
    pub input_file: String,

    #[command(flatten)]
    pub scan: ScanArgs,
}

#[derive(Args, Debug)]
pub struct CidrArgs {
    /// CIDR range to scan
    #[arg(long)]
    pub cidr: String,

    /// Comma-separated list of ports to scan
    #[arg(long, default_value = "80,443,8080,8443")]
    pub ports: String,

    /// Maximum number of hosts in CIDR range
    #[arg(long, default_value_t = 65536)]
    pub cidr_max: u32,

    /// Force scanning even if range exceeds cidr-max
    #[arg(long, default_value_t = false)]
    pub force: bool,

    #[command(flatten)]
    pub scan: ScanArgs,
}

#[derive(Args, Debug)]
pub struct NmapArgs {
    /// Path to Nmap XML output file
    #[arg(short = 'f', long)]
    pub input_file: String,

    /// Filter services containing this string (repeatable)
    #[arg(long)]
    pub service_contains: Vec<String>,

    /// Only include open ports
    #[arg(long, default_value_t = false)]
    pub open: bool,

    #[command(flatten)]
    pub scan: ScanArgs,
}

#[derive(Args, Debug)]
pub struct NessusArgs {
    /// Path to Nessus XML output file
    #[arg(short = 'f', long)]
    pub input_file: String,

    #[command(flatten)]
    pub scan: ScanArgs,
}
