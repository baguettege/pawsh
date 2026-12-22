use super::Context;
use crate::cli::save::{Command, Play, New, Delete, Rename, View};
use miette::Result;

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result<()> {
    match command {
        Command::Play(command) => play(command, ctx),
        Command::New(command) => new(command, ctx),
        Command::Delete(command) => delete(command, ctx),
        Command::Rename(command) => rename(command, ctx),
        Command::View(command) => view(command, ctx),
    }
}

fn play(command: Play, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn new(command: New, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn delete(command: Delete, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn rename(command: Rename, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}

fn view(command: View, ctx: &Context<'_>) -> Result<()> {
    Ok(())
}
