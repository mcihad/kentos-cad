//! What Mesafe ölç and Alan hesapla take in a geographic project: its drawing is in degrees, so a length and an area are
//! measured on its system's ellipsoid; and a height as the forms write it.

use kentos_commands::ProjectSettings;
use kentos_geometry_core::crs::ground::ground_measures;
use kentos_geometry_core::crs::measure::Ring;
use kentos_geometry_core::display::fixed;
use kentos_project::systems;

/// Said in place of the measure when a point is beyond the project's system.
pub const UNREACHED: &str = "Elipsoit üstünde: ölçülen yerin bir noktası projenin sisteminin ulaştığı yerin dışında; değer yazılmadı.";

/// A height as the form writes it: the display rule's four decimals without
/// trailing zeros or a bare point.
pub fn trimmed(v: f64) -> String {
    let s = fixed(v, 4);
    let s = if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s.as_str()
    };
    if s.is_empty() || s == "-0" {
        "0".to_owned()
    } else {
        s.to_owned()
    }
}

/// What a geographic project measures: its drawing is in degrees of latitude and longitude, so a length
/// and an area are taken on its system's ellipsoid (the geodesics between the vertices, GeographicLib's polygon) and
/// written in metres and square metres; none in a projected project or one without a system. `Err` when a point is
/// beyond the system.
pub fn on_geographic_ellipsoid(
    settings: &ProjectSettings,
    rings: &[Ring],
    closed: bool,
) -> Option<Result<(f64, Option<f64>), ()>> {
    let system = systems::own(settings).and_then(|n| n.system)?;
    if !matches!(system, kentos_geometry_core::crs::System::Geographic { .. }) {
        return None;
    }
    Some(
        ground_measures(&system, rings, closed, None)
            .map(|m| (m.ellipsoid_length, m.ellipsoid_area))
            .map_err(|_| ()),
    )
}

/// The project's own system when it is geographic: its drawing in degrees.
pub fn geographic_system(settings: &ProjectSettings) -> Option<kentos_geometry_core::crs::System> {
    systems::own(settings)
        .and_then(|n| n.system)
        .filter(|s| matches!(s, kentos_geometry_core::crs::System::Geographic { .. }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_height_is_written_as_the_form_writes_it() {
        assert_eq!(trimmed(850.0), "850");
        assert_eq!(trimmed(850.25), "850.25");
        assert_eq!(trimmed(-27.123456), "-27.1235");
        assert_eq!(trimmed(-0.0), "0");
    }
}
