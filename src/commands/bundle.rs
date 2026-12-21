use super::Context;
use crate::cli::bundle::{Command, Install, Uninstall, Restore, View};
use color_eyre::Result;

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result<()> {
    match command {
        Command::Install(command) => install(command, ctx),
        Command::Uninstall(command) => uninstall(command, ctx),
        Command::Restore(command) => restore(command, ctx),
        Command::View(command) => view(command, ctx),
    }
}

fn install(command: Install, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn uninstall(command: Uninstall, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn restore(command: Restore, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn view(command: View, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}