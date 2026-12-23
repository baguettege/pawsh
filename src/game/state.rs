use super::{id::Id, text::Name, paws::Paws, save::Save};
use std::{collections::{BTreeMap, BTreeSet}, num::NonZeroU32};

/// A player's progress in a running game.
#[derive(Debug, Clone)]
pub(super) struct State {
    paws: Paws,
    producers: BTreeMap<Id, NonZeroU32>,
    upgrades: BTreeSet<Id>,
}

impl State {
    /// Creates a new [`State`] from `save` and returns its [`Name`].
    #[must_use]
    pub fn from_save(save: Save) -> (Name, Self) {
        let Save { name, paws, producers, upgrades } = save;
        (name, Self { paws, producers, upgrades })
    }

    /// Builds a [`Save`] from this state with `name`.
    #[must_use]
    pub fn to_save(&self, name: Name) -> Save {
        Save {
            name,
            paws: self.paws,
            producers: self.producers.clone(),
            upgrades: self.upgrades.clone(),
        }
    }
}

impl State {
    #[must_use]
    pub fn paws(&self) -> Paws {
        self.paws
    }

    /// Returns the [`Id`]s of the producers owned, in sorted order.
    pub fn producer_ids(&self) -> impl Iterator<Item = &Id> {
        self.producers.keys()
    }

    /// Returns the [`Id`]s of the upgrades bought, in sorted order.
    pub fn upgrade_ids(&self) -> impl Iterator<Item = &Id> {
        self.upgrades.iter()
    }
}

impl State {
    pub fn add_paws(&mut self, amount: Paws) {
        self.paws += amount;
    }

    /// Subtracts `cost` from the current paws.
    /// 
    /// Returns `false` and changes nothing if there aren't enough paws.
    #[must_use]
    pub fn try_spend(&mut self, cost: Paws) -> bool {
        match self.paws.checked_sub(cost) {
            None => false,
            Some(remaining) => {
                self.paws = remaining;
                true
            }
        }
    }

    #[must_use]
    pub fn owned(&self, producer: &Id) -> u32 {
        self.producers.get(producer).map_or(0, |n| n.get())
    }

    /// Records one more copy of `producer`.
    /// 
    /// If `producer` alrady has [`u32::MAX`] copies owned, nothing changes.
    pub fn add_producer(&mut self, producer: Id) {
        self.producers
            .entry(producer)
            .and_modify(|count| *count = count.saturating_add(1))
            .or_insert(NonZeroU32::MIN);
    }

    #[must_use]
    pub fn has_upgrade(&self, upgrade: &Id) -> bool {
        self.upgrades.contains(upgrade)
    }

    /// Records `upgrade` as bought. Returns `false` if it already was.
    pub fn add_upgrade(&mut self, upgrade: Id) -> bool {
        self.upgrades.insert(upgrade)
    }
}

#[cfg(test)]
mod tests {
    use super::{State, super::testing::save_with};

    #[test]
    fn save_round_trips() {
        let save = save_with(0.0, &[("test:kitten", 12)], &["test:warmer-mittens"]);
        let (metadata, state) = State::from_save(save.clone());
        assert_eq!(state.to_save(metadata), save);
    }
}
