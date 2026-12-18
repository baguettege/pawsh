use super::{id::Namespace, bundle::{self, Bundle}};
use crate::fs::{self, ReadError};
use std::collections::HashSet;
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
    /// Loads every bundle in the directory at `bundles_dir`, except those
    /// whose namespace is in `disabled`.
    pub fn load(
        bundles_dir: impl AsRef<std::path::Path>,
        disabled: &[Namespace],
    ) -> Result<Self, LoadError> {
        let mut bundles = fs::load_dir(bundles_dir, |path| Bundle::load(path))?;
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

    #[must_use]
    pub fn bundles(&self) -> &[Bundle] {
        &self.bundles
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
