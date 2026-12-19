use super::super::{id::Id, paws::{Paws, Notation}};
use std::fmt::{self, Formatter};
use serde::Deserialize;

/// A condition for an upgrade to become available.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Requirement {
    /// The player owns at least `count` of `helper`.
    Owns {
        helper: Id,
        count: u32,
    },

    /// The player has earned at least `amount` paws in total.
    Earned { amount: Paws },
}

impl Requirement {
    /// Returns an adapter that formats `self` as a short, single-line
    /// description, such as `owns 5 of pawsh:kitten`.
    ///
    /// `notation` controls how [`Paws`] amounts are formatted.
    pub(super) fn display(&self, notation: Notation) -> Display<'_> {
        Display { requirement: self, notation }
    }
}

/// See [`Requirement::display`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Display<'a> {
    requirement: &'a Requirement,
    notation: Notation,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.requirement {
            Requirement::Owns { helper, count } => write!(f, "owns {count} of {helper}"),
            Requirement::Earned { amount } => write!(f, "earned {} in total", amount.display(self.notation)),
        }
    }
}
