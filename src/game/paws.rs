mod arith;
mod display;

pub(crate) use self::display::Notation;

use crate::decimal::Decimal;
use serde::{Serialize, Deserialize};

/// A quantity of pawsh's currency: kitten paws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Paws {
    amount: Decimal,
}

impl Paws {
    pub const ZERO: Self = Self { amount: Decimal::ZERO };
}
