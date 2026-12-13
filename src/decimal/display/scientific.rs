use super::super::Decimal;
use std::fmt::{self, Formatter};

pub(super) fn format(value: Decimal, f: &mut Formatter<'_>) -> fmt::Result {
    write!(f, "{}e{}", value.significand.truncated(), value.exponent)
}
