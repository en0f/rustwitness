use clap::{Args, Subcommand};

#[derive(Args, Debug)]
pub struct DbCommand {
    #[command(subcommand)]
    pub command: DbSubcommand,

    /// Database connection URI
    #[arg(
        long,
        default_value = "sqlite://rustwitness.sqlite3?mode=rwc",
        global = true
    )]
    pub db_uri: String,
}

#[derive(Subcommand, Debug)]
pub enum DbSubcommand {
    /// Run database migrations
    Migrate(MigrateArgs),

    /// Show database statistics
    Stats,

    /// Export database contents
    Export(ExportArgs),

    /// Clean old records from the database
    Clean(CleanArgs),
}

#[derive(Args, Debug)]
pub struct MigrateArgs {
    /// Path to migration files
    #[arg(long)]
    pub from: String,
}

#[derive(Args, Debug)]
pub struct ExportArgs {
    /// Export format (jsonl or csv)
    #[arg(long)]
    pub format: String,

    /// Output file path
    #[arg(long)]
    pub output: Option<String>,
}

#[derive(Args, Debug)]
pub struct CleanArgs {
    /// Remove records older than this many days
    #[arg(long)]
    pub older_than: u32,
}
