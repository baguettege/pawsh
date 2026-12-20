use crate::decimal::Decimal;
use super::{paws::Paws, content::Content, save::{Save, Metadata}};
use std::num::NonZeroU32;

/// Creates a [`Content`] with a single bundle `test` containing `items`.
/// 
/// `items` is the TOML for helpers and upgrades.
/// 
/// # Panics
/// 
/// Panics if `items` is not a valid helper or upgrade TOML string.
#[track_caller]
pub(super) fn content_with(items: &str) -> Content {
    let dir = tempfile::tempdir().unwrap();
    let toml = format!(r#"
        [bundle]
        namespace = "test"
        name = "Test"
        
        {items}
    "#);

    std::fs::write(dir.path().join("test.toml"), toml).unwrap();
    Content::load(dir.path(), &[]).unwrap()
}

/// Creates a new save owning `paws` with the given helpers as `(id, owned)`
/// and upgrades as `id`.
/// 
/// # Panics
/// 
/// Panics if:
/// - any `id` is not a valid [`Id`](super::id::Id)
/// - `owned` is zero
#[track_caller]
pub(super) fn save_with(paws: f64, helpers: &[(&str, u32)], upgrades: &[&str]) -> Save {
    let metadata = Metadata {
        name: "test".parse().unwrap(),
        created_at: "2026-01-01T00:00:00Z".parse().unwrap(),
        last_played_at: "2026-01-02T00:00:00Z".parse().unwrap(),
    };
    
    let paws = Paws { amount: Decimal::from_f64(paws) };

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
