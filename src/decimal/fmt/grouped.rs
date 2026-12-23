use super::{scientific, super::Decimal};
use std::fmt::{self, Formatter, Write as _};

pub(super) fn format(value: Decimal, f: &mut Formatter<'_>) -> fmt::Result {
    match value.exponent {
        shift_places @ -3..3 => {
            let shift_places = i8::try_from(shift_places).expect("`shift_places` is in `-3..3`");
            return write!(f, "{}", value.significand.shifted(shift_places));
        }
        3..21 => {}
        _ => return scientific::format(value, f),
    }

    #[expect(
        clippy::cast_sign_loss,
        clippy::cast_possible_truncation,
        reason = "`exponent` is in `3..21`"
    )]
    let point = value.exponent as usize + 1;

    let digits = value
        .significand
        .as_f64()
        .to_string()
        .replace('.', "");
    let digits = format!("{digits:0<point$}");

    for (i, digit) in digits[..point].chars().enumerate() {
        if i > 0 && (point - i).is_multiple_of(3) {
            f.write_char(',')?;
        }

        f.write_char(digit)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Decimal, super::Notation};

    #[test]
    fn drops_decimals_from_one_thousand() {
        let s = Decimal::new(1.0009999, 3)
            .with_notation(Notation::Grouped)
            .to_string();
        assert_eq!(s, "1,000");
    }

    #[test]
    fn falls_back_to_scientific() {
        for exponent in [-4, 21] {
            let value = Decimal::new(1.0, exponent);

            assert_eq!(
                value.with_notation(Notation::Grouped).to_string(),
                value.with_notation(Notation::Scientific).to_string(),
            );
        }
    }
}
