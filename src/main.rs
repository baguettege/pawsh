//! A cat-themed incremental game for your terminal.

mod cli;
mod fs;
mod decimal;
mod paths;
mod log;
mod game;
mod commands;

use self::{cli::Cli, paths::Paths};
use color_eyre::{Result, eyre::OptionExt};
use clap::Parser as _;

fn main() -> Result {
    color_eyre::install()?;

    let cli = Cli::parse();
    let paths = Paths::new(cli.config_dir, cli.data_dir, cli.state_dir)
        .ok_or_eyre("could not determine a home directory: pass --config-dir, --data-dir and --state-dir")?;
    fs::dir::create_all(paths.dirs())?;

    commands::run(cli.command, &paths)
}
