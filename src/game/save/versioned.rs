use super::{Save, v1};
use serde::{Serialize, Deserialize};

/// A [`Save`] tagged with the version of the format it was written in.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "version", content = "save")]
pub(super) enum Versioned {
    V1(v1::Save),
}

impl Versioned {
    pub fn latest(save: Save) -> Self {
        Self::V1(save)
    }

    /// Migrates the save to the latest version, one step at a time.
    /// 
    /// Each version converts into the next, so an old save passes through every
    /// version after it (v1 -> v2 -> v3).
    /// 
    /// Steps use [`Into`], so they cannot fail. If a step ever needs to reject
    /// data, switch it to [`TryFrom`] and make this return a [`Result`].
    pub fn into_latest(self) -> Save {
        match self {
            Self::V1(save) => return save,
        }
    }
}
