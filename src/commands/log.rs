use super::Context;
use crate::cli::log::{Command, Clear};
use color_eyre::Result;

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result<()> {
    match command {
        Command::Clear(command) => clear(command, ctx),
    }
}

fn clear(command: Clear, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}