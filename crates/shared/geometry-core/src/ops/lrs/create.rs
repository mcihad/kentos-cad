//! Rota oluştur (docs/adr/0224 §4): the routes made of pieces by their
//! route id, their measures from their length in plan, a field each or a
//! from and to each.
//!
//! Every vertex keeps its piece's Z (docs/adr/9407 §3, decision 30). Two
//! pieces' ends that meet are one vertex when their Zs are one (or one has
//! none); at two Zs both stay, an edge straight up between them, as
//! Birleştir joins. That edge has no length in plan: its second vertex takes
//! the first's measure, so the measures are the plane route's. A piece with
//! no length in plan is left out (`NoLength`): it has no measure to spread,
//! and the pieces either side of it still meet at its place.

use super::{ON, RoutePart, dist, steps};
use crate::coords::Coords;
use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};
use std::collections::HashMap;

/// How a route's measures are made from its pieces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// The pieces' length (Uzunluk).
    Length,
    /// Each piece's field value as its measured length (Tek alan).
    OneField,
    /// Each piece's from and to measures (İki alan).
    TwoFields,
}

/// The corner of the route's box its measures start nearest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    UpperLeft,
    LowerLeft,
    UpperRight,
    LowerRight,
}

words!(Method { Length => "length", OneField => "oneField", TwoFields => "twoFields" });
words!(Priority { UpperLeft => "upperLeft", LowerLeft => "lowerLeft", UpperRight => "upperRight", LowerRight => "lowerRight" });

/// Create's rules.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateRules {
    pub method: Method,
    pub priority: Option<Priority>,
    pub factor: Option<f64>,
    pub start: Option<f64>,
    pub ignore_gaps: Option<bool>,
}

crate::json_struct!(CreateRules {
    method,
    priority,
    factor,
    start,
    ignore_gaps => "ignoreGaps"
});

/// A piece of a route to be: its route id, path (its vertices with their
/// Zs), and its field values.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub id: String,
    pub pts: Coords,
    pub bulges: Option<Vec<f64>>,
    pub value: Option<f64>,
    pub from: Option<f64>,
    pub to: Option<f64>,
}

crate::json_struct!(Piece {
    id,
    pts,
    bulges,
    value,
    from,
    to
});

/// Why a piece was left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceFault {
    /// Its route id is empty.
    NoId,
    /// Tek alan: its value is not a number.
    NoValue,
    /// İki alan: its from or to is not a number.
    NoFromTo,
    /// Fewer than two vertices.
    NoPath,
    /// No length in plan (its vertices at one place, one above the other): it gives the route no measure to spread
    /// (plan/geometri.md GM-50).
    NoLength,
}

words!(PieceFault { NoId => "noId", NoValue => "noValue", NoFromTo => "noFromTo", NoPath => "noPath", NoLength => "noLength" });

#[derive(Clone, Debug, PartialEq)]
pub struct LeftOut {
    pub piece: usize,
    pub why: PieceFault,
}

crate::json_struct!(LeftOut { piece, why });

/// A route made: its id and parts.
#[derive(Clone, Debug, PartialEq)]
pub struct Made {
    pub id: String,
    pub parts: Vec<RoutePart>,
}

crate::json_struct!(Made { id, parts });

#[derive(Clone, Debug, PartialEq)]
pub struct Created {
    pub routes: Vec<Made>,
    pub faults: Vec<LeftOut>,
}

crate::json_struct!(Created { routes, faults });

/// A piece's vertices with their Zs and its bulges, oriented.
#[derive(Clone)]
struct Path {
    pts: Coords,
    bulges: Vec<f64>,
}

impl Path {
    fn reversed(&self) -> Path {
        let mut pts = self.pts.clone();
        pts.reverse();
        Path {
            pts,
            bulges: self.bulges.iter().rev().map(|b| -b).collect(),
        }
    }

    /// The length walked to each vertex, in plan (its Zs are not needed).
    fn walked(&self) -> Vec<f64> {
        let part = RoutePart {
            pts: Coords::plane(self.pts.to_vec()),
            bulges: Some(self.bulges.clone()),
            ms: Vec::new(),
        };
        let mut out = Vec::with_capacity(self.pts.len());
        out.push(0.0);
        for s in steps(&part) {
            let last = out[out.len() - 1];
            out.push(last + s.len);
        }
        out
    }

    /// The path as a route's part with its vertices' measures.
    fn into_part(self, ms: Vec<Option<f64>>) -> RoutePart {
        RoutePart {
            pts: self.pts,
            bulges: Some(self.bulges),
            ms,
        }
    }
}

