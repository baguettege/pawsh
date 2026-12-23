use super::{
    id::{Namespace, Key},
    text::{Name, Description},
    view::{Layout, View},
    paws::Notation,
    producer::Producer,
    upgrade::Upgrade,
};
use crate::fs::{self, ReadError};
use std::{path::Path, collections::HashSet};
use thiserror::Error;
use serde::Deserialize;

/// A collection of game content.
/// 
/// Every [`Producer`] and [`Upgrade`] has a globally unique [`Key`].
#[derive(Debug, Clone)]
pub(crate) struct Mod {
    metadata: Metadata,
    producers: Vec<Producer>,
    upgrades: Vec<Upgrade>,
}

impl Mod {
    pub fn load(path: &Path) -> Result<Self, LoadError> {
        let ModRepr { metadata, producers, upgrades } = fs::file::read_toml(path)?;

        let mut seen = HashSet::with_capacity(producers.len() + upgrades.len());

        if let Some(duplicate) = producers
            .iter()
            .map(|producer| &producer.key)
            .chain(upgrades.iter().map(|upgrade| &upgrade.key))
            .find(|&key| !seen.insert(key))
        {
            return Err(LoadError::DuplicateKey {
                namespace: metadata.namespace.clone(),
                key: duplicate.clone(),
            });
        }

        Ok(Self { metadata, producers, upgrades })
    }

    #[must_use]
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    #[must_use]
    pub fn producers(&self) -> &[Producer] {
        &self.producers
    }

    #[must_use]
    pub fn upgrades(&self) -> &[Upgrade] {
        &self.upgrades
    }
}

impl View for Mod {
    fn view(&self, notation: Notation) -> Layout {
        let metadata = &self.metadata;

        let producers = self
            .producers
            .iter()
            .map(|producer| producer.view(notation));
        let upgrades = self
            .upgrades
            .iter()
            .map(|upgrade| upgrade.view(notation));

        Layout::new(&metadata.name)
            .row("namespace", [&metadata.namespace])
            .description(metadata.description.as_ref())
            .section("producer", "producers", producers)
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
    
    #[serde(default, rename = "producer")]
    producers: Vec<Producer>,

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

    fn producer(key: &str) -> String {
        format!(r#"
            [[producer]]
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
            effect = {{ type = "multiply", multiplier = 1.01, producer = "test:test" }}
        "#)
    }

    #[test]
    fn rejects_duplicate_producer_keys() {
        let producer = producer("kitten");
        let error = load(&mod_toml(&format!("{producer}{producer}"))).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn rejects_duplicate_upgrade_keys() {
        let upgrade = upgrade("warmer-mittens");
        let error = load(&mod_toml(&format!("{upgrade}{upgrade}"))).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn producers_and_upgrades_share_one_key_space() {
        let body = format!("{}{}", producer("same-key"), upgrade("same-key"));
        let error = load(&mod_toml(&body)).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateKey { .. }));
    }

    #[test]
    fn accepts_distinct_keys() {
        let body = format!("{}{}", producer("kitten"), upgrade("warmer-mittens"));
        assert!(load(&mod_toml(&body)).is_ok());
    }
}
