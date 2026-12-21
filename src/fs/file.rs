use super::{ReadResult, ReadError, ReadErrorKind, WriteResult, WriteError, WriteErrorKind};
use std::{io::{self, Write as _}, path::{Path, PathBuf}, fs::File};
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

/// Writes `s` to `path`, replacing any existing file.
pub(crate) fn write_string<P, S>(path: P, s: S) -> WriteResult
where
    P: AsRef<Path>,
    S: AsRef<str>,
{
    write(path.as_ref(), s.as_ref(), Ok)
}

/// Serializes `value` as JSON and writes it to `path`, replacing any existing file.
pub(crate) fn write_json<P, T>(path: P, value: &T) -> WriteResult
where
    P: AsRef<Path>,
    T: Serialize,
{
    write(path.as_ref(), value, |value| Ok(serde_json::to_string_pretty(value)?))
}

fn write<T, F, B>(path: &Path, value: T, encode: F) -> WriteResult
where
    F: FnOnce(T) -> Result<B, WriteErrorKind>,
    B: AsRef<[u8]>,
{
    encode(value)
        .and_then(|buf| Ok(write_atomic(path, buf.as_ref())?))
        .map_err(|kind| WriteError { kind, path: path.to_owned() })
}

fn write_atomic(path: &Path, buf: &[u8]) -> io::Result<()> {
    write_atomic_with(path, |file| file.write_all(buf))
}

/// Copies the file at `from` to `to`, replacing any existing file.
pub(crate) fn copy<P, Q>(from: P, to: Q) -> Result<(), CopyError>
where
    P: AsRef<Path>,
    Q: AsRef<Path>,
{
    fn inner(from: &Path, to: &Path) -> io::Result<()> {
        let mut source = File::open(from)?;

        write_atomic_with(to, |dest| {
            io::copy(&mut source, dest)?;
            Ok(())
        })
    }

    let from = from.as_ref();
    let to = to.as_ref();

    inner(from, to).map_err(|source| CopyError {
        source,
        from: from.to_owned(),
        to: to.to_owned(),
    })
}

#[derive(Debug, Error)]
#[error("failed to copy file from `{}` to `{}`: {source}", from.display(), to.display())]
pub(crate) struct CopyError {
    #[source]
    pub source: io::Error,
    pub from: PathBuf,
    pub to: PathBuf,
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

fn write_atomic_with<F>(path: &Path, write: F) -> io::Result<()>
where
    F: FnOnce(&mut File) -> io::Result<()>,
{
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };

    let mut temp = NamedTempFile::new_in(dir)?;
    write(temp.as_file_mut())?;
    temp.as_file().sync_all()?;
    temp.persist(path)?;

    Ok(())
}
