use super::{
    Game,
    id::Id,
    paws::Paws,
    helper::Helper,
    upgrade::{Upgrade, Effect, Production},
};
use crate::decimal::Decimal;
use std::time::Duration;

impl Game {
    /// Adds the paws earned from one click.
    pub fn click(&mut self) {
        self.state.add_paws(self.paws_per_click());
    }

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

    /// Returns the paws produced per second by all owned helpers.
    /// 
    /// Each helper contributes its base rate times the number owned, scaled by
    /// the multipliers of the owned upgrades that target it.
    #[must_use]
    pub fn paws_per_second(&self) -> Paws {
        let mut total = Paws { amount: Decimal::ZERO };

        for helper_id in self.state.helper_ids() {
            let helper = self.owned_helper(helper_id);
            let owned = self.state.owned(helper_id);

            let mut multiplier = Decimal::from_f64(1.0);

            for upgrade_id in self.state.upgrade_ids() {
                let upgrade = self.owned_upgrade(upgrade_id);

                match &upgrade.effect {
                    Effect::Multiply {
                        multiplier: mul,
                        production: Production::Helper(target),
                    } if target == helper_id => multiplier *= mul.as_decimal(),
                    Effect::Multiply { .. } => {}
                }
            }

            total += helper.paws_per_second * multiplier * Decimal::from_f64(f64::from(owned));
        }
        
        total
    }

    /// Returns the paws earned per click.
    /// 
    /// This is one paw, scaled by the multipliers of the owned upgrades that target clicks.
    #[must_use]
    pub fn paws_per_click(&self) -> Paws {
        let mut multiplier = Decimal::from_f64(1.0);

        for id in self.state.upgrade_ids() {
            let upgrade = self.owned_upgrade(id);

            match &upgrade.effect {
                Effect::Multiply {
                    multiplier: mul,
                    production: Production::Clicks,
                } => multiplier *= mul.as_decimal(),
                Effect::Multiply { .. } => {}
            }
        }

        Paws { amount: Decimal::from_f64(1.0) } * multiplier
    }

    /// # Panics
    /// 
    /// Panics if `id` is missing from `self.content`.
    #[track_caller]
    fn owned_helper(&self, id: &Id) -> &Helper {
        self.content
            .get::<Helper>(id)
            .unwrap_or_else(|| panic!(
                "owned helper `{id}` is missing from content, \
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
    fn helper_multipliers_stack_multiplicatively_and_only_affect_their_target() {
        let content = content_with(r#"
            [[helper]]
            path = "kitten"
            name = "Kitten"
            base_cost = 10
            paws_per_second = 1

            [[helper]]
            path = "cat"
            name = "Cat"
            base_cost = 10
            paws_per_second = 1

            [[upgrade]]
            path = "double-purr"
            name = "Double Purr"
            cost = 1
            effect = { type = "multiply", multiplier = 2, production = { helper = "test:kitten" } }

            [[upgrade]]
            path = "triple-purr"
            name = "Triple Purr"
            cost = 1
            effect = { type = "multiply", multiplier = 3, production = { helper = "test:kitten" } }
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

    #[test]
    fn click_multipliers_stack_multiplicatively() {
        let content = content_with(r#"
            [[upgrade]]
            path = "soft-paws"
            name = "Soft Paws"
            cost = 1
            effect = { type = "multiply", multiplier = 2, production = "clicks" }

            [[upgrade]]
            path = "sharp-claws"
            name = "Sharp Claws"
            cost = 1
            effect = { type = "multiply", multiplier = 3, production = "clicks" }
        "#);
        let save = save_with(0.0, &[], &["test:soft-paws", "test:sharp-claws"]);
        let game = Game::new(Config::default(), content, save).unwrap();

        // 1 * 2 * 3 = 6
        assert_eq!(game.paws_per_click(), Paws { amount: Decimal::from_f64(6.0) });
    }
}
