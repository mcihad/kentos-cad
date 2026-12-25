//! What the drawing's audit asks of its layers' shapes: which objects are not valid (Geçerli olmalı), which areas of a
//! layer cover each other (Çakışmamalı) and what a layer's areas close in without covering it (Boşluk olmamalı).
//! Areas meet areas in the core's overlay (`geom::overlay`). The independent reference is
//! scripts/fixtures/topology_rules_cases.py.

use crate::coords::Coords;
use crate::entity::Shape;
use crate::geom::arrangement::{Area, Ring, Rule as Fill, edge_box, edge_len};
use crate::geom::centroid::areas_centroid;
use crate::geom::intersect::{Edge, closest_on_edge, point_at};
use crate::geom::overlay::overlay;
use crate::geom::region::{area_source, net_area};
use crate::geometry::{Bounds, empty_bounds};
use crate::ops::geoprocess::clip::class_box;
use crate::ops::geoprocess::validity::problems;
use crate::ops::geoprocess::{Class, boundary_edges, class_of, intersect_all};
use crate::store::rtree::PackedTree;
use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};

/// What a rule asks of its layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Every line and area is valid (`ops::geoprocess::validity`).
    MustBeValid,
    /// No two areas cover each other.
    MustNotOverlap,
    /// The areas' union closes nothing in.
    MustNotHaveGaps,
}

/// A rule of a layer, by the layer's id.
#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub kind: Kind,
    pub layer: String,
}

/// The objects the check looks at: each one's shape and layer.
pub struct Objects<'a> {
    pub shapes: &'a [Shape],
    pub layers: &'a [String],
}

/// One finding.
#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// The rule's place in the rules.
    pub rule: usize,
    /// `overlap`, `gap` or a validity problem's key.
    pub problem: &'static str,
    /// The objects, by their place among the objects: the one not valid, the two that cover each other, or those round
    /// a gap (the longest shared boundary first).
    pub objects: Vec<usize>,
    pub at: Vec2,
    /// The area covered twice, or the gap's (m²).
    pub area: Option<f64>,
}

