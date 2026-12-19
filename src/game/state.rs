use super::{id::Id, paws::Paws, save::{Save, Metadata}};
use std::{collections::{BTreeMap, BTreeSet}, num::NonZeroU32};

/// A player's progress in a running game.
/// 
/// This is the mutable, in-memory counterpart of [`Save`].
#[derive(Debug, Clone)]
pub(super) struct State {
    paws: Paws,
    helpers: BTreeMap<Id, NonZeroU32>,
    upgrades: BTreeSet<Id>,
}

impl State {
    /// Splits `save` into its [`Metadata`] and the progress it recorded.
    #[must_use]
    pub fn from_save(save: Save) -> (Metadata, Self) {
        let Save { metadata, paws, helpers, upgrades } = save;
        (metadata, Self { paws, helpers, upgrades })
    }

    /// Builds a [`Save`] from this state, with the given `metadata`.
    #[must_use]
    pub fn to_save(&self, metadata: Metadata) -> Save {
        Save {
            metadata,
            paws: self.paws,
            helpers: self.helpers.clone(),
            upgrades: self.upgrades.clone(),
        }
    }
}

impl State {
    /// Returns the current paws.
    #[must_use]
    pub fn paws(&self) -> Paws {
        self.paws
    }

    /// Returns the [`Id`]s of the helpers owned, in sorted order.
    #[must_use]
    pub fn helper_ids(&self) -> impl Iterator<Item = &Id> {
        self.helpers.keys()
    }

    /// Returns the [`Id`]s of the upgrades bought, in sorted order.
    #[must_use]
    pub fn upgrade_ids(&self) -> impl Iterator<Item = &Id> {
        self.upgrades.iter()
    }
}

impl State {
    /// Returns how many copies of `helper` are owned.
    #[must_use]
    pub fn owned(&self, helper: &Id) -> u32 {
        self.helpers.get(helper).map_or(0, |n| n.get())
    }

    /// Returns whether `upgrade` has been bought.
    #[must_use]
    pub fn has_upgrade(&self, upgrade: &Id) -> bool {
        self.upgrades.contains(upgrade)
    }

    /// Adds `amount` to the current paws.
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

    /// Records one more copy of `helper`.
    pub fn add_helper(&mut self, helper: Id) {
        self.helpers
            .entry(helper)
            .and_modify(|count| *count = count.saturating_add(1))
            .or_insert(NonZeroU32::MIN);
    }

    /// Records `upgrade` as bought. Returns `false` if it already was.
    pub fn add_upgrade(&mut self, upgrade: Id) -> bool {
        self.upgrades.insert(upgrade)
    }
}
