use super::Decimal;
use std::cmp::Ordering;

impl Ord for Decimal {
    fn cmp(&self, other: &Self) -> Ordering {
        let self_significand = self.significand.as_f64();
        let other_significand = other.significand.as_f64();

        match (self_significand == 0.0, other_significand == 0.0) {
            (true, true) => Ordering::Equal,
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self
                .exponent
                .cmp(&other.exponent)
                .then_with(|| self_significand.total_cmp(&other_significand))
        }
    }
}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Eq for Decimal {}

impl PartialEq for Decimal {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;
    use std::cmp::Ordering;

    fn assert_ordered(smaller: Decimal, bigger: Decimal) {
        assert_eq!(smaller.cmp(&bigger), Ordering::Less);
        assert_eq!(bigger.cmp(&smaller), Ordering::Greater);
    }

    #[test]
    fn zero_is_smallest() {
        let zero = Decimal::ZERO;
        let tiny = Decimal::new(1.0, -1000);
        assert_ordered(zero, tiny);
    }

    #[test]
    fn exponent_decides_before_significand() {
        let smaller = Decimal::new(9.0, 1);
        let bigger = Decimal::new(1.0, 5);
        assert_ordered(smaller, bigger);
    }

    #[test]
    fn significand_decides_when_exponents_match() {
        let smaller = Decimal::new(2.0, 3);
        let bigger = Decimal::new(5.0, 3);
        assert_ordered(smaller, bigger);
    }
}
