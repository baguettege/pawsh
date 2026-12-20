use super::{
    Game,
    id::Id,
    paws::{Paws, Notation},
    helper::Helper,
    upgrade::{Upgrade, Requirement},
};
use thiserror::Error;

impl Game {
    /// Buys one more copy of the helper `id`.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if:
    /// - no loaded bundle provides `id`
    /// - the player cannot afford the next copy
    /// 
    /// Nothing changes on error.
    pub fn buy_helper(&mut self, id: &Id) -> Result<(), BuyError> {
        let helper = self
            .content
            .get::<Helper>(id)
            .ok_or_else(|| BuyError::UnknownHelper(id.clone()))?;
        let cost = helper.next_cost(self.state.owned(id));

        self.spend(cost)?;
        self.state.add_helper(id.clone());

        Ok(())
    }

    /// Buys the upgrade `id`.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if:
    /// - no loaded bundle provides `id`
    /// - it is already bought
    /// - a requirement is not met
    /// - the player cannot afford it
    /// 
    /// Nothing changes on error.
    pub fn buy_upgrade(&mut self, id: &Id) -> Result<(), BuyError> {
        let upgrade = self
            .content
            .get::<Upgrade>(id)
            .ok_or_else(|| BuyError::UnknownUpgrade(id.clone()))?;
        
        if self.state.has_upgrade(id) {
            return Err(BuyError::AlreadyOwned(id.clone()));
        }

        if let Some(unmet) = upgrade
            .requirements
            .iter()
            .find(|req| !self.meets_requirement(req))
        {
            return Err(BuyError::RequirementNotMet {
                upgrade: id.clone(),
                requirement: unmet.clone(),
                notation: self.config.notation,
            });
        }

        self.spend(upgrade.cost)?;
        self.state.add_upgrade(id.clone());
        
        Ok(())
    }

    fn spend(&mut self, cost: Paws) -> Result<(), BuyError> {
        if self.state.try_spend(cost) {
            return Ok(());
        }

        Err(BuyError::InsufficientPaws {
            shortfall: cost.saturating_sub(self.state.paws()),
            notation: self.config.notation,
        })
    }

    fn meets_requirement(&self, requirement: &Requirement) -> bool {
        match requirement {
            Requirement::Owns { helper, count } => self.state.owned(helper) >= *count,
        }
    }
}

/// See [`Game::buy_helper`] and [`Game::buy_upgrade`].
#[derive(Debug, Error)]
pub(crate) enum BuyError {
    #[error("unknown helper `{0}`")]
    UnknownHelper(Id),

    #[error("unknown upgrade `{0}`")]
    UnknownUpgrade(Id),

    #[error("upgrade `{0}` is already owned")]
    AlreadyOwned(Id),

    #[error("{upgrade} is locked, you must: {}", requirement.display(*notation))]
    RequirementNotMet {
        upgrade: Id,
        requirement: Requirement,
        notation: Notation,
    },

    #[error("you are short by {}", shortfall.display(*notation))]
    InsufficientPaws {
        shortfall: Paws,
        notation: Notation,
    },
}
