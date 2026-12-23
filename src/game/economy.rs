use super::{
    Game,
    id::Id,
    paws::Paws,
    producer::Producer,
    upgrade::{Upgrade, Effect},
};
use crate::decimal::Decimal;
use std::time::Duration;

impl Game {
    /// Advances the game by `elapsed` of game time.
    pub fn tick(&mut self, elapsed: Duration) {
        let produced = self.paws_per_second() * Decimal::from_f64(elapsed.as_secs_f64());
        self.state.add_paws(produced);
        self.since_last_save += elapsed;
    }

    /// Returns the amount of paws the player currently has.
    #[must_use]
    pub fn paws(&self) -> Paws {
        self.state.paws()
    }

    /// Returns the paws produced per second by all owned producers.
    /// 
    /// Each producer contributes its base rate times the number owned, scaled by
    /// the multipliers of the owned upgrades that target it.
    #[must_use]
    pub fn paws_per_second(&self) -> Paws {
        let mut total = Paws { amount: Decimal::ZERO };

        for producer_id in self.state.producer_ids() {
            let producer = self.owned_producer(producer_id);
            let owned = self.state.owned(producer_id);

            let mut multiplier = Decimal::from_f64(1.0);

            for upgrade_id in self.state.upgrade_ids() {
                let upgrade = self.owned_upgrade(upgrade_id);

                match &upgrade.effect {
                    Effect::Multiply { multiplier: mul, producer }
                        if producer == producer_id => multiplier *= mul.as_decimal(),
                    Effect::Multiply { .. } => {}
                }
            }

            total += producer.paws_per_second * multiplier * Decimal::from_f64(f64::from(owned));
        }
        
        total
    }

    /// # Panics
    /// 
    /// Panics if `id` is missing from `self.content`.
    #[track_caller]
    fn owned_producer(&self, id: &Id) -> &Producer {
        self.content
            .get::<Producer>(id)
            .unwrap_or_else(|| panic!(
                "owned producer `{id}` is missing from content, \
                but `Game::new` should have rejected it"
            ))
    }

    /// # Panics
    /// 
    /// Panics if `id` is missing from `self.content`.
    #[track_caller]
    fn owned_upgrade(&self, id: &Id) -> &Upgrade {
        self.content
            .get::<Upgrade>(id)
            .unwrap_or_else(|| panic!(
                "owned upgrade `{id}` is missing from content, \
                but `Game::new` should have rejected it"
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Game,
        super::{paws::Paws, config::Config, testing::{content_with, save_with}},
    };
    use crate::decimal::Decimal;

    #[test]
    fn producer_multipliers_stack_multiplicatively_and_only_affect_their_target() {
        let content = content_with(r#"
            [[producer]]
            key = "kitten"
            name = "Kitten"
            base_cost = 10
            paws_per_second = 1

            [[producer]]
            key = "cat"
            name = "Cat"
            base_cost = 10
            paws_per_second = 1

            [[upgrade]]
            key = "double-purr"
            name = "Double Purr"
            cost = 1
            effect = { type = "multiply", multiplier = 2, producer = "test:kitten" }

            [[upgrade]]
            key = "triple-purr"
            name = "Triple Purr"
            cost = 1
            effect = { type = "multiply", multiplier = 3, producer = "test:kitten" }
        "#);
        let save = save_with(
            0.0,
            &[("test:kitten", 2), ("test:cat", 1)],
            &["test:double-purr", "test:triple-purr"],
        );
        let game = Game::new(Config::default(), content, save).unwrap();

        // Kitten: 2 * 1 * 2 * 3 = 12
        // Cat: 1 * 1 = 1
        assert_eq!(game.paws_per_second(), Paws { amount: Decimal::from_f64(13.0) });
    }
}
