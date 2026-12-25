//! An object's shape as GeoJSON: what an audit rule and an extension's code read a drawing's objects as.

use kentos_commands::{Entity, Vec2};
use kentos_geometry_core::vec2::Vec2 as CoreVec2;
use serde_json::{Value, json};

fn core(p: Vec2) -> CoreVec2 {
    CoreVec2::new(p.x, p.y)
}

/// How far a chord of a tessellated arc may come from its arc, metres: a millimetre, below what a cadastral plan
/// draws. A parcel's curve of chord 30 m and bulge 0.3 (r = 27.25 m) is cut into 69 chords and its area comes 0.02 m²
/// short of the arc's 991.60 m²; the drawing's own 5° tessellation (`DEFAULT_STEP`) came 0.50 m² short (991.10 m²,
/// measured in the real window, 14 November 2026).
pub const CHORD_TOLERANCE: f64 = 1e-3;

/// A path's vertices with its arcs as chords within [`CHORD_TOLERANCE`] (`ops::derive::path_chords`, the shared
/// core's); `closed`: on round to its first vertex.
fn flattened(pts: &[Vec2], bulges: Option<&[f64]>, closed: bool) -> Vec<[f64; 2]> {
    let core: Vec<_> = pts.iter().map(|p| core(*p)).collect();
    let chords =
        kentos_geometry_core::ops::derive::path_chords(&core, bulges, closed, CHORD_TOLERANCE);
    let mut out: Vec<[f64; 2]> = chords.pts.iter().map(|p| [p.x, p.y]).collect();
    if closed && out.len() > 1 && out.first() != out.last() {
        let first = out[0];
        out.push(first);
    }
    out
}

/// An area's rings as GeoJSON writes them: its outline, then its holes, each closed.
fn rings(
    pts: &[Vec2],
    bulges: Option<&[f64]>,
    holes: Option<&Vec<kentos_commands::RingGeometry>>,
) -> Vec<Vec<[f64; 2]>> {
    let mut out = vec![flattened(pts, bulges, true)];
    for h in holes.into_iter().flatten() {
        out.push(flattened(&h.pts, h.bulges.as_deref(), true));
    }
    out
}

/// An object's shape as GeoJSON (RFC 7946's geometry, in the project's plane, metres), its arcs tessellated: what
/// Python's libraries read alike (`shapely.geometry.shape`, GeoPandas, `__geo_interface__`). A point, a line, an area
/// and their multi-part kinds, a circle as an area; none for a kind GeoJSON has no shape for.
pub fn geojson(e: &Entity) -> Value {
    match e {
        Entity::Point(p) => match p.parts.as_deref() {
            Some(parts) if !parts.is_empty() => json!({
                "type": "MultiPoint",
                "coordinates": std::iter::once([p.p.x, p.p.y])
                    .chain(parts.iter().map(|q| [q.p.x, q.p.y]))
                    .collect::<Vec<_>>(),
            }),
            _ => json!({ "type": "Point", "coordinates": [p.p.x, p.p.y] }),
        },
        Entity::Polyline(path) => {
            let first = flattened(&path.pts, path.bulges.as_deref(), path.closed);
            match path.parts.as_deref() {
                Some(parts) if !parts.is_empty() => json!({
                    "type": "MultiLineString",
                    "coordinates": std::iter::once(first)
                        .chain(parts.iter().map(|q| flattened(&q.pts, q.bulges.as_deref(), false)))
                        .collect::<Vec<_>>(),
                }),
                _ => json!({ "type": "LineString", "coordinates": first }),
            }
        }
        Entity::Polygon(path) => {
            let first = rings(&path.pts, path.bulges.as_deref(), path.holes.as_ref());
            match path.parts.as_deref() {
                Some(parts) if !parts.is_empty() => json!({
                    "type": "MultiPolygon",
                    "coordinates": std::iter::once(first)
                        .chain(parts.iter().map(|q| rings(&q.pts, q.bulges.as_deref(), q.holes.as_ref())))
                        .collect::<Vec<_>>(),
                }),
                _ => json!({ "type": "Polygon", "coordinates": first }),
            }
        }
        Entity::Circle(c) => {
            let chords = kentos_geometry_core::ops::derive::arc_chords(
                core(c.c),
                c.r,
                0.0,
                std::f64::consts::TAU,
                CHORD_TOLERANCE,
            );
            let mut ring: Vec<[f64; 2]> = chords.pts.iter().map(|p| [p.x, p.y]).collect();
            if ring.len() > 1 && ring.first() != ring.last() {
                let first = ring[0];
                ring.push(first);
            }
            json!({ "type": "Polygon", "coordinates": [ring] })
        }
        _ => Value::Null,
    }
}
