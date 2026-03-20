pub mod db;
pub mod scan;
pub mod server;

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "rustwitness",
    about = "A web screenshot tool for security professionals",
    version = concat!(
        env!("CARGO_PKG_VERSION"),
        " (",
        env!("GIT_SHA"),
        ") [Wappalyzer rules: ",
        env!("WAPPALYZER_DATE"),
        "]"
    )
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Increase log verbosity (repeatable: -v, -vv, -vvv)
    #[arg(short, long, action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Take screenshots
    Scan(Box<scan::ScanCommand>),

    /// Start the report web server
    Server(server::ServerArgs),

    /// Database management
    Db(db::DbCommand),
}
