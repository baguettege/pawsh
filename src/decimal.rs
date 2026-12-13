mod cmp;
mod arith;
mod from_str;
mod display;
mod serde;

pub(crate) use self::display::Notation;

/// A non-negative, finite number stored as `significand × 10^exponent`.
/// 
/// The value is either zero (both significand and exponent are zero), or
/// `significand` is in `1.0..10.0`. Precision is that of an [`f64`] significand.
/// 
/// All arithmetic saturates to the range [`ZERO`](Self::ZERO)..=[`MAX`](Self::MAX)
/// instead of overflowing.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Decimal {
    significand: f64,
    exponent: i64,
}

impl Decimal {
    /// The smallest value that can be represented, `0e0`.
    pub const ZERO: Self = Self {
        significand: 0.0,
        exponent: 0,
    };

    /// The largest value that can be represented,`9.999999999999998e9223372036854775807`.
    pub const MAX: Self = Self {
        significand: 10f64.next_down(),
        exponent: i64::MAX,
    };

    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// See [`try_new`](Self::try_new), the non-panicking version, for more details.
    /// 
    /// # Panics
    /// 
    /// Panics if [`try_new`](Self::try_new) returns [`Err`].
    #[must_use]
    #[track_caller]
    pub const fn new(significand: f64, exponent: i64) -> Self {
        match Self::try_new(significand, exponent) {
            Ok(value) => value,
            Err(SignificandError::NonFinite) => panic!("{}", SignificandError::NON_FINITE),
            Err(SignificandError::Negative) => panic!("{}", SignificandError::NEGATIVE),
        }
    }

    /// Creates a value equal to `significand × 10^exponent`.
    /// 
    /// The result is normalized so that its stored significand is in `1.0..10.0`
    /// (or 0.0 if the value is zero), with the exponent adjusted accordingly.
    /// 
    /// If the value is too large or too small to represent, it saturates to
    /// [`MAX`](Self::MAX) or [`ZERO`](Self::ZERO) respectively.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if `significand` is non-finite or negative.
    pub const fn try_new(
        mut significand: f64,
        mut exponent: i64,
    ) -> Result<Self, SignificandError> {
        if !significand.is_finite() {
            return Err(SignificandError::NonFinite);
        }

        if significand < 0.0 {
            return Err(SignificandError::Negative);
        }

        if significand == 0.0 {
            return Ok(Self::ZERO);
        }

        while significand >= 10.0 {
            significand /= 10.0;
            
            match exponent.checked_add(1) {
                None => return Ok(Self::MAX),
                Some(exp) => exponent = exp,
            }
        }

        while significand < 1.0 {
            significand *= 10.0;
            
            match exponent.checked_sub(1) {
                None => return Ok(Self::ZERO),
                Some(exp) => exponent = exp,
            }
        }

        Ok(Self { significand: significand, exponent })
    }

    /// Returns the significand, which is in `1.0..10.0`, or `0.0` if the value is zero.
    #[must_use]
    pub fn significand(&self) -> f64 {
        self.significand
    }

    #[must_use]
    pub fn exponent(&self) -> i64 {
        self.exponent
    }
}

/// See [`Decimal::try_new`].
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SignificandError {
    #[error("{}", Self::NON_FINITE)]
    NonFinite,

    #[error("{}", Self::NEGATIVE)]
    Negative,
}

impl SignificandError {
    const NON_FINITE: &str = "expected a finite significand";
    const NEGATIVE: &str = "expected a non-negative significand";
}

#[cfg(test)]
mod tests {
    use super::{Decimal, SignificandError};

    #[test]
    fn rejects_non_finite() {
        assert_eq!(Decimal::try_new(f64::NAN, 1), Err(SignificandError::NonFinite));
        assert_eq!(Decimal::try_new(f64::INFINITY, 1), Err(SignificandError::NonFinite));
        assert_eq!(Decimal::try_new(f64::NEG_INFINITY, 1), Err(SignificandError::NonFinite));
    }

    #[test]
    fn rejects_negative() {
        assert_eq!(Decimal::try_new(-1.0, 1), Err(SignificandError::Negative));
    }

    #[test]
    fn saturates() {
        assert_eq!(Decimal::new(10.0, i64::MAX), Decimal::MAX);
        assert_eq!(Decimal::new(0.1, i64::MIN), Decimal::ZERO);
    }

    #[test]
    fn normalizes() {
        let decimal = Decimal::new(115.0, -2);
        assert_eq!(decimal.significand, 1.15);
        assert_eq!(decimal.exponent, 0);
    }
}
