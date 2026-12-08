//! A new object's Zs from its input's points (docs/adr/9407 §1, decision 35). The drawing commands
//! (`cad.line.create`, `cad.polyline.create`, `cad.polygon.create`) take each point as `{x, y, z?}`. A new object is XY
//! or XYZ: every point has a finite Z or none has one. A point whose `z` is null, or a list some of whose points have a
//! `z` and some none, is the input's mistake (`invalid_input`); no Z is made up and none is dropped.

use kentos_commands::{Coord, RingGeometry, Vec2};

use crate::checks::{self, Stop, error};
use crate::codes;

/// A list's places and, when its points have Zs, theirs (one per place).
pub(crate) type Placed = (Vec<Vec2>, Option<Vec<Option<f64>>>);

/// Each point's coordinates finite, in order: x, y, then z (`whose(i)` names the point in the message, `at(i)` is its
/// path, `z_at(i)` its Z's: `pts[1].z`).
pub(crate) fn finite(
    pts: &[Coord],
    whose: impl Fn(usize) -> String,
    at: impl Fn(usize) -> String,
    z_at: impl Fn(usize) -> String,
) -> Result<(), Stop> {
    for (i, c) in pts.iter().enumerate() {
        for (axis, value) in [("x", c.x), ("y", c.y)] {
            if !value.is_finite() {
                return Err(checks::not_finite(
                    &whose(i),
                    axis,
                    format!("{}.{axis}", at(i)),
                ));
            }
        }
        if c.z.flatten().is_some_and(|z| !z.is_finite()) {
            return Err(checks::not_finite(&whose(i), "z", z_at(i)));
        }
    }
    Ok(())
}

/// The list's places and Zs once every point has a `z` or none has: its first point says which. A null `z` and a point
/// that differs are refused at that point's Z (`z_at(i)`).
pub(crate) fn placed(
    pts: &[Coord],
    whose: impl Fn(usize) -> String,
    z_at: impl Fn(usize) -> String,
) -> Result<Placed, Stop> {
    let with = pts.first().is_some_and(|c| c.z.is_some());
    for (i, c) in pts.iter().enumerate() {
        let message = match c.z {
            Some(None) => format!(
                "{} z'si boş (null). Yeni nesnenin noktası Z'siz olamaz: Z'li nesnede her nokta sonlu bir z taşır. \
                 Z'yi verin ya da bütün noktaların z'sini kaldırın.",
                whose(i)
            ),
            Some(Some(_)) if !with => mixed(&whose(i), "var", "yok"),
            None if with => mixed(&whose(i), "yok", "var"),
            _ => continue,
        };
        return Err(Stop::failed(error(
            codes::INVALID_INPUT,
            message,
            Some(z_at(i)),
        )));
    }
    Ok(split(pts))
}

/// A checked list's places and Zs ([`placed`] passed): its first point says whether it has Zs.
pub(crate) fn split(pts: &[Coord]) -> Placed {
    let places = pts.iter().map(Coord::place).collect();
    let with = pts.first().is_some_and(|c| c.z.is_some());
    let zs = with.then(|| pts.iter().map(|c| c.z.flatten()).collect());
    (places, zs)
}

fn mixed(whose: &str, this: &str, first: &str) -> String {
    format!(
        "{whose} z'si {this}, ilk noktanınki {first}: yeni nesnenin ya her noktası z taşır ya hiçbiri. Eksik z'leri \
         verin ya da hepsini kaldırın."
    )
}

/// A hole's Zs one for each corner, where it has them: `h` is its index. On the wire a corner's Z is in its point, so
/// only the old form (its Zs beside them, `zs`) can give another count; refused there.
pub(crate) fn ring_count(ring: &RingGeometry, h: usize) -> Result<(), Stop> {
    let Some(zs) = &ring.zs else {
        return Ok(());
    };
    if zs.len() == ring.pts.len() {
        return Ok(());
    }
    Err(Stop::failed(error(
        codes::INVALID_INPUT,
        format!(
            "{}. deliğin {} köşesi için {} z verildi: her köşeye bir z verin.",
            h + 1,
            ring.pts.len(),
            zs.len()
        ),
        Some(format!("holes[{h}].zs")),
    )))
}

/// A hole's points as the input gives them: its places with its Zs ([`ring_count`] checked). A corner without a Z in a
/// list with Zs, null or not given (the command reads a hole as given, docs/adr/9407 decision 52), is one without a
/// `z`: refused as the outer ring's corner that has none, at its own path.
pub(crate) fn ring_coords(ring: &RingGeometry) -> Vec<Coord> {
    ring.pts
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let z = ring
                .zs
                .as_ref()
                .and_then(|zs| zs.get(i).copied().flatten())
                .map(Some);
            Coord::at(*p, z)
        })
        .collect()
}

/// An area's holes of its outer ring's dimension (`with`: its corners have Zs): a hole that is not is refused at its
/// `pts`.
pub(crate) fn holes_alike(holes: &[RingGeometry], with: bool) -> Result<(), Stop> {
    for (h, hole) in holes.iter().enumerate() {
        if hole.zs.is_some() != with {
            let (this, outer) = if with { ("yok", "var") } else { ("var", "yok") };
            return Err(Stop::failed(error(
                codes::INVALID_INPUT,
                format!(
                    "{}. deliğin z'si {this}, dış halkanınki {outer}: alanın delikleri dış halkayla aynı boyuttadır. \
                     Deliğe de z verin ya da hepsini kaldırın.",
                    h + 1
                ),
                Some(format!("holes[{h}].pts")),
            )));
        }
    }
    Ok(())
}
