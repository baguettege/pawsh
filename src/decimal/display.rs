use super::Decimal;
use std::fmt::{self, Formatter, Display};

impl Display for Decimal {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}e{}", self.significand, self.exponent)
    }
}
