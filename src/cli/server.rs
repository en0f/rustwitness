use clap::Args;

#[derive(Args, Debug)]
pub struct ServerArgs {
    /// Address to bind the server to
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,

    /// Port to listen on
    #[arg(long, default_value_t = 7171)]
    pub port: u16,

    /// Database connection URI
    #[arg(long, default_value = "sqlite://rustwitness.sqlite3?mode=rwc")]
    pub db_uri: String,

    /// Directory containing screenshots
    #[arg(long, default_value = "./screenshots")]
    pub screenshot_dir: String,

    /// Base URL path prefix
    #[arg(long)]
    pub base_path: Option<String>,

    /// Enable URL submission via the web UI
    #[arg(long, default_value_t = false)]
    pub enable_submit: bool,
}
