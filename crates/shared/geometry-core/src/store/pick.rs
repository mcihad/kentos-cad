//! Picking and selection on the store, ported
//! rule for rule: points and edges before interiors, the smallest area
//! containing the cursor, window and crossing selection, the smallest
//! closed shape around a point. Candidates come in the document's order and
//! the TypeScript's comparisons decide, ties included.

use super::{Item, Store, padded};
use crate::entity::{
    Shape, TextPlace, area_parts, dimension_geom, ellipse_geom, entity_area, entity_outline,
    inside_polygon, is_closed_outline, is_multi_part, polygon_holes, polygon_ring,
};
use crate::geom::dimension::layout_dimension;
use crate::geom::ellipse::{ellipse_area, inside_ellipse, is_full_ellipse, tessellate_ellipse};
use crate::geom::intersect::{Edge, closest_on_edge, seg_seg};
use crate::geom::leader::note_place;
use crate::geometry::{Bounds, point_in_polygon, signed_area};
use crate::ops::edges::entity_edges;
use crate::text::Font;
use crate::vec2::Vec2;
use kentos_num::{PI, hypot, maximum, minimum};

fn infinite(s: &Shape) -> bool {
    matches!(s, Shape::Xline { .. } | Shape::Ray { .. })
}

/// An object's answer to a click: its distance when a point or edge of it
/// is within reach, its area when the click is inside it.
struct Score {
    edge: Option<f64>,
    area: Option<f64>,
}

impl Store {
    /// Visible objects whose boxes come within `tol` of `p` (`PickIndex.near`).
    pub fn near(&self, p: Vec2, tol: f64) -> Vec<&Item> {
        let q = padded(
            Bounds {
                min_x: p.x,
                min_y: p.y,
                max_x: p.x,
                max_y: p.y,
            },
            tol,
        );
        self.candidates(&q)
            .into_iter()
            .filter(|it| {
                if !self.shown(it) {
                    return false;
                }
                // Infinite lines have no useful bounds; their distance test decides.
                if infinite(&it.shape) {
                    return true;
                }
                let b = &it.bounds;
                !(p.x < b.min_x - tol
                    || p.x > b.max_x + tol
                    || p.y < b.min_y - tol
                    || p.y > b.max_y + tol)
            })
            .collect()
    }

    /// Visible objects whose boxes overlap `r`, one id left out (`PickIndex.overlapping`).
    pub fn overlapping(&self, r: &Bounds, except: Option<f64>) -> Vec<&Item> {
        self.candidates(&padded(*r, 0.0))
            .into_iter()
            .filter(|it| {
                if Some(it.id) == except || !self.shown(it) {
                    return false;
                }
                if infinite(&it.shape) {
                    return true;
                }
                let b = &it.bounds;
                !(b.max_x < r.min_x || b.min_x > r.max_x || b.max_y < r.min_y || b.min_y > r.max_y)
            })
            .collect()
    }

    /// The most specific object at `p`: points and edges first, then the
    /// smallest area containing it (building before parcel before block).
    /// Layers with `pickInterior: false` are edge-pick only (`PickIndex.hit`).
    /// The first of [`Store::hits`], found without sorting them.
    ///
    /// Nearest first (docs/adr/9234): the objects in a small box round `p` first, the box four
    /// times wider each round up to the reach. An edge found no farther than the box's half width is the answer:
    /// every object as near or nearer has its box within that distance, so it was in the small box, in the
    /// document's order, ties as before. A far view's click met a reach over an eighth of the drawing and scored
    /// every object (601 619 in the SİVAS AVM DWG, 37 ms).
    pub fn hit(&self, p: Vec2, tol: f64) -> Option<f64> {
        let reach = tol * 1.5;
        let mut r = reach / 64.0;
        loop {
            // NaN too: the whole reach at once.
            let last = !(r < reach);
            let within = if last { reach } else { r };
            let (edge, area) = self.hit_within(p, tol, within);
            match edge {
                Some((id, d)) if last || d <= within => return Some(id),
                None if last => return area.map(|(id, _)| id),
                _ => r *= 4.0,
            }
        }
    }

