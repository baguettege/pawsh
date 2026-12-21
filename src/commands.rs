mod warning;
mod view;
mod save;
mod bundle;
mod log;

use crate::{
    cli::Command,
    fs::{ReadError, ReadErrorKind},
    paths::Paths,
    game::config::Config,
};
use std::{io::{self, Write as _}, cell::OnceCell};
use color_eyre::Result;
use dialoguer::Confirm;

/// Runs `command`, using `paths`.
pub(crate) fn run(command: Command, paths: &Paths) -> Result<()> {
    let ctx = Context::new(paths);

    match command {
        Command::Paths => self::paths(&ctx),
        Command::Save(command) => save::run(command, &ctx),
        Command::Bundle(command) => bundle::run(command, &ctx),
        Command::Log(command) => log::run(command, &ctx),
    }
}

fn paths(ctx: &Context<'_>) -> Result<()> {
    let paths = ctx.paths;
    let mut out = io::stdout().lock();

    writeln!(out, "config directory: {}", paths.config_dir().display())?;
    writeln!(out, "data directory: {}", paths.data_dir().display())?;
    writeln!(out, "state directory: {}", paths.state_dir().display())?;
    writeln!(out)?;
    writeln!(out, "config: {}", paths.config_file().display())?;
    writeln!(out, "saves: {}", paths.saves_dir().display())?;
    writeln!(out, "bundles: {}", paths.bundles_dir().display())?;
    writeln!(out, "logs: {}", paths.logs_dir().display())?;
    writeln!(out, "latest save: {}", paths.latest_save_file().display())?;

    Ok(())
}

/// What every command handler receives.
#[derive(Debug)]
struct Context<'a> {
    paths: &'a Paths,
    config: OnceCell<Config>,
}

impl<'a> Context<'a> {
    fn new(paths: &'a Paths) -> Self {
        Self { paths, config: OnceCell::new() }
    }

    /// Returns the config, loading it on first use.
    /// 
    /// Loading is lazy so that commands which don't require the config, like
    /// `pawsh paths`, still work when `config.toml` is broken.
    /// 
    /// A missing file gives the default config.
    fn config(&self) -> Result<&Config> {
        if let Some(config) = self.config.get() {
            return Ok(config);
        }

        let config = match Config::load(self.paths.config_file()) {
            Ok(config) => config,
            Err(ReadError { kind: ReadErrorKind::Io(e), .. })
                if e.kind() == io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e.into()),
        };

        Ok(self.config.get_or_init(|| config))
    }
}

/// Asks the user to confirm `prompt`, unless `skip` is `true`.
fn confirm(prompt: &str, skip: bool) -> Result<bool> {
    if skip {
        return Ok(true);
    }

    Ok(Confirm::new()
        .with_prompt(prompt)
        .default(false)
        .interact()?)
}
