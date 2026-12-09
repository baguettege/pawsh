use super::Decimal;
use std::{str::FromStr, num::ParseIntError};
use thiserror::Error;
use miette::Diagnostic;

impl FromStr for Decimal {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (mantissa, exponent) = s.split_once('e').unwrap_or((s, "0"));

        let mantissa = parse_mantissa(mantissa)?;
        let exponent = parse_exponent(exponent)?;

        Ok(Self::new(mantissa, exponent))
    }
}

fn parse_mantissa(s: &str) -> Result<f64, ParseError> {
    let mut seen_point = false;
    let mut has_digit = false;

    for c in s.chars() {
        match c {
            _ if c.is_ascii_digit() => has_digit = true,
            '.' if !seen_point => seen_point = true,
            '.' => return Err(ParseError::MultiplePoints),
            _ => return Err(ParseError::InvalidChar(c)),
        }
    }

    if !has_digit {
        return Err(ParseError::NoDigits);
    }

    let mantissa = s
        .parse::<f64>()
        .expect("mantissa should be ASCII digits with at most one point and at least one digit");

    if mantissa.is_infinite() {
        return Err(ParseError::TooLarge);
    }

    Ok(mantissa)
}

fn parse_exponent(s: &str) -> Result<i64, ParseError> {
    let digits = s.strip_prefix('-').unwrap_or(s);

    if let Some(c) = digits.chars().find(|&c| !c.is_ascii_digit()) {
        return Err(ParseError::InvalidChar(c));
    }

    Ok(s.parse::<i64>()?)
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParseError {
    #[error("character {0:?} is not allowed")]
    #[diagnostic(
        code(decimal::invalid_char),
        help("numbers are non-negative and look like `12.5` or `1.25e-3`"),
    )]
    InvalidChar(char),

    #[error("number has more than one decimal point")]
    #[diagnostic(code(decimal::multiple_points))]
    MultiplePoints,

    #[error("expected at least one digit")]
    #[diagnostic(code(decimal::no_digits))]
    NoDigits,

    #[error("number is too large to parse")]
    #[diagnostic(
        code(decimal::too_large),
        help("use scientific notation instead, e.g. `1e4000`"),
    )]
    TooLarge,

    #[error("invalid exponent")]
    #[diagnostic(code(decimal::invalid_exponent))]
    InvalidExponent(#[from] ParseIntError),
}

#[cfg(test)]
mod tests {
    use super::{Decimal, ParseError};

    #[test]
    fn rejects_negative() {
        assert_eq!("-1".parse::<Decimal>(), Err(ParseError::InvalidChar('-')));
    }

    #[test]
    fn rejects_plus_sign() {
        assert_eq!("+1".parse::<Decimal>(), Err(ParseError::InvalidChar('+')));
        assert_eq!("1e+6".parse::<Decimal>(), Err(ParseError::InvalidChar('+')));
    }

    #[test]
    fn rejects_non_finite() {
        assert_eq!("nan".parse::<Decimal>(), Err(ParseError::InvalidChar('n')));
        assert_eq!("inf".parse::<Decimal>(), Err(ParseError::InvalidChar('i')));
        assert_eq!("-inf".parse::<Decimal>(), Err(ParseError::InvalidChar('-')));
    }

    #[test]
    fn rejects_uppercase_e() {
        assert_eq!("1E5".parse::<Decimal>(), Err(ParseError::InvalidChar('E')));
    }
}
