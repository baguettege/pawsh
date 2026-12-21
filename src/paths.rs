use std::{path::{Path, PathBuf}, fmt::{self, Formatter, Display}};
use directories::ProjectDirs;

/// The paths used by pawsh.
#[derive(Debug, Clone)]
#[expect(
    clippy::struct_field_names,
    reason = "`PathBuf` doesn't say whether a path is a file or directory, so the `_dir` suffix does",
)]
pub(crate) struct Paths {
    config_dir: PathBuf,
    data_dir: PathBuf,
    state_dir: PathBuf,
}

impl Paths {
    /// Creates a new [`Paths`], using the platform defaults for any directory
    /// that is [`None`].
    /// 
    /// Returns [`None`] if a default is needed but no home directory was found.
    #[must_use]
    pub fn new(
        config_dir: Option<impl Into<PathBuf>>,
        data_dir: Option<impl Into<PathBuf>>,
        state_dir: Option<impl Into<PathBuf>>,
    ) -> Option<Self> {
        fn resolve_dir<P, F>(
            dirs: Option<&ProjectDirs>,
            explicit: Option<P>,
            default: F,
        ) -> Option<PathBuf>
        where
            P: Into<PathBuf>,
            F: FnOnce(&ProjectDirs) -> &Path,
        {
            match explicit {
                Some(dir) => Some(dir.into()),
                None => Some(default(dirs?).to_owned()),
            }
        }

        let dirs = ProjectDirs::from("", "", env!("CARGO_PKG_NAME"));

        let config_dir = resolve_dir(
            dirs.as_ref(),
            config_dir,
            ProjectDirs::config_dir,
        )?;
        let data_dir = resolve_dir(
            dirs.as_ref(),
            data_dir,
            ProjectDirs::data_dir,
        )?;
        let state_dir = resolve_dir(
            dirs.as_ref(),
            state_dir,
            |dirs| dirs.state_dir().unwrap_or(dirs.data_local_dir()),
        )?;

        Some(Self { config_dir, data_dir, state_dir })
    }

    /// Returns every directory pawsh uses.
    #[must_use]
    pub fn dirs(&self) -> [PathBuf; 6] {
        [
            self.config_dir().to_owned(),
            self.data_dir().to_owned(),
            self.state_dir().to_owned(),
            self.saves_dir(),
            self.bundles_dir(),
            self.logs_dir(),
        ]
    }

    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    #[must_use]
    pub fn state_dir(&self) -> &Path {
        &self.state_dir
    }
}

impl Paths {
    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.config_dir().join("config.toml")
    }

    #[must_use]
    pub fn saves_dir(&self) -> PathBuf {
        self.data_dir().join("saves")
    }

    #[must_use]
    pub fn bundles_dir(&self) -> PathBuf {
        self.data_dir().join("bundles")
    }

    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.state_dir().join("logs")
    }

    #[must_use]
    pub fn latest_save_file(&self) -> PathBuf {
        self.state_dir().join("latest-save.json")
    }
}

impl Display for Paths {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(f, "config directory: {}", self.config_dir().display())?;
        writeln!(f, "data directory: {}", self.data_dir().display())?;
        writeln!(f, "state directory: {}", self.state_dir().display())?;

        writeln!(f)?;

        writeln!(f, "config: {}", self.config_file().display())?;
        writeln!(f, "saves: {}", self.saves_dir().display())?;
        writeln!(f, "bundles: {}", self.bundles_dir().display())?;
        writeln!(f, "logs: {}", self.logs_dir().display())?;
        write!(f, "latest save: {}", self.latest_save_file().display())?;

        Ok(())
    }
}
