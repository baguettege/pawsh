use super::Decimal;
use std::{str::FromStr, num::IntErrorKind};
use thiserror::Error;
use miette::Diagnostic;

impl FromStr for Decimal {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (significand, exponent) = s
            .split_once('e')
            .ok_or(ParseError::MissingE)?;

        let significand = parse_significand(significand)?;
        let exponent = parse_exponent(exponent)?;

        Ok(Self::new(significand, exponent))
    }
}

fn parse_significand(s: &str) -> Result<f64, ParseError> {
    let mut seen_point = false;
    let mut has_digit = false;

    for c in s.chars() {
        match c {
            _ if c.is_ascii_digit() => has_digit = true,
            '.' if !seen_point => seen_point = true,
            '.' => return Err(SignificandError::MultiplePoints.into()),
            _ => return Err(ParseError::InvalidChar(c)),
        }
    }

    if !has_digit {
        return Err(SignificandError::NoDigits.into());
    }

    let significand = s
        .parse::<f64>()
        .expect("significand should be ASCII digits with at most one point and at least one digit");

    if significand.is_infinite() {
        return Err(SignificandError::TooLarge.into());
    }

    Ok(significand)
}

fn parse_exponent(s: &str) -> Result<i64, ParseError> {
    let digits = s.strip_prefix('-').unwrap_or(s);

    if digits.is_empty() {
        return Err(ExponentError::NoDigits.into());
    }

    if let Some(c) = digits.chars().find(|&c| !c.is_ascii_digit()) {
        return Err(ParseError::InvalidChar(c));
    }

    let error = match s.parse::<i64>() {
        Ok(exp) => return Ok(exp),
        Err(e) => *e.kind(),
    };

    match error {
        IntErrorKind::NegOverflow => Err(ExponentError::TooSmall.into()),
        IntErrorKind::PosOverflow => Err(ExponentError::TooLarge.into()),
        _ => unreachable!("exponent should be ASCII digits with an optional '-' and at least one digit"),
    }
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("expected {{significand}}e{{exponent}}")]
    #[diagnostic(
        code(decimal::missing_e),
        help("separate the significand and exponent with 'e', e.g. `1.25e5`"),
    )]
    MissingE,

    #[error("character {0:?} is not allowed")]
    #[diagnostic(
        code(decimal::invalid_char),
        help("numbers look like `1.25e-3`"),
    )]
    InvalidChar(char),

    #[error(transparent)]
    #[diagnostic(transparent)]
    Significand(#[from] SignificandError),

    #[error(transparent)]
    #[diagnostic(transparent)]
    Exponent(#[from] ExponentError),
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum SignificandError {
    #[error("significand has more than one decimal point")]
    #[diagnostic(code(decimal::significand::multiple_points))]
    MultiplePoints,

    #[error("expected at least one digit in the significand")]
    #[diagnostic(code(decimal::significand::no_digits))]
    NoDigits,

    #[error("significand is too large to parse")]
    #[diagnostic(
        code(decimal::significand::too_large),
        help("use a smaller significand and larger exponent"),
    )]
    TooLarge,
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ExponentError {
    #[error("expected at least one digit in the exponent")]
    #[diagnostic(code(decimal::exponent::no_digits))]
    NoDigits,

    #[error("exponent is too large to parse")]
    #[diagnostic(
        code(decimal::exponent::too_large),
        help("the maximum exponent is 9223372036854775807"),
    )]
    TooLarge,

    #[error("exponent is too small to parse")]
    #[diagnostic(
        code(decimal::exponent::too_small),
        help("the minimum exponent is -9223372036854775808"),
    )]
    TooSmall,
}

#[cfg(test)]
mod tests {
    use super::{Decimal, ParseError, SignificandError, ExponentError};

    #[test]
    fn rejects_missing_e() {
        assert_eq!("1.0".parse::<Decimal>(), Err(ParseError::MissingE));
    }

    #[test]
    fn rejects_uppercase_e() {
        assert_eq!("1.0E0".parse::<Decimal>(), Err(ParseError::MissingE));
    }

    #[test]
    fn rejects_negative() {
        assert_eq!("-1e0".parse::<Decimal>(), Err(ParseError::InvalidChar('-')));
    }

    #[test]
    fn rejects_plus_sign() {
        assert_eq!("+1e0".parse::<Decimal>(), Err(ParseError::InvalidChar('+')));
        assert_eq!("1e+6".parse::<Decimal>(), Err(ParseError::InvalidChar('+')));
    }

    #[test]
    fn rejects_no_digits() {
        assert_eq!("e0".parse::<Decimal>(), Err(SignificandError::NoDigits.into()));
        assert_eq!("0e".parse::<Decimal>(), Err(ExponentError::NoDigits.into()));
    }

    #[test]
    fn rejects_non_finite() {
        assert_eq!("nane0".parse::<Decimal>(), Err(ParseError::InvalidChar('n')));
        assert_eq!("infe0".parse::<Decimal>(), Err(ParseError::InvalidChar('i')));
        assert_eq!("-infe0".parse::<Decimal>(), Err(ParseError::InvalidChar('-')));
    }
}
