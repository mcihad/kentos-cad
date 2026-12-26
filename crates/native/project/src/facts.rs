//! The project's coordinate facts in words: the datum, the ellipsoid, the
//! projection with its central meridian and scale factor, what the heights are and the EPSG code. A sheet's texts read them from here (`@datum`, `@elipsoit`, `@projeksiyon`,
//! `@kot_sistemi`, `@epsg_kodu`), so a title block says what the project is and never what
//! someone typed once. The project's variables
//! (`crate::variables`) keep their own built-ins; these are the sheets'.
//!
//! A registry system gives every one; a project's own definition gives its name (`@koordinat_sistemi`) only, the rest
//! none (not guessed). A project without a system has none.

use kentos_contracts::{HeightKind, ProjectSettings};

use crate::crs::{LOCAL_SRID, datum_label, system};

/// The facts; an empty text or none where the project does not say it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CoordinateFacts {
    pub datum: String,
    pub ellipsoid: String,
    pub projection: String,
    pub heights: String,
    /// “EPSG:5256” for a registry system.
    pub epsg: String,
}

/// A number as a sheet writes it: no trailing zeros, a decimal comma (36 → “36”, 0.9996 → “0,9996”).
fn plain(v: f64) -> String {
    kentos_num::text::comma_trimmed(v, 10)
}

/// The project's coordinate facts.
pub fn coordinate_facts(settings: &ProjectSettings) -> CoordinateFacts {
    let mut out = CoordinateFacts::default();
    if let Some(s) = (settings.srid != LOCAL_SRID)
        .then(|| system(settings.srid))
        .flatten()
    {
        out.datum = datum_label(&s.datum).to_owned();
        out.ellipsoid = s.ellipsoid.clone().unwrap_or_default();
        out.epsg = format!("EPSG:{}", s.srid);
        if let Some(p) = &s.projection {
            let mut words = vec![p.clone()];
            if let Some(m) = s.central_meridian {
                words.push(format!("DOM {}°", plain(m)));
            }
            if let Some(k) = s.scale_factor {
                words.push(format!("ölçek katsayısı {}", plain(k)));
            }
            out.projection = words.join(", ");
        }
    }
    if let Some(h) = &settings.heights {
        let kind = match h.kind {
            HeightKind::Ellipsoidal => Some("Elipsoit yüksekliği"),
            HeightKind::Orthometric => Some("Ortometrik yükseklik"),
            HeightKind::Unknown => None,
        };
        if let Some(kind) = kind {
            out.heights = match h.vertical() {
                Some(v) => format!("{kind} ({})", v.name),
                None => kind.to_owned(),
            };
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use kentos_contracts::HeightReference;

    fn settings(srid: u32) -> ProjectSettings {
        serde_json::from_value(serde_json::json!({
            "srid": srid, "lengthDecimals": 3, "areaDecimals": 2, "areaUnit": "m2", "angleUnit": "deg",
            "plotScale": 1000.0
        }))
        .expect("settings")
    }

    /// TUREF / TM36 (EPSG:5256) by EPSG's own record: the TUREF datum (ITRF96), GRS 1980, Transverse Mercator with
    /// its natural origin at 36° E and a scale factor of 1.
    #[test]
    fn turef_tm36_by_its_epsg_record() {
        let f = coordinate_facts(&settings(5256));
        assert_eq!(f.datum, "TUREF (ITRF96)");
        // EPSG's ellipsoid 7019, “GRS 1980”, as the registry names it.
        assert_eq!(f.ellipsoid, "GRS80");
        assert_eq!(
            f.projection,
            "Transverse Mercator, DOM 36°, ölçek katsayısı 1"
        );
        assert_eq!(f.epsg, "EPSG:5256");
        assert_eq!(f.heights, "");
    }

    /// ED50 / UTM zone 36N (EPSG:23036): central meridian 33° E, scale factor 0.9996, International 1924.
    #[test]
    fn ed50_utm_36_by_its_epsg_record() {
        let f = coordinate_facts(&settings(23036));
        assert_eq!(f.datum, "ED50");
        assert!(
            f.ellipsoid.contains("1924") || f.ellipsoid.contains("International"),
            "{}",
            f.ellipsoid
        );
        assert!(
            f.projection.ends_with("DOM 33°, ölçek katsayısı 0,9996"),
            "{}",
            f.projection
        );
    }

    #[test]
    fn the_heights_name_their_vertical_system() {
        let mut s = settings(5256);
        s.heights = Some(HeightReference {
            kind: HeightKind::Orthometric,
            vertical_srid: Some(5775),
        });
        assert_eq!(
            coordinate_facts(&s).heights,
            "Ortometrik yükseklik (Antalya height)"
        );
    }

    #[test]
    fn a_local_project_says_none() {
        assert_eq!(
            coordinate_facts(&settings(LOCAL_SRID)),
            CoordinateFacts::default()
        );
    }
}
