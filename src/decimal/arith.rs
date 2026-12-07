use super::Decimal;
use std::{ops::{Add, AddAssign, Sub, SubAssign, Mul, MulAssign}, iter::Sum};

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

        let mantissa = bigger.mantissa + rescaled_mantissa(smaller, bigger.exponent);
        let exponent = i128::from(bigger.exponent);
        saturating_normalize(mantissa, exponent)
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

        let mantissa = self.mantissa - rescaled_mantissa(rhs, self.exponent);
        let exponent = i128::from(self.exponent);
        saturating_normalize(mantissa, exponent)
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

        let mantissa = self.mantissa * rhs.mantissa;
        let exponent = i128::from(self.exponent) + i128::from(rhs.exponent);
        saturating_normalize(mantissa, exponent)
    }
}

impl MulAssign for Decimal {
    fn mul_assign(&mut self, rhs: Self) {
        *self = *self * rhs;
    }
}

impl Sum for Decimal {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, Add::add)
    }
}

/// Creates a new [`Decimal`] equal to `mantissa × 10^exponent`.
/// 
/// The result saturates to the range of [`Decimal`].
/// 
/// # Panics
/// 
/// Panics if `mantissa` is non-finite or negative.
#[must_use]
#[track_caller]
fn saturating_normalize(mut mantissa: f64, mut exponent: i128) -> Decimal {
    assert!(mantissa.is_finite(), "expected finite mantissa, found {mantissa}");
    assert!(mantissa >= 0.0, "expected non-negative mantissa, found {mantissa}");

    if mantissa == 0.0 {
        return Decimal::ZERO;
    }

    while mantissa >= 10.0 {
        mantissa /= 10.0;
        exponent += 1;
    }

    while mantissa < 1.0 {
        mantissa *= 10.0;
        exponent -= 1;
    }

    match i64::try_from(exponent) {
        Ok(exponent) => Decimal::new(mantissa, exponent),
        Err(_) if exponent.is_positive() => Decimal::MAX,
        Err(_) => Decimal::ZERO,
    }
}

/// Returns `value`'s mantissa rescaled to `exponent`.
/// 
/// # Panics
/// 
/// Panics if `value`'s exponent is greater than `exponent`.
#[must_use]
#[track_caller]
fn rescaled_mantissa(value: Decimal, exponent: i64) -> f64 {
    assert!(
        value.exponent <= exponent,
        "expected `value.exponent` ({}) to be at most `exponent` ({})",
        value.exponent,
        exponent,
    );

    if value == Decimal::ZERO {
        return 0.0;
    }

    // `10^i32::MAX` is already `inf`, so clamping can't change the result.
    let gap = i32::try_from(exponent.abs_diff(value.exponent)).unwrap_or(i32::MAX);
    value.mantissa / 10f64.powi(gap)
}
