pub(crate) mod file;
pub(crate) mod dir;

use std::{io, path::PathBuf};
use thiserror::Error;

pub(crate) type ReadResult<T, E = ReadError> = Result<T, E>;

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

pub(crate) type WriteResult<T = (), E = WriteError> = Result<T, E>;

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
