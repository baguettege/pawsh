mod versioned;
mod info;
mod v1;

// This must only export the latest version.
pub(crate) use self::v1::{Save, Metadata};

use self::versioned::Versioned;
use crate::fs::{self, ReadError, WriteError};
use std::path::Path;

impl Save {
    /// Loads a [`Save`] from the JSON file at `path`, migrating it to the latest version.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ReadError> {
        Ok(fs::read_json::<_, Versioned>(path)?.into_latest())
    }

    /// Writes the save to `path`.
    pub fn write(&self, path: impl AsRef<Path>) -> Result<(), WriteError> {
        // Saves are small, so cloning is cheaper than maintaining a borrowed twin of `Versioned`.
        let versioned = Versioned::latest(self.clone());
        fs::write_json(path, &versioned)
    }
}
