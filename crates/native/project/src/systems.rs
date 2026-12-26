//! The project's coordinate system: the registry's by its SRID or a definition of the project's own (`customCrs`,
//! docs/adr/0168 §1), named, and as a drawing's points are read on it (their latitude and longitude, true north).

use kentos_contracts::{
    CrsDefinition, CrsPlane, CrsSystem, DatumRef, ProjectSettings, RegistryDatum, TmDefinition,
};
use kentos_geometry_core::crs as core;
use kentos_geometry_core::geodesy::Tm;

use crate::crs::{LOCAL_SRID, System, code, ellipsoid, system, title};

/// A coordinate system of the project's, named: one of the registry's, or a
/// definition of the project's own.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    /// “TUREF / TM30”, “Şantiye”.
    pub name: String,
    /// As a sentence names it: “TUREF / TM30 (EPSG:5254)”, “Şantiye (özel sistem)”.
    pub title: String,
    /// As a value or a chip shows it: “EPSG:5254”, “Özel sistem”.
    pub code: String,
    /// As points are read on it; none for a definition whose base is not a
    /// projected system of the registry.
    pub system: Option<core::System>,
}

impl Named {
    fn registry(s: &System) -> Self {
        Self {
            name: s.name.clone(),
            title: title(s),
            code: code(s),
            system: s.grid(),
        }
    }

    fn definition(d: &CrsDefinition) -> Self {
        Self {
            name: d.name.clone(),
            title: definition_title(d),
            code: DEFINITION_CODE.to_owned(),
            system: definition_system(d),
        }
    }
}

/// A definition as a sentence names it: “Şantiye (özel sistem)”.
pub fn definition_title(d: &CrsDefinition) -> String {
    format!("{} (özel sistem)", d.name)
}

/// A definition's code as a value or a chip shows it.
pub const DEFINITION_CODE: &str = "Özel sistem";

/// The project's own system: the registry's by its SRID, or its definition;
/// none for a project without one (SRID 0, docs/adr/0165 §2) and an SRID the
/// registry does not have.
pub fn own(settings: &ProjectSettings) -> Option<Named> {
    match (settings.srid, &settings.custom_crs) {
        (LOCAL_SRID, Some(d)) => Some(Named::definition(d)),
        (LOCAL_SRID, None) => None,
        (srid, _) => system(srid).map(Named::registry),
    }
}

/// The semi-major axis (m) and the inverse flattening of a definition's datum.
fn datum_ellipsoid(d: DatumRef<'_>) -> Option<(f64, f64)> {
    match d {
        DatumRef::Registry(RegistryDatum::Turef) => ellipsoid("GRS80"),
        DatumRef::Registry(RegistryDatum::Ed50) => ellipsoid("International 1924"),
        DatumRef::Registry(RegistryDatum::Wgs84) => ellipsoid("WGS84"),
        DatumRef::Custom(c) => Some((c.ellipsoid.semi_major, c.ellipsoid.inverse_flattening)),
    }
}

/// A definition's transverse Mercator as points are read on it.
fn grid(t: &TmDefinition) -> Option<core::System> {
    let (semi_major, inverse_flattening) = datum_ellipsoid(t.datum()?)?;
    Some(core::System {
        tm: Tm {
            central_meridian: t.central_meridian,
            scale_factor: t.scale_factor,
            false_easting: t.false_easting,
            false_northing: t.false_northing,
            semi_major,
            inverse_flattening,
        },
        latitude_of_origin: t.latitude_of_origin.unwrap_or(0.0),
        plane: None,
    })
}

