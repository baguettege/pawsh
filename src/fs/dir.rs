use super::ReadError;
use std::{io, fs, path::{Path, PathBuf}};
use thiserror::Error;

/// Creates each directory in `paths`, along with any missing parents.
pub(crate) fn create_all<I, P>(paths: I) -> Result<(), CreateError>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    for path in paths {
        let path = path.as_ref();

        fs::create_dir_all(path)
            .map_err(|source| CreateError { source, path: path.to_owned() })?;
    }

    Ok(())
}

#[derive(Debug, Error)]
#[error("failed to create directory `{path}`")]
pub(crate) struct CreateError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}

/// Lists the paths of the entries in the directory at `path`, in sorted order.
pub(crate) fn list(path: &Path) -> Result<Vec<PathBuf>, ReadError> {
    fn inner(path: &Path) -> io::Result<Vec<PathBuf>> {
        let mut paths = fs::read_dir(path)?
            .map(|result| result.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;

        paths.sort();
        Ok(paths)
    }

    inner(path).map_err(|e| ReadError { kind: e.into(), path: path.to_owned() })
}
