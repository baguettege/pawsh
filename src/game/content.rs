use super::{
    id::{self, Id, Namespace},
    helper::Helper,
    upgrade::Upgrade,
    mods::{self, Mod},
};
use crate::fs::{self, ReadError};
use std::{collections::HashSet, path::Path};
use thiserror::Error;

/// All game content loaded from the mods directory.
/// 
/// Every mod has a distinct [`Namespace`], and mods are kept in sorted
/// path order.
#[derive(Debug, Clone)]
pub(crate) struct Content {
    mods: Box<[Mod]>,
}

impl Content {
    /// Loads every mod in the directory at `dir`, except those whose
    /// namespace is in `disabled`.
    pub fn load(dir: &Path, disabled: &[Namespace]) -> Result<Self, LoadError> {
        let mut mods = fs::dir::list(dir)?
            .iter()
            .map(|path| Mod::load(path))
            .collect::<Result<Vec<_>, _>>()?;

        let mut seen = HashSet::with_capacity(mods.len());

        if let Some(duplicate) = mods
            .iter()
            .map(|m| &m.metadata().namespace)
            .find(|&namespace| !seen.insert(namespace))
        {
            return Err(LoadError::DuplicateNamespace(duplicate.clone()));
        }

        mods.retain(|m| !disabled.contains(&m.metadata().namespace));
        Ok(Content { mods: mods.into_boxed_slice() })
    }

    /// Returns the `T` with the given `id`, if any loaded mod provides it.
    #[must_use]
    pub(super) fn get<T: Item>(&self, id: &Id) -> Option<&T> {
        T::in_mod(self.mod_by_namespace(&id.namespace)?)
            .iter()
            .find(|&item| item.path() == &id.path)
    }

    /// Returns every `T` provided by the loaded mods, paired with its [`Namespace`].
    pub(super) fn all<'a, T: Item + 'a>(&'a self) -> impl Iterator<Item = (&'a Namespace, &'a T)> {
        self.mods.iter().flat_map(|m| {
            let namespace = &m.metadata().namespace;

            T::in_mod(m)
                .iter()
                .map(move |item| (namespace, item))
        })
    }

    fn mod_by_namespace(&self, namespace: &Namespace) -> Option<&Mod> {
        self.mods
            .iter()
            .find(|&m| m.metadata().namespace == *namespace)
    }
}

#[derive(Debug, Error)]
pub(crate) enum LoadError {
    #[error("duplicate mod namespace `{0}`")]
    DuplicateNamespace(Namespace),

    #[error(transparent)]
    Mod(#[from] mods::LoadError),

    #[error(transparent)]
    Read(#[from] ReadError),
}

/// A kind of item that mods provide.
pub(super) trait Item: Sized {
    fn in_mod(m: &Mod) -> &[Self];
    fn path(&self) -> &id::Path;
}

impl Item for Helper {
    fn in_mod(m: &Mod) -> &[Self] {
        m.helpers()
    }

    fn path(&self) -> &id::Path {
        &self.path
    }
}

impl Item for Upgrade {
    fn in_mod(m: &Mod) -> &[Self] {
        m.upgrades()
    }

    fn path(&self) -> &id::Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::{Content, LoadError};
    use std::path::Path;

    fn write_mod(dir: &Path, file: &str, namespace: &str) {
        let s = format!(r#"
            [mod]
            namespace = "{namespace}"
            name = "{namespace}"
        "#);

        std::fs::write(dir.join(file), s).unwrap();
    }

    #[test]
    fn rejects_duplicate_namespaces() {
        let dir = tempfile::tempdir().unwrap();
        write_mod(dir.path(), "a.toml", "pawsh");
        write_mod(dir.path(), "b.toml", "pawsh");

        let error = Content::load(dir.path(), &[]).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateNamespace(_)));
    }

    #[test]
    fn rejects_duplicate_namespaces_even_if_disabled() {
        let dir = tempfile::tempdir().unwrap();
        write_mod(dir.path(), "a.toml", "pawsh");
        write_mod(dir.path(), "b.toml", "pawsh");

        let disabled = &["pawsh".parse().unwrap()];
        let error = Content::load(dir.path(), disabled).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateNamespace(_)));
    }

    #[test]
    fn excludes_disabled_mods() {
        let dir = tempfile::tempdir().unwrap();
        write_mod(dir.path(), "a.toml", "a");
        write_mod(dir.path(), "b.toml", "b");

        let disabled = &["b".parse().unwrap()];
        let content = Content::load(dir.path(), disabled).unwrap();

        let namespaces = content
            .mods
            .iter()
            .map(|m| m.metadata().namespace.to_string())
            .collect::<Vec<_>>();
        assert_eq!(namespaces, ["a"]);
    }
}
