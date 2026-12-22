use super::{ReadResult, ReadError, ReadErrorKind, WriteResult, WriteError, WriteErrorKind};
use std::{io::{self, Write as _}, path::{Path, PathBuf}};
use thiserror::Error;
use serde::{Serialize, de::DeserializeOwned};
use tempfile::NamedTempFile;

/// Reads the file at `path` and deserializes it as JSON.
pub(crate) fn read_json<P, T>(path: P) -> ReadResult<T>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(serde_json::from_str(s)?))
}

/// Reads the file at `path` and deserializes it as TOML.
pub(crate) fn read_toml<P, T>(path: P) -> ReadResult<T>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    read(path.as_ref(), |s| Ok(toml::from_str(s)?))
}

fn read<T, F>(path: &Path, parse: F) -> ReadResult<T>
where
    F: FnOnce(&str) -> Result<T, ReadErrorKind>,
{
    std::fs::read_to_string(path)
        .map_err(ReadErrorKind::from)
        .and_then(|s| parse(&s))
        .map_err(|kind| ReadError { kind, path: path.to_owned() })
}

/// Serializes `value` as JSON and writes it to `path`, replacing any existing file.
pub(crate) fn write_json<P, T>(path: P, value: &T) -> WriteResult
where
    P: AsRef<Path>,
    T: Serialize,
{
    fn inner<T>(path: &Path, value: &T) -> Result<(), WriteErrorKind>
    where
        T: Serialize + ?Sized,
    {
        let s = serde_json::to_string_pretty(value)?;
        write_atomic(path, s.as_bytes())?;
        Ok(())
    }

    let path = path.as_ref();
    inner(path, value).map_err(|kind| WriteError { kind, path: path.to_owned() })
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

/// Removes `path` from the filesystem.
pub(crate) fn remove(path: impl AsRef<Path>) -> Result<(), RemoveError> {
    let path = path.as_ref();
    std::fs::remove_file(path)
        .map_err(|source| RemoveError { source, file: path.to_owned() })
}

#[derive(Debug, Error)]
#[error("failed to remove file `{}`: {source}", file.display())]
pub(crate) struct RemoveError {
    #[source]
    pub source: io::Error,
    pub file: PathBuf,
}
