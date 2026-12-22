//! A cat-themed incremental game for your terminal.

mod cli;
mod fs;
mod decimal;
mod paths;
mod log;
mod game;
mod commands;

use self::{cli::Cli, paths::Paths};
use miette::{Result, WrapErr as _, IntoDiagnostic as _};
use clap::Parser as _;

fn main() -> Result<()> {
    let cli = Cli::parse();

    let paths = Paths::new(cli.config_dir, cli.data_dir, cli.state_dir)
        .wrap_err("could not determine a home directory: pass --config-dir, --data-dir and --state-dir")?;
    fs::dir::create_all(paths.dirs()).into_diagnostic()?;
    
    commands::run(cli.command, &paths)
}
