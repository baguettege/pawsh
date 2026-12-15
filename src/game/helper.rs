use super::{id::Path, text::{Name, Description}, paws::{Paws, Notation}};
use crate::decimal::Decimal;
use std::fmt::{self, Formatter, Display};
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
    pub fn next_cost(&self, owned: u32) -> Paws {
        self.base_cost * Self::COST_GROWTH.powu(owned)
    }

    /// The combined production of `owned` copies, per second.
    #[must_use]
    pub fn total_production(&self, owned: u32) -> Paws {
        self.paws_per_second * Decimal::new(f64::from(owned), 0)
    }

    /// Returns an adapter that formats `self` as a detailed view.
    /// 
    /// `notation` controls how the [`Paws`] amounts are formatted.
    #[must_use]
    pub fn info(&self, notation: Notation) -> Info<'_> {
        Info { helper: self, notation }
    }
}

/// See [`Helper::info`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Info<'a> {
    helper: &'a Helper,
    notation: Notation,
}

impl Display for Info<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let helper = self.helper;

        writeln!(f, "{}", helper.name)?;
        writeln!(f, "path:       {}", helper.path)?;
        writeln!(f, "cost:       {}", helper.base_cost.display(self.notation))?;
        write!(f, "production: {}/s", helper.paws_per_second.display(self.notation))?;
        
        if let Some(description) = &helper.description {
            writeln!(f)?;
            writeln!(f)?;
            write!(f, "{description}")?;
        }

        Ok(())
    }
}
