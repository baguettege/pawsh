use super::{
    id::{self, Namespace},
    text::{Name, Description},
    paws::Notation,
    helper::Helper,
    upgrade::Upgrade,
};
use crate::fs::{self, ReadError};
use std::{collections::HashSet, fmt::{self, Formatter, Display}};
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
                bundle: metadata.namespace.to_owned(),
                path: duplicate.to_owned(),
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

    /// Returns an adapter that formats `self` as a detailed view.
    /// 
    /// `notation` controls how the [`Paws`](super::paws::Paws) amounts are formatted.
    #[must_use]
    pub fn info(&self, notation: Notation) -> Info<'_> {
        Info { bundle: self, notation }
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

#[derive(Debug, Clone, Copy)]
pub(crate) struct Info<'a> {
    bundle: &'a Bundle,
    notation: Notation,
}

impl Display for Info<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fn write_section<'a, T, F, D>(
            singular_title: &str,
            plural_title: &str,
            items: &'a [T],
            info: F,
            f: &mut Formatter<'_>,
        ) -> fmt::Result
        where
            F: Fn(&'a T) -> D,
            D: Display,
        {
            let count = items.len();

            if count == 0 {
                return Ok(());
            }

            let title = if count == 1 { singular_title } else { plural_title };
            write!(f, "\n\n== {count} {title} ==")?;

            for item in items {
                write!(f, "\n\n{}", info(item))?;
            }

            Ok(())
        }

        let bundle = self.bundle;
        let metadata = &bundle.metadata;

        writeln!(f, "{}", metadata.name)?;
        write!(f, "namespace: {}", metadata.namespace)?;

        if let Some(description) = &metadata.description {
            write!(f, "\n\n{description}")?;
        }

        write_section(
            "helper",
            "helpers",
            &bundle.helpers,
            |helper| helper.info(self.notation),
            f,
        )?;
        write_section(
            "upgrade",
            "upgrades",
            &bundle.upgrades,
            |upgrade| upgrade.info(self.notation),
            f,
        )?;

        Ok(())
    }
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
