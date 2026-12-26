//! The coordinate systems KentOS knows: the registry (fixtures/crs/v1/registry.json), in its order, its systems grouped
//! by datum. A project, a new project and a file's statement choose from it; setting a system is not a transformation
//! (CLAUDE.md §5).

use std::sync::OnceLock;

use kentos_geometry_core::{crs, geodesy::Tm};

/// A coordinate system of the registry.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    pub srid: u32,
    pub name: String,
    /// `projected` or `local` (SRID 0: no coordinate system, docs/adr/0165 §2).
    pub kind: String,
    /// `TUREF`, `ED50`, `WGS84`, or `LOCAL` for the local system.
    pub datum: String,
    /// `Transverse Mercator` or `UTM`; none for the local system.
    #[serde(default)]
    pub projection: Option<String>,
    #[serde(default)]
    pub false_easting: Option<f64>,
    #[serde(default)]
    pub false_northing: Option<f64>,
    /// None for the local system.
    #[serde(default)]
    pub ellipsoid: Option<String>,
    #[serde(default)]
    pub central_meridian: Option<f64>,
    #[serde(default)]
    pub scale_factor: Option<f64>,
    /// Where the system is meant for (“25.5°–28.5° D (3° dilim)”).
    #[serde(default)]
    pub area: Option<String>,
}

/// The registry's systems, their datums in the order they first appear.
pub fn systems() -> &'static [System] {
    static SYSTEMS: OnceLock<Vec<System>> = OnceLock::new();
    SYSTEMS.get_or_init(|| {
        #[derive(serde::Deserialize)]
        struct Registry {
            systems: Vec<System>,
        }
        let all = serde_json::from_str::<Registry>(include_str!(
            "../../../../fixtures/crs/v1/registry.json"
        ))
        .map(|r| r.systems)
        .unwrap_or_default();
        // The web's list: one group per datum, in the order the datums first come.
        let mut datums: Vec<&str> = Vec::new();
        for s in &all {
            if !datums.contains(&s.datum.as_str()) {
                datums.push(&s.datum);
            }
        }
        datums
            .iter()
            .flat_map(|d| all.iter().filter(move |s| s.datum == *d).cloned())
            .collect()
    })
}

pub fn system(srid: u32) -> Option<&'static System> {
    systems().iter().find(|s| s.srid == srid)
}

/// A datum as the lists name it.
pub fn datum_label(datum: &str) -> &str {
    match datum {
        "TUREF" => "TUREF (ITRF96)",
        "ED50" => "ED50",
        "WGS84" => "WGS 84",
        "LOCAL" => "Yerel",
        other => other,
    }
}

/// The local system's SRID: not an EPSG code; PostGIS reads 0 as “unknown” (docs/adr/0165 §2).
pub const LOCAL_SRID: u32 = 0;

/// A system as a sentence names it: “TUREF / TM36
/// (EPSG:5256)”, the local one “Yerel (koordinat sistemi yok)”.
pub fn title(s: &System) -> String {
    if s.is_local() {
        "Yerel (koordinat sistemi yok)".to_owned()
    } else {
        format!("{} (EPSG:{})", s.name, s.srid)
    }
}

/// A system's code as a value or a chip shows it:
/// “EPSG:5256”; the local one is no EPSG code: “SRID 0”.
pub fn code(s: &System) -> String {
    if s.is_local() {
        format!("SRID {}", s.srid)
    } else {
        format!("EPSG:{}", s.srid)
    }
}

impl System {
    /// Whether this is the local system: no coordinate system, coordinates bound to no place.
    pub fn is_local(&self) -> bool {
        self.kind == "local"
    }

    /// Its transverse Mercator projection with its ellipsoid (a TM3 or UTM
    /// zone); none for the local system.
    pub fn tm(&self) -> Option<Tm> {
        if !matches!(
            self.projection.as_deref(),
            Some("Transverse Mercator" | "UTM")
        ) {
            return None;
        }
        let (semi_major, inverse_flattening) = ellipsoid(self.ellipsoid.as_deref()?)?;
        Some(Tm {
            central_meridian: self.central_meridian?,
            scale_factor: self.scale_factor.unwrap_or(1.0),
            false_easting: self.false_easting.unwrap_or(0.0),
            false_northing: self.false_northing.unwrap_or(0.0),
            semi_major,
            inverse_flattening,
        })
    }

    /// The grid a drawing's points are read on (their latitude and longitude, true north); none for the local system.
    pub fn grid(&self) -> Option<crs::System> {
        Some(crs::System {
            tm: self.tm()?,
            latitude_of_origin: 0.0,
            plane: None,
        })
    }
}

/// An ellipsoid of the registry: semi-major axis (m) and inverse flattening.
pub fn ellipsoid(name: &str) -> Option<(f64, f64)> {
    match name {
        "GRS80" => Some((6_378_137.0, 298.257_222_101)),
        "WGS84" => Some((6_378_137.0, 298.257_223_563)),
        "International 1924" => Some((6_378_388.0, 297.0)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_projected_system_has_its_transverse_mercator() {
        assert!(system(0).expect("the local system").tm().is_none());
        assert_eq!(
            system(32636).expect("UTM 36N").tm().map(|t| t.scale_factor),
            Some(0.9996)
        );
        assert!(systems().iter().all(|s| s.is_local() || s.grid().is_some()));
    }
}
