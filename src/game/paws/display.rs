use super::Paws;
use crate::decimal::{self, Decimal};
use std::fmt::{self, Formatter};
use serde::{Serialize, Deserialize};

impl Paws {
    /// Returns an adapter that formats `self` using the specified notation.
    #[must_use]
    pub fn display(&self, notation: Notation) -> Display {
        Display { paws: *self, notation }
    }
}

/// See [`Paws::display`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Display {
    paws: Paws,
    notation: Notation,
}

impl fmt::Display for Display {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let amount = self.paws.amount;

        let notation = match self.notation {
            Notation::Auto => match amount.exponent() {
                ..6 => decimal::Notation::Grouped,
                6..3003 => decimal::Notation::Named,
                3003.. => decimal::Notation::Scientific,
            }
            Notation::Manual(notation) => notation,
        };

        let unit = if amount == Decimal::from_f64(1.0) {
            "paw"
        } else {
            "paws"
        };

        write!(f, "{} {unit}", amount.with_notation(notation))
    }
}

/// How a [`Paws`] is formatted with [`Paws::display`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Notation {
    /// Formats the value using a notation chosen automatically from its magnitude.
    /// 
    /// The notation is chosen based on the exponent of the value:
    /// - `..6`: [`Grouped`](decimal::Notation::Grouped)
    /// - `6..3003`: [`Named`](decimal::Notation::Named)
    /// - `3003..`: [`Scientific`](decimal::Notation::Scientific)
    #[default]
    Auto,

    /// Always uses the given notation, regardless of the value's magnitude.
    /// 
    /// [`decimal::Notation`]'s own fallbacks still apply.
    Manual(decimal::Notation),
}
