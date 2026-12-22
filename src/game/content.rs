use super::{
    id::{self, Id, Namespace},
    helper::Helper,
    upgrade::Upgrade,
    bundle::{self, Bundle},
};
use crate::fs::{self, ReadError};
use std::{collections::HashSet, path::Path};
use thiserror::Error;

/// All game content loaded from the bundles directory.
/// 
/// Every bundle has a distinct [`Namespace`], and bundles are kept in sorted
/// path order.
#[derive(Debug, Clone)]
pub(crate) struct Content {
    bundles: Box<[Bundle]>,
}

impl Content {
    /// Loads every bundle in the directory at `dir`, except those whose
    /// namespace is in `disabled`.
    pub fn load(dir: &Path, disabled: &[Namespace]) -> Result<Self, LoadError> {
        let mut bundles = fs::dir::list(dir)?
            .iter()
            .map(|path| Bundle::load(path))
            .collect::<Result<Vec<_>, _>>()?;

        let mut seen = HashSet::with_capacity(bundles.len());

        if let Some(duplicate) = bundles
            .iter()
            .map(|bundle| &bundle.metadata().namespace)
            .find(|&namespace| !seen.insert(namespace))
        {
            return Err(LoadError::DuplicateNamespace(duplicate.clone()));
        }

        bundles.retain(|bundle| !disabled.contains(&bundle.metadata().namespace));
        Ok(Content { bundles: bundles.into_boxed_slice() })
    }

    /// Returns the `T` with the given `id`, if any loaded bundle provides it.
    #[must_use]
    pub(super) fn get<T: Item>(&self, id: &Id) -> Option<&T> {
        T::in_bundle(self.bundle(&id.namespace)?)
            .iter()
            .find(|&item| item.path() == &id.path)
    }

    /// Returns every `T` provided by the loaded bundles, paired with its [`Namespace`].
    pub(super) fn all<'a, T: Item + 'a>(&'a self) -> impl Iterator<Item = (&'a Namespace, &'a T)> {
        self.bundles.iter().flat_map(|bundle| {
            let namespace = &bundle.metadata().namespace;

            T::in_bundle(bundle)
                .iter()
                .map(move |item| (namespace, item))
        })
    }

    /// Returns the bundle with the given `namespace`.
    fn bundle(&self, namespace: &Namespace) -> Option<&Bundle> {
        self.bundles
            .iter()
            .find(|&bundle| bundle.metadata().namespace == *namespace)
    }
}

#[derive(Debug, Error)]
pub(crate) enum LoadError {
    #[error("duplicate bundle namespace `{0}`")]
    DuplicateNamespace(Namespace),

    #[error(transparent)]
    Bundle(#[from] bundle::LoadError),

    #[error(transparent)]
    Read(#[from] ReadError),
}

/// A kind of item that bundles provide.
pub(super) trait Item: Sized {
    /// Returns the items of this kind in `bundle`.
    fn in_bundle(bundle: &Bundle) -> &[Self];

    fn path(&self) -> &id::Path;
}

impl Item for Helper {
    fn in_bundle(bundle: &Bundle) -> &[Self] {
        bundle.helpers()
    }

    fn path(&self) -> &id::Path {
        &self.path
    }
}

impl Item for Upgrade {
    fn in_bundle(bundle: &Bundle) -> &[Self] {
        bundle.upgrades()
    }

    fn path(&self) -> &id::Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::{Content, LoadError};
    use std::path::Path;

    fn write_bundle(dir: &Path, file: &str, namespace: &str) {
        let s = format!(r#"
            [bundle]
            namespace = "{namespace}"
            name = "{namespace}"
        "#);

        std::fs::write(dir.join(file), s).unwrap();
    }

    #[test]
    fn rejects_duplicate_namespaces() {
        let dir = tempfile::tempdir().unwrap();
        write_bundle(dir.path(), "a.toml", "pawsh");
        write_bundle(dir.path(), "b.toml", "pawsh");

        let error = Content::load(dir.path(), &[]).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateNamespace(_)));
    }

    #[test]
    fn rejects_duplicate_namespaces_even_if_disabled() {
        let dir = tempfile::tempdir().unwrap();
        write_bundle(dir.path(), "a.toml", "pawsh");
        write_bundle(dir.path(), "b.toml", "pawsh");

        let disabled = &["pawsh".parse().unwrap()];
        let error = Content::load(dir.path(), disabled).unwrap_err();
        assert!(matches!(error, LoadError::DuplicateNamespace(_)));
    }

    #[test]
    fn excludes_disabled_bundles() {
        let dir = tempfile::tempdir().unwrap();
        write_bundle(dir.path(), "a.toml", "a");
        write_bundle(dir.path(), "b.toml", "b");

        let disabled = &["b".parse().unwrap()];
        let content = Content::load(dir.path(), disabled).unwrap();

        let namespaces = content
            .bundles
            .iter()
            .map(|bundle| bundle.metadata().namespace.to_string())
            .collect::<Vec<_>>();
        assert_eq!(namespaces, ["a"]);
    }
}