/// A definition as points are read on it (docs/adr/0168 §1); none when a local system's base is not a projected system
/// of the registry or a transverse Mercator.
pub fn definition_system(d: &CrsDefinition) -> Option<core::System> {
    let l = match &d.system {
        CrsSystem::Tm(t) => return grid(t),
        CrsSystem::Local(l) => l,
    };
    let base = match (l.base.srid, &l.base.definition) {
        (Some(srid), None) => system(srid)?.grid()?,
        (None, Some(b)) => match &b.system {
            CrsSystem::Tm(t) => grid(t)?,
            CrsSystem::Local(_) => return None,
        },
        _ => return None,
    };
    Some(core::System {
        plane: Some(match l.plane {
            CrsPlane::Similarity {
                east,
                north,
                rotation,
                scale,
            } => core::Plane::Similarity {
                east,
                north,
                rotation,
                scale,
            },
            CrsPlane::Affine { a, b, c, d, e, f } => core::Plane::Affine { a, b, c, d, e, f },
        }),
        ..base
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn settings(more: Value) -> ProjectSettings {
        let mut all = json!({"srid": 0, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "grad",
            "plotScale": 1000});
        for (k, v) in more.as_object().expect("an object") {
            all[k] = v.clone();
        }
        serde_json::from_value(all).expect("settings")
    }

    /// The names of docs/adr/0168 §1: a registry system with its code, a definition as the project's own, a local
    /// project without one.
    #[test]
    fn a_project_s_system_is_the_registry_s_or_its_own() {
        let tm36 = own(&settings(json!({"srid": 5256}))).expect("TM36");
        assert_eq!(
            (tm36.name.as_str(), tm36.title.as_str(), tm36.code.as_str()),
            ("TUREF / TM36", "TUREF / TM36 (EPSG:5256)", "EPSG:5256")
        );
        assert_eq!(tm36.system, system(5256).and_then(System::grid));
        assert_eq!(own(&settings(json!({}))), None);
        assert_eq!(own(&settings(json!({"srid": 9999}))), None);

        let tm = json!({"kind": "tm", "datum": "ED50", "latitudeOfOrigin": 39.0, "centralMeridian": 33.0,
            "scaleFactor": 0.99998, "falseEasting": 200000.0, "falseNorthing": 100000.0});
        let site = own(&settings(
            json!({"customCrs": {"name": "Şantiye", "system": tm}}),
        ))
        .expect("the project's own");
        assert_eq!(
            (site.name.as_str(), site.title.as_str(), site.code.as_str()),
            ("Şantiye", "Şantiye (özel sistem)", "Özel sistem")
        );
        let s = site.system.expect("a grid");
        assert_eq!((s.latitude_of_origin, s.tm.semi_major), (39.0, 6_378_388.0));
        assert_eq!(s.plane, None);
    }

    /// A local plane's points are read on its base: the registry's system by its code or a definition; not another
    /// local plane, nor the registry's local system.
    #[test]
    fn a_local_plane_lies_on_its_base() {
        let plane = json!({"kind": "similarity", "east": 1.0, "north": 2.0, "rotation": 12.5, "scale": 1.0});
        let local = |base: Value| json!({"kind": "local", "base": base, "plane": plane});
        let read = |system: Value| {
            own(&settings(
                json!({"customCrs": {"name": "Şantiye", "system": system}}),
            ))
            .expect("the project's own")
            .system
        };
        let on_tm33 = read(local(json!({"srid": 5255}))).expect("on TM33");
        assert_eq!(Some(on_tm33.tm), system(5255).and_then(System::tm));
        assert!(
            matches!(on_tm33.plane, Some(core::Plane::Similarity { rotation, .. }) if rotation == 12.5)
        );
        let own_datum = json!({"kind": "tm", "customDatum": {"name": "Eski", "ellipsoid": {"name": "Bessel 1841",
            "semiMajor": 6377397.155, "inverseFlattening": 299.1528128}}, "centralMeridian": 33.0, "scaleFactor": 1.0,
            "falseEasting": 500000.0, "falseNorthing": 0.0});
        let on_own = read(local(
            json!({"definition": {"name": "Taban", "system": own_datum}}),
        ))
        .expect("on a definition");
        assert_eq!(on_own.tm.semi_major, 6_377_397.155);
        assert_eq!(read(local(json!({"srid": 0}))), None);
        let nested = local(json!({"srid": 5255}));
        assert_eq!(
            read(local(
                json!({"definition": {"name": "Taban", "system": nested}})
            )),
            None
        );
    }
}
