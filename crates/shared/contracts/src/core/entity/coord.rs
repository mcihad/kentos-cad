//! The contract's point with its Z (docs/adr/9407 §5 and decision 16, plan/geometri.md GM-26): `{x, y, z?}`, the wire
//! type `Coord`.
//!
//! An object's elevations are in its points. A list of points is one: a path's vertices (a hole's and a part's each
//! their own), a line's or a dimension's two points, a point's place with a multi-point's other points.
//!
//! - A list with a Z gives every one of its points a `z`: a number, or null for a point without one (data written
//!   before docs/adr/9407, §6; in a geometry an edit writes, none on purpose).
//! - A list without any gives none, so an XY object's points are `{x, y}` as before.
//! - A list in which some points have a `z` and some none is refused ([`MIXED`]): a point without a Z in a list with
//!   Zs says so with null.
//!
//! In memory the objects keep their places and their Zs side by side (`pts` and `zs`, `a`/`b` and `za`/`zb`, `p` and
//! `z`): the code that reads them is as it was, only the wire changes (`wire.rs`).
//!
//! The old fields (`zs`, `za`, `zb`, a point's and a multi-point's `z`) are read and turned, never written. A list
//! whose point has its own `z` beside an old field is refused ([`TWICE`]): the two could say different things.

use std::fmt;

use serde::de::{self, SeqAccess, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
#[cfg(feature = "ts")]
use ts_rs::TS;

use super::Vec2;

/// A list's places and their Zs, side by side as the objects keep them: one Z per place (none a place without), or no
/// Zs for a list without any.
type Placed = (Vec<Vec2>, Option<Vec<Option<f64>>>);

/// A point as the contract writes it: x east (Y, sağa), y north (X, yukarı), z up, in the project's units (m).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Coord {
    pub x: f64,
    pub y: f64,
    /// The elevation (Z), m. Absent: its list of points has no Zs. Null: this point has none while its list's others
    /// have (data written before docs/adr/9407, §6); in a geometry an edit writes, none on purpose.
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "ts", ts(optional, as = "Option<Option<f64>>"))]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<f64>", extend("x-unit" = "elevation"))
    )]
    pub z: Option<Option<f64>>,
}

impl Coord {
    /// A place with its Z as its list writes it: `None` no `z`, `Some(None)` null.
    pub fn at(p: Vec2, z: Option<Option<f64>>) -> Coord {
        Coord { x: p.x, y: p.y, z }
    }

    pub fn place(&self) -> Vec2 {
        Vec2 {
            x: self.x,
            y: self.y,
        }
    }
}

/// A place without a Z: a point of a list without any.
impl From<Vec2> for Coord {
    fn from(p: Vec2) -> Coord {
        Coord::at(p, None)
    }
}

/// The words of a list whose points' Zs are given twice.
pub const TWICE: &str = "Bir noktanın kotu iki kez verildi: noktanın z'si ile eski alan (zs, za, zb ya da \
                                noktanın ayrı z'si) birlikte. Kotu yalnız noktaların z'siyle verin.";

/// The words of a list in which some points have a Z and some none.
pub const MIXED: &str = "Bir nokta listesinin bazı noktalarında z var, bazılarında yok. Z'li listede her nokta \
                                z taşır, Z'si olmayan nokta z: null ile; Z'siz listede hiçbiri taşımaz.";

/// A path's points as the contract writes them, from its places and its Zs, borrowed: each point takes its vertex's Z
/// when the path has Zs (null for a vertex without one), none when it has none. Zs that are not one per vertex are no
/// path's (docs/adr/9407 decision 6): the path is written without, never as a list some of whose points have a `z`.
pub(crate) struct CoordsOut<'a> {
    pts: &'a [Vec2],
    zs: Option<&'a [Option<f64>]>,
}

impl<'a> CoordsOut<'a> {
    pub(crate) fn of(pts: &'a [Vec2], zs: &'a Option<Vec<Option<f64>>>) -> CoordsOut<'a> {
        CoordsOut {
            pts,
            zs: zs.as_deref().filter(|zs| zs.len() == pts.len()),
        }
    }
}

impl Serialize for CoordsOut<'_> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(self.pts.len()))?;
        for (i, p) in self.pts.iter().enumerate() {
            seq.serialize_element(&Coord::at(*p, self.zs.map(|zs| zs[i])))?;
        }
        seq.end()
    }
}

/// A list of points as the contract reads it: its places and, when its points have Zs, theirs (null a point without).
/// Its first point says which: a later point that says otherwise is [`MIXED`].
pub(crate) struct Points {
    pts: Vec<Vec2>,
    zs: Option<Vec<Option<f64>>>,
}

