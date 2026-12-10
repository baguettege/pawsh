use std::{fmt::{self, Formatter, Display}, str::FromStr};
use thiserror::Error;
use miette::Diagnostic;
use serde::{Serialize, Deserialize};
use serde_with::{SerializeDisplay, DeserializeFromStr};

/// A namespaced identifier such as `pawsh:kitten`.
/// 
/// Both parts are non-empty and contain only lowercase ASCII letters, digits and '-'.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct Id {
    pub namespace: Namespace,
    pub path: Path,
}

impl Display for Id {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.namespace, self.path)
    }
}

impl FromStr for Id {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (namespace, path) = s
            .split_once(':')
            .ok_or(ParseError::MissingColon)?;

        let namespace = namespace.parse::<Namespace>()?;
        let path = path.parse::<Path>()?;

        Ok(Self { namespace, path })
    }
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("expected `namespace:path`")]
    #[diagnostic(
        code(id::missing_colon),
        help("separate the namespace and path with ':'"),
    )]
    MissingColon,

    #[error(transparent)]
    #[diagnostic(transparent)]
    Part(#[from] ParsePartError),
}

/// The `pawsh` part of `pawsh:kitten`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Namespace(Part);

impl Display for Namespace {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Namespace {
    type Err = ParsePartError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<Part>().map(Self)
    }
}

/// The `kitten` part of `pawsh:kitten`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Path(Part);

impl Display for Path {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl FromStr for Path {
    type Err = ParsePartError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<Part>().map(Self)
    }
}

/// A non-empty string of lowercase ASCII letters, digits, and `-`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, SerializeDisplay, DeserializeFromStr)]
struct Part(Box<str>);

impl Part {
    #[must_use]
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for Part {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl FromStr for Part {
    type Err = ParsePartError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(ParsePartError::Empty);
        }

        if let Some(c) = s
            .chars()
            .find(|&c| !c.is_ascii_lowercase() && !c.is_ascii_digit() && c != '-')
        {
            return Err(ParsePartError::InvalidChar(c));
        }

        Ok(Self(s.into()))
    }
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParsePartError {
    #[error("namespace and path must both be non-empty")]
    #[diagnostic(code(id::empty))]
    Empty,

    #[error("character {0:?} is not allowed")]
    #[diagnostic(
        code(id::invalid_char),
        help("allowed characters are lowercase ASCII letters, digits, and '-'"),
    )]
    InvalidChar(char),
}

#[cfg(test)]
mod tests {
    use super::{Id, ParseError, Part, ParsePartError};

    #[test]
    fn id_rejects_missing_colon() {
        for s in ["", "pawsh", "pawsh-kitten"] {
            assert_eq!(s.parse::<Id>(), Err(ParseError::MissingColon));
        }
    }

    #[test]
    fn part_rejects_empty() {
        assert_eq!("".parse::<Part>(), Err(ParsePartError::Empty));
    }

    #[test]
    fn part_rejects_invalid_characters() {
        for c in ['A', ' ', '_', ':', 'é', '\n'] {
            assert_eq!(
                format!("pawsh-{c}").parse::<Part>(),
                Err(ParsePartError::InvalidChar(c)),
            );
        }
    }
}
