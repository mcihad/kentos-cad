//! A parallel road's line measured along (docs/adr/9255 §23, §42, §45): straight parts and arcs, its ends running on
//! straight along their tangents, so Paralel yol finds where a road or the boundary stops it and keeps the part between
//! as vertices and bulges (an arc stays an arc).

use kentos_geometry_core::geom::arc::norm_angle;
use kentos_geometry_core::geom::bulge::bulge_arc;
use kentos_geometry_core::geom::intersect::{line_circle_params, line_line};
use kentos_num::{TAU, atan2, cos, hypot, sin, tan};

use crate::Vec2;

/// How far the ends run on: 20 km, past a plan's boundary; no farther, so the places along the line keep their digits
/// (a place 10⁶ m along has lost four of them).
const RUN_ON: f64 = 2.0e4;

/// One part of the line: a straight one or an arc (its centre, radius, start angle and signed sweep).
#[derive(Clone, Copy, Debug)]
enum Piece {
    Line(Vec2, Vec2),
    Arc {
        c: Vec2,
        r: f64,
        a0: f64,
        sweep: f64,
    },
}

impl Piece {
    fn length(&self) -> f64 {
        match *self {
            Piece::Line(a, b) => hypot(b.x - a.x, b.y - a.y),
            Piece::Arc { r, sweep, .. } => r * sweep.abs(),
        }
    }

    /// The point `s` along it.
    fn point(&self, s: f64) -> Vec2 {
        match *self {
            Piece::Line(a, b) => {
                let l = self.length();
                Vec2::new(a.x + (b.x - a.x) * s / l, a.y + (b.y - a.y) * s / l)
            }
            Piece::Arc { c, r, a0, sweep } => {
                let t = a0 + sweep.signum() * s / r;
                Vec2::new(c.x + r * cos(t), c.y + r * sin(t))
            }
        }
    }

    /// The direction it runs at `s`.
    fn direction(&self, s: f64) -> Vec2 {
        match *self {
            Piece::Line(a, b) => {
                let l = self.length();
                Vec2::new((b.x - a.x) / l, (b.y - a.y) / l)
            }
            Piece::Arc { r, a0, sweep, .. } => {
                let k = sweep.signum();
                let t = a0 + k * s / r;
                Vec2::new(-k * sin(t), k * cos(t))
            }
        }
    }

    /// How far along the arc the angle `theta` is, in its sweep's direction; none past its end.
    fn along_arc(&self, theta: f64) -> Option<f64> {
        let Piece::Arc { r, a0, sweep, .. } = *self else {
            return None;
        };
        let turned = norm_angle(sweep.signum() * (theta - a0));
        let turned = if turned > sweep.abs() && TAU - turned < 1e-12 {
            0.0
        } else {
            turned
        };
        (turned <= sweep.abs() + 1e-12).then_some(r * turned.min(sweep.abs()))
    }

    /// The place on it nearest `p` and how far `p` is from it.
    fn nearest(&self, p: Vec2) -> (f64, f64) {
        let l = self.length();
        let at = match *self {
            Piece::Line(a, b) => {
                let t = ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (l * l);
                t.clamp(0.0, 1.0) * l
            }
            Piece::Arc { c, .. } => {
                self.along_arc(atan2(p.y - c.y, p.x - c.x))
                    .unwrap_or_else(|| {
                        let (s, e) = (self.point(0.0), self.point(l));
                        if hypot(p.x - s.x, p.y - s.y) <= hypot(p.x - e.x, p.y - e.y) {
                            0.0
                        } else {
                            l
                        }
                    })
            }
        };
        let q = self.point(at);
        (hypot(p.x - q.x, p.y - q.y), at)
    }

    /// Where the segment `s`–`t` crosses it, as places along it.
    fn crossings(&self, s: Vec2, t: Vec2) -> Vec<f64> {
        match *self {
            Piece::Line(a, b) => line_line(a, b, s, t)
                .filter(|h| (0.0..=1.0).contains(&h.t) && (0.0..=1.0).contains(&h.u))
                .map(|h| h.t * self.length())
                .into_iter()
                .collect(),
            Piece::Arc { c, r, .. } => line_circle_params(s, t, c, r)
                .into_iter()
                .filter(|u| (0.0..=1.0).contains(u))
                .filter_map(|u| {
                    let q = Vec2::new(s.x + (t.x - s.x) * u, s.y + (t.y - s.y) * u);
                    self.along_arc(atan2(q.y - c.y, q.x - c.x))
                })
                .collect(),
        }
    }

    /// Its part from `s0` to `s1`: the end point and the bulge.
    fn part(&self, s0: f64, s1: f64) -> (Vec2, f64) {
        let bulge = match *self {
            Piece::Line(..) => 0.0,
            Piece::Arc { r, sweep, .. } => tan(sweep.signum() * (s1 - s0) / r / 4.0),
        };
        (self.point(s1), bulge)
    }
}

