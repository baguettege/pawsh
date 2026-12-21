use crate::{
    cli::log::{Command, Clear},
    paths::Paths,
};
use color_eyre::Result;

pub(super) fn run(command: Command, paths: &Paths) -> Result<()> {
    match command {
        Command::Clear(command) => clear(command, paths),
    }
}

fn clear(command: Clear, paths: &Paths) -> Result<()> {
    Ok(())
}