    /// [`Store::hit`]'s answer among the objects whose boxes come within `within` of `p`: the nearest edge in reach
    /// and the smallest area around `p`, each with its distance or its size.
    #[allow(clippy::type_complexity)]
    fn hit_within(
        &self,
        p: Vec2,
        tol: f64,
        within: f64,
    ) -> (Option<(f64, f64)>, Option<(f64, f64)>) {
        let mut edge: Option<(f64, f64)> = None;
        let mut area: Option<(f64, f64)> = None;
        for it in self
            .near(p, within)
            .into_iter()
            .filter(|it| self.pickable(it))
        {
            let s = self.score(it, p, tol);
            if let Some(d) = s.edge
                && edge.is_none_or(|(_, best)| d < best)
            {
                edge = Some((it.id, d));
            }
            if let Some(a) = s.area
                && area.is_none_or(|(_, best)| a < best)
            {
                area = Some((it.id, a));
            }
        }
        (edge, area)
    }

    /// Every object a click at `p` could mean, the most specific first
    /// (Sıradakini seç, docs/adr/0187 §1): points, texts and edges within
    /// reach by their distance, then the areas around `p` by their size;
    /// equals keep the document's order. The first is [`Store::hit`]'s.
    pub fn hits(&self, p: Vec2, tol: f64) -> Vec<f64> {
        let mut edges: Vec<(f64, f64)> = Vec::new();
        let mut areas: Vec<(f64, f64)> = Vec::new();
        // A room's outline lies on its walls' faces: inside a wall's body its edge is in reach only because the face
        // is, so it goes after every area there (docs/adr/0776 §3, B4) and the wall is the click's first.
        let mut rooms: Vec<(f64, f64)> = Vec::new();
        let mut in_wall = false;
        for it in self
            .near(p, tol * 1.5)
            .into_iter()
            .filter(|it| self.pickable(it))
        {
            let s = self.score(it, p, tol);
            in_wall |= matches!(it.shape, Shape::Wall { .. }) && s.area.is_some();
            match (s.edge, s.area) {
                (Some(d), _) if matches!(it.shape, Shape::Space { .. }) => rooms.push((it.id, d)),
                (Some(d), _) => edges.push((it.id, d)),
                (None, Some(a)) => areas.push((it.id, a)),
                (None, None) => {}
            }
        }
        if !in_wall {
            edges.append(&mut rooms);
        }
        // As `hit`'s strict `<`: a later equal never goes first, a NaN area never moves.
        let order = |a: &(f64, f64), b: &(f64, f64)| a.1.total_cmp(&b.1);
        edges.sort_by(order);
        areas.sort_by(order);
        rooms.sort_by(order);
        edges
            .into_iter()
            .chain(areas)
            .chain(rooms)
            .map(|(id, _)| id)
            .collect()
    }

    /// Whether a click at `p` lies on the object itself, a point, a text or an edge of it within reach, and not only
    /// inside it (docs/adr/9506).
    pub fn on_edge(&self, id: f64, p: Vec2, tol: f64) -> bool {
        self.get(id)
            .is_some_and(|it| self.score(it, p, tol).edge.is_some())
    }

