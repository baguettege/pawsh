use super::Decimal;
use std::fmt::{self, Formatter};
use serde::{Serialize, Serializer, Deserialize, Deserializer, de};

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
        f.write_str("a finite, non-negative number, or a string in plain or scientific notation")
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
        Decimal::try_new(value, 0).map_err(E::custom)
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
