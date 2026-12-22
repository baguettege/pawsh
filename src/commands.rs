mod save;
mod bundle;

use crate::{
    cli::Command,
    fs::{ReadError, ReadErrorKind},
    paths::Paths,
    game::config::Config,
};
use std::{io::{self, Write}, path::Path, cell::OnceCell};
use miette::{Result, IntoDiagnostic as _};

pub(crate) fn run(command: Command, paths: &Paths) -> Result<()> {
    let ctx = Context::new(paths);

    match command {
        Command::Paths => self::paths(&ctx),
        Command::Save(command) => save::run(command, &ctx),
        Command::Bundle(command) => bundle::run(command, &ctx),
    }
}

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

        let config = match Config::load(&self.paths.config_file()) {
            Ok(config) => config,
            Err(ReadError { kind: ReadErrorKind::Io(e), .. })
                if e.kind() == io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e).into_diagnostic(),
        };

        Ok(self.config.get_or_init(|| config))
    }
}

fn paths(ctx: &Context<'_>) -> Result<()> {
    fn write_path(out: &mut impl Write, label: &str, path: &Path) -> Result<()> {
        writeln!(out, "{label}: {}", path.display()).into_diagnostic()
    }

    let paths = ctx.paths;
    let mut out = io::stdout().lock();

    write_path(&mut out, "config directory", &paths.config_dir())?;
    write_path(&mut out, "data directory", &paths.data_dir())?;
    write_path(&mut out, "state directory", &paths.state_dir())?;
    writeln!(out).into_diagnostic()?;
    write_path(&mut out, "config", &paths.config_file())?;
    write_path(&mut out, "saves", &paths.saves_dir())?;
    write_path(&mut out, "bundles", &paths.bundles_dir())?;
    write_path(&mut out, "logs", &paths.logs_dir())?;
    write_path(&mut out, "latest save", &paths.latest_save_file())?;

    Ok(())
}
