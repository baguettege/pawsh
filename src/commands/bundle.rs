use super::{Context, confirm, view};
use crate::{
    cli::bundle::{Command, Install, Uninstall, Restore, View},
    fs,
    game::bundle::Bundle,
};
use std::io;
use color_eyre::{Result, Report};

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result {
    match command {
        Command::Install(command) => install(command, ctx),
        Command::Uninstall(command) => uninstall(command, ctx),
        Command::Restore(command) => restore(command, ctx),
        Command::View(command) => view(command, ctx),
    }
}

fn install(command: Install, ctx: &Context<'_>) -> Result {
    Ok(())
}

fn uninstall(command: Uninstall, ctx: &Context<'_>) -> Result {
    Ok(())
}

fn restore(command: Restore, ctx: &Context<'_>) -> Result {
    const BUNDLE: &str = include_str!("../../bundles/pawsh.toml");
    const FILE: &str = "pawsh.toml";

    let path = ctx.paths.bundles_dir().join(FILE);
    let prompt = "overwrite `bundles/pawsh.toml`? your edits will be lost";

    if path.exists() && !confirm(prompt, command.force)? {
        eprintln!("nothing changed");
        return Ok(());
    }

    fs::file::write_string(&path, BUNDLE)?;
    eprintln!("restored `{}`", path.display());

    Ok(())
}

fn view(command: View, ctx: &Context<'_>) -> Result {
    let results = fs::dir::read_partial(
        ctx.paths.bundles_dir(),
        |path| Bundle::load(path),
    )?;

    let mut bundles = Vec::new();

    for result in results {
        match result {
            Ok(bundle) => bundles.push(bundle),
            Err(error) => {
                let report = format!("{:#}", Report::new(error));
                eprintln!("warning: skipping invalid bundle:\n{}\n", report.trim_end());
            }
        }
    }

    if !command.bundles.is_empty() {
        bundles.retain(|bundle| command.bundles.contains(&bundle.metadata().namespace));
    }

    if bundles.is_empty() {
        eprintln!("no bundles found (run `pawsh bundle restore` to install the built-in one)");
        return Ok(());
    }

    let notation = ctx.config()?.notation;
    let mut out = io::stdout().lock();
    view::write_views(&mut out, bundles, notation)?;

    Ok(())
}