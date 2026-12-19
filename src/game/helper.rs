use super::{
    id::Path,
    text::{Name, Description},
    view::{Layout, View},
    paws::{Paws, Notation},
};
use crate::decimal::Decimal;
use std::num::NonZeroU32;
use serde::Deserialize;

/// A purchasable source of passive [`Paws`] income.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Helper {
    pub path: Path,
    pub name: Name,
    pub description: Option<Description>,
    
    /// The price of the first purchase.
    pub base_cost: Paws,

    /// The production of a single copy, per second.
    pub paws_per_second: Paws,
}

impl Helper {
    /// The factor by which the price grows with each copy owned.
    const COST_GROWTH: Decimal = Decimal::new(1.15, 0);

    /// The price of the next purchase when `owned` are already owned.
    #[must_use]
    pub fn next_cost(&self, owned: NonZeroU32) -> Paws {
        self.base_cost * Self::COST_GROWTH.powu(owned.get())
    }

    /// The combined production of `owned` copies, per second.
    #[must_use]
    pub fn total_production(&self, owned: NonZeroU32) -> Paws {
        self.paws_per_second * Decimal::new(f64::from(owned.get()), 0)
    }
}

impl View for Helper {
    fn view(&self, notation: Notation) -> Layout {
        Layout::new(&self.name)
            .row("path", [&self.path])
            .row("cost", [self.base_cost.display(notation)])
            .row("production", [self.paws_per_second.display(notation)])
            .description(self.description.as_ref())
    }
}
