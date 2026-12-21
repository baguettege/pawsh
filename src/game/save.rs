mod versioned;
mod v1;

// This must only export the latest version.
pub(crate) use self::v1::Save;
#[allow(unused_imports, reason = "part of the latest-version API even when unused")]
pub(crate) use self::v1::Metadata;

use self::versioned::Versioned;
use super::{view::{Layout, View}, paws::Notation};
use crate::fs::{self, ReadError, WriteError};
use std::path::Path;
use jiff::tz::TimeZone;

impl Save {
    /// Loads a [`Save`] from the JSON file at `path`, migrating it to the latest version.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ReadError> {
        Ok(fs::file::read_json::<_, Versioned>(path)?.into_latest())
    }

    /// Writes the save to `path`.
    pub fn write(&self, path: impl AsRef<Path>) -> Result<(), WriteError> {
        // Saves are small, so cloning is cheaper than maintaining a borrowed twin of `Versioned`.
        let versioned = Versioned::latest(self.clone());
        fs::file::write_json(path, &versioned)
    }
}

impl View for Save {
    fn view(&self, notation: Notation) -> Layout {
        const TIME_FORMAT: &str = "%B %-d %Y at %H:%M:%S";

        let metadata = &self.metadata;
        let tz = TimeZone::system();

        let created_at = metadata
            .created_at
            .to_zoned_datetime(tz.clone())
            .strftime(TIME_FORMAT);
        let last_played_at = metadata
            .last_played_at
            .to_zoned_datetime(tz)
            .strftime(TIME_FORMAT);

        let helpers = self
            .helpers
            .iter()
            .map(|(helper, owned)| format!("{owned} × {helper}"));

        Layout::new(&metadata.name)
            .row("created", [created_at])
            .row("last played", [last_played_at])
            .row("paws", [self.paws.display(notation)])
            .row("helpers", helpers)
            .row("upgrades", &self.upgrades)
    }
}

#[cfg(test)]
mod tests {
    use crate::decimal::Decimal;
    use super::{Save, Metadata, super::paws::Paws};
    use std::{path::Path, num::NonZeroU32};

    fn sample_save() -> Save {
        Save {
            metadata: Metadata {
                name: "my-save".parse().unwrap(),
                created_at: "2026-01-01T00:00:00Z".parse().unwrap(),
                last_played_at: "2026-01-02T00:00:00Z".parse().unwrap(),
            },
            paws: Paws { amount: Decimal::from_f64(12.42) },
            helpers: [("pawsh:kitten".parse().unwrap(), NonZeroU32::new(3).unwrap())].into(),
            upgrades: ["pawsh:warmer-paws".parse().unwrap()].into(),
        }
    }

    #[test]
    fn write_then_load_round_trips() {
        let save = sample_save();

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("save.json");

        save.write(&path).unwrap();
        assert_eq!(Save::load(&path).unwrap(), save);
    }

    #[test]
    fn old_saves_still_load() {
        let expected = sample_save();
        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");

        let mut count = 0usize;

        for entry in std::fs::read_dir(&fixtures).unwrap() {
            let path = entry.unwrap().path();

            let save = Save::load(&path)
                .unwrap_or_else(|e| panic!("failed to load fixture {}: {e}", path.display()));
            assert_eq!(save, expected, "fixture {} decoded to a different save", path.display());

            count += 1;
        }

        assert!(count > 0, "no fixtures found in {}", fixtures.display());
    }
}
