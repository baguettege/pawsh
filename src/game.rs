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
    id::Id,
    text::Name,
    producer::Producer,
    upgrade::Upgrade,
    config::Config,
    content::Content,
    save::Save,
    state::State,
};
use std::time::Duration;
use thiserror::Error;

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
    /// # Errors
    ///
    /// Returns [`Err`] if `save` owns a producer or upgrade that no loaded mod provides.
    pub fn new(config: Config, content: Content, save: Save) -> Result<Self, NewError> {
        let (save_name, state) = State::from_save(save);

        for producer in state.producer_ids() {
            if content.get::<Producer>(producer).is_none() {
                return Err(NewError::UnknownProducer(producer.clone()));
            }
        }

        for upgrade in state.upgrade_ids() {
            if content.get::<Upgrade>(upgrade).is_none() {
                return Err(NewError::UnknownUpgrade(upgrade.clone()));
            }
        }

        let since_last_save = Duration::ZERO;
        Ok(Self { config, content, save_name, state, since_last_save })
    }
}

/// See [`Game::new`].
#[derive(Debug, PartialEq, Error)]
pub(crate) enum NewError {
    #[error("save references unknown producer `{0}`")]
    UnknownProducer(Id),

    #[error("save references unknown upgrade `{0}`")]
    UnknownUpgrade(Id),
}

#[cfg(test)]
mod tests {
    use super::{Game, NewError, config::Config, testing::{content_with, save_with}};

    #[test]
    fn rejects_unknown_producer() {
        let save = save_with(0.0, &[("test:unknown", 1)], &[]);
        let error = Game::new(Config::default(), content_with(""), save).unwrap_err();
        assert_eq!(error, NewError::UnknownProducer("test:unknown".parse().unwrap()))
    }

    #[test]
    fn rejects_unknown_upgrade() {
        let save = save_with(0.0, &[], &["test:unknown"]);
        let error = Game::new(Config::default(), content_with(""), save).unwrap_err();
        assert_eq!(error, NewError::UnknownUpgrade("test:unknown".parse().unwrap()))
    }

    #[test]
    fn accepts_owned_items_that_content_provides() {
        let content = content_with(r#"
            [[producer]]
            key = "kitten"
            name = "Kitten"
            base_cost = 60
            paws_per_second = 1
        "#);
        let save = save_with(0.0, &[("test:kitten", 1)], &[]);

        assert!(Game::new(Config::default(), content, save).is_ok());
    }
}
