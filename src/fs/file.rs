use super::{ReadResult, ReadError, ReadErrorKind, WriteResult, WriteError, WriteErrorKind};
use std::{io::{self, Write as _}, path::Path};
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