/// The rules run over the objects, in the rules' order. Pieces no wider than `tolerance` (their mean width) are none.
/// `stopped` is asked now and then; asked to stop, the check answers nothing.
pub fn check(
    objects: &Objects<'_>,
    rules: &[Rule],
    tolerance: f64,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<Finding>> {
    let taken: Vec<Taken> = objects.shapes.iter().map(taken).collect();
    let mut out = Vec::new();
    for (r, rule) in rules.iter().enumerate() {
        let of = |want: fn(&Class) -> bool| -> Vec<usize> {
            (0..taken.len())
                .filter(|&i| objects.layers[i] == rule.layer && want(&taken[i].class))
                .collect()
        };
        out.extend(match rule.kind {
            Kind::MustBeValid => validity(
                objects.shapes,
                r,
                &of(|c| is_areas(c) || is_paths(c)),
                stopped,
            ),
            Kind::MustNotOverlap => overlaps(&taken, r, &of(is_areas), tolerance, stopped),
            Kind::MustNotHaveGaps => gaps(&taken, r, &of(is_areas), tolerance, stopped),
        }?);
    }
    (!stopped()).then_some(out)
}

fn is_areas(c: &Class) -> bool {
    matches!(c, Class::Areas(a) if !a.is_empty())
}

fn is_paths(c: &Class) -> bool {
    matches!(c, Class::Paths(p) if !p.is_empty())
}

/// Whether to stop, asked at the first of a list and every sixteenth after it.
fn stops(at: usize, stopped: &dyn Fn() -> bool) -> bool {
    at.is_multiple_of(16) && stopped()
}

/// Geçerli olmalı: each object's problems, object by object.
fn validity(
    shapes: &[Shape],
    rule: usize,
    idx: &[usize],
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<Finding>> {
    let mut out = Vec::new();
    for (at, &i) in idx.iter().enumerate() {
        if stops(at, stopped) {
            return None;
        }
        out.extend(problems(&shapes[i]).into_iter().map(|p| Finding {
            rule,
            problem: p.kind.key(),
            objects: vec![i],
            at: p.at,
            area: None,
        }));
    }
    Some(out)
}

/// Çakışmamalı: every pair of the layer's areas and the counted pieces of what both cover.
fn overlaps(
    taken: &[Taken],
    rule: usize,
    idx: &[usize],
    t: f64,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<Finding>> {
    let boxes: Vec<Bounds> = idx.iter().map(|&i| taken[i].bounds).collect();
    // Boxes that overlap by no more than `t` across hold no piece wider than `t` (a region within a strip of width w
    // has 2A/P ≤ w): neighbours that only share a boundary are not overlaid.
    let mut out = Vec::new();
    for (k, (i, j)) in pairs(&boxes, -t).into_iter().enumerate() {
        if stops(k, stopped) {
            return None;
        }
        let (i, j) = (idx[i], idx[j]);
        let pieces = counted(intersect_all(areas_of(taken, i), areas_of(taken, j)), t);
        if pieces.is_empty() {
            continue;
        }
        out.push(Finding {
            rule,
            problem: "overlap",
            objects: vec![i, j],
            at: largest(&pieces).c,
            area: Some(pieces.iter().map(|p| p.a).sum()),
        });
    }
    Some(out)
}

/// Boşluk olmamalı: the gaps from one overlay of the whole layer, then each gap's neighbours.
fn gaps(
    taken: &[Taken],
    rule: usize,
    idx: &[usize],
    t: f64,
    stopped: &dyn Fn() -> bool,
) -> Option<Vec<Finding>> {
    if stopped() {
        return None;
    }
    let near = Boxes::new(idx.iter().map(|&i| taken[i].bounds));
    let mut out = Vec::new();
    for (k, g) in gap_pieces(taken, idx, t).into_iter().enumerate() {
        if stops(k, stopped) {
            return None;
        }
        out.push(Finding {
            rule,
            problem: "gap",
            objects: neighbours(taken, &g.area, idx, &near, t),
            at: g.c,
            area: Some(g.a),
        });
    }
    Some(out)
}

/// A region the rules measure: its area, perimeter and centroid.
struct Piece {
    area: Area,
    a: f64,
    p: f64,
    c: Vec2,
}

impl Piece {
    fn of(area: Area) -> Option<Piece> {
        let a = net_area(&area);
        let p: f64 = boundary_edges(std::slice::from_ref(&area))
            .iter()
            .map(edge_len)
            .sum();
        let c = areas_centroid(std::slice::from_ref(&area))?;
        Some(Piece { area, a, p, c })
    }

    /// Its mean width 2A/P.
    fn width(&self) -> f64 {
        if self.p > 0.0 {
            2.0 * self.a / self.p
        } else {
            0.0
        }
    }
}

/// The pieces wider than the tolerance, in the overlay's order.
fn counted(areas: Vec<Area>, t: f64) -> Vec<Piece> {
    areas
        .into_iter()
        .filter_map(Piece::of)
        .filter(|p| p.width() > t)
        .collect()
}

/// The largest piece (the first of equal ones).
fn largest(pieces: &[Piece]) -> &Piece {
    let mut best = &pieces[0];
    for p in &pieces[1..] {
        if p.a > best.a {
            best = p;
        }
    }
    best
}

fn areas_of(taken: &[Taken], i: usize) -> &[Area] {
    match &taken[i].class {
        Class::Areas(a) => a,
        _ => &[],
    }
}

/// The length of `boundary` (cut at the other's vertices within `t` of it)
/// whose pieces' middles lie within `t` of the other's edges: the shared
/// boundary.
fn shared_length(boundary: &[Edge], other: &[Edge], vertices: &[Vec2], t: f64) -> f64 {
    let mut total = 0.0;
    for e in boundary {
        let mut cuts = vec![0.0, 1.0];
        for v in vertices {
            let q = closest_on_edge(e, *v);
            if q.d <= t && q.t > 0.0 && q.t < 1.0 {
                cuts.push(q.t);
            }
        }
        cuts.sort_by(f64::total_cmp);
        let l = edge_len(e);
        for w in cuts.windows(2) {
            if w[1] - w[0] <= 1e-15 {
                continue;
            }
            let m = point_at(e, (w[0] + w[1]) / 2.0);
            if other.iter().any(|f| closest_on_edge(f, m).d <= t) {
                total += (w[1] - w[0]) * l;
            }
        }
    }
    total
}

fn ring_vertices(areas: &[Area]) -> Vec<Vec2> {
    let mut out = Vec::new();
    for a in areas {
        out.extend_from_slice(&a.outer.pts);
        for h in &a.holes {
            out.extend_from_slice(&h.pts);
        }
    }
    out
}

/// The areas sharing a region's boundary, the longest shared first (the
/// first in order of equal ones). `near` holds the boxes of `idx`, in its order.
fn neighbours(taken: &[Taken], region: &Area, idx: &[usize], near: &Boxes, t: f64) -> Vec<usize> {
    let boundary = boundary_edges(std::slice::from_ref(region));
    let mut b = empty_bounds();
    for e in &boundary {
        grow(&mut b, &edge_box(e));
    }
    let mut found: Vec<(usize, f64)> = Vec::new();
    let mut hits = Vec::new();
    near.near(&b, t, &mut hits);
    for k in hits.into_iter().map(|h| idx[h as usize]) {
        let kb = &taken[k].bounds;
        if kb.min_x > b.max_x + t
            || kb.max_x < b.min_x - t
            || kb.min_y > b.max_y + t
            || kb.max_y < b.min_y - t
        {
            continue;
        }
        let areas = areas_of(taken, k);
        let shared = shared_length(&boundary, &boundary_edges(areas), &ring_vertices(areas), t);
        if shared > 0.0 {
            found.push((k, shared));
        }
    }
    found.sort_by(|a, b| b.1.total_cmp(&a.1));
    found.into_iter().map(|(k, _)| k).collect()
}

fn frame(b: &Bounds, margin: f64) -> Area {
    let (x0, y0, x1, y1) = (
        b.min_x - margin,
        b.min_y - margin,
        b.max_x + margin,
        b.max_y + margin,
    );
    Area {
        outer: Ring {
            pts: Coords::plane(vec![
                Vec2::new(x0, y0),
                Vec2::new(x1, y0),
                Vec2::new(x1, y1),
                Vec2::new(x0, y1),
            ]),
            bulges: None,
        },
        holes: Vec::new(),
    }
}

/// The gaps of a layer: what the areas' union closes in,
/// north to south, then west to east.
fn gap_pieces(taken: &[Taken], idx: &[usize], t: f64) -> Vec<Piece> {
    let all: Vec<Area> = idx
        .iter()
        .flat_map(|&i| areas_of(taken, i).iter().cloned())
        .collect();
    if all.is_empty() {
        return Vec::new();
    }
    let mut b = empty_bounds();
    for &i in idx {
        grow(&mut b, &taken[i].bounds);
    }
    let f = frame(&b, t + 1.0);
    let edge = f.outer.pts[0].x;
    let rest = overlay(
        &[area_source(std::slice::from_ref(&f)), area_source(&all)],
        Fill::FirstNotOthers,
    );
    let mut pieces: Vec<Piece> = counted(
        rest.into_iter()
            .filter(|a| !a.outer.pts.iter().any(|p| p.x <= edge + 1e-9))
            .collect(),
        t,
    );
    pieces.sort_by(|p, q| q.c.y.total_cmp(&p.c.y).then(p.c.x.total_cmp(&q.c.x)));
    pieces
}

/// The pairs (i < j) of boxes that meet when grown by `t`, in the order of i, then of j.
fn pairs(boxes: &[Bounds], t: f64) -> Vec<(usize, usize)> {
    let meet = |p: &Bounds, q: &Bounds| {
        p.min_x <= q.max_x + t
            && q.min_x <= p.max_x + t
            && p.min_y <= q.max_y + t
            && q.min_y <= p.max_y + t
    };
    let near = Boxes::new(boxes.iter().copied());
    let mut found = Vec::new();
    let mut out = Vec::new();
    for (i, p) in boxes.iter().enumerate() {
        near.near(p, t, &mut found);
        out.extend(
            found
                .iter()
                .map(|&j| j as usize)
                .filter(|&j| j > i && meet(p, &boxes[j]))
                .map(|j| (i, j)),
        );
    }
    out
}

/// Boxes asked which of them may meet another: the finite ones in a packed tree, those that are not set
/// apart and always asked, the empty ones never (they meet nothing). It only narrows: each caller applies its own
/// exact test after it, so what it keeps is what a walk over every box keeps, in the boxes' order.
struct Boxes {
    tree: PackedTree,
    odd: Vec<u32>,
}

impl Boxes {
    fn new(boxes: impl IntoIterator<Item = Bounds>) -> Boxes {
        let mut entries = Vec::new();
        let mut odd = Vec::new();
        for (i, b) in boxes.into_iter().enumerate() {
            let finite = b.min_x.is_finite()
                && b.min_y.is_finite()
                && b.max_x.is_finite()
                && b.max_y.is_finite();
            if finite && b.min_x <= b.max_x && b.min_y <= b.max_y {
                entries.push((i as u32, b));
            } else if !(b.min_x > b.max_x || b.min_y > b.max_y) {
                odd.push(i as u32);
            }
        }
        Boxes {
            tree: PackedTree::build(&entries),
            odd,
        }
    }

    /// The places of the boxes that may meet `b` grown by `t`, in order: never fewer than meet, a few more (the
    /// query grows by a margin over the rounding of a test that grows the other box instead).
    fn near(&self, b: &Bounds, t: f64, out: &mut Vec<u32>) {
        out.clear();
        let m = maximum(
            maximum(b.min_x.abs(), b.max_x.abs()),
            maximum(b.min_y.abs(), b.max_y.abs()),
        );
        let grown = t + (m + t.abs()) * 1e-12;
        let q = Bounds {
            min_x: b.min_x - grown,
            min_y: b.min_y - grown,
            max_x: b.max_x + grown,
            max_y: b.max_y + grown,
        };
        self.tree.search(&q, out);
        out.extend_from_slice(&self.odd);
        out.sort_unstable();
    }
}

fn grow(b: &mut Bounds, by: &Bounds) {
    b.min_x = minimum(b.min_x, by.min_x);
    b.min_y = minimum(b.min_y, by.min_y);
    b.max_x = maximum(b.max_x, by.max_x);
    b.max_y = maximum(b.max_y, by.max_y);
}

/// An object's class and box.
struct Taken {
    class: Class,
    bounds: Bounds,
}

fn taken(s: &Shape) -> Taken {
    let class = class_of(s);
    let bounds = class_box(&class).unwrap_or_else(empty_bounds);
    Taken { class, bounds }
}