    /// How an object answers a click at `p`: its nearest point or edge
    /// within reach, and the smallest of its areas around `p` when its
    /// layer picks interiors. An insert by its pieces (docs/adr/0144), each
    /// as an object of its own would be.
    fn score(&self, it: &Item, p: Vec2, tol: f64) -> Score {
        // A mask is picked by its boundary only (docs/adr/0310 §4).
        let interior = self.flags(it).pick_interior && !self.is_mask(it.id);
        let mut out = Score {
            edge: None,
            area: None,
        };
        // Only the pieces whose boxes come within the reach (docs/adr/9398): an edge nearer than the reach, or an area
        // round `p`, lies in its piece's box.
        let reach = tol * 1.5;
        let near = Bounds {
            min_x: p.x - reach,
            min_y: p.y - reach,
            max_x: p.x + reach,
            max_y: p.y + reach,
        };
        for e in it.shapes_in(&near) {
            let d = edge_distance(e, p, self.font);
            let t = if matches!(
                e,
                Shape::Point { .. } | Shape::Text { .. } | Shape::Insert { .. }
            ) {
                tol * 1.5
            } else {
                tol
            };
            if d <= t && out.edge.is_none_or(|best| d < best) {
                out.edge = Some(d);
            }
            if !interior {
                continue;
            }
            let a = match e {
                Shape::Hatch { ring, holes, .. }
                    if point_in_polygon(p, ring)
                        && !holes.iter().flatten().any(|h| point_in_polygon(p, h)) =>
                {
                    // Slightly smaller than its boundary so the hatch wins over the parcel it fills.
                    Some(entity_area(e).unwrap_or(0.0) * 0.999)
                }
                // Net area: a parcel with a building hole still loses to the building.
                Shape::Polygon { .. } if inside_polygon(e, p) => {
                    Some(entity_area(e).unwrap_or(0.0))
                }
                Shape::Circle { c, r, .. } if hypot(p.x - c.x, p.y - c.y) < *r => Some(PI * r * r),
                Shape::Ellipse {
                    c,
                    major,
                    ratio,
                    t0,
                    t1,
                    ..
                } => {
                    let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
                    (is_full_ellipse(&g) && inside_ellipse(&g, p)).then(|| ellipse_area(&g))
                }
                _ => None,
            };
            if let Some(a) = a
                && out.area.is_none_or(|best| a < best)
            {
                out.area = Some(a);
            }
        }
        // A wall is picked inside its body too, as an area (docs/adr/0776 §3): its pieces are its faces' lines, so a
        // click between the faces of a 25 cm wall farther than the aperture from both picked nothing at 1:100 and
        // Ölçülü bölme said “click a wall's edge”.
        if interior
            && let Shape::Wall { pts, bulges, wall } = &it.shape
            && let Ok((outer, holes)) = crate::geom::wall::body(pts, bulges.as_deref(), wall)
            && point_in_polygon(p, &outer)
            && !holes.iter().flatten().any(|h| point_in_polygon(p, h))
        {
            let a = crate::geom::wall::area(pts, bulges.as_deref(), wall).unwrap_or(0.0);
            if out.area.is_none_or(|best| a < best) {
                out.area = Some(a);
            }
        }
        // An opening is picked in its gap, between its jambs (docs/adr/0798 §3): the wall's body runs on through it
        // as an area, so a click on a door in the wall picked the wall; the gap is smaller, the door goes first.
        if interior
            && let Shape::Opening { place, .. } = &it.shape
            && place.len() == 4
        {
            let ring = [place[0], place[2], place[3], place[1]];
            if point_in_polygon(p, &ring) {
                let a = (0..4)
                    .map(|i| ring[i].x * ring[(i + 1) % 4].y - ring[(i + 1) % 4].x * ring[i].y)
                    .sum::<f64>()
                    .abs()
                    / 2.0;
                if out.area.is_none_or(|best| a < best) {
                    out.area = Some(a);
                }
            }
        }
        // A room is picked on its floor too, as its net area (docs/adr/8023): its pieces are its outline and its
        // label, so a click on its floor picked nothing and a tagged room (Oda's, its label the tag's) could be chosen
        // only at its outline, from the click's list. Edges still go first, and so does anything smaller in it. A
        // slab is not: it covers the whole floor.
        if interior
            && let Shape::Space { parts, space } = &it.shape
            && space.slab.is_none()
            && let Some(a) = parts
                .iter()
                .filter(|part| crate::geom::region::inside_area(part, p))
                .map(crate::geom::region::net_area)
                .reduce(minimum)
            && out.area.is_none_or(|best| a < best)
        {
            out.area = Some(a);
        }
        out
    }

