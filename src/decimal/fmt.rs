mod scientific;
mod grouped;
mod named;

use super::Decimal;
use std::fmt::{self, Formatter, Display};
use serde::{Serialize, Deserialize};

impl Decimal {
    /// Returns an adapter that formats `self` using the specified notation.
    #[must_use]
    pub fn with_notation(&self, notation: Notation) -> WithNotation {
        WithNotation { value: *self, notation }
    }
}

impl Display for Decimal {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}e{}", self.significand, self.exponent)
    }
}

/// See [`Decimal::with_notation`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct WithNotation {
    value: Decimal,
    notation: Notation,
}

impl Display for WithNotation {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.notation {
            Notation::Scientific => scientific::format(self.value, f),
            Notation::Grouped => grouped::format(self.value, f),
            Notation::Named => named::format(self.value, f),
        }
    }
}

/// How a [`Decimal`] is formatted with [`Decimal::with_notation`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Notation {
    /// A significand and a power of ten, e.g. `1.23e456`.
    /// 
    /// This formats the significand with at most 4 digits, unlike [`Decimal::fmt`],
    /// which formats it exactly.
    Scientific,

    /// Digits grouped by commas, e.g. `1,234,567`.
    /// 
    /// Values less than `1,000` show decimal places, e.g. `12.34`.
    /// 
    /// Falls back to [`Scientific`](Self::Scientific) if the value is outside `1e-3..1e21`.
    Grouped,

    /// A significand and a scale name, e.g. `1.23 sextillion`.
    /// 
    /// Falls back to [`Grouped`](Self::Grouped) if the value is less than `1e3`, and
    /// to [`Scientific`](Self::Scientific) if it is `1e3003` or above.
    Named,
}
