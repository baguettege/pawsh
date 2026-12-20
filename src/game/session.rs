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
