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
