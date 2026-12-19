mod effect;
mod requirement;

pub(crate) use self::{
    effect::{Effect, Production, Multiplier},
    requirement::Requirement,
};

use super::{
    id::Path,
    text::{Name, Description},
    paws::{Paws, Notation},
    view::{Layout, View},
};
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
