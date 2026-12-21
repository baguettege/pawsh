use super::{Context, confirm, warning::warning, view};
use crate::{
    cli::bundle::{Command, Install, Uninstall, Restore, View},
    fs,
    paths::Paths,
    game::bundle::{self, Bundle},
};
use std::{io::{self, Write as _}, path::PathBuf};
use color_eyre::{Result, eyre::WrapErr};
use itertools::Itertools as _;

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
            warning!("skipping path `{}` (no file name)", path.display());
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
    let (mut installed, invalid) = load_bundles(ctx.paths)?;

    for error in invalid {
        warning!(error = &error, "skipping invalid bundle");
        eprintln!();
    }

    let mut out = io::stdout().lock();

    for namespace in &command.bundles {
        let Some(index) = installed
            .iter()
            .position(|(_, bundle)| bundle.metadata().namespace == *namespace)
        else {
            warning!("no bundle with namespace `{namespace}` is installed");
            continue;
        };

        let prompt = format!("uninstall bundle `{namespace}`?");

        if !confirm(&prompt, command.yes)? {
            eprintln!("skipping bundle `{namespace}`");
            continue;
        }

        let (path, _) = installed.remove(index);

        std::fs::remove_file(&path)
            .wrap_err_with(|| format!("failed to remove `{}`", path.display()))?;

        writeln!(out ,"uninstalled bundle `{namespace}`")?;
    }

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
    let (bundles, invalid) = load_bundles(ctx.paths)?;
    let mut bundles = bundles
        .into_iter()
        .map(|(_, bundle)| bundle)
        .collect::<Vec<_>>();

    for error in invalid {
        warning!(error = &error, "skipping invalid bundle");
        eprintln!();
    }

    if !command.bundles.is_empty() {
        bundles.retain(|bundle| command.bundles.contains(&bundle.metadata().namespace));
    }

    if bundles.is_empty() {
        eprintln!("no bundles to view (run `pawsh bundle restore` to install the built-in one)");
        return Ok(());
    }

    let notation = ctx.config()?.notation;
    let mut out = io::stdout().lock();
    view::write_views(&mut out, bundles, notation)?;

    Ok(())
}

fn load_bundles(paths: &Paths) -> Result<(Vec<(PathBuf, Bundle)>, Vec<bundle::LoadError>)> {
    let results = fs::dir::read_partial(
        paths.bundles_dir(),
        |path| Bundle::load(path).map(|bundle| (path.to_owned(), bundle)),
    )?;

    Ok(results.into_iter().partition_result())
}
