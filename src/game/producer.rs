use super::{
    id::Key,
    text::{Name, Description},
    view::{Layout, View},
    paws::{Paws, Notation},
};
use crate::decimal::Decimal;
use serde::Deserialize;

/// A purchasable source of passive [`Paws`] income.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Producer {
    pub key: Key,
    pub name: Name,
    pub description: Option<Description>,
    
    /// The price of the first purchase.
    pub base_cost: Paws,

    /// The production of a single copy, per second.
    pub paws_per_second: Paws,
}

impl Producer {
    /// The price of the next purchase when `owned` are already owned.
    #[must_use]
    pub fn next_cost(&self, owned: u32) -> Paws {
        self.base_cost * Decimal::from_f64(1.15).powu(owned)
    }

    /// The combined production of `owned` copies, per second.
    #[must_use]
    pub fn total_production(&self, owned: u32) -> Paws {
        self.paws_per_second * Decimal::from_f64(f64::from(owned))
    }
}

impl View for Producer {
    fn view(&self, notation: Notation) -> Layout {
        Layout::new(&self.name)
            .row("key", [&self.key])
            .row("cost", [self.base_cost.display(notation)])
            .row("production", [self.paws_per_second.display(notation)])
            .description(self.description.as_ref())
    }
}
