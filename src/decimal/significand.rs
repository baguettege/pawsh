mod fmt;

#[derive(Debug, Clone, Copy)]
pub(super) struct Significand(f64);

impl Significand {
    /// Creates a new [`Significand`] wrapping `value`.
    /// 
    /// `-0.0` is normalized to `0.0`.
    /// 
    /// # Panics
    /// 
    /// Panics if `value` is non-finite or is neither `0.0` nor in `1.0..10.0`.
    #[must_use]
    #[track_caller]
    pub const fn new(value: f64) -> Self {
        assert!(value.is_finite(), "expected finite significand");

        assert!(
            value == 0.0 || (value >= 1.0 && value < 10.0),
            "expected significand of `0.0` or in `1.0..10.0`",
        );

        // Normalize `-0.0` to `0.0`.
        Self(value + 0.0)
    }

    #[must_use]
    pub fn as_f64(self) -> f64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::Significand;
    use std::panic;

    #[test]
    fn normalizes_negative_zero() {
        assert_eq!(Significand::new(-0.0).as_f64(), 0.0);
    }

    #[test]
    fn rejects_non_finite() {
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(panic::catch_unwind(|| Significand::new(value)).is_err());
        }
    }

    #[test]
    #[should_panic = "expected significand of `0.0` or in `1.0..10.0`"]
    fn rejects_negative() {
        let _ = Significand::new(-1.0);
    }

    #[test]
    #[should_panic = "expected significand of `0.0` or in `1.0..10.0`"]
    fn rejects_between_zero_and_one() {
        let _ = Significand::new(0.5);
    }

    #[test]
    fn accepts_one() {
        let _ = Significand::new(1.0);
    }

    #[test]
    #[should_panic = "expected significand of `0.0` or in `1.0..10.0`"]
    fn rejects_ten() {
        let _ = Significand::new(10.0);
    }
}
