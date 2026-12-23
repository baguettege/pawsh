use super::{
    id::{Namespace, Key},
    text::{Name, Description},
    view::{Layout, View},
    paws::Notation,
    helper::Helper,
    upgrade::Upgrade,
};
use crate::fs::{self, ReadError};
use std::{path::Path, collections::HashSet};
use thiserror::Error;
use serde::Deserialize;

/// A collection of game content.
/// 
/// Every [`Helper`] and [`Upgrade`] has a globally unique [`Key`].
#[derive(Debug, Clone)]
pub(crate) struct Mod {
    metadata: Metadata,
    helpers: Vec<Helper>,
    upgrades: Vec<Upgrade>,
}

impl Mod {
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let ModRepr { metadata, helpers, upgrades } = fs::file::read_toml(path)?;

        let mut seen = HashSet::with_capacity(helpers.len() + upgrades.len());

        if let Some(duplicate) = helpers
            .iter()
            .map(|helper| &helper.key)
            .chain(upgrades.iter().map(|upgrade| &upgrade.key))
            .find(|&key| !seen.insert(key))
        {
            return Err(LoadError::DuplicateKey {
                namespace: metadata.namespace.clone(),
                key: duplicate.clone(),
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

impl View for Mod {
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

/// Information about a [`Mod`] itself.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Metadata {
    pub namespace: Namespace,
    pub name: Name,
    pub description: Option<Description>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModRepr {
    #[serde(rename = "mod")]
    metadata: Metadata,
    
    #[serde(default, rename = "helper")]
    helpers: Vec<Helper>,

    #[serde(default, rename = "upgrade")]
    upgrades: Vec<Upgrade>,
}

#[derive(Debug, Error)]
pub(crate) enum LoadError {
    #[error("duplicate key `{key}` in mod `{namespace}`")]
    DuplicateKey {
        namespace: Namespace,
        key: Key,
    },

    #[error(transparent)]
    Read(#[from] ReadError),
}

#[cfg(test)]
mod tests {
    use super::{Mod as Mod, LoadError};

    fn load(mod_toml: &str) -> Result<Mod, LoadError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("mod.toml");
        std::fs::write(&path, mod_toml).unwrap();
        Mod::load(&path)
    }

    fn mod_toml(body: &str) -> String {
        format!(r#"
            [mod]
            namespace = "pawsh-test"
            name = "Pawsh Test"

            {body}
        "#)
    }

    fn helper(key: &str) -> String {
        format!(r#"
            [[helper]]
            key = "{key}"
            name = "{key}"
            base_cost = 60
            paws_per_second = 1
        "#)
    }

    fn upgrade(key: &str) -> String {
        format!(r#"
            [[upgrade]]
            key = "{key}"
            name = "{key}"
            cost = 100
            effect = {{ type = "multiply", multiplier = 1.01, helper = "test:test" }}
        "#)
    }

    #[test]
    fn rejects_duplicate_helper_keys() {
        let helper = helper("kitten");
        let error = load(&mod_toml(&format!("{helper}{helper}"))).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn rejects_duplicate_upgrade_keys() {
        let upgrade = upgrade("warmer-mittens");
        let error = load(&mod_toml(&format!("{upgrade}{upgrade}"))).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn helpers_and_upgrades_share_one_key_space() {
        let body = format!("{}{}", helper("same-key"), upgrade("same-key"));
        let error = load(&mod_toml(&body)).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn accepts_distinct_keys() {
        let body = format!("{}{}", helper("kitten"), upgrade("warmer-mittens"));
        assert!(load(&mod_toml(&body)).is_ok());
    }
}
