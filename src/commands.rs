mod save;
mod bundle;
mod log;

use crate::{cli::Command, paths::Paths};
use std::io::{self, Write as _};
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
    let mut out = io::stdout().lock();

    writeln!(out, "config directory: {}", paths.config_dir().display())?;
    writeln!(out, "data directory: {}", paths.data_dir().display())?;
    writeln!(out, "state directory: {}", paths.state_dir().display())?;
    writeln!(out)?;
    writeln!(out, "config: {}", paths.config_file().display())?;
    writeln!(out, "saves: {}", paths.saves_dir().display())?;
    writeln!(out, "bundles: {}", paths.bundles_dir().display())?;
    writeln!(out, "logs: {}", paths.logs_dir().display())?;
    writeln!(out, "latest save: {}", paths.latest_save_file().display())?;

    Ok(())
}