    /// Objects whose edges come within `tol` of `p` (not points or text),
    /// nearest first and in the document's order among equals: the first
    /// one a caller's filter accepts is what `PickIndex.hitEdge` picked.
    pub fn hit_edge(&self, p: Vec2, tol: f64) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = self
            .near(p, tol)
            .into_iter()
            .filter(|it| self.pickable(it))
            .filter(|it| {
                // A wall's faces are its pieces, no edge an edge tool acts on (docs/adr/0339 §1); an opening's symbol
                // likewise (docs/adr/0341 §2).
                !matches!(
                    it.shape,
                    Shape::Point { .. }
                        | Shape::Text { .. }
                        | Shape::Insert { .. }
                        | Shape::Wall { .. }
                        | Shape::Opening { .. }
                        | Shape::Space { .. }
                )
            })
            .map(|it| (it.id, edge_distance(&it.shape, p, self.font)))
            .filter(|&(_, d)| d <= tol)
            .collect();
        // Stable, and −0 equals 0 as in `d < best.d`: equal distances keep the document's order.
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    /// The smallest visible closed shape (polygon, closed polyline, circle, full ellipse, closed
    /// spline) containing `p`, with its ring: the boundary a hatch fills.
    pub fn enclosing(&self, p: Vec2) -> Option<(f64, Vec<Vec2>)> {
        let mut best: Option<(f64, Vec<Vec2>, f64)> = None;
        for it in self.near(p, 0.0).into_iter().filter(|it| self.pickable(it)) {
            let e = &it.shape;
            let ring = match e {
                // The part `p` is in, of a multi-part area (docs/adr/0143).
                Shape::Polygon { .. } if is_multi_part(e) => {
                    area_parts(e).iter().find_map(|part| {
                        let Shape::Polygon { pts, bulges, .. } = part else {
                            return None;
                        };
                        inside_polygon(part, p).then(|| polygon_ring(pts, bulges.as_deref()))
                    })
                }
                Shape::Polygon { pts, bulges, .. } => {
                    inside_polygon(e, p).then(|| polygon_ring(pts, bulges.as_deref()))
                }
                // A closed polyline, or an open one back at its start, as its area is (usage review G30-34,
                // docs/adr/9371): its ring with its arcs, its last bulge the closing edge's.
                Shape::Polyline { .. } => crate::ops::areas::areas_of_entity(e)
                    .first()
                    .map(|a| polygon_ring(&a.outer.pts, a.outer.bulges.as_deref())),
                Shape::Circle { .. } => Some(entity_outline(e, 96.0)),
                Shape::Ellipse {
                    c,
                    major,
                    ratio,
                    t0,
                    t1,
                    ..
                } => {
                    let g = ellipse_geom(*c, *major, *ratio, *t0, *t1);
                    is_full_ellipse(&g).then(|| tessellate_ellipse(&g, 256.0))
                }
                Shape::Spline { closed: true, .. } | Shape::Nurbs { closed: true, .. } => {
                    let mut r = entity_outline(e, 72.0);
                    r.pop();
                    Some(r)
                }
                _ => None,
            };
            let Some(ring) = ring else { continue };
            if !point_in_polygon(p, &ring) {
                continue;
            }
            let a = signed_area(&ring).abs();
            if best.as_ref().is_none_or(|b| a < b.2) {
                best = Some((it.id, ring, a));
            }
        }
        best.map(|(id, ring, _)| (id, ring))
    }

