use std::{io::{self, Write as _}, path::{Path, PathBuf}};
use thiserror::Error;
use miette::{NamedSource, SourceSpan, Diagnostic};
use serde::{Serialize, de::DeserializeOwned};
use tempfile::NamedTempFile;

/// Reads the file at `path` and deserializes it as JSON.
pub(crate) fn read_json<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    fn inner<T: DeserializeOwned>(path: &Path) -> Result<T, ReadErrorKind> {
        let s = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&s)?)
    }

    read(path, inner)
}

/// Reads the file at `path` and deserializes it as TOML.
pub(crate) fn read_toml<P, T>(path: P) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    T: DeserializeOwned,
{
    fn inner<T: DeserializeOwned>(path: &Path) -> Result<T, ReadErrorKind> {
        let s = std::fs::read_to_string(path)?;

        let error = match toml::from_str(&s) {
            Ok(value) => return Ok(value),
            Err(e) => e,
        };

        let span = error.span().map(SourceSpan::from);
        let src = NamedSource::new(path.display().to_string(), s);
        Err(Box::new(ReadTomlError { error, src, span }).into())
    }

    read(path, inner)
}

fn read<P, T, F>(path: P, f: F) -> Result<T, ReadError>
where
    P: AsRef<Path>,
    F: FnOnce(&Path) -> Result<T, ReadErrorKind>,
{
    let path = path.as_ref();
    f(path).map_err(|kind| ReadError { kind, path: path.to_owned() })
}

/// Serializes `value` as JSON and writes it to `path`, replacing any existing file.
pub(crate) fn write_json<P, T>(path: P, value: &T) -> Result<(), WriteError>
where
    P: AsRef<Path>,
    T: Serialize,
{
    use serde_json::{Serializer, ser::PrettyFormatter};

    fn inner<T: Serialize>(path: &Path, value: &T) -> Result<(), WriteErrorKind> {
        let mut buf = Vec::new();

        let formatter = PrettyFormatter::with_indent(b"    ");
        let mut serializer = Serializer::with_formatter(&mut buf, formatter);
        value.serialize(&mut serializer)?;

        write_atomic(path, &buf)?;
        Ok(())
    }

    write(path, value, inner)
}

fn write<P, T, F>(path: P, value: &T, f: F) -> Result<(), WriteError>
where
    P: AsRef<Path>,
    F: FnOnce(&Path, &T) -> Result<(), WriteErrorKind>,
{
    let path = path.as_ref();
    f(path, value).map_err(|kind| WriteError { kind, path: path.to_owned() })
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

#[derive(Debug, Error, Diagnostic)]
#[error("failed to read `{path}`")]
pub(crate) struct ReadError {
    #[source]
    #[diagnostic_source]
    pub kind: ReadErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum ReadErrorKind {
    #[error(transparent)]
    #[diagnostic(code(fs::read::io))]
    Io(#[from] io::Error),

    // Boxed to keep the enum small.
    #[error(transparent)]
    #[diagnostic(transparent)]
    Toml(#[from] Box<ReadTomlError>),

    #[error("invalid JSON")]
    #[diagnostic(code(fs::read::json))]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Error, Diagnostic)]
#[error("invalid TOML")]
#[diagnostic(code(fs::read::toml))]
pub(crate) struct ReadTomlError {
    #[source]
    pub error: toml::de::Error,

    #[source_code]
    pub src: NamedSource<String>,

    #[label("{}", .error.message())]
    pub span: Option<SourceSpan>,
}

#[derive(Debug, Error, Diagnostic)]
#[error("failed to write `{path}`")]
pub(crate) struct WriteError {
    #[source]
    #[diagnostic_source]
    pub kind: WriteErrorKind,
    pub path: PathBuf,
}

#[derive(Debug, Error, Diagnostic)]
pub(crate) enum WriteErrorKind {
    #[error(transparent)]
    #[diagnostic(code(fs::write::io))]
    Io(#[from] io::Error),

    #[error(transparent)]
    #[diagnostic(code(fs::write::json))]
    Json(#[from] serde_json::Error),
}
