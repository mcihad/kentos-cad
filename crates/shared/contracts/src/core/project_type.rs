//! What kind of work a project is: what the sheet profiles and the new project window offer by.

use serde::{Deserialize, Serialize};

/// What kind of work a project is. A label only.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ProjectType {
    /// General CAD work; also every project made before types existed.
    #[default]
    Cad,
    /// GIS work.
    Gis,
    /// A land readjustment under article 18 of the Zoning Law (18 uygulaması).
    LandReadjustment,
    /// A zoning plan (imar planı).
    ZoningPlan,
    /// Dividing and merging parcels (ifraz and tevhit).
    Subdivision,
    /// Road design.
    Road,
    /// Architecture.
    Architecture,
}

impl ProjectType {
    pub const ALL: [ProjectType; 7] = [
        Self::Cad,
        Self::Gis,
        Self::LandReadjustment,
        Self::ZoningPlan,
        Self::Subdivision,
        Self::Road,
        Self::Architecture,
    ];

    /// Its name in files.
    pub fn name(self) -> &'static str {
        match self {
            Self::Cad => "cad",
            Self::Gis => "gis",
            Self::LandReadjustment => "landReadjustment",
            Self::ZoningPlan => "zoningPlan",
            Self::Subdivision => "subdivision",
            Self::Road => "road",
            Self::Architecture => "architecture",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.name() == name)
    }
}