impl Points {
    /// Its places and Zs: its own, or the old `zs` when none of its points has one; both are [`TWICE`].
    pub(crate) fn with_old(self, old: Option<Vec<Option<f64>>>) -> Result<Placed, &'static str> {
        match (self.zs, old) {
            (Some(_), Some(_)) => Err(TWICE),
            (Some(zs), None) => Ok((self.pts, Some(zs))),
            (None, old) => Ok((self.pts, old)),
        }
    }
}

impl<'de> Deserialize<'de> for Points {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Points, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Points;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a list of points {x, y, z?}")
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Points, A::Error> {
                // A hint is the reader's, not a promise: a hostile length is not reserved.
                let room = seq.size_hint().unwrap_or(0).min(4096);
                let mut pts = Vec::with_capacity(room);
                let mut zs: Option<Vec<Option<f64>>> = None;
                while let Some(c) = seq.next_element::<Coord>()? {
                    if pts.is_empty() && c.z.is_some() {
                        zs = Some(Vec::with_capacity(room));
                    }
                    match (&mut zs, c.z) {
                        (Some(zs), Some(z)) => zs.push(z),
                        (None, None) => {}
                        _ => return Err(de::Error::custom(MIXED)),
                    }
                    pts.push(c.place());
                }
                Ok(Points { pts, zs })
            }
        }
        d.deserialize_seq(V)
    }
}

/// One point's Z as its own list (a single point, a multi-point's point read alone): its `z`, or the old field beside
/// it when it has none; both are [`TWICE`].
pub(crate) fn one(c: &Coord, old: Option<f64>) -> Result<Option<f64>, &'static str> {
    match (c.z, old) {
        (Some(_), Some(_)) => Err(TWICE),
        (Some(z), None) => Ok(z),
        (None, old) => Ok(old),
    }
}

/// Two points as one list (a line's ends, a dimension's points), from their places and Zs: both with a `z` when either
/// has one.
pub(crate) fn ends_out(a: Vec2, b: Vec2, za: Option<f64>, zb: Option<f64>) -> (Coord, Coord) {
    let with = za.is_some() || zb.is_some();
    (
        Coord::at(a, with.then_some(za)),
        Coord::at(b, with.then_some(zb)),
    )
}

/// Two points' Zs as one list: theirs when both have a `z`, none when neither has; one alone is [`MIXED`].
pub(crate) fn ends_in(a: &Coord, b: &Coord) -> Result<Option<[Option<f64>; 2]>, &'static str> {
    match (a.z, b.z) {
        (Some(za), Some(zb)) => Ok(Some([za, zb])),
        (None, None) => Ok(None),
        _ => Err(MIXED),
    }
}

/// Two points' Zs with the old `za` and `zb` beside them: the points', or the old ones when the points have none.
pub fn ends_with_old(
    a: &Coord,
    b: &Coord,
    za: Option<f64>,
    zb: Option<f64>,
) -> Result<(Option<f64>, Option<f64>), &'static str> {
    match (ends_in(a, b)?, za.is_some() || zb.is_some()) {
        (Some(_), true) => Err(TWICE),
        (Some([a, b]), false) => Ok((a, b)),
        (None, _) => Ok((za, zb)),
    }
}

/// A path's places and Zs from its points as a hand-written reader holds them, with the old `zs` beside them: the
/// points' Zs, or the old ones when the points have none; [`MIXED`] or [`TWICE`] as the contract's own reader finds
/// them.
pub fn path_in(coords: &[Coord], old: Option<Vec<Option<f64>>>) -> Result<Placed, &'static str> {
    let places = coords.iter().map(Coord::place).collect();
    let with = coords.iter().filter(|c| c.z.is_some()).count();
    if with == 0 {
        return Ok((places, old));
    }
    if with < coords.len() {
        return Err(MIXED);
    }
    if old.is_some() {
        return Err(TWICE);
    }
    Ok((places, Some(coords.iter().map(|c| c.z.flatten()).collect())))
}

