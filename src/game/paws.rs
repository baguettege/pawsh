mod arith;

use crate::decimal::Decimal;

/// A quantity of pawsh's currency: kitten paws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Paws(Decimal);

impl Paws {
    pub const ZERO: Self = Self::new(Decimal::ZERO);

    #[must_use]
    pub const fn new(paws: Decimal) -> Self {
        Self(paws)
    }

    #[must_use]
    pub fn as_decimal(&self) -> Decimal {
        self.0
    }
}
