use crate::{
    cli::save::{Command, Play, New, Delete, Rename, Import, Export, View},
    paths::Paths,
};
use color_eyre::Result;

pub(super) fn run(command: Command, paths: &Paths) -> Result<()> {
    match command {
        Command::Play(command) => play(command, paths),
        Command::New(command) => new(command, paths),
        Command::Delete(command) => delete(command, paths),
        Command::Rename(command) => rename(command, paths),
        Command::Import(command) => import(command, paths),
        Command::Export(command) => export(command, paths),
        Command::View(command) => view(command, paths),
    }
}

fn play(command: Play, paths: &Paths) -> Result<()> {
    Ok(())
}

fn new(command: New, paths: &Paths) -> Result<()> {
    Ok(())
}

fn delete(command: Delete, paths: &Paths) -> Result<()> {
    Ok(())
}

fn rename(command: Rename, paths: &Paths) -> Result<()> {
    Ok(())
}

fn import(command: Import, paths: &Paths) -> Result<()> {
    Ok(())
}

fn export(command: Export, paths: &Paths) -> Result<()> {
    Ok(())
}

fn view(command: View, paths: &Paths) -> Result<()> {
    Ok(())
}
