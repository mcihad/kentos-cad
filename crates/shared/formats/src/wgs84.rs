//! What the writers into WGS 84 share (GeoJSON, KML, GPX; docs/adr/0222): the system they write, the decimals of a
//! degree, the move of a geometry with its Zs, XML's escaped text and the objects WGS 84 does not reach, said by why.
//! Its own module, not KML's, so the GeoJSON and GPX writers build without the KML codec (docs/adr/8054 §11).

use std::sync::Arc;

use kentos_contracts::{BlockDefinition, Entity, Vec2};
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::crs::{Choice, Datum, System, Unreached, transform_in};

use crate::blocks::Placing;
use crate::export_geom::{GEOJSON, Geometry, geometry};
use crate::report::Report;

/// WGS 84 longitude and latitude: what the writers write, and what a [`Mover`] moves a vertex into.
pub const WGS84: System = System::Geographic {
    datum: Datum::Wgs84,
};

/// Decimals of a longitude or latitude (1e-10° is about 0.01 mm).
pub(crate) const DEGREE_DECIMALS: usize = 10;

/// What a writer's report calls the objects whose Zs it left out (`Zs::Dropped`); the note counts them.
pub const DROPPED_Z: &str = "Bırakılan Z";

/// A vertex with its Z moved into WGS 84 by the heights' way (docs/adr/9407 decision 33): the caller's, which knows
/// the project's heights and the grids (`crs_heights::move_point`); why not when it does not reach the vertex.
pub type Mover = Arc<dyn Fn(CoreVec2, f64) -> Result<(CoreVec2, f64), Unreached> + Send + Sync>;

/// What a writer into WGS 84 does with the objects' Zs (docs/adr/9407 decision 33).
#[derive(Clone, Default)]
pub enum Zs {
    /// Written as they are: their vertical datum is the format's, or it stays.
    #[default]
    Kept,
    /// Each vertex with a Z moved with it ([`Mover`]); one without by the plane's way.
    Moved(Mover),
    /// Left out: every position is written without one.
    Dropped,
}

/// How many of `entities` a writer into WGS 84 writes with a Z (docs/adr/9407 decision 33), an insert's by its
/// `blocks`: what a window asks the heights' rule about before it writes. The writers' own geometry decides, so a kind
/// they write without one (a curve, a hatch, a text) or leave out is not counted.
pub fn with_z(entities: &[Entity], blocks: &[BlockDefinition]) -> u32 {
    let placing = Placing::new(blocks);
    let mut said = Report::default();
    let n = entities
        .iter()
        .filter(|e| geometry(e, &placing, &mut said, &GEOJSON).is_some_and(|g| g.has_z()))
        .count();
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// The geometry moved into WGS 84 longitude and latitude from `from` with the project's datum `choices` (none: it is
/// in WGS 84 already, a WGS 84 project's), each vertex's Z the way `zs` says. On a vertex the move does not reach,
/// why; the geometry is then not written.
pub(crate) fn moved(
    g: &mut Geometry,
    from: Option<(&System, &[Choice])>,
    zs: &Zs,
) -> Result<(), Option<Unreached>> {
    let plane = |p: Vec2| match from {
        Some((system, choices)) => transform_in(system, &WGS84, CoreVec2::new(p.x, p.y), choices)
            .map(|t| Vec2 {
                x: t.point.x,
                y: t.point.y,
            }),
        None => Ok(p),
    };
    let mut why = None;
    let all = g.map(&mut |p, z| {
        let to = match (zs, z) {
            (Zs::Moved(m), Some(z)) => m(CoreVec2::new(p.x, p.y), z).map(|(q, h)| {
                // A WGS 84 project's position stays as it is: only its Z is turned.
                let q = if from.is_some() {
                    Vec2 { x: q.x, y: q.y }
                } else {
                    p
                };
                (q, Some(h))
            }),
            (Zs::Dropped, _) => plane(p).map(|q| (q, None)),
            (_, z) => plane(p).map(|q| (q, z)),
        };
        to.map_err(|u| why = Some(u)).ok()
    });
    if all { Ok(()) } else { Err(why) }
}

/// Text in an XML element or attribute (kentos-codec's one rule).
pub(crate) fn escape(t: &str, out: &mut String) {
    kentos_codec::xml::escape_into(t, out);
}

/// One more of `u` among the objects left out.
pub(crate) fn tally(list: &mut Vec<(Unreached, u32)>, u: Unreached) {
    match list.iter_mut().find(|(w, _)| *w == u) {
        Some((_, n)) => *n += 1,
        None => list.push((u, 1)),
    }
}

/// The objects one of whose vertices WGS 84 does not reach, said by why.
pub(crate) fn say_unreached(rep: &mut Report, mut list: Vec<(Unreached, u32)>) {
    list.sort_by_key(|(u, _)| u.as_str());
    for (u, n) in list {
        rep.skip_n(
            "Çevrilemeyen nesne",
            &format!(
                "bir köşesi WGS 84'e çevrilemedi ({}); yazılmadı",
                crate::reproject::why(u)
            ),
            0,
            n,
        );
    }
}
