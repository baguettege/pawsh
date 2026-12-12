mod cmp;
mod arith;
mod from_str;
mod display;

use serde_with::{SerializeDisplay, DeserializeFromStr};

/// A non-negative, finite number stored as `significand × 10^exponent`.
/// 
/// The value is either zero (both significand and exponent are zero), or
/// `significand` is in `1.0..10.0`. Precision is that of an [`f64`] significand.
/// 
/// All arithmetic saturates to the range [`ZERO`](Self::ZERO)..=[`MAX`](Self::MAX)
/// instead of overflowing.
#[derive(Debug, Clone, Copy, SerializeDisplay, DeserializeFromStr)]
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
    /// The result is normalized so that its stored significand is in `1.0..10.0`
    /// (or 0.0 if the value is zero), with the exponent adjusted accordingly.
    /// 
    /// If the value is too large or too small to represent, it saturates to
    /// [`MAX`](Self::MAX) or [`ZERO`](Self::ZERO) respectively.
    /// 
    /// # Panics
    /// 
    /// Panics if `significand` is not finite or is negative.
    #[must_use]
    #[track_caller]
    pub const fn new(mut significand: f64, mut exponent: i64) -> Self {
        assert!(significand.is_finite(), "expected finite significand");
        assert!(significand >= 0.0, "expected non-negative significand");

        if significand == 0.0 {
            return Self { significand: 0.0, exponent: 0 };
        }

        while significand >= 10.0 {
            significand /= 10.0;
            
            match exponent.checked_add(1) {
                None => return Self::MAX,
                Some(exp) => exponent = exp,
            }
        }

        while significand < 1.0 {
            significand *= 10.0;
            
            match exponent.checked_sub(1) {
                None => return Self::ZERO,
                Some(exp) => exponent = exp,
            }
        }

        Self { significand: significand, exponent }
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

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    #[should_panic = "expected finite significand"]
    fn rejects_nan() {
        let _ = Decimal::new(f64::NAN, 1);
    }

    #[test]
    #[should_panic = "expected finite significand"]
    fn rejects_infinity() {
        let _ = Decimal::new(f64::INFINITY, 1);
    }

    #[test]
    #[should_panic = "expected finite significand"]
    fn rejects_negative_infinity() {
        let _ = Decimal::new(f64::NEG_INFINITY, 1);
    }

    #[test]
    #[should_panic = "expected non-negative significand"]
    fn rejects_negative() {
        let _ = Decimal::new(-1.0, 1);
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

    #[test]
    fn display_from_str_round_trips() {
        for decimal in [
            Decimal::ZERO,
            Decimal::MAX,
            Decimal::new(1.0, 0),
            Decimal::new(1.5, 3),
            Decimal::new(2.5, -7),
        ] {
            assert_eq!(decimal.to_string().parse::<Decimal>().unwrap(), decimal);
        }
    }
}
