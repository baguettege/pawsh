use std::fmt::{self, Formatter, Display};

/// Either `0.0` or in `1.0..10.0`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Significand(f64);

impl Significand {
    /// Creates a new [`Significand`] wrapping `value`.
    /// 
    /// # Panics
    /// 
    /// Panics if `value` is:
    /// - non finite
    /// - negative
    /// - not `0.0` and not in `1.0..10.0`
    #[must_use]
    #[track_caller]
    pub const fn new(value: f64) -> Self {
        assert!(value.is_finite(), "expected finite significand");
        assert!(value >= 0.0, "expected non-negative significand");

        assert!(
            value == 0.0 || (value >= 1.0 && value < 10.0),
            "expected significand of `0.0` or in `1.0..10.0`",
        );

        Self(value)
    }

    #[must_use]
    pub fn as_f64(self) -> f64 {
        self.0
    }

    /// Returns an adapter that formats `self` using at most 3 decimal places,
    /// truncating rather than rounding.
    #[must_use]
    pub fn truncated(&self) -> Truncated {
        Truncated { significand: *self }
    }
}

impl Display for Significand {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_f64()) // Ignore formatter flags.
    }
}

/// See [`Significand::truncated`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Truncated {
    significand: Significand,
}

impl Display for Truncated {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let s = self.significand.as_f64().to_string();

        let Some((integer, fraction)) = s.split_once('.') else {
            return f.write_str(&s);
        };

        let fraction = fraction[..fraction.len().min(3)].trim_end_matches('0');

        if fraction.is_empty() {
            f.write_str(integer)
        } else {
            write!(f, "{integer}.{fraction}")
        }
    }
}
