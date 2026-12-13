use super::Significand;
use std::fmt::{self, Formatter, Display};

impl Significand {
    /// Returns an adapter that formats `self` using at most 3 decimal places,
    /// truncating rather than rounding.
    #[must_use]
    pub fn truncated(&self) -> Truncated {
        Truncated { significand: *self }
    }

    /// Returns an adapter that formats `self` with the decimal point moved
    /// `places` to the right, truncated to 4 significant digits.
    /// 
    /// # Panics
    /// 
    /// Panics if `places` is not in `0..3`.
    #[must_use]
    #[track_caller]
    pub fn shifted(&self, places: usize) -> Shifted {
        assert!(places < 3, "expected places in `0..3`, found {places}");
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
pub(in super::super) struct Truncated {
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
pub(in super::super) struct Shifted {
    significand: Significand,

    /// Always in `0..3`.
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

        let decimals = 3usize.strict_sub(self.places); // `places` is always in `0..3`.
        let rest = rest[..rest.len().min(decimals)].trim_end_matches('0');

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
    fn truncated_truncates_instead_of_rounding() {
        assert_eq!(Significand::new(9.9999).truncated().to_string(), "9.999");
    }

    #[test]
    fn shifted_truncates_to_four_significant_digits() {
        let significand = Significand::new(9.999999);

        assert_eq!(significand.shifted(0).to_string(), "9.999");
        assert_eq!(significand.shifted(1).to_string(), "99.99");
        assert_eq!(significand.shifted(2).to_string(), "999.9");
    }

    #[test]
    fn shifted_pads_with_zeros() {
        assert_eq!(Significand::new(1.5).shifted(2).to_string(), "150");
    }

    #[test]
    fn shifted_zero_is_a_single_digit() {
        assert_eq!(Significand::new(0.0).shifted(2).to_string(), "0");
    }

    #[test]
    #[should_panic = "expected places in `0..3`"]
    fn shifted_rejects_three_places() {
        let _ = Significand::new(1.5).shifted(3);
    }
}
