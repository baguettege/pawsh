use super::Significand;
use std::fmt::{self, Formatter, Display};

impl Significand {
    /// Returns an adapter that formats `self` with the decimal point shifted
    /// `places` to the right if positive, or `-places` to the left if negative.
    /// 
    /// The output has at most 4 digits in total, counting any leading zero before
    /// the decimal point. Trailing zeros after the point are removed.
    /// 
    /// # Panics
    /// 
    /// Panics if `places` is not in `-3..3`.
    #[must_use]
    #[track_caller]
    pub fn shifted(self, places: i64) -> Shifted {
        assert!((-3..3).contains(&places), "expected `places` in `-3..3`, found {places}");
        Shifted { significand: self, places }
    }
}

impl Display for Significand {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // Ignore formatter flags, since this should always print exactly.
        write!(f, "{}", self.as_f64())
    }
}

/// See [`Significand::shifted`].
#[derive(Debug, Clone, Copy)]
pub(in super::super) struct Shifted {
    significand: Significand,
    places: i64,
}

impl Display for Shifted {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.significand.as_f64() == 0.0 {
            return f.write_str("0");
        }

        let digits = self
            .significand
            .as_f64()
            .to_string()
            .replace('.', "");

        // Zeros needed infront for a left shift.
        let zeros = usize::try_from(-self.places).unwrap_or(0);
        // Digits before the point.
        let point = usize::try_from(self.places).unwrap_or(0) + 1;

        // Pad on the left, then on the right up to the point.
        let digits = format!("{}{digits}", "0".repeat(zeros));
        let digits = format!("{digits:0<point$}");
        let (integer, fraction) = digits.split_at(point);

        // 4 significant digits, but never more than 3 decimal places.
        let decimals = usize::try_from(3 - self.places).unwrap_or(0).min(3);
        let fraction = fraction[..fraction.len().min(decimals)].trim_end_matches('0');

        f.write_str(integer)?;

        if !fraction.is_empty() {
            write!(f, ".{fraction}")?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::Significand;

    #[test]
    fn truncates_to_four_significant_digits() {
        let significand = Significand::new(9.999999);

        assert_eq!(significand.shifted(0).to_string(), "9.999");
        assert_eq!(significand.shifted(1).to_string(), "99.99");
        assert_eq!(significand.shifted(2).to_string(), "999.9");
    }

    #[test]
    fn moves_point_left_with_at_most_three_decimal_places() {
        let significand = Significand::new(9.999999);

        assert_eq!(significand.shifted(-1).to_string(), "0.999");
        assert_eq!(significand.shifted(-2).to_string(), "0.099");
        assert_eq!(significand.shifted(-3).to_string(), "0.009");
    }

    #[test]
    fn pads_with_zeros() {
        assert_eq!(Significand::new(1.5).shifted(2).to_string(), "150");
    }

    #[test]
    fn zero_is_a_single_digit() {
        assert_eq!(Significand::new(0.0).shifted(2).to_string(), "0");
    }

    #[test]
    #[should_panic = "expected places in `-3..3`"]
    fn rejects_three_places() {
        let _ = Significand::new(1.5).shifted(3);
    }

    #[test]
    #[should_panic = "expected places in `-3..3`"]
    fn rejects_negative_four_places() {
        let _ = Significand::new(1.5).shifted(-4);
    }
}
