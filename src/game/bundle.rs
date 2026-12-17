use super::{
    id::Namespace,
    text::{Name, Description},
    paws::Notation,
    helper::Helper,
    upgrade::Upgrade,
};
use crate::fs::{self, ReadError};
use std::{path::Path, fmt::{self, Formatter, Display}};
use serde::Deserialize;

/// A collection of game content.
/// 
/// Bundles contain data only: they add [`Helper`]s and [`Upgrade`]s, but cannot
/// run code.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bundle {
    #[serde(rename = "bundle")]
    pub metadata: Metadata,
    
    #[serde(default, rename = "helper")]
    pub helpers: Vec<Helper>,

    #[serde(default, rename = "upgrade")]
    pub upgrades: Vec<Upgrade>,
}

impl Bundle {
    /// Loads the [`Bundle`] from the TOML file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ReadError> {
        fs::read_toml(path)
    }

    /// Returns an adapter that formats `self` as a detailed view.
    /// 
    /// `notation` controls how the [`Paws`](super::paws::Paws) amounts are formatted.
    #[must_use]
    pub fn info(&self, notation: Notation) -> Info<'_> {
        Info { bundle: self, notation }
    }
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
