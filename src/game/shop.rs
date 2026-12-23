use super::{
    Game,
    id::Id,
    paws::{Paws, Notation},
    producer::Producer,
    upgrade::{Upgrade, Requirement},
};
use thiserror::Error;

impl Game {
    /// Buys one more copy of the producer `id`.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if:
    /// - no loaded mod provides `id`
    /// - the player cannot afford the next copy
    /// 
    /// Nothing changes on error.
    pub fn buy_producer(&mut self, id: &Id) -> Result<(), BuyError> {
        let producer = self
            .content
            .get::<Producer>(id)
            .ok_or_else(|| BuyError::UnknownProducer(id.clone()))?;
        let owned = self.state.owned(id);

        if owned == u32::MAX {
            return Err(BuyError::MaxOwned(id.clone()));
        }

        let cost = producer.next_cost(self.state.owned(id));
        self.spend(cost)?;
        self.state.add_producer(id.clone());

        Ok(())
    }

    /// Buys the upgrade `id`.
    /// 
    /// # Errors
    /// 
    /// Returns [`Err`] if:
    /// - no loaded mod provides `id`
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
            Requirement::Owns { producer, count } => self.state.owned(producer) >= *count,
        }
    }
}

/// See [`Game::buy_producer`] and [`Game::buy_upgrade`].
#[derive(Debug, Error)]
pub(crate) enum BuyError {
    #[error("unknown producer `{0}`")]
    UnknownProducer(Id),

    #[error("unknown upgrade `{0}`")]
    UnknownUpgrade(Id),

    #[error("you already own the maximum number of `{0}`")]
    MaxOwned(Id),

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

#[cfg(test)]
mod tests {
    use super::{
        Game, BuyError,
        super::{config::Config, testing::{content_with, save_with}},
    };

    #[test]
    fn failed_producer_purchase_changes_nothing() {
        let id = "test:kitten".parse().unwrap();

        let content = content_with(r#"
            [[producer]]
            key = "kitten"
            name = "Kitten"
            base_cost = 10
            paws_per_second = 1
        "#);
        let save = save_with(5.0, &[], &[]);

        let mut game = Game::new(Config::default(), content, save).unwrap();
        let before = game.state.paws();

        let error = game.buy_producer(&id).unwrap_err();
        assert!(matches!(error, BuyError::InsufficientPaws { .. }));

        assert_eq!(game.state.paws(), before);
        assert_eq!(game.state.owned(&id), 0);
    }

    #[test]
    fn failed_upgrade_purchase_changes_nothing() {
        let id = "test:warmer-mittens".parse().unwrap();

        let content = content_with(r#"
            [[upgrade]]
            key = "warmer-mittens"
            name = "Warmer Mittens"
            cost = 10
            effect = { type = "multiply", multiplier = 1.01, producer = "test:kitten" }
        "#);
        let save = save_with(5.0, &[], &[]);

        let mut game = Game::new(Config::default(), content, save).unwrap();
        let before = game.state.paws();

        let error = game.buy_upgrade(&id).unwrap_err();
        assert!(matches!(error, BuyError::InsufficientPaws { .. }));

        assert_eq!(game.state.paws(), before);
        assert!(!game.state.has_upgrade(&id));
    }
}
