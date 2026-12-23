pub(crate) mod id;
pub(crate) mod text;
pub(crate) mod paws;
pub(crate) mod view;
pub(crate) mod producer;
pub(crate) mod upgrade;
pub(crate) mod mods;
pub(crate) mod config;
pub(crate) mod content;
pub(crate) mod save;

mod state;
mod session;
mod economy;
mod shop;
mod available;

#[cfg(test)]
mod testing;

use self::{
    text::Name,
    config::Config,
    content::Content,
    save::Save,
    state::State,
};
use std::time::Duration;

/// A running game of Pawsh.
#[derive(Debug)]
pub(crate) struct Game {
    config: Config,
    content: Content,
    save_name: Name,
    state: State,
    since_last_save: Duration,
}

impl Game {
    /// Starts a game from `content` and `save`.
    /// 
    /// [`Id`](id::Id)'s that `save` references which `content` does not have
    /// are silently ignored, but never removed from the save file.
    pub fn new(config: Config, content: Content, save: Save) -> Self {
        let (save_name, state) = State::from_save(save);
        let since_last_save = Duration::ZERO;
        Self { config, content, save_name, state, since_last_save }
    }
}
