use super::super::{id::Id, text::Name, paws::Paws};
use std::{collections::{BTreeMap, BTreeSet}, num::NonZeroU32};
use serde::{Serialize, Deserialize};
use jiff::Timestamp;

/// A player's saved progress.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Save {
    pub metadata: Metadata,

    /// The current amount of paws.
    pub paws: Paws,

    /// The number of copies owned of each helper.
    pub helpers: BTreeMap<Id, NonZeroU32>,

    /// The upgrades that have been bought.
    pub upgrades: BTreeSet<Id>,
}

/// Information about a save itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Metadata {
    pub name: Name,
    pub created_at: Timestamp,
    pub last_played_at: Timestamp,
}
