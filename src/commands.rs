mod save;
mod bundle;
mod log;

use crate::{cli::Command, paths::Paths};
use color_eyre::Result;

/// Runs `command`, using `paths`.
pub(crate) fn run(command: Command, paths: &Paths) -> Result<()> {
    match command {
        Command::Paths => self::paths(paths),
        Command::Save(command) => save::run(command, paths),
        Command::Bundle(command) => bundle::run(command, paths),
        Command::Log(command) => log::run(command, paths),
    }
}

fn paths(paths: &Paths) -> Result<()> {
    Ok(())
}
