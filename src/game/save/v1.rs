use super::super::{id::Id, text::Name, paws::Paws};
use std::{collections::{BTreeMap, BTreeSet}, num::NonZeroU32};
use serde::{Serialize, Deserialize};

/// A player's saved progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    pub name: Name,

    /// The current amount of paws.
    pub paws: Paws,

    /// The number of copies owned of each producer.
    pub producers: BTreeMap<Id, NonZeroU32>,

    /// The upgrades that have been bought.
    pub upgrades: BTreeSet<Id>,
}