    /// Edges of every visible object overlapping `r`, one left out: boundaries for trim and extend.
    pub fn edges_in(&self, r: &Bounds, except: Option<f64>) -> Vec<Edge> {
        self.overlapping(r, except)
            .into_iter()
            .filter(|it| self.pickable(it))
            .flat_map(|it| it.shapes().flat_map(entity_edges))
            .collect()
    }

    /// Window (fully inside) or crossing (touching) selection, in the document's order.
    pub fn in_rect(&self, r: &Bounds, crossing: bool) -> Vec<f64> {
        let mut out = Vec::new();
        for it in self.candidates(&padded(*r, 0.0)) {
            if !self.pickable(it) {
                continue;
            }
            let b = &it.bounds;
            // Infinite lines are never "inside" a window; a crossing box catches them.
            let inf = infinite(&it.shape);
            let inside = !inf
                && b.min_x >= r.min_x
                && b.max_x <= r.max_x
                && b.min_y >= r.min_y
                && b.max_y <= r.max_y;
            if inside {
                out.push(it.id);
                continue;
            }
            if !crossing {
                continue;
            }
            let over = inf
                || (b.min_x <= r.max_x
                    && b.max_x >= r.min_x
                    && b.min_y <= r.max_y
                    && b.max_y >= r.min_y);
            if over && it.shapes().any(|s| touches_rect(s, r, self.font)) {
                out.push(it.id);
            }
        }
        out
    }
}

/// Distance from `p` to what can be clicked of an object: its edges, a
/// text's whole body, a dimension's value text.
pub fn edge_distance(e: &Shape, p: Vec2, font: Font) -> f64 {
    // A multi-point object by its nearest point (docs/adr/0174).
    if let Shape::Point { .. } = e
        && is_multi_part(e)
    {
        return area_parts(e)
            .iter()
            .fold(f64::INFINITY, |d, q| minimum(d, edge_distance(q, p, font)));
    }
    match e {
        // An insert is clicked at its insertion point until its block is expanded (docs/adr/0144).
        Shape::Point { p: q, .. } | Shape::Insert { p: q, .. } => {
            return hypot(p.x - q.x, p.y - q.y);
        }
        Shape::Text { p: at, .. } => {
            // Anywhere on the text body counts as a hit, where its alignment puts it (docs/adr/0145).
            let b = TextPlace::of(e)
                .map(|t| t.outline(font))
                .unwrap_or_default();
            if point_in_polygon(p, &b) {
                return 0.0;
            }
            let mut d = hypot(p.x - at.x, p.y - at.y);
            for i in 0..4 {
                let side = Edge::Seg {
                    a: b[i],
                    b: b[(i + 1) % 4],
                };
                d = minimum(d, closest_on_edge(&side, p).d);
            }
            return d;
        }
        // Anywhere inside it counts as a hit, as a text's body (docs/adr/0184 §2).
        Shape::Table { .. } => {
            let b = crate::entity::entity_vertices(e);
            if b.len() == 4 {
                if point_in_polygon(p, &b) {
                    return 0.0;
                }
                let mut d = f64::INFINITY;
                for i in 0..4 {
                    let side = Edge::Seg {
                        a: b[i],
                        b: b[(i + 1) % 4],
                    };
                    d = minimum(d, closest_on_edge(&side, p).d);
                }
                return d;
            }
        }
        // Its note's body counts as a text's; its line and landing as edges (docs/adr/0146 §4).
        Shape::Leader { .. } => {
            if let Some(b) = note_place(e).map(|t| t.outline(font)) {
                if point_in_polygon(p, &b) {
                    return 0.0;
                }
                let mut d = f64::INFINITY;
                for i in 0..4 {
                    let side = Edge::Seg {
                        a: b[i],
                        b: b[(i + 1) % 4],
                    };
                    d = minimum(d, closest_on_edge(&side, p).d);
                }
                for ed in entity_edges(e) {
                    d = minimum(d, closest_on_edge(&ed, p).d);
                }
                return d;
            }
        }
        _ => {}
    }
    let mut d = f64::INFINITY;
    if let Shape::Dimension { height, .. } = e
        && let Some(l) = dimension_geom(e).and_then(|g| layout_dimension(&g))
    {
        // The value text is part of the dimension: clicking it selects the dimension.
        d = maximum(0.0, hypot(p.x - l.text_at.x, p.y - l.text_at.y) - height);
    }
    for ed in entity_edges(e) {
        d = minimum(d, closest_on_edge(&ed, p).d);
    }
    d
}

