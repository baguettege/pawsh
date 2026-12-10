mod cmp;
mod arith;
mod from_str;
mod display;

use serde_with::{SerializeDisplay, DeserializeFromStr};

/// A non-negative, finite number stored as `mantissa × 10^exponent`.
/// 
/// The value is either zero (both mantissa and exponent are zero), or
/// `mantissa` is in `1.0..10.0`. Precision is that of an [`f64`] mantissa.
/// 
/// All arithmetic saturates to the range [`ZERO`](Self::ZERO)..=[`MAX`](Self::MAX)
/// instead of overflowing.
#[derive(Debug, Clone, Copy, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct Decimal {
    mantissa: f64,
    exponent: i64,
}

impl Decimal {
    /// The smallest value that can be represented.
    pub const ZERO: Self = Self {
        mantissa: 0.0,
        exponent: 0,
    };

    /// The largest value that can be represented.
    pub const MAX: Self = Self {
        mantissa: 10f64.next_down(),
        exponent: i64::MAX,
    };

    /// Creates a value equal to `mantissa × 10^exponent`.
    /// 
    /// The result is normalized so that its stored mantissa is in `1.0..10.0`
    /// (or 0.0 if the value is zero).
    /// 
    /// If the value is too large or too small to represent, it saturates to
    /// [`MAX`](Self::MAX) or [`ZERO`](Self::ZERO) respectively.
    /// 
    /// # Panics
    /// 
    /// Panics if `mantissa` is not finite or is negative.
    #[must_use]
    #[track_caller]
    pub const fn new(mut mantissa: f64, mut exponent: i64) -> Self {
        assert!(mantissa.is_finite(), "expected finite mantissa");
        assert!(mantissa >= 0.0, "expected non-negative mantissa");

        if mantissa == 0.0 {
            return Self { mantissa: 0.0, exponent: 0 };
        }

        while mantissa >= 10.0 {
            mantissa /= 10.0;
            
            match exponent.checked_add(1) {
                None => return Self::MAX,
                Some(exp) => exponent = exp,
            }
        }

        while mantissa < 1.0 {
            mantissa *= 10.0;
            
            match exponent.checked_sub(1) {
                None => return Self::ZERO,
                Some(exp) => exponent = exp,
            }
        }

        Self { mantissa, exponent }
    }

    /// Returns the mantissa, which is in `1.0..10.0`, or `0.0` if the value is zero.
    #[must_use]
    pub fn mantissa(&self) -> f64 {
        self.mantissa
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
    #[should_panic = "expected finite mantissa"]
    fn rejects_nan() {
        let _ = Decimal::new(f64::NAN, 1);
    }

    #[test]
    #[should_panic = "expected finite mantissa"]
    fn rejects_infinity() {
        let _ = Decimal::new(f64::INFINITY, 1);
    }

    #[test]
    #[should_panic = "expected finite mantissa"]
    fn rejects_negative_infinity() {
        let _ = Decimal::new(f64::NEG_INFINITY, 1);
    }

    #[test]
    #[should_panic = "expected non-negative mantissa"]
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
        assert_eq!(decimal.mantissa, 1.15);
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
