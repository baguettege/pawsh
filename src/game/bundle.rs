use super::{
    id::{self, Namespace},
    text::{Name, Description},
    view::{Layout, View},
    paws::Notation,
    helper::Helper,
    upgrade::Upgrade,
};
use crate::fs::{self, ReadError};
use std::collections::HashSet;
use thiserror::Error;
use serde::Deserialize;

/// A collection of game content.
/// 
/// Bundles contain data only: they add [`Helper`]s and [`Upgrade`]s, but cannot
/// run code.
/// 
/// Every [`Helper`] and [`Upgrade`] in a bundle has a unique [`id::Path`].
#[derive(Debug, Clone)]
pub(crate) struct Bundle {
    metadata: Metadata,
    helpers: Vec<Helper>,
    upgrades: Vec<Upgrade>,
}

impl Bundle {
    /// Loads the [`Bundle`] from the TOML file at `path`.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self, LoadError> {
        let BundleRepr { metadata, helpers, upgrades } = fs::read_toml(path)?;

        let mut seen = HashSet::with_capacity(helpers.len() + upgrades.len());

        if let Some(duplicate) = helpers
            .iter()
            .map(|helper| &helper.path)
            .chain(upgrades.iter().map(|upgrade| &upgrade.path))
            .find(|&path| !seen.insert(path))
        {
            return Err(LoadError::DuplicatePath {
                bundle: metadata.namespace.clone(),
                path: duplicate.clone(),
            });
        }

        Ok(Self { metadata, helpers, upgrades })
    }

    #[must_use]
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    #[must_use]
    pub fn helpers(&self) -> &[Helper] {
        &self.helpers
    }

    #[must_use]
    pub fn upgrades(&self) -> &[Upgrade] {
        &self.upgrades
    }
}

impl View for Bundle {
    fn view(&self, notation: Notation) -> Layout {
        let metadata = &self.metadata;

        let helpers = self
            .helpers
            .iter()
            .map(|helper| helper.view(notation));
        let upgrades = self
            .upgrades
            .iter()
            .map(|upgrade| upgrade.view(notation));

        Layout::new(&metadata.name)
            .row("namespace", [&metadata.namespace])
            .description(metadata.description.as_ref())
            .section("helper", "helpers", helpers)
            .section("upgrade", "upgrades", upgrades)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct BundleRepr {
    #[serde(rename = "bundle")]
    metadata: Metadata,
    
    #[serde(default, rename = "helper")]
    helpers: Vec<Helper>,

    #[serde(default, rename = "upgrade")]
    upgrades: Vec<Upgrade>,
}

/// Information about a [`Bundle`] itself.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Metadata {
    pub namespace: Namespace,
    pub name: Name,
    pub description: Option<Description>,
}

#[derive(Debug, Error)]
pub(crate) enum LoadError {
    #[error("duplicate path `{path}` in bundle `{bundle}`")]
    DuplicatePath {
        bundle: Namespace,
        path: id::Path,
    },

    #[error(transparent)]
    Read(#[from] ReadError),
}
