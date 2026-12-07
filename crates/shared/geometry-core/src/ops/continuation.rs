//! Sürdür (docs/adr/0173 §4): a line or an open polyline continued from one of its ends by a
//! drawn path. The drawn path starts at that end. From the last end its
//! points follow the object's; from the first they go before them turned
//! (their order and their arcs' sides reversed), so the object keeps its
//! direction. A line becomes a polyline. The object's vertices keep their Zs; a drawn point takes the drawn path's Z
//! there, none when it has none (the tool gives it Z ile çiz's, docs/adr/9407 decision 48), so a path with Zs misses
//! it then (§3). An XY object stays XY. The independent reference is `scripts/fixtures/reshape_cases.py`.

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{Entity, Shape};
use crate::geom::bulge::{bulge_at, clean_bulge_coords, segment_tangent};
use crate::op;
use crate::vec2::Vec2;
use kentos_num::hypot;

/// A drawn point this near the previous one is the same point.
const SAME: f64 = kentos_num::tol::SAME_PLACE.metres();

/// A path's two ends and the directions out of them: from the first
/// backwards, from the last onwards (along an end arc's tangent).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ends {
    pub first: Vec2,
    pub last: Vec2,
    /// None on an end segment of no length.
    pub out_first: Option<Vec2>,
    pub out_last: Option<Vec2>,
}

crate::json_struct!(Ends {
    first,
    last,
    out_first => "outFirst",
    out_last => "outLast"
});

/// A line's or an open polyline's vertices, each with its Z, and one bulge per vertex.
fn path_of(e: &Shape) -> Option<(Coords, Vec<f64>)> {
    match e {
        Shape::Line { a, b, za, zb } => Some((Coords::ends(*a, *b, *za, *zb), vec![0.0, 0.0])),
        // One part: a multi-part polyline is not continued (docs/adr/0174 §3); a closed one has
        // no free end (docs/adr/0258 §1).
        Shape::Polyline {
            pts,
            bulges,
            holes: None,
            parts,
            closed: false,
            ..
        } if pts.len() >= 2 && parts.as_ref().is_none_or(Vec::is_empty) => {
            let b = (0..pts.len())
                .map(|i| bulge_at(bulges.as_deref(), i))
                .collect();
            Some((pts.clone(), b))
        }
        _ => None,
    }
}

/// A unit direction, none for a segment of no length.
fn unit(v: Vec2, a: Vec2, b: Vec2) -> Option<Vec2> {
    (hypot(b.x - a.x, b.y - a.y) > SAME).then_some(v)
}

/// The ends of a line or an open polyline and the directions out of them;
/// none for any other object.
pub fn path_ends(e: &Shape) -> Option<Ends> {
    let (pts, b) = path_of(e)?;
    let n = pts.len();
    let onwards = segment_tangent(pts[n - 2], pts[n - 1], b[n - 2], true);
    let into = segment_tangent(pts[0], pts[1], b[0], false);
    Some(Ends {
        first: pts[0],
        last: pts[n - 1],
        out_first: unit(Vec2::new(-into.x, -into.y), pts[0], pts[1]),
        out_last: unit(onwards, pts[n - 2], pts[n - 1]),
    })
}

/// The object continued from its first end (`from_first`) or its last by
/// the drawn path `drawn` (its first point the end itself, its points with their Zs when it has them), with one bulge
/// per drawn segment. None when the object is no line or open polyline, or
/// nothing is drawn beyond the end.
pub fn continue_path(e: &Shape, from_first: bool, drawn: &Coords, bulges: &[f64]) -> Option<Shape> {
    let (pts, b) = path_of(e)?;
    let n0 = pts.len();
    let k = drawn.len().checked_sub(1).filter(|&k| k > 0)?;
    let seg = |i: usize| bulges.get(i).copied().unwrap_or(0.0);
    let (all, all_b) = if from_first {
        // The drawn path turned: its last point first; segment i runs from
        // drawn[k − i] to drawn[k − i − 1], drawn segment k − 1 − i turned.
        let mut all = Coords::begin(pts.z(), k + n0);
        for (p, z) in drawn.with_z().skip(1).collect::<Vec<_>>().into_iter().rev() {
            all.push(p, z);
        }
        let mut all_b: Vec<f64> = (0..k).map(|i| -seg(k - 1 - i)).collect();
        for (p, z) in pts.with_z() {
            all.push(p, z);
        }
        all_b.extend(b);
        (all, all_b)
    } else {
        // The last vertex's bulge is the first drawn segment's.
        let n = pts.len();
        let mut all = pts;
        let mut all_b = b;
        all_b[n - 1] = seg(0);
        for (p, z) in drawn.with_z().skip(1) {
            all.push(p, z);
        }
        all_b.extend((1..k).map(seg));
        all_b.push(0.0);
        (all, all_b)
    };
    let (pts, bulges) = clean_bulge_coords(&all, Some(&all_b), false, SAME);
    (pts.len() > n0).then_some(Shape::Polyline {
        pts,
        bulges,
        holes: None,
        parts: None,
        closed: false,
        widths: None,
    })
}

pub(crate) static OPS: &[Op] = &[
    op!("pathEnds", |e: Entity| path_ends(&e.shape)),
    op!("continuePath", |e: Entity,
                         from_first: bool,
                         drawn: Vec<Vec2>,
                         bulges: Vec<f64>| {
        continue_path(&e.shape, from_first, &Coords::plane(drawn), &bulges).map(Entity::new)
    }),
];
