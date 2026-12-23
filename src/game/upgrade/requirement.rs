use super::super::{id::Id, paws::Notation};
use std::fmt::{self, Formatter};
use serde::Deserialize;

/// A condition for an upgrade to become available.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Requirement {
    /// The player owns at least `count` of `producer`.
    Owns {
        producer: Id,
        count: u32,
    },
}

impl Requirement {
    /// Returns an adapter that formats `self` as a short, single-line
    /// description, such as `own 5 of pawsh:kitten`.
    pub fn display(&self, notation: Notation) -> Display<'_> {
        Display { requirement: self, _notation: notation }
    }
}

/// See [`Requirement::display`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Display<'a> {
    requirement: &'a Requirement,

    // Keep this to not change the signature of `Requirement::display`, so we can easily
    // add new requirements later.
    _notation: Notation,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.requirement {
            Requirement::Owns { producer, count } => write!(f, "own {count} of {producer}"),
        }
    }
}
