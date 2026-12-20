use super::{Game, config::Autosave, save::{Save, Metadata}};
use std::time::Duration;
use jiff::Timestamp;

impl Game {
    /// Returns a [`Save`] of the current progress, with
    /// [`last_played_at`](Metadata::last_played_at) set to `now`.
    #[must_use]
    pub fn to_save(&self, now: Timestamp) -> Save {
        let metadata = Metadata {
            last_played_at: now,
            ..self.metadata.clone()
        };

        self.state.to_save(metadata)
    }

    #[must_use]
    pub fn autosave_due(&self) -> bool {
        match self.config.autosave {
            Autosave::Seconds(secs) => self.since_last_save >= Duration::from_secs(secs.get()),
            Autosave::Off => false,
        }
    }

    /// Records that the game was just saved, so the autosave interval
    /// starts again.
    pub fn mark_saved(&mut self) {
        self.since_last_save = Duration::ZERO;
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Game,
        super::{
            config::{Autosave, Config},
            testing::{content_with, save_with},
        },
    };
    use std::{num::NonZeroU64, time::Duration};

    #[test]
    fn autosave_is_due_at_the_interval_and_resets_when_marked_saved() {
        let config = Config {
            autosave: Autosave::Seconds(NonZeroU64::new(30).unwrap()),
            ..Default::default()
        };
        let mut game = Game::new(config, content_with(""), save_with(0.0, &[], &[])).unwrap();

        game.tick(Duration::from_secs(29));
        assert!(!game.autosave_due());

        game.tick(Duration::from_secs(1));
        assert!(game.autosave_due());

        game.mark_saved();
        assert!(!game.autosave_due());
    }
}
