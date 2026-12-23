use super::Significand;
use std::fmt::{self, Formatter, Display, Write as _};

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
    pub fn shifted(self, places: i8) -> Shifted {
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
    places: i8,
}

impl Display for Shifted {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let significand = self.significand.as_f64();

        if significand == 0.0 {
            return f.write_char('0');
        }

        let digits = significand.to_string().replace('.', "");
        let integer_len = usize::from(self.places.max(0).unsigned_abs()) + 1;

        let digits = if self.places.is_negative() {
            let leading_zeros = usize::from(self.places.min(0).unsigned_abs());
            // Shifting left: zeros go after the point, before the digits.
            //     0.{}12345
            format!("{}{digits}", "0".repeat(leading_zeros))
        } else {
            // Shifting right: zeros go after the last digit, which puts them
            // before the point, in the integer part.
            //     12345{}
            format!("{digits:0<integer_len$}")
        };

        let (integer, fraction) = digits.split_at(integer_len);
        let decimal_places = usize::from((3 - self.places).clamp(0, 3).unsigned_abs());
        let fraction = fraction[..fraction.len().min(decimal_places)].trim_end_matches('0');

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
    #[should_panic = "expected `places` in `-3..3`"]
    fn rejects_three_places() {
        let _ = Significand::new(1.5).shifted(3);
    }

    #[test]
    #[should_panic = "expected `places` in `-3..3`"]
    fn rejects_negative_four_places() {
        let _ = Significand::new(1.5).shifted(-4);
    }

    // This already tests that it truncates over rounding.
    #[test]
    fn outputs_at_most_four_digits() {
        let significand = Significand::new(9.999999);

        for (places, expected) in [
            (-3, "0.009"),
            (-2, "0.099"),
            (-1, "0.999"),
            (0,  "9.999"),
            (1,  "99.99"),
            (2,  "999.9"),
        ] {
            assert_eq!(significand.shifted(places).to_string(), expected);
        }
    }

    #[test]
    fn trailing_zeros_are_removed() {
        assert_eq!(Significand::new(1.2).shifted(1).to_string(), "12");
        assert_eq!(Significand::new(1.23).shifted(1).to_string(), "12.3");
    }
}
