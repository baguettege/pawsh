//! A cat-themed idle clicker for your shell.

#![forbid(unsafe_code)]
#![warn(rust_2018_idioms)]
#![warn(clippy::pedantic)]

mod cli;
mod fs;
mod decimal;
mod game;

use self::cli::Cli;
use color_eyre::Result;
use clap::Parser as _;

fn main() -> Result<()> {
    color_eyre::install()?;
    let _ = Cli::parse();
    Ok(())
}
