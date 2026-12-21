use crate::{
    cli::bundle::{Command, Install, Uninstall, Restore, View},
    paths::Paths,
};
use color_eyre::Result;

pub(super) fn run(command: Command, paths: &Paths) -> Result<()> {
    match command {
        Command::Install(command) => install(command, paths),
        Command::Uninstall(command) => uninstall(command, paths),
        Command::Restore(command) => restore(command, paths),
        Command::View(command) => view(command, paths),
    }
}

fn install(command: Install, paths: &Paths) -> Result<()> {
    Ok(())
}

fn uninstall(command: Uninstall, paths: &Paths) -> Result<()> {
    Ok(())
}

fn restore(command: Restore, paths: &Paths) -> Result<()> {
    Ok(())
}

fn view(command: View, paths: &Paths) -> Result<()> {
    Ok(())
}
