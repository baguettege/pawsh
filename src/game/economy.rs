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
        let produced = self.paws_per_second() * Decimal::new(elapsed.as_secs_f64(), 0);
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
    /// Each helper contributes its base rate times the number owned. Only
    /// effects that target that helper apply its contribution. Additions
    /// are applied first, then multiplications.
    #[must_use]
    pub fn paws_per_second(&self) -> Paws {
        let mut total = Paws::ZERO;

        for helper_id in self.state.helper_ids() {
            let helper = self.owned_helper(helper_id);
            let owned = self.state.owned(helper_id);

            let mut added = Paws::ZERO;
            let mut multiplier = Decimal::ONE;

            for upgrade_id in self.state.upgrade_ids() {
                let upgrade = self.owned_upgrade(upgrade_id);

                match &upgrade.effect {
                    Effect::Multiply {
                        multiplier: mul,
                        production: Production::Helper(target),
                    } if target == helper_id => multiplier *= mul.as_decimal(),
                    Effect::Add {
                        amount,
                        production: Production::Helper(target),
                    } if target == helper_id => added += *amount,
                    _ => {}
                }
            }

            let base = helper.paws_per_second * Decimal::from_f64(f64::from(owned));
            total += (base + added) * multiplier;
        }
        
        total
    }

    /// Returns the paws earned per click.
    /// 
    /// Additions from click effects are applied first, then multiplications.
    #[must_use]
    pub fn paws_per_click(&self) -> Paws {
        let mut added = Paws { amount: Decimal::ONE };
        let mut multiplier = Decimal::ONE;

        for id in self.state.upgrade_ids() {
            let upgrade = self.owned_upgrade(id);

            match &upgrade.effect {
                Effect::Multiply {
                    multiplier: mul,
                    production: Production::Clicks,
                } => multiplier *= mul.as_decimal(),
                Effect::Add {
                    amount,
                    production: Production::Clicks,
                } => added += *amount,
                _ => {}
            }
        }

        added * multiplier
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
