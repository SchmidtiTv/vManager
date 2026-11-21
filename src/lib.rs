//! Library half of the `vmanager` CLI; both binaries delegate to [`main`].

pub mod archive;
pub mod cli;
pub mod commands;
pub mod config;
pub mod db;
pub mod error;
pub mod link;
pub mod logging;
pub mod menu;
pub mod pinfile;
pub mod shim;
pub mod sweep;
pub mod version;

pub use cli::Cli;
pub use error::{Error, Result};

use std::process::ExitCode;

use clap::Parser;
use cli::Command;
use commands::Context;

/// The whole process for both binaries: parse, set up logging, run, map the result to an exit code.
pub fn main() -> ExitCode {
    // clap prints its own diagnostics and exits with 2 on a usage error.
    let cli = Cli::parse();

    logging::init(&cli.globals);

    match run(cli) {
        Ok(()) => ExitCode::from(error::exit::SUCCESS),
        // A closed stdout (`vmanager list | head -1`) is not a failure.
        Err(Error::Io(err)) if err.kind() == std::io::ErrorKind::BrokenPipe => {
            ExitCode::from(error::exit::SUCCESS)
        }
        Err(err) => err.report(),
    }
}

/// Execute a parsed command line.
pub fn run(cli: Cli) -> Result<()> {
    let Cli { globals, command } = cli;
    let ctx = Context::new(globals);

    match &command {
        Command::Run(args) => commands::run::run(args, &ctx),
        Command::List(args) => commands::list::run(args, &ctx),
        Command::Folder(args) => commands::folder::run(args, &ctx),
        Command::Use(args) => commands::r#use::run(args, &ctx),
        Command::Schedule(args) => commands::schedule::run(args, &ctx),
        Command::Shim(args) => commands::shim::run(args, &ctx),
        Command::Hook(args) => commands::hook::run(args, &ctx),
        Command::Pin(args) => commands::pin::run(args, &ctx),
        Command::Completions(args) => commands::completions::run(args, &ctx),
    }
}
