use super::{id::Namespace, paws::Notation};
use crate::fs::{self, ReadError};
use std::{path::Path, num::NonZeroU64};
use serde::Deserialize;

/// User settings.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Config {
    pub notation: Notation,
    pub disabled_bundles: Vec<Namespace>,
    pub autosave: Autosave
}

impl Config {
    /// Loads the [`Config`] from the TOML file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ReadError> {
        fs::file::read_toml(path)
    }
}

/// How often the game saves automatically.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Autosave {
    /// Save every this many seconds.
    Seconds(NonZeroU64),

    /// Never save automatically.
    Off,
}

impl Default for Autosave {
    fn default() -> Self {
        Self::Seconds(NonZeroU64::new(30).expect("`30` is nonzero"))
    }
}
