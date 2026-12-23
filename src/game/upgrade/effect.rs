use super::super::{id::Id, paws::Notation};
use crate::decimal::{self, Decimal};
use std::fmt::{self, Formatter};
use serde::Deserialize;

/// A change an upgrade makes to the game.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Effect {
    /// Multiplies the paws produced by `producer` by `multiplier`.
    Multiply {
        multiplier: Multiplier,
        producer: Id,
    },
}

impl Effect {
    /// Returns an adapter that formats `self` as a short, single-line
    /// description, such as `1.01x paws from pawsh:kitten`.
    ///
    /// `notation` controls how [`Paws`] amounts are formatted.
    pub fn display(&self, notation: Notation) -> Display<'_> {
        Display { effect: self, notation }
    }
}

/// See [`Effect::display`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Display<'a> {
    effect: &'a Effect,
    notation: Notation,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.effect {
            Effect::Multiply { multiplier, producer } => write!(f, "{multiplier} paws from {producer}"),
        }
    }
}

/// A number that production is multiplied by.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(transparent)]
pub(crate) struct Multiplier(Decimal);

impl Multiplier {
    #[must_use]
    pub fn as_decimal(&self) -> Decimal {
        self.0
    }
}

impl fmt::Display for Multiplier {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x", self.as_decimal().with_notation(decimal::Notation::Grouped))
    }
}
