use crate::decimal::Decimal;
use super::{paws::Paws, content::Content, save::{Save, Metadata}};
use std::num::NonZeroU32;

pub(super) fn empty_content() -> Content {
    let dir = tempfile::tempdir().unwrap();
    Content::load(dir.path(), &[]).unwrap()
}

/// Creates a new save with the given helpers as `(id, owned)`, and upgrades as `id`.
/// 
/// # Panics
/// 
/// Panics if:
/// - any `id` is not a valid [`Id`](super::id::Id)
/// - `owned` is zero
#[track_caller]
pub(super) fn save_with(helpers: &[(&str, u32)], upgrades: &[&str]) -> Save {
    let metadata = Metadata {
        name: "test".parse().unwrap(),
        created_at: "2026-01-01T00:00:00Z".parse().unwrap(),
        last_played_at: "2026-01-02T00:00:00Z".parse().unwrap(),
    };
    
    let paws = Paws { amount: Decimal::from_f64(19022025.0) };

    let helpers = helpers
        .iter()
        .map(|&(id, owned)| (id.parse().unwrap(), NonZeroU32::new(owned).unwrap()))
        .collect();
    let upgrades = upgrades
        .iter()
        .map(|&id| id.parse().unwrap())
        .collect();

    Save { metadata, paws, helpers, upgrades }
}
