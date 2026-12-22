use super::Context;
use crate::cli::bundle::{Command, View};
use miette::Result;

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result<()> {
    match command {
        Command::View(command) => view(command, ctx),
    }
}

fn view(command: View, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

