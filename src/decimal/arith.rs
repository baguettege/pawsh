use super::{Decimal, NormalizeError};
use std::ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign};

impl Decimal {
    #[must_use]
    pub fn powu(self, exponent: u32) -> Self {
        pow(self, u64::from(exponent), Self::from_f64(1.0))
    }
}

impl Add for Decimal {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        if self == Self::ZERO {
            return rhs;
        } else if rhs == Self::ZERO {
            return self;
        }

        let (bigger, smaller) = if self.exponent >= rhs.exponent {
            (self, rhs)
        } else {
            (rhs, self)
        };

        let gap = bigger.exponent.abs_diff(smaller.exponent);
        let smaller_scaled = smaller.significand.as_f64() / pow10(gap);
        let significand = bigger.significand.as_f64() + smaller_scaled;

        saturating_normalize(significand, bigger.exponent)
    }
}

impl AddAssign for Decimal {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Decimal {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        if self <= rhs {
            return Self::ZERO;
        }

        if rhs == Self::ZERO {
            return self;
        }

        let gap = self.exponent.abs_diff(rhs.exponent);
        let rhs_scaled = rhs.significand.as_f64() / pow10(gap);
        let significand = self.significand.as_f64() - rhs_scaled;

        saturating_normalize(significand, self.exponent)
    }
}

impl SubAssign for Decimal {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl Mul for Decimal {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        if self == Self::ZERO || rhs == Self::ZERO {
            return Self::ZERO;
        }

        let significand = self.significand.as_f64() * rhs.significand.as_f64();
        let exponent = i128::from(self.exponent) + i128::from(rhs.exponent);

        match i64::try_from(exponent) {
            Ok(exponent) => saturating_normalize(significand, exponent),
            Err(_) if exponent.is_positive() => Decimal::MAX,
            Err(_) => Decimal::ZERO,
        }
    }
}

impl MulAssign for Decimal {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

/// Like [`Decimal::normalize`], but returns [`Decimal::MAX`] on overflow and
/// [`Decimal::ZERO`] on underflow, instead of returning [`Err`].
#[track_caller]
fn saturating_normalize(significand: f64, exponent: i64) -> Decimal {
    match Decimal::normalize(significand, exponent) {
        Ok(value) => value,
        Err(NormalizeError::Overflow) => Decimal::MAX,
        Err(NormalizeError::Underflow) => Decimal::ZERO,
    }
}

/// Computes `10^n` as an [`f64`], returning [`f64::INFINITY`] once the result
/// exceeds [`f64::MAX`].
fn pow10(n: u64) -> f64 {
    pow(10.0, n, 1.0)
}

/// Computes `base^exponent` using repeated squaring.
fn pow<T>(mut base: T, mut exponent: u64, one: T) -> T
where
    T: Copy + Mul<Output = T>,
{
    let mut result = one;

    while exponent > 0 {
        if exponent & 1 == 1 {
            result = result * base;
        }

        base = base * base;
        exponent >>= 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::Decimal;

    #[test]
    fn powu_by_zero_returns_one() {
        assert_eq!(Decimal::from_f64(15.0).powu(0), Decimal::from_f64(1.0))
    }

    #[test]
    fn powu_saturates_to_max() {
        assert_eq!(Decimal::MAX.powu(2), Decimal::MAX);
    }

    #[test]
    fn add_saturates_to_max() {
        assert_eq!(Decimal::MAX + Decimal::MAX, Decimal::MAX);
    }

    #[test]
    fn sub_saturates_to_zero() {
        assert_eq!(Decimal::from_f64(1.0) - Decimal::from_f64(2.0), Decimal::ZERO);
    }

    #[test]
    fn mul_saturates_to_zero() {
        assert_eq!(Decimal::pow10(i64::MIN) * Decimal::from_f64(0.1), Decimal::ZERO);
    }

    #[test]
    fn mul_saturates_to_max() {
        assert_eq!(Decimal::MAX * Decimal::from_f64(2.0), Decimal::MAX);
    }
}
