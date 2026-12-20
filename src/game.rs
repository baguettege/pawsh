pub(crate) mod id;
pub(crate) mod text;
pub(crate) mod paws;
pub(crate) mod view;
pub(crate) mod helper;
pub(crate) mod upgrade;
pub(crate) mod bundle;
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
    helper::Helper,
    upgrade::Upgrade,
    config::Config,
    content::Content,
    save::{Save, Metadata},
    state::State,
};
use std::time::Duration;
use thiserror::Error;

/// A running game of Pawsh.
#[derive(Debug)]
pub(crate) struct Game {
    config: Config,
    content: Content,
    metadata: Metadata,
    state: State,
    since_last_save: Duration,
}

impl Game {
    /// Starts a game from `content` and `save`.
    ///
    /// # Errors
    ///
    /// Returns [`Err`] if `save` owns a helper or upgrade that no loaded bundle provides.
    pub fn new(config: Config, content: Content, save: Save) -> Result<Self, NewError> {
        let (metadata, state) = State::from_save(save);

        for helper in state.helper_ids() {
            if content.get::<Helper>(helper).is_none() {
                return Err(NewError::UnknownHelper(helper.clone()));
            }
        }

        for upgrade in state.upgrade_ids() {
            if content.get::<Upgrade>(upgrade).is_none() {
                return Err(NewError::UnknownUpgrade(upgrade.clone()));
            }
        }

        let since_last_save = Duration::ZERO;
        Ok(Self { config, content, metadata, state, since_last_save })
    }
}

/// See [`Game::new`].
#[derive(Debug, PartialEq, Error)]
pub(crate) enum NewError {
    #[error("save references unknown helper `{0}`")]
    UnknownHelper(Id),

    #[error("save references unknown upgrade `{0}`")]
    UnknownUpgrade(Id),
}

#[cfg(test)]
mod tests {
    use super::{Game, NewError, config::Config, testing::{content_with, save_with}};

    #[test]
    fn rejects_unknown_helper() {
        let save = save_with(0.0, &[("test:unknown", 1)], &[]);
        let error = Game::new(Config::default(), content_with(""), save).unwrap_err();
        assert_eq!(error, NewError::UnknownHelper("test:unknown".parse().unwrap()))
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
            [[helper]]
            path = "kitten"
            name = "Kitten"
            base_cost = 60
            paws_per_second = 1
        "#);
        let save = save_with(0.0, &[("test:kitten", 1)], &[]);

        assert!(Game::new(Config::default(), content, save).is_ok());
    }
}
