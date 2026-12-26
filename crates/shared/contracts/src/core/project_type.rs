//! What kind of work a project is: what the sheet profiles and the new project window offer by.

use serde::{Deserialize, Serialize};

/// What kind of work a project is. A label only.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ProjectType {
    /// General CAD work.
    #[default]
    Cad,
    /// Architecture.
    Architecture,
}

impl ProjectType {
    pub const ALL: [ProjectType; 2] = [Self::Cad, Self::Architecture];

    /// Its name in files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cad => "cad",
            Self::Architecture => "architecture",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.name() == name)
    }
}
