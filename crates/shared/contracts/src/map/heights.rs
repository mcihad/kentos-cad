//! What a project's elevations rest on (docs/adr/0519 §1): whether they are ellipsoidal or orthometric heights and the
//! vertical system, kept with the project's settings (`heights`) and written into an IFC file's projected coordinate
//! system as its vertical datum (docs/adr/0721 §3). The vertical systems are [`VERTICAL_SYSTEMS`], from EPSG's registry.

use serde::{Deserialize, Serialize};

/// What a drawing's elevations are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum HeightKind {
    /// Heights above the horizontal datum's ellipsoid (a GNSS receiver's).
    Ellipsoidal,
    /// Heights above a geoid or a mean sea level (levelling's).
    Orthometric,
    /// Not said: what `cad.settings.set` takes to forget the project's. A project never keeps it (its settings leave `heights` out instead).
    Unknown,
}

/// What a drawing's elevations rest on: their kind, and for orthometric heights the vertical system (one of
/// [`VERTICAL_SYSTEMS`] by its EPSG code). An ellipsoidal height names none: its ellipsoid is the horizontal system's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HeightReference {
    pub kind: HeightKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub vertical_srid: Option<u32>,
}

/// A vertical system of EPSG's registry: its code, its name and its datum (what its heights are
/// measured from).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VerticalSystem {
    pub srid: u32,
    pub name: &'static str,
    pub datum: &'static str,
}

/// The vertical systems a project may name, as EPSG's registry has them.
pub const VERTICAL_SYSTEMS: &[VerticalSystem] = &[
    VerticalSystem {
        srid: 5775,
        name: "Antalya height",
        datum: "Antalya",
    },
    VerticalSystem {
        srid: 3855,
        name: "EGM2008 height",
        datum: "EGM2008 geoid",
    },
    VerticalSystem {
        srid: 5773,
        name: "EGM96 height",
        datum: "EGM96 geoid",
    },
    VerticalSystem {
        srid: 5714,
        name: "MSL height",
        datum: "Mean Sea Level",
    },
    VerticalSystem {
        srid: 8050,
        name: "MSL height (ft)",
        datum: "Mean Sea Level",
    },
    VerticalSystem {
        srid: 5735,
        name: "Black Sea height",
        datum: "Black Sea",
    },
];

/// The vertical system of an EPSG code, if KentOS knows it.
pub fn vertical_system(srid: u32) -> Option<&'static VerticalSystem> {
    VERTICAL_SYSTEMS.iter().find(|v| v.srid == srid)
}

impl HeightReference {
    /// What is wrong with the reference, or none; the path names the field.
    pub fn problem(&self) -> Option<(&'static str, String)> {
        if self.kind != HeightKind::Orthometric && self.vertical_srid.is_some() {
            return Some((
                "kind",
                "düşey sistem yalnız ortometrik yüksekliğin olur; elipsoit yüksekliğinin elipsoidi yatay sistemindir".into(),
            ));
        }
        if let Some(srid) = self.vertical_srid
            && vertical_system(srid).is_none()
        {
            return Some((
                "verticalSrid",
                format!(
                    "EPSG:{srid} KentOS'un bildiği düşey sistemlerden değil (Antalya, EGM2008, EGM96, MSL, Karadeniz)"
                ),
            ));
        }
        None
    }

    /// The vertical system it names.
    pub fn vertical(&self) -> Option<&'static VerticalSystem> {
        self.vertical_srid.and_then(vertical_system)
    }
}
