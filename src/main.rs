mod interfaces;
mod scan;
mod speedtest;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "netcli")]
#[command(about = "A small CLI to inspect your LAN and test your connection speed", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List local network interfaces and their IP addresses
    Interfaces,
    /// Scan the local subnet for active devices
    Scan {
        /// Timeout in milliseconds for each host ping
        #[arg(short, long, default_value_t = 500)]
        timeout: u64,
    },
    /// Run a simple download speed test
    Speedtest {
        /// URL of a file to download for the test
        #[arg(short, long, default_value = "https://speed.hetzner.de/100MB.bin")]
        url: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Interfaces => interfaces::list()?,
        Commands::Scan { timeout } => scan::run(timeout).await?,
        Commands::Speedtest { url } => speedtest::run(&url).await?,
    }

    Ok(())
}
