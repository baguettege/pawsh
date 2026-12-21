use super::{ReadResult, ReadError};
use std::{io, path::{Path, PathBuf}};
use thiserror::Error;

/// Reads every entry in the directory at `path` with `read_entry`, in sorted path order.
/// 
/// Unlike [`read_partial`], this will fail on the first error.
pub(crate) fn read<P, T, E, F>(path: P, read_entry: F) -> ReadResult<Vec<T>, E>
where
    P: AsRef<Path>,
    E: From<ReadError>,
    F: FnMut(&Path) -> ReadResult<T, E>,
{
    read_partial(path, read_entry)?.into_iter().collect()
}

/// Reads every entry in the directory at `path` with `read_entry`, in sorted path order.
/// 
/// Unlike [`read`], a failing entry doesn't stop the rest from loading, since
/// each entry gets its own [`Result`].
/// 
/// # Errors
/// 
/// Returns [`Err`] if the directory itself cannot be read.
pub(crate) fn read_partial<P, T, E, F>(
    path: P,
    mut read_entry: F,
) -> ReadResult<Vec<Result<T, E>>>
where
    P: AsRef<Path>,
    F: FnMut(&Path) -> Result<T, E>,
{
    Ok(list(path)?
        .iter()
        .map(|entry| read_entry(entry))
        .collect())
}

/// Lists the paths of all entries in the directory at `path`, in sorted order.
pub(crate) fn list(path: impl AsRef<Path>) -> Result<Vec<PathBuf>, ReadError> {
    let path = path.as_ref();
    let map_err = |e: io::Error| ReadError { kind: e.into(), path: path.to_owned() };

    let mut paths = std::fs::read_dir(path)
        .map_err(map_err)?
        .map(|entry| entry.map(|e| e.path()).map_err(map_err))
        .collect::<Result<Vec<_>, _>>()?;

    paths.sort();
    Ok(paths)
}

/// Creates each directory in `dirs`, along with any missing parents.
///
/// Directories that already exist are left alone.
/// 
/// This is not atomic. If it returns [`Err`], any parent components it was able
/// to create will remain.
pub fn create_all<I, P>(dirs: I) -> Result<(), CreateAllError>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    for dir in dirs {
        let dir = dir.as_ref();

        std::fs::create_dir_all(dir)
            .map_err(|source| CreateAllError { source, path: dir.to_owned() })?;
    }

    Ok(())
}

#[derive(Debug, Error)]
#[error("failed to create directory `{path}`")]
pub(crate) struct CreateAllError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}
