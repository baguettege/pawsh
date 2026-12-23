use super::Decimal;
use std::fmt::{self, Formatter};
use serde::{Serialize, Serializer, Deserialize, Deserializer, de::{self, Unexpected}};

impl Serialize for Decimal {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Decimal {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(DeVisitor)
    }
}

struct DeVisitor;

impl de::Visitor<'_> for DeVisitor {
    type Value = Decimal;

    fn expecting(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str("a finite, nonnegative number, or a string in scientific notation")
    }

    fn visit_str<E>(self, s: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        s.parse::<Decimal>().map_err(E::custom)
    }

    fn visit_f64<E>(self, value: f64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        if !value.is_finite() || value < 0.0 {
            return Err(E::invalid_value(Unexpected::Float(value), &self));
        }

        Ok(Decimal::from_f64(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        #[expect(
            clippy::cast_precision_loss,
            reason = "`Decimal` only has `f64` precision",
        )]
        self.visit_f64(value as f64)
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        #[expect(
            clippy::cast_precision_loss,
            reason = "`Decimal` only has `f64` precision",
        )]
        self.visit_f64(value as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::Decimal;
    use serde::{Serialize, Deserialize};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    struct Test {
        value: Decimal,
    }

    // `rejects_non_finite` and `rejects_negative` test that it does not panic,
    // so these are not duplicating `Significand::new`.

    #[test]
    fn rejects_non_finite() {
        for s in ["value = nan", "value = inf", "value = -inf"] {
            assert!(toml::from_str::<Test>(s).is_err());
        }
    }

    #[test]
    fn rejects_negative() {
        assert!(toml::from_str::<Test>("value = -1.0").is_err());
    }

    #[test]
    fn round_trips() {
        let test = Test { value: Decimal::new(1.23456789, 5) };
        let s = toml::to_string(&test).unwrap();
        assert_eq!(toml::from_str::<Test>(&s).unwrap(), test);
    }
}
