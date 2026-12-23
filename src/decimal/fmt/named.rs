use super::{grouped, scientific, super::Decimal};
use std::fmt::{self, Formatter};

pub(super) fn format(value: Decimal, f: &mut Formatter<'_>) -> fmt::Result {
    if value.exponent < 3 {
        return grouped::format(value, f);
    }

    if value.exponent >= 3003 {
        return scientific::format(value, f);
    }

    let shift_places = i8::try_from(value.exponent % 3).expect("`% 3` gives a value in `0..3`");
    let significand = value.significand.shifted(shift_places);
    let scale_name = scale_name(value.exponent);

    write!(f, "{significand} {scale_name}")
}

/// Returns the name of the power of a thousand that `exponent` falls in.
/// 
/// # Panics
/// 
/// Panics if `exponent` is not in `3..3003`.
#[track_caller]
fn scale_name(exponent: i64) -> String {
    match exponent / 3 {
        ..1 | 1001.. => panic!("exponent {exponent} has no suffix"),
        1 => "thousand".to_owned(),
        #[expect(
            clippy::cast_sign_loss,
            clippy::cast_possible_truncation,
            reason = "`n` is in `2..=1000`",
        )]
        n => illion(n as usize - 1),
    }
}

/// A tens or hundreds part of an -illion name.
#[derive(Debug, Clone, Copy)]
struct Component {
    name: &'static str,
    markers: &'static [Marker],
}

impl Component {
    fn has(&self, marker: Marker) -> bool {
        self.markers.contains(&marker)
    }
}

/// Marks which linking letter a component accepts from a preceding unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Marker {
    M,
    N,
    S,
    X,
}

/// Stems for the first 9 -illions, which don't follow the pattern.
const IRREGULAR: [&str; 10] = [
    "",
    "m",
    "b",
    "tr",
    "quadr",
    "quint",
    "sext",
    "sept",
    "oct",
    "non",
];

const UNITS: [&str; 10] = [
    "",
    "un",
    "duo",
    "tre",
    "quattuor",
    "quinqua",
    "se",
    "septe",
    "octo",
    "nove",
];

const TENS: [Component; 10] = [
    Component { name: "",             markers: &[]                     },
    Component { name: "deci",         markers: &[Marker::N]            },
    Component { name: "viginti",      markers: &[Marker::M, Marker::S] },
    Component { name: "triginta",     markers: &[Marker::N, Marker::S] },
    Component { name: "quadraginta",  markers: &[Marker::N, Marker::S] },
    Component { name: "quinquaginta", markers: &[Marker::N, Marker::S] },
    Component { name: "sexaginta",    markers: &[Marker::N]            },
    Component { name: "septuaginta",  markers: &[Marker::N]            },
    Component { name: "octoginta",    markers: &[Marker::M, Marker::X] },
    Component { name: "nonaginta",    markers: &[]                     },
];

const HUNDREDS: [Component; 10] = [
    Component { name: "",             markers: &[]                     },
    Component { name: "centi",        markers: &[Marker::N, Marker::X] },
    Component { name: "ducenti",      markers: &[Marker::N]            },
    Component { name: "trecenti",     markers: &[Marker::N, Marker::S] },
    Component { name: "quadringenti", markers: &[Marker::N, Marker::S] },
    Component { name: "quingenti",    markers: &[Marker::N, Marker::S] },
    Component { name: "sescenti",     markers: &[Marker::N]            },
    Component { name: "septingenti",  markers: &[Marker::N]            },
    Component { name: "octingenti",   markers: &[Marker::M, Marker::X] },
    Component { name: "nongenti",     markers: &[]                     },
];

/// Returns the name of the `n`th -illion, using the Conway-Wechsler system.
/// 
/// The 1st -illion is "million".
/// 
/// # Panics
/// 
/// Panics if `n` is not in `1..=999`.
#[track_caller]
fn illion(n: usize) -> String {
    assert!((1..=999).contains(&n), "there is no `{n}`th -illion");

    if n <= 9 {
        return format!("{}illion", IRREGULAR[n]);
    }

    let h = n / 100;
    let t = n / 10 % 10;
    let u = n % 10;

    let hundreds = HUNDREDS[h];
    let tens = TENS[t];
    let units = UNITS[u];

    // The component directly after the unit in the finished word.
    let next = if t != 0 { tens } else { hundreds };

    let units_name = match u {
        3 if next.has(Marker::S) || next.has(Marker::X) => "tres".to_owned(),
        6 if next.has(Marker::S) => "ses".to_owned(),
        6 if next.has(Marker::X) => "sex".to_owned(),
        7 | 9 if next.has(Marker::M) => format!("{units}m"),
        7 | 9 if next.has(Marker::N) => format!("{units}n"),
        _ => units.to_owned(),
    };

    let mut name = format!("{units_name}{}{}", tens.name, hundreds.name);

    // Replace the final vowel of the full name with `illion`.
    name.pop();
    name.push_str("illion");

    name
}

#[cfg(test)]
mod tests {
    use super::{Decimal, super::Notation};

    #[test]
    fn falls_back_to_grouped_below_one_thousand() {
        let value = Decimal::new(1.0, 2);

        assert_eq!(
            value.with_notation(Notation::Named).to_string(),
            value.with_notation(Notation::Grouped).to_string(),
        );
    }

    #[test]
    fn falls_back_to_scientific_when_out_of_names() {
        let value = Decimal::new(1.0, 3003);

        assert_eq!(
            value.with_notation(Notation::Named).to_string(),
            value.with_notation(Notation::Scientific).to_string(),
        );
    }

    #[test]
    fn switches_names_every_three_exponents() {
        fn to_string(exponent: i64) -> String {
            Decimal::new(1.0, exponent)
                .with_notation(Notation::Named)
                .to_string()
        }

        assert_eq!(to_string(3), "1 thousand");
        assert_eq!(to_string(5), "100 thousand");
        assert_eq!(to_string(6), "1 million");
        assert_eq!(to_string(3002), "100 novenonagintanongentillion");
    }
}
