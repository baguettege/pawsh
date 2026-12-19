use super::super::{id::Id, paws::{Paws, Notation}};
use crate::decimal::{self, Decimal};
use std::fmt::{self, Formatter};
use serde::Deserialize;

/// A change an upgrade makes to the game.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Effect {
    /// Multiplies the paws produced by `production` by `multiplier`.
    Multiply {
        multiplier: Multiplier,
        production: Production,
    },

    /// Adds `amount` to the paws produced by `production`.
    /// 
    /// The amount is per click for [`Clicks`](Production::Clicks), and per
    /// second for [`Helper`](Production::Helper).
    Add {
        amount: Paws,
        production: Production,
    },
}

impl Effect {
    /// Returns an adapter that formats `self` as a short, single-line
    /// description, such as `+5/s per pawsh:kitten`.
    ///
    /// `notation` controls how [`Paws`] amounts are formatted.
    pub(super) fn display(&self, notation: Notation) -> Display<'_> {
        Display { effect: self, notation }
    }
}

/// See [`Effect::display`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Display<'a> {
    effect: &'a Effect,
    notation: Notation,
}

impl fmt::Display for Display<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.effect {
            Effect::Multiply { multiplier, production } => match production {
                Production::Clicks => write!(f, "{multiplier} paws from clicks"),
                Production::Helper(helper) => write!(f, "{multiplier} paws from {helper}"),
            }
            Effect::Add { amount, production } => {
                let amount = amount.display(self.notation);

                match production {
                    Production::Clicks => write!(f, "+{amount} per click"),
                    Production::Helper(helper) => write!(f, "+{amount}/s per {helper}"),
                }
            }
        }
    }
}

/// A source of paws that an [`Effect`] can apply to.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Production {
    Clicks,
    Helper(Id),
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
