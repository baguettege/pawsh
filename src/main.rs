//! A cat-themed idle clicker for your shell.

mod cli;
mod fs;
mod decimal;
mod paths;
mod log;
mod game;

use self::cli::Cli;
use color_eyre::Result;
use clap::Parser as _;

fn main() -> Result<()> {
    color_eyre::install()?;
    let _ = Cli::parse();
    Ok(())
}
