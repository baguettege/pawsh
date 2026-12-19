use super::{
    id::{Id, Path},
    text::{Name, Description},
    paws::{Paws, Notation},
    view::{Layout, View},
};
use crate::decimal::{self, Decimal};
use std::fmt::{self, Formatter, Display};
use serde::Deserialize;

/// A permanent bonus bought with [`Paws`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Upgrade {
    pub path: Path,
    pub name: Name,
    pub description: Option<Description>,
    pub cost: Paws,
    pub effect: Effect,
    #[serde(default)]
    pub requirements: Vec<Requirement>,
}

impl View for Upgrade {
    fn view(&self, notation: Notation) -> Layout {
        let requirements = self
            .requirements
            .iter()
            .map(|req| req.display(notation));

        Layout::new(&self.name)
            .row("path", [&self.path])
            .row("cost", [self.cost.display(notation)])
            .row("effect", [self.effect.display(notation)])
            .row("requirements", requirements)
            .description(self.description.as_ref())
    }
}

/// A change an upgrade makes to the game.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Effect {
    /// Multiplies the paws produced by `production` by `multiplier`.
    Multiply {
        multiplier: Multiplier,
        production: Production,
    },

    /// Adds `amount` to the paws produced by `production`.
    /// 
    /// The amount is per click for [`Clicks`](Production::Clicks), and per
    /// second for [`Helper`](Production::Helper).
    Add {
        amount: Paws,
        production: Production,
    },
}

impl Effect {
    fn display(&self, notation: Notation) -> EffectDisplay<'_> {
        EffectDisplay { effect: self, notation }
    }
}

#[derive(Debug, Clone, Copy)]
struct EffectDisplay<'a> {
    effect: &'a Effect,
    notation: Notation,
}

impl Display for EffectDisplay<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.effect {
            Effect::Multiply { multiplier, production } => match production {
                Production::Clicks => write!(f, "{multiplier} paws from clicks"),
                Production::Helper(helper) => write!(f, "{multiplier} paws from {helper}"),
            }
            Effect::Add { amount, production } => {
                let amount = amount.display(self.notation);

                match production {
                    Production::Clicks => write!(f, "+{amount} per click"),
                    Production::Helper(helper) => write!(f, "+{amount}/s per {helper}"),
                }
            }
        }
    }
}

/// A source of paws that an [`Effect`] can apply to.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Production {
    Clicks,
    Helper(Id),
}

/// A number that production is multiplied by.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(transparent)]
pub(crate) struct Multiplier(Decimal);

impl Multiplier {
    #[must_use]
    pub fn as_decimal(&self) -> Decimal {
        self.0
    }
}

impl Display for Multiplier {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}x", self.as_decimal().with_notation(decimal::Notation::Grouped))
    }
}

/// A condition for an upgrade to become available.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) enum Requirement {
    /// The player owns at least `count` of `helper`.
    Owns {
        helper: Id,
        count: u32,
    },

    /// The player has earned at least `amount` paws in total.
    Earned { amount: Paws },
}

impl Requirement {
    fn display(&self, notation: Notation) -> RequirementDisplay<'_> {
        RequirementDisplay { requirement: self, notation }
    }
}

#[derive(Debug, Clone, Copy)]
struct RequirementDisplay<'a> {
    requirement: &'a Requirement,
    notation: Notation,
}

impl Display for RequirementDisplay<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.requirement {
            Requirement::Owns { helper, count } => write!(f, "owns {count} of {helper}"),
            Requirement::Earned { amount } => write!(f, "earned {} in total", amount.display(self.notation)),
        }
    }
}