/// A multi-point's points' Zs as one list (a single point's alone), `coords` with the old `z`s beside them (`old` one
/// per point): the points', or the old ones when the points have none.
pub fn points_in(coords: &[Coord], old: &[Option<f64>]) -> Result<Vec<Option<f64>>, &'static str> {
    let with = coords.iter().filter(|c| c.z.is_some()).count();
    if with == 0 {
        return Ok(old.to_vec());
    }
    if with < coords.len() {
        return Err(MIXED);
    }
    if old.iter().any(Option::is_some) {
        return Err(TWICE);
    }
    Ok(coords.iter().map(|c| c.z.flatten()).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    fn read(value: serde_json::Value) -> Result<Points, String> {
        serde_json::from_value(value).map_err(|e| e.to_string())
    }

    #[test]
    fn a_path_with_zs_gives_every_point_one_and_one_without_none() {
        let pts = [v(0.0, 0.0), v(1.0, 0.0), v(2.0, 0.0)];
        let zs = Some(vec![Some(100.0), None, Some(102.5)]);
        assert_eq!(
            serde_json::to_value(CoordsOut::of(&pts, &zs)).expect("written"),
            json!([{"x": 0.0, "y": 0.0, "z": 100.0}, {"x": 1.0, "y": 0.0, "z": null},
                   {"x": 2.0, "y": 0.0, "z": 102.5}])
        );
        assert_eq!(
            serde_json::to_value(CoordsOut::of(&pts, &None)).expect("written"),
            json!([{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}, {"x": 2.0, "y": 0.0}])
        );
        // Zs that are not one per vertex make no list with Zs (decision 6), never a mixed one.
        let short = Some(vec![Some(1.0)]);
        assert_eq!(
            serde_json::to_value(CoordsOut::of(&pts[..2], &short)).expect("written"),
            json!([{"x": 0.0, "y": 0.0}, {"x": 1.0, "y": 0.0}])
        );
    }

    #[test]
    fn points_read_back_into_places_and_zs() {
        let read = read(json!([{"x": 0, "y": 0, "z": 100}, {"x": 1, "y": 0, "z": null}]))
            .expect("one way");
        assert_eq!(
            read.with_old(None),
            Ok((
                vec![v(0.0, 0.0), v(1.0, 0.0)],
                Some(vec![Some(100.0), None])
            ))
        );
        let plain = read_plain();
        assert_eq!(plain.with_old(None), Ok((vec![v(0.0, 0.0)], None)));
    }

    fn read_plain() -> Points {
        read(json!([{"x": 0, "y": 0}])).expect("plain")
    }

    #[test]
    fn a_list_some_of_whose_points_have_a_z_is_refused_either_way() {
        for list in [
            json!([{"x": 0, "y": 0, "z": 1}, {"x": 1, "y": 0}]),
            json!([{"x": 0, "y": 0}, {"x": 1, "y": 0, "z": null}]),
        ] {
            let e = read(list).err().expect("refused");
            assert!(e.contains(MIXED), "{e}");
        }
    }

    #[test]
    fn the_old_zs_is_taken_alone_and_refused_beside_a_points_z() {
        let old = Some(vec![Some(1.0)]);
        assert_eq!(read_plain().with_old(old.clone()).expect("taken").1, old);
        let with = read(json!([{"x": 0, "y": 0, "z": null}])).expect("one way");
        assert_eq!(with.with_old(old), Err(TWICE));
    }

    #[test]
    fn two_ends_are_one_list() {
        let (a, b) = ends_out(v(0.0, 0.0), v(1.0, 0.0), Some(5.0), None);
        assert_eq!((a.z, b.z), (Some(Some(5.0)), Some(None)));
        assert_eq!(ends_in(&a, &b), Ok(Some([Some(5.0), None])));
        let (a, b) = ends_out(v(0.0, 0.0), v(1.0, 0.0), None, None);
        assert_eq!((a.z, b.z), (None, None));
        assert_eq!(
            ends_with_old(&a, &b, Some(2.0), None),
            Ok((Some(2.0), None))
        );
        let half = Coord::at(v(0.0, 0.0), Some(Some(1.0)));
        assert_eq!(ends_in(&half, &b), Err(MIXED));
        assert_eq!(
            ends_with_old(&half, &Coord::at(v(1.0, 0.0), Some(None)), None, Some(3.0)),
            Err(TWICE)
        );
    }

    #[test]
    fn a_hand_written_readers_path_is_one_list() {
        let z = |x: f64, z: Option<Option<f64>>| Coord::at(v(x, 0.0), z);
        let with = [z(0.0, Some(Some(1.0))), z(1.0, Some(None))];
        assert_eq!(
            path_in(&with, None),
            Ok((vec![v(0.0, 0.0), v(1.0, 0.0)], Some(vec![Some(1.0), None])))
        );
        assert_eq!(path_in(&with, Some(vec![None, None])), Err(TWICE));
        let plain = [z(0.0, None), z(1.0, None)];
        assert_eq!(
            path_in(&plain, Some(vec![Some(2.0), None])).expect("old").1,
            Some(vec![Some(2.0), None])
        );
        assert_eq!(path_in(&[with[0], plain[1]], None), Err(MIXED));
    }

    #[test]
    fn a_multi_points_points_are_one_list() {
        let out = [
            Coord::at(v(0.0, 0.0), Some(None)),
            Coord::at(v(1.0, 0.0), Some(Some(7.0))),
        ];
        assert_eq!(points_in(&out, &[None, None]), Ok(vec![None, Some(7.0)]));
        assert_eq!(points_in(&out, &[Some(1.0), None]), Err(TWICE));
        let plain = [Coord::at(v(0.0, 0.0), None)];
        assert_eq!(points_in(&plain, &[Some(4.0)]), Ok(vec![Some(4.0)]));
        let mixed = [out[0], plain[0]];
        assert_eq!(points_in(&mixed, &[None, None]), Err(MIXED));
    }
}