/// Each route id's route, in the order the ids first come, and the pieces
/// left out with why.
pub fn create(pieces: &[Piece], rules: &CreateRules) -> Created {
    let factor = rules.factor.unwrap_or(1.0);
    let start = rules.start.unwrap_or(0.0);
    let ignore = rules.ignore_gaps.unwrap_or(true);
    let mut order: Vec<&str> = Vec::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut seen: HashMap<&str, usize> = HashMap::new();
    let mut faults = Vec::new();
    for (k, piece) in pieces.iter().enumerate() {
        let why = if crate::tools::point_text::trim_white(&piece.id).is_empty() {
            Some(PieceFault::NoId)
        } else if piece.pts.len() < 2 {
            Some(PieceFault::NoPath)
        } else if rules.method == Method::OneField && piece.value.is_none() {
            Some(PieceFault::NoValue)
        } else if rules.method == Method::TwoFields && (piece.from.is_none() || piece.to.is_none())
        {
            Some(PieceFault::NoFromTo)
        } else if path_of(piece).walked().last().is_none_or(|&l| l <= ON) {
            Some(PieceFault::NoLength)
        } else {
            None
        };
        if let Some(why) = why {
            faults.push(LeftOut { piece: k, why });
            continue;
        }
        match seen.get(piece.id.as_str()) {
            Some(&g) => groups[g].push(k),
            None => {
                seen.insert(&piece.id, order.len());
                order.push(&piece.id);
                groups.push(vec![k]);
            }
        }
    }
    let routes = order
        .iter()
        .zip(&groups)
        .map(|(id, group)| Made {
            id: (*id).to_owned(),
            parts: if rules.method == Method::TwoFields {
                two_fields(pieces, group)
            } else {
                chained(
                    pieces,
                    group,
                    rules.priority.unwrap_or(Priority::UpperLeft),
                    rules.method,
                    factor,
                    start,
                    ignore,
                )
            },
        })
        .collect();
    Created { routes, faults }
}

fn path_of(piece: &Piece) -> Path {
    Path {
        pts: piece.pts.clone(),
        bulges: (0..piece.pts.len() - 1)
            .map(|i| {
                piece
                    .bulges
                    .as_ref()
                    .and_then(|b| b.get(i))
                    .copied()
                    .unwrap_or(0.0)
            })
            .collect(),
    }
}

fn chained(
    pieces: &[Piece],
    group: &[usize],
    priority: Priority,
    method: Method,
    factor: f64,
    start: f64,
    ignore: bool,
) -> Vec<RoutePart> {
    let all = group.iter().flat_map(|&k| pieces[k].pts.iter());
    let (mut x0, mut y0, mut x1, mut y1) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in all {
        x0 = minimum(x0, p.x);
        y0 = minimum(y0, p.y);
        x1 = maximum(x1, p.x);
        y1 = maximum(y1, p.y);
    }
    let corner = match priority {
        Priority::UpperLeft => Vec2::new(x0, y1),
        Priority::LowerLeft => Vec2::new(x0, y0),
        Priority::UpperRight => Vec2::new(x1, y1),
        Priority::LowerRight => Vec2::new(x1, y0),
    };
    let mut used = vec![false; group.len()];
    // The pieces' ends by their distance from the corner (input order, start
    // before end, on a tie): each chain starts at the first unused.
    let mut queue: Vec<(f64, usize, bool)> = Vec::with_capacity(group.len() * 2);
    // The ends by x, for the joins.
    let mut ends: Vec<(f64, usize, bool)> = Vec::with_capacity(group.len() * 2);
    for (i, &k) in group.iter().enumerate() {
        let pts = &pieces[k].pts;
        for (end, q) in [(false, pts[0]), (true, pts[pts.len() - 1])] {
            queue.push((dist(q, corner), i, end));
            ends.push((q.x, i, end));
        }
    }
    queue.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let end_of = |i: usize, end: bool| {
        let pts = &pieces[group[i]].pts;
        if end { pts[pts.len() - 1] } else { pts[0] }
    };
    let mut chains: Vec<Vec<(Path, usize)>> = Vec::new();
    let mut next_start = 0;
    loop {
        while next_start < queue.len() && used[queue[next_start].1] {
            next_start += 1;
        }
        let Some(&(_, i, end)) = queue.get(next_start) else {
            break;
        };
        used[i] = true;
        let path = path_of(&pieces[group[i]]);
        let mut chain = vec![(if end { path.reversed() } else { path }, group[i])];
        loop {
            let tail = {
                let last = &chain[chain.len() - 1].0.pts;
                last[last.len() - 1]
            };
            // The first unused piece in input order with an end on the tail,
            // its start before its end.
            let from = ends.partition_point(|e| e.0 < tail.x - ON);
            let mut next: Option<usize> = None;
            for &(x, j, e) in &ends[from..] {
                if x > tail.x + ON {
                    break;
                }
                if !used[j] && next.is_none_or(|n| j < n) && dist(end_of(j, e), tail) <= ON {
                    next = Some(j);
                }
            }
            let Some(j) = next else {
                break;
            };
            let rev = dist(end_of(j, false), tail) > ON;
            used[j] = true;
            let path = path_of(&pieces[group[j]]);
            chain.push((if rev { path.reversed() } else { path }, group[j]));
        }
        chains.push(chain);
    }
    let mut parts = Vec::with_capacity(chains.len());
    let mut cum = 0.0;
    let mut last_end: Option<Vec2> = None;
    for chain in chains {
        if let Some(e) = last_end
            && !ignore
        {
            cum += dist(e, chain[0].0.pts[0]);
        }
        let mut part: Option<RoutePart> = None;
        for (path, k) in chain {
            let walked = path.walked();
            let total = walked[walked.len() - 1];
            let scale = match method {
                Method::OneField => pieces[k].value.unwrap_or(0.0) / total,
                _ => 1.0,
            };
            let ms: Vec<Option<f64>> = walked
                .iter()
                .map(|w| Some(start + factor * (cum + w * scale)))
                .collect();
            match &mut part {
                Some(q) => join_on(q, &path, &ms),
                None => part = Some(path.into_part(ms)),
            }
            cum += total * scale;
        }
        if let Some(q) = part {
            last_end = q.pts.last().copied();
            parts.push(q);
        }
    }
    bends_only(&mut parts);
    parts
}

