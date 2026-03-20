use clap::Parser;
use rustwitness::cli::{Cli, Commands};
use rustwitness::cli::scan::ScanSubcommand;
use rustwitness::cli::db::DbSubcommand;

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan(scan) => match scan.command {
            ScanSubcommand::Single(_) => println!("scan single not implemented yet"),
            ScanSubcommand::File(_) => println!("scan file not implemented yet"),
            ScanSubcommand::Cidr(_) => println!("scan cidr not implemented yet"),
            ScanSubcommand::Nmap(_) => println!("scan nmap not implemented yet"),
            ScanSubcommand::Nessus(_) => println!("scan nessus not implemented yet"),
        },
        Commands::Server(_) => println!("server not implemented yet"),
        Commands::Db(db) => match db.command {
            DbSubcommand::Migrate(_) => println!("db migrate not implemented yet"),
            DbSubcommand::Stats => println!("db stats not implemented yet"),
            DbSubcommand::Export(_) => println!("db export not implemented yet"),
            DbSubcommand::Clean(_) => println!("db clean not implemented yet"),
        },
    }
}
