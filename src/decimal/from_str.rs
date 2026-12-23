use super::{Decimal, NormalizeError};
use std::{str::FromStr, num::IntErrorKind};
use thiserror::Error;

impl FromStr for Decimal {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (significand, exponent) = s
            .split_once('e')
            .ok_or(ParseError::MissingE)?;

        let significand = parse_significand(significand)?;
        let exponent = parse_exponent(exponent)?;

        Ok(Self::normalize(significand, exponent)?)
    }
}

fn parse_significand(s: &str) -> Result<f64, ParseError> {
    let mut seen_point = false;
    let mut has_digit = false;

    for c in s.chars() {
        match c {
            _ if c.is_ascii_digit() => has_digit = true,
            '.' if !seen_point => seen_point = true,
            '.' => return Err(ParseSignificandError::MultiplePoints.into()),
            _ => return Err(ParseError::InvalidChar(c)),
        }
    }

    if !has_digit {
        return Err(ParseSignificandError::NoDigits.into());
    }

    let significand = s
        .parse::<f64>()
        .expect("significand should be ASCII digits with at most one point and at least one digit");

    if significand.is_infinite() {
        return Err(ParseSignificandError::TooLarge.into());
    }

    Ok(significand)
}

fn parse_exponent(s: &str) -> Result<i64, ParseError> {
    let digits = s.strip_prefix('-').unwrap_or(s);

    if digits.is_empty() {
        return Err(ParseExponentError::NoDigits.into());
    }

    if let Some(c) = digits.chars().find(|&c| !c.is_ascii_digit()) {
        return Err(ParseError::InvalidChar(c));
    }

    let error = match s.parse::<i64>() {
        Ok(exp) => return Ok(exp),
        Err(e) => *e.kind(),
    };

    match error {
        IntErrorKind::NegOverflow => Err(ParseExponentError::TooSmall.into()),
        IntErrorKind::PosOverflow => Err(ParseExponentError::TooLarge.into()),
        _ => unreachable!("exponent should be ASCII digits with an optional '-' and at least one digit"),
    }
}

#[derive(Debug, PartialEq, Eq, Error)]
pub(crate) enum ParseError {
    #[error("expected {{significand}}e{{exponent}}")]
    MissingE,

    #[error("character {0:?} is not allowed, expected 0-9, '.', 'e', or '-'")]
    InvalidChar(char),

    #[error(transparent)]
    Significand(#[from] ParseSignificandError),

    #[error(transparent)]
    Exponent(#[from] ParseExponentError),

    #[error(transparent)]
    Normalize(#[from] NormalizeError),
}

#[derive(Debug, PartialEq, Eq, Error)]
pub(crate) enum ParseSignificandError {
    #[error("significand has more than one decimal point")]
    MultiplePoints,

    #[error("expected at least one digit in the significand")]
    NoDigits,

    #[error("significand is too large to parse")]
    TooLarge,
}

#[derive(Debug, PartialEq, Eq, Error)]
pub(crate) enum ParseExponentError {
    #[error("expected at least one digit in the exponent")]
    NoDigits,

    #[error("exponent is too large to parse")]
    TooLarge,

    #[error("exponent is too small to parse")]
    TooSmall,
}

#[cfg(test)]
mod tests {
    use super::{Decimal, ParseError, ParseSignificandError, ParseExponentError};

    #[test]
    fn normalizes() {
        assert_eq!("115e-2".parse::<Decimal>(), Ok(Decimal::new(1.15, 0)));
    }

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
        assert_eq!("e0".parse::<Decimal>(), Err(ParseSignificandError::NoDigits.into()));
        assert_eq!("0e".parse::<Decimal>(), Err(ParseExponentError::NoDigits.into()));
    }

    #[test]
    fn rejects_non_finite() {
        assert_eq!("nane0".parse::<Decimal>(), Err(ParseError::InvalidChar('n')));
        assert_eq!("infe0".parse::<Decimal>(), Err(ParseError::InvalidChar('i')));
        assert_eq!("-infe0".parse::<Decimal>(), Err(ParseError::InvalidChar('-')));
    }
}
