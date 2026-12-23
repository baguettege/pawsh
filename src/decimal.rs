mod significand;
mod cmp;
mod arith;
mod from_str;
mod fmt;
mod serde;

pub(crate) use self::fmt::Notation;

use self::significand::Significand;
use thiserror::Error;

/// An unsigned floating-point number with a huge exponent range.
/// 
/// Arithmetic saturates at [`ZERO`](Self::ZERO) and [`MAX`](Self::MAX)
/// instead of overflowing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Decimal {
    significand: Significand,
    exponent: i64,
}

impl Decimal {
    pub const ZERO: Self = Self {
        significand: Significand::new(0.0),
        exponent: 0,
    };

    pub const MAX: Self = Self {
        significand: Significand::new(10f64.next_down()),
        exponent: i64::MAX,
    };

    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is:
    /// - not finite
    /// - zero and `exponent` is not zero
    /// - nonzero and is not in `1.0..10.0`
    #[must_use]
    #[track_caller]
    pub const fn new(significand: f64, exponent: i64) -> Self {
        if significand == 0.0 {
            assert!(exponent == 0, "expected zero exponent with zero significand");
            return Self::ZERO;
        }

        Self { significand: Significand::new(significand), exponent }
    }

    /// Creates a value equal to `significand × 10^exponent`, normalizing it
    /// so that `1.0 <= significand < 10.0`.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if the normalized exponent does not fit in an [`i64`].
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is not finite or negative.
    #[track_caller]
    pub fn normalize(mut significand: f64, mut exponent: i64) -> Result<Self, NormalizeError> {
        assert!(significand.is_finite(), "expected finite significand, found {significand}");
        assert!(significand >= 0.0, "expected nonnegative significand, found {significand}");

        if significand == 0.0 {
            return Ok(Self::ZERO);
        }

        while significand >= 10.0 {
            significand /= 10.0;
            exponent = exponent
                .checked_add(1)
                .ok_or(NormalizeError::Overflow)?;
        }

        while significand < 1.0 {
            significand *= 10.0;
            exponent = exponent
                .checked_sub(1)
                .ok_or(NormalizeError::Underflow)?;
        }
        
        Ok(Self::new(significand, exponent))
    }

    /// # Panics
    /// 
    /// Panics if `value` is not finite.
    #[must_use]
    #[track_caller]
    pub fn from_f64(value: f64) -> Self {
        Self::normalize(value, 0).expect("`f64` base 10 exponent should never overflow `i64`")
    }

    /// Creates a value equal to `10^exponent`.
    #[must_use]
    pub fn pow10(exponent: i64) -> Self {
        Self::new(1.0, exponent)
    }
}

/// See [`Decimal::normalize`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub(crate) enum NormalizeError {
    #[error("number is too large")]
    Overflow,

    #[error("number is too small")]
    Underflow,   
}

#[cfg(test)]
mod tests {
    use super::{Decimal, NormalizeError};

    #[test]
    fn zero_is_canonical() {
        for zero in [
            Decimal::new(0.0, 0),
            Decimal::new(-0.0, 0),
            Decimal::normalize(0.0, 100).unwrap(),
        ] {
            assert_eq!(zero, Decimal::ZERO);
        }
    }

    #[test]
    #[should_panic = "expected zero exponent with zero significand"]
    fn new_rejects_zero_significand_and_nonzero_exponent() {
        let _ = Decimal::new(0.0, 1);
    }

    #[test]
    fn normalize_moves_significand_into_range() {
        assert_eq!(Decimal::normalize(10.0, 0), Ok(Decimal::new(1.0, 1)));
        assert_eq!(Decimal::normalize(0.1, 0), Ok(Decimal::new(1.0, -1)));
    }

    #[test]
    fn normalize_overflows_at_i64_max() {
        assert_eq!(Decimal::normalize(10.0, i64::MAX), Err(NormalizeError::Overflow));
    }

    #[test]
    fn normalize_underflows_at_i64_min() {
        assert_eq!(Decimal::normalize(0.1, i64::MIN), Err(NormalizeError::Underflow));
    }
}
