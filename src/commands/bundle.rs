use super::{Context, confirm, warning::warning, view};
use crate::{
    cli::bundle::{Command, Install, Uninstall, Restore, View},
    fs,
    game::bundle::Bundle,
};
use std::io::{self, Write as _};
use color_eyre::Result;

pub(super) fn run(command: Command, ctx: &Context<'_>) -> Result {
    match command {
        Command::Install(command) => install(command, ctx),
        Command::Uninstall(command) => uninstall(command, ctx),
        Command::Restore(command) => restore(command, ctx),
        Command::View(command) => view(command, ctx),
    }
}

fn install(command: Install, ctx: &Context<'_>) -> Result {
    let bundles_dir = ctx.paths.bundles_dir();

    let mut out = io::stdout().lock();
    let mut paths = command.paths.iter().peekable();

    while let Some(path) = paths.next() {
        let Some(file_name) = path.file_name() else {
            eprintln!("warning: skipping path `{}` (no file name)", path.display());
            continue;
        };

        if let Err(error) = Bundle::load(&path) {
            warning!(error = &error, "skipping invalid bundle `{}`", path.display());
            
            if paths.peek().is_some() {
                eprintln!();
            }

            continue;
        }

        let dest = bundles_dir.join(file_name);
        let name = file_name.to_string_lossy();
        let prompt = format!("`{name}` is already installed. overwrite?");

        if dest.exists() && !confirm(&prompt, command.force)? {
            eprintln!("skipping bundle `{name}`");
            continue;
        }

        fs::file::copy(&path, &dest)?;
        writeln!(out, "installed bundle `{name}`")?;
    }

    Ok(())
}

fn uninstall(command: Uninstall, ctx: &Context<'_>) -> Result {
    Ok(())
}

fn restore(command: Restore, ctx: &Context<'_>) -> Result {
    const BUNDLE: &str = include_str!("../../bundles/pawsh.toml");

    let path = ctx.paths.builtin_bundle_file();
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
                warning!(error = &error, "skipping invalid bundle");
                eprintln!();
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