fn rect_corner(r: &Bounds, i: usize) -> Vec2 {
    let k = i % 4;
    Vec2::new(
        if k == 1 || k == 2 { r.max_x } else { r.min_x },
        if k >= 2 { r.max_y } else { r.min_y },
    )
}

/// Whether an object touches a box: a point of its outline inside, the box's
/// centre inside its area, or an edge (a hole's included) crossing the box;
/// a leader also by its note's body, measured in `font`.
pub fn touches_rect(e: &Shape, r: &Bounds, font: Font) -> bool {
    // A multi-part area touches it when one of its parts does (docs/adr/0143).
    if is_multi_part(e) {
        return area_parts(e).iter().any(|part| touches_rect(part, r, font));
    }
    let pts = entity_outline(e, 32.0);
    let in_r = |q: &Vec2| q.x >= r.min_x && q.x <= r.max_x && q.y >= r.min_y && q.y <= r.max_y;
    if pts.iter().any(in_r) {
        return true;
    }
    // A leader's note as its box: a corner in the window, the window's middle in it, or a side across it (docs/adr/0146 §4).
    if let Some(body) = note_place(e).map(|t| t.outline(font)) {
        let centre = Vec2::new((r.min_x + r.max_x) / 2.0, (r.min_y + r.max_y) / 2.0);
        let across = (0..4).any(|i| {
            (0..4).any(|j| {
                seg_seg(
                    body[i],
                    body[(i + 1) % 4],
                    rect_corner(r, j),
                    rect_corner(r, j + 1),
                    1e-9,
                )
                .is_some()
            })
        });
        if body.iter().any(in_r) || point_in_polygon(centre, &body) || across {
            return true;
        }
    }
    let centre = Vec2::new((r.min_x + r.max_x) / 2.0, (r.min_y + r.max_y) / 2.0);
    let inside = match e {
        Shape::Polygon { .. } => inside_polygon(e, centre),
        Shape::Hatch { ring, holes, .. } => {
            point_in_polygon(centre, ring)
                && !holes.iter().flatten().any(|h| point_in_polygon(centre, h))
        }
        _ => false,
    };
    if inside {
        return true;
    }
    // A window crossing a hole's boundary touches the polygon.
    for h in polygon_holes(e) {
        for i in 0..h.len() {
            for j in 0..4 {
                if seg_seg(
                    h[i],
                    h[(i + 1) % h.len()],
                    rect_corner(r, j),
                    rect_corner(r, j + 1),
                    1e-9,
                )
                .is_some()
                {
                    return true;
                }
            }
        }
    }
    let n = if is_closed_outline(e) {
        pts.len()
    } else {
        pts.len().saturating_sub(1)
    };
    for i in 0..n {
        for j in 0..4 {
            if seg_seg(
                pts[i],
                pts[(i + 1) % pts.len()],
                rect_corner(r, j),
                rect_corner(r, j + 1),
                1e-9,
            )
            .is_some()
            {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(items: &[String]) -> Store {
        let mut s = Store::new();
        s.put_json(&format!("[{}]", items.join(","))).unwrap();
        s
    }

    fn square(id: u32, x: f64, y: f64, side: f64) -> String {
        format!(
            r#"{{"id":{id},"layerId":"a","attrs":{{}},"kind":"polygon","pts":[{{"x":{x},"y":{y}}},{{"x":{},"y":{y}}},{{"x":{},"y":{}}},{{"x":{x},"y":{}}}]}}"#,
            x + side,
            x + side,
            y + side,
            y + side
        )
    }

    fn line(id: u32, a: (f64, f64), b: (f64, f64)) -> String {
        format!(
            r#"{{"id":{id},"layerId":"a","attrs":{{}},"kind":"line","a":{{"x":{},"y":{}}},"b":{{"x":{},"y":{}}}}}"#,
            a.0, a.1, b.0, b.1
        )
    }

    fn point(id: u32, x: f64, y: f64) -> String {
        format!(
            r#"{{"id":{id},"layerId":"a","attrs":{{}},"kind":"point","p":{{"x":{x},"y":{y}}}}}"#
        )
    }

    #[test]
    fn hits_come_most_specific_first_and_the_first_is_the_pick() {
        // A parcel, a building in it, a line and a point near the click.
        let s = store(&[
            square(1, 0.0, 0.0, 10.0),
            square(2, 2.0, 2.0, 2.0),
            line(3, (0.0, 3.0), (10.0, 3.0)),
            point(4, 3.1, 3.1),
        ]);
        let at = Vec2::new(3.0, 3.05);
        assert_eq!(s.hits(at, 0.2), vec![3.0, 4.0, 2.0, 1.0]);
        assert_eq!(s.hit(at, 0.2), Some(3.0));
        // Inside the parcel only: its area alone.
        assert_eq!(s.hits(Vec2::new(8.0, 8.0), 0.2), vec![1.0]);
        assert!(s.hits(Vec2::new(50.0, 50.0), 0.2).is_empty());
        // Wherever it is clicked, the first of the hits is the pick.
        for i in 0..60 {
            for j in 0..60 {
                let p = Vec2::new(-1.0 + f64::from(i) * 0.2, -1.0 + f64::from(j) * 0.2);
                assert_eq!(s.hits(p, 0.25).first().copied(), s.hit(p, 0.25), "{p:?}");
            }
        }
    }

    /// Nearest first is the same answer (docs/adr/9234): a dense drawing of a big tree (lines on a grid, two lines
    /// lying on each other, nested areas, points), clicked over a grid at a near and a far view's reach, gives the pick
    /// the whole reach's candidates give, ties to the document's order included.
    #[test]
    fn the_nearest_first_pick_is_the_whole_reach_s_pick() {
        let mut items = Vec::new();
        let mut id = 1;
        for i in 0..40 {
            for j in 0..40 {
                let (x, y) = (f64::from(i) * 5.0, f64::from(j) * 5.0);
                items.push(line(id, (x, y), (x + 3.0, y + 1.0)));
                id += 1;
                if (i + j) % 7 == 0 {
                    items.push(point(id, x + 1.0, y + 2.5));
                    id += 1;
                }
            }
        }
        // Two lines on each other: the earlier is picked.
        items.push(line(id, (100.5, 50.5), (104.5, 50.5)));
        items.push(line(id + 1, (100.5, 50.5), (104.5, 50.5)));
        items.push(square(id + 2, -50.0, -50.0, 300.0));
        items.push(square(id + 3, 60.0, 60.0, 30.0));
        let s = store(&items);
        let whole = |p: Vec2, tol: f64| {
            let (edge, area) = s.hit_within(p, tol, tol * 1.5);
            edge.or(area).map(|(id, _)| id)
        };
        for tol in [0.3, 2.0, 40.0] {
            for i in 0..50 {
                for j in 0..50 {
                    let p = Vec2::new(-10.0 + f64::from(i) * 4.37, -10.0 + f64::from(j) * 4.37);
                    assert_eq!(s.hit(p, tol), whole(p, tol), "{p:?} at {tol}");
                }
            }
        }
        assert_eq!(s.hit(Vec2::new(104.0, 50.55), 0.3), Some(f64::from(id)));
    }
}
