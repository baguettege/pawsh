mod scientific;
mod grouped;
mod named;

use super::Decimal;
use std::fmt::{self, Formatter};
use serde::{Serialize, Deserialize};

impl Decimal {
    /// Returns an adapter that formats `self` using the specified notation.
    #[must_use]
    pub fn display(&self, notation: Notation) -> Display {
        Display { value: *self, notation }
    }
}

/// See [`Decimal::display`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Display {
    value: Decimal,
    notation: Notation,
}

impl fmt::Display for Display {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.notation {
            Notation::Scientific => scientific::format(self.value, f),
            Notation::Grouped => grouped::format(self.value, f),
            Notation::Named => named::format(self.value, f),
        }
    }
}

/// How a [`Decimal`] is formatted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Notation {
    /// A significand and a power of ten, e.g. `1.23e456`.
    Scientific,

    /// Digits grouped by commas, e.g. `1,234,567`.
    /// 
    /// Values less than `1,000` display decimal places, e.g. `12.34`.
    Grouped,

    /// A significand and a scale name, e.g. `1.23 sextillion`.
    Named,
}
