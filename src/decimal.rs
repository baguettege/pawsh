mod cmp;

/// A non-negative, finite number stored as `mantissa × 10^exponent`.
/// 
/// The value is either zero (both mantissa and exponent are zero), or
/// `mantissa` is in `1.0..10.0`. Precision is that of an [`f64`] mantissa.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Decimal {
    mantissa: f64,
    exponent: i64,
}

impl Decimal {
    /// The smallest value that can be represented.
    pub const ZERO: Self = Self::new(0.0, 0);

    /// The largest value that can be represented.
    pub const MAX: Self = Self::new(10f64.next_down(), i64::MAX);

    /// Creates a value equal to `mantissa × 10^exponent`.
    /// 
    /// # Panics
    /// 
    /// Panics if `mantissa` is:
    /// - not finite or is negative
    /// - nonzero and outside `1.0..10.0`
    /// - zero and `exponent` is not zero
    #[must_use]
    #[track_caller]
    pub const fn new(mantissa: f64, exponent: i64) -> Self {
        assert!(mantissa.is_finite(), "expected finite mantissa");
        assert!(mantissa >= 0.0, "expected non-negative mantissa");

        if mantissa == 0.0 {
            assert!(exponent == 0, "zero mantissa requires zero exponent");
            return Self { mantissa: 0.0, exponent: 0 };
        }

        assert!(
            mantissa >= 1.0 && mantissa < 10.0,
            "expected mantissa in range `1.0..10.0`",
        );

        Self { mantissa, exponent }
    }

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
    #[should_panic = "zero mantissa requires zero exponent"]
    fn rejects_zero_with_nonzero_exponent() {
        let _ = Decimal::new(0.0, 1);
    }

    #[test]
    #[should_panic = "expected mantissa in range `1.0..10.0`"]
    fn rejects_below_one() {
        let _ = Decimal::new(0.5, 1);
    }

    #[test]
    #[should_panic = "expected mantissa in range `1.0..10.0`"]
    fn rejects_ten() {
        let _ = Decimal::new(10.0, 1);
    }

    #[test]
    #[should_panic = "expected mantissa in range `1.0..10.0`"]
    fn rejects_above_ten() {
        let _ = Decimal::new(15.0, 1);
    }
}
