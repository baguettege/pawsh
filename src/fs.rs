use std::{io::{self, Write as _}, path::{Path, PathBuf}};
use thiserror::Error;
use serde::{Serialize, de::DeserializeOwned};
use tempfile::NamedTempFile;

/// Reads the file at `path` and deserializes it as JSON.
pub(crate) fn read_json<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(serde_json::from_str(s)?))
}

/// Reads the file at `path` and deserializes it as TOML.
pub(crate) fn read_toml<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(toml::from_str(s)?))
}

fn read<T, F>(path: &Path, parse: F) -> Result<T, ReadError>
where
    F: FnOnce(&str) -> Result<T, ReadErrorKind>,
{
    std::fs::read_to_string(path)
        .map_err(ReadErrorKind::from)
        .and_then(|s| parse(&s))
        .map_err(|kind| ReadError { kind, path: path.to_owned() })
}

/// Serializes `value` as JSON and writes it to `path`, replacing any existing file.
pub(crate) fn write_json<P, T>(path: P, value: &T) -> Result<(), WriteError>
where
    P: AsRef<Path>,
    T: Serialize,
{
    write(path.as_ref(), value, |value| Ok(serde_json::to_string_pretty(value)?))
}

fn write<T, F>(path: &Path, value: &T, to_string: F) -> Result<(), WriteError>
where
    F: FnOnce(&T) -> Result<String, WriteErrorKind>,
{
    to_string(value)
        .and_then(|s| Ok(write_atomic(path, s.as_bytes())?))
        .map_err(|kind| WriteError { kind, path: path.to_owned() })
}

fn write_atomic(path: &Path, buf: &[u8]) -> io::Result<()> {
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut temp = NamedTempFile::new_in(dir)?;
    temp.write_all(buf)?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;

    Ok(())
}

/// Creates each directory in `dirs`, along with any missing parents.
///
/// Directories that already exist are left alone.
/// 
/// This is not atomic. If it returns [`Err`], any parent components it was able
/// to create will remain.
pub fn create_dirs<I, P>(dirs: I) -> Result<(), CreateDirError>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    for dir in dirs {
        let dir = dir.as_ref();

        std::fs::create_dir_all(dir)
            .map_err(|source| CreateDirError { source, path: dir.to_owned() })?;
    }

    Ok(())
}

/// Reads every entry in the directory at `path` with `load`, in sorted path order.
/// 
/// Unlike [`load_dir_partial`], this will fail on the first error.
/// 
/// `load` is called for files and directories alike.
pub(crate) fn load_dir<P, T, E, F>(path: P, load: F) -> Result<Vec<T>, E>
where
    P: AsRef<Path>,
    E: From<ReadError>,
    F: FnMut(&Path) -> Result<T, E>,
{
    load_dir_partial(path, load)?.into_iter().collect()
}

/// Reads every entry in the directory at `path` with `load`, in sorted path order.
/// 
/// Unlike [`load_dir`], a failing entry doesn't stop the rest from loading, since
/// each entry gets its own [`Result`].
/// 
/// `load` is called for files and directories alike.
/// 
/// # Errors
/// 
/// Returns [`Err`] if the directory itself cannot be read.
pub(crate) fn load_dir_partial<P, T, E, F>(
    path: P,
    mut load: F,
) -> Result<Vec<Result<T, E>>, ReadError>
where
    P: AsRef<Path>,
    F: FnMut(&Path) -> Result<T, E>,
{
    Ok(list_dir(path.as_ref())?
        .iter()
        .map(|entry| load(entry))
        .collect())
}

fn list_dir(path: &Path) -> Result<Vec<PathBuf>, ReadError> {
    let map_err = |e: io::Error| ReadError { kind: e.into(), path: path.to_owned() };

    let mut paths = std::fs::read_dir(path)
        .map_err(map_err)?
        .map(|entry| entry.map(|e| e.path()).map_err(map_err))
        .collect::<Result<Vec<_>, _>>()?;

    paths.sort();
    Ok(paths)
}

#[derive(Debug, Error)]
#[error("failed to read `{path}`")]
pub(crate) struct ReadError {
    #[source]
    pub kind: ReadErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error)]
pub(crate) enum ReadErrorKind {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error("invalid TOML")]
    Toml(#[from] toml::de::Error),

    #[error("invalid JSON")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
#[error("failed to write `{path}`")]
pub(crate) struct WriteError {
    #[source]
    pub kind: WriteErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error)]
pub(crate) enum WriteErrorKind {
    #[error(transparent)]
    Io(#[from] io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Error)]
#[error("failed to create directory `{path}`")]
pub(crate) struct CreateDirError {
    #[source]
    pub source: io::Error,
    pub path: PathBuf,
}
