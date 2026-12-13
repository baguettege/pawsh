use super::{scientific, super::Decimal};
use std::fmt::{self, Formatter, Write as _};

pub(super) fn format(value: Decimal, f: &mut Formatter<'_>) -> fmt::Result {
    match value.exponent {
        places @ -3..3 => return write!(f, "{}", value.significand.shifted(places)),
        3..21 => {}
        _ => return scientific::format(value, f),
    }

    #[expect(clippy::cast_sign_loss, reason = "`exponent` is in `3..21`")]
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
