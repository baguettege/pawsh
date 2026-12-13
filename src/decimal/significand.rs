use std::fmt::{self, Formatter, Display};

/// Either `0.0` or in `1.0..10.0`.
#[derive(Debug, Clone, Copy)]
pub(super) struct Significand(f64);

impl Significand {
    /// Creates a new [`Significand`] wrapping `value`.
    /// 
    /// `-0.0` is normalized to `0.0`.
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

        Self(value + 0.0) // Normalize `-0.0` to `0.0`.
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

    /// Returns an adapter that formats `self` with the decimal point moved
    /// `places` to the right, truncating to at most 3 decimal places.
    #[must_use]
    pub fn shifted(&self, places: usize) -> Shifted {
        Shifted { significand: *self, places }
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
        if self.significand.as_f64() == 0.0 {
            return f.write_str("0");
        }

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

/// See [`Significand::shifted`].
#[derive(Debug, Clone, Copy)]
pub(super) struct Shifted {
    significand: Significand,
    places: usize,
}

impl Display for Shifted {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.significand.as_f64() == 0.0 {
            return f.write_str("0");
        }

        let s = self.significand.as_f64().to_string();
        let (integer, fraction) = s.split_once('.').unwrap_or((s.as_str(), ""));

        let fraction = format!("{fraction:0<width$}", width = self.places);
        let (moved, rest) = fraction.split_at(self.places);

        write!(f, "{integer}{moved}")?;

        if !rest.is_empty() {
            write!(f, ".{rest}")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Significand;

    #[test]
    #[should_panic = "expected significand of `0.0` or in `1.0..10.0`"]
    fn rejects_ten() {
        let _ = Significand::new(10.0);
    }

    #[test]
    #[should_panic = "expected significand of `0.0` or in `1.0..10.0`"]
    fn rejects_between_zero_and_one() {
        let _ = Significand::new(0.5);
    }

    #[test]
    fn normalizes_negative_zero() {
        assert_eq!(Significand::new(-0.0).as_f64(), 0.0);
    }

    #[test]
    fn truncates_instead_of_rounding() {
        let significand = Significand::new(9.9999);
        assert_eq!(significand.truncated().to_string(), "9.999");
    }
}
