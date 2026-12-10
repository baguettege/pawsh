use super::Paws;
use crate::decimal::Decimal;
use std::ops::{Add, AddAssign, Mul, MulAssign};

impl Paws {
    /// Performs the operation `self - rhs`, returning [`None`] if `rhs > self`.
    #[must_use]
    pub fn checked_sub(self, rhs: Self) -> Option<Self> {
        (self >= rhs).then(|| Self::new(self.as_decimal() - rhs.as_decimal()))
    }
}

impl Add for Paws {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.as_decimal() + rhs.as_decimal())
    }
}

impl AddAssign for Paws {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Mul<Decimal> for Paws {
    type Output = Self;

    fn mul(self, rhs: Decimal) -> Self::Output {
        Self::new(self.as_decimal() * rhs)
    }
}

impl MulAssign<Decimal> for Paws {
    fn mul_assign(&mut self, rhs: Decimal) {
        *self = *self * rhs;
    }
}