/// The line measured along: its pieces (the ends' run-ons first and last) and where each starts; the places of the
/// road's own ends.
pub(crate) struct Along {
    pieces: Vec<Piece>,
    starts: Vec<f64>,
    /// Where the offset line itself starts and ends (after the first run-on).
    pub(crate) own: (f64, f64),
}

impl Along {
    /// The line through `pts` with the parts' `bulges`; none when it has no length.
    pub(crate) fn of(pts: &[Vec2], bulges: &[f64]) -> Option<Along> {
        let mut middle = Vec::new();
        for i in 0..pts.len().saturating_sub(1) {
            let (a, b) = (pts[i], pts[i + 1]);
            let piece = match bulge_arc(a, b, bulges.get(i).copied().unwrap_or(0.0)) {
                Some(arc) => Piece::Arc {
                    c: arc.c,
                    r: arc.r,
                    a0: arc.a0,
                    sweep: arc.sweep,
                },
                None => Piece::Line(a, b),
            };
            if piece.length() > 1e-9 {
                middle.push(piece);
            }
        }
        let (first, last) = (*middle.first()?, *middle.last()?);
        let start = first.point(0.0);
        let d0 = first.direction(0.0);
        let end = last.point(last.length());
        let d1 = last.direction(last.length());
        let mut pieces = vec![Piece::Line(
            Vec2::new(start.x - d0.x * RUN_ON, start.y - d0.y * RUN_ON),
            start,
        )];
        pieces.extend(middle);
        pieces.push(Piece::Line(
            end,
            Vec2::new(end.x + d1.x * RUN_ON, end.y + d1.y * RUN_ON),
        ));
        let mut starts = Vec::with_capacity(pieces.len());
        let mut total = 0.0;
        for p in &pieces {
            starts.push(total);
            total += p.length();
        }
        let own = (RUN_ON, total - RUN_ON);
        Some(Along {
            pieces,
            starts,
            own,
        })
    }

    /// The place along the line nearest `p`.
    pub(crate) fn place(&self, p: Vec2) -> f64 {
        self.pieces
            .iter()
            .zip(&self.starts)
            .map(|(piece, start)| {
                let (d, at) = piece.nearest(p);
                (d, start + at)
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map_or(self.own.0, |(_, s)| s)
    }

    /// Whether `p` is left of the line where it is nearest it.
    pub(crate) fn left_of(&self, p: Vec2) -> bool {
        let Some((piece, at)) = self
            .pieces
            .iter()
            .map(|piece| {
                let (d, at) = piece.nearest(p);
                (d, piece, at)
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, piece, at)| (piece, at))
        else {
            return true;
        };
        let (q, d) = (piece.point(at), piece.direction(at));
        d.x * (p.y - q.y) - d.y * (p.x - q.x) >= 0.0
    }

    /// Where the segment `stop` crosses the line, as places along it.
    pub(crate) fn crossings(&self, [s, t]: [Vec2; 2]) -> Vec<f64> {
        self.pieces
            .iter()
            .zip(&self.starts)
            .flat_map(|(piece, start)| piece.crossings(s, t).into_iter().map(move |a| start + a))
            .collect()
    }

    /// The line from place `from` to place `to`: its vertices and each part's bulge (a straight run on and the straight
    /// part it continues are one).
    pub(crate) fn between(&self, from: f64, to: f64) -> (Vec<Vec2>, Vec<f64>) {
        let mut pts: Vec<Vec2> = Vec::new();
        let mut bulges: Vec<f64> = Vec::new();
        for (piece, start) in self.pieces.iter().zip(&self.starts) {
            let (s0, s1) = (
                from.max(*start) - start,
                to.min(start + piece.length()) - start,
            );
            if s1 - s0 <= 1e-9 {
                continue;
            }
            if pts.is_empty() {
                pts.push(piece.point(s0));
            }
            let (end, bulge) = piece.part(s0, s1);
            // A straight part going on straight from a straight one: its end moves on.
            if bulge == 0.0
                && bulges.last() == Some(&0.0)
                && let [.., p, q] = pts.as_slice()
            {
                let (u, w) = ((q.x - p.x, q.y - p.y), (end.x - q.x, end.y - q.y));
                let cross = u.0 * w.1 - u.1 * w.0;
                if cross.abs() <= 1e-9 * hypot(u.0, u.1) * hypot(w.0, w.1)
                    && u.0 * w.0 + u.1 * w.1 > 0.0
                {
                    if let Some(last) = pts.last_mut() {
                        *last = end;
                    }
                    continue;
                }
            }
            pts.push(end);
            bulges.push(bulge);
        }
        (pts, bulges)
    }
}
