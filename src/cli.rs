/// CLI Module
///
/// The responsibility of the CLI module is to define the commands and
/// arguments this application requires.
use clap::{Parser, Subcommand};

/// A NYC Taxi and Limousine Commission (TLC) data processing CLI
#[derive(Debug, Parser)]
#[command(name = "taxifare")]
#[command(about = "A NYC Taxi and Limousine Commission (TLC) data processing CLI", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// Define subcommands for the CLI
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Downloads, verifies and stores raw NYC TLC trip data release
    #[command(arg_required_else_help = true)]
    Ingest {
        /// The target NYC TLC data release to download
        release: String,
    },
    #[command(arg_required_else_help = true)]
    Transform {
        /// The target artifact manifest reference
        manifest: String,
    },
    #[command(arg_required_else_help = true)]
    Aggregate {
        /// The target artifact manifest reference
        manifest: String,
    },
}

/// Parse the CLI command from the operator
pub fn parse_args() -> Result<Cli, clap::Error> {
    Cli::try_parse()
}

/// Execute the parsed CLI command
pub fn execute_command(args: Cli) {
    match args.command {
        Commands::Ingest { release } => {
            println!("Ingesting release: {release}");
        }
        Commands::Transform { manifest } => {
            println!("Transforming manifest: {manifest}");
        }
        Commands::Aggregate { manifest } => {
            println!("Aggregating manifest: {manifest}")
        }
    }
}