fn two_fields(pieces: &[Piece], group: &[usize]) -> Vec<RoutePart> {
    let mut ordered: Vec<usize> = group.to_vec();
    ordered.sort_by(|&a, &b| {
        let (fa, fb) = (pieces[a].from.unwrap_or(0.0), pieces[b].from.unwrap_or(0.0));
        fa.total_cmp(&fb).then(a.cmp(&b))
    });
    let mut parts: Vec<RoutePart> = Vec::new();
    for k in ordered {
        let path = path_of(&pieces[k]);
        let walked = path.walked();
        let total = walked[walked.len() - 1];
        let (f, t) = (pieces[k].from.unwrap_or(0.0), pieces[k].to.unwrap_or(0.0));
        let ms: Vec<Option<f64>> = walked
            .iter()
            .map(|w| Some(f + (t - f) * w / total))
            .collect();
        let last = parts
            .last_mut()
            .filter(|q| dist(q.pts[q.pts.len() - 1], path.pts[0]) <= ON);
        if let Some(q) = last {
            join_on(q, &path, &ms);
        } else {
            parts.push(path.into_part(ms));
        }
    }
    bends_only(&mut parts);
    parts
}

/// `path` joined on where `q` ends, `ms` its vertices' measures (docs/adr/9407 §3, as Birleştir joins). The two ends
/// are one vertex at `q`'s place when their Zs are one or one has none, its Z the one there is; at two Zs both stay,
/// the path's first at `q`'s place with its own Z, an edge straight up between them. That edge has no length in plan,
/// so its second vertex takes the first's measure: the measures are the plane route's (docs/adr/0224). A part without
/// Zs takes a column when the path has them, its vertices missing theirs (the tool settles the mix, decision 29).
fn join_on(q: &mut RoutePart, path: &Path, ms: &[Option<f64>]) {
    if !q.pts.has_z() && path.pts.has_z() {
        let none = vec![None; q.pts.len()];
        q.pts = Coords::read_or_plane(q.pts.to_vec(), Some(none.as_slice()));
    }
    let n = q.pts.len() - 1;
    let (at, za, zb) = (q.pts[n], q.pts.z_at(n), path.pts.z_at(0));
    let bulges = q.bulges.get_or_insert_with(Vec::new);
    if matches!((za, zb), (Some(a), Some(b)) if a != b) {
        q.pts.push(at, zb);
        bulges.push(0.0);
        q.ms.push(q.ms[n]);
    } else {
        q.pts.put(n, at, za.or(zb));
    }
    for (p, z) in path.pts.with_z().skip(1) {
        q.pts.push(p, z);
    }
    bulges.extend_from_slice(&path.bulges);
    q.ms.extend_from_slice(&ms[1..]);
}

/// The parts' bulges only where an edge bends.
fn bends_only(parts: &mut [RoutePart]) {
    for q in parts {
        if q.bulges
            .as_ref()
            .is_some_and(|b| b.iter().all(|&v| v == 0.0))
        {
            q.bulges = None;
        }
    }
}
