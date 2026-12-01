//! `cad.hatchpatterns.edit`'s fromObjects (docs/adr/9387, Seçimden desen oluştur): a pattern made from the lines and
//! dots drawn in a tile. The tile's box is `tile`, else a closed rectangle among the objects (left out of the
//! pattern), else the box around them. Each straight edge and point inside it becomes a line family repeating the box
//! edge to edge (`kentos_geometry_core::geom::tile_pattern`); what lies outside is cut away and said. The numbers are
//! in `unit`: the drawing's lengths, or millimetres or inches on paper read at the drawing scale.
//!
//! The checks, in order: the name; a pattern of that name without `replace`; the ids; each object a line, a straight
//! polyline or area, or a point; the box; something inside it; each line along a direction the box repeats; the
//! pattern's rules.

use kentos_commands::units::Scale;
use kentos_commands::{
    CommandWarning, Entity, HatchPatternDef, HatchPatternUnit, HatchPatternsEdit, PatternLine,
    TileBox, Vec2, hatch_patterns_problem, same_hatch_pattern_name,
};
use kentos_domain::Document;
use kentos_geometry_core::geom::tile_pattern::{TileProblem, tile_families};

use crate::checks::{self, Stop, error, fail};
use crate::codes;

/// The pattern a fromObjects makes, and what it says.
pub(crate) struct Made {
    pub def: HatchPatternDef,
    pub warnings: Vec<CommandWarning>,
}

/// A straight edge drawn in the tile and where the input names its object (`uids[at]`).
type Edge = ([f64; 2], [f64; 2], usize);

/// The pattern `input` makes in `doc`, or why none.
pub(crate) fn made(doc: &Document, input: &HatchPatternsEdit) -> Result<Made, Stop> {
    let Some(name) = input.name.as_deref().filter(|n| !checks::is_blank(n)) else {
        return Err(fail(
            codes::EMPTY_NAME,
            "Yeni desenin adını verin (name).".into(),
            "name",
        ));
    };
    let name = name.trim();
    if !input.replace
        && doc
            .settings()
            .hatch_patterns
            .iter()
            .any(|d| same_hatch_pattern_name(&d.name, name))
    {
        return Err(fail(
            codes::INVALID_HATCH_PATTERN,
            format!(
                "“{name}” adlı tarama deseni projede var. Değiştirmek için replace verin ya da başka bir ad seçin."
            ),
            "name",
        ));
    }
    let uids = input.uids.as_deref().unwrap_or_default();
    checks::uids(uids, "Desen olacak nesne verilmedi.")?;
    let named = checks::named(doc, uids)?;
    let mut edges: Vec<Edge> = Vec::new();
    let mut dots: Vec<([f64; 2], usize)> = Vec::new();
    // Each object's rings: its points and whether it closes.
    let mut rectangles: Vec<(usize, [f64; 4])> = Vec::new();
    for &(at, _, entity, uid) in &named {
        let mut rings: Vec<(Vec<Vec2>, bool)> = Vec::new();
        let straight =
            |bulges: &Option<Vec<f64>>| bulges.as_ref().is_none_or(|b| b.iter().all(|v| *v == 0.0));
        let refuse = |what: &str| {
            Stop::failed(error(
                codes::TILE_NOT_LINEWORK,
                format!(
                    "“{uid}” {what}; desen yalnız doğru çizgilerden ve noktalardan olur. Onu kısa doğrulara bölün ya da seçimden çıkarın."
                ),
                Some(format!("uids[{at}]")),
            ))
        };
        match entity {
            Entity::Line(l) => rings.push((vec![l.a, l.b], false)),
            Entity::Point(p) => dots.push(([p.p.x, p.p.y], at)),
            Entity::Polyline(p) | Entity::Polygon(p) => {
                let area = matches!(entity, Entity::Polygon(_));
                if !straight(&p.bulges) {
                    return Err(refuse("yaylı bir çoklu çizgi"));
                }
                rings.push((p.pts.clone(), area || p.closed));
                for h in p.holes.iter().flatten() {
                    if !straight(&h.bulges) {
                        return Err(refuse("yaylı bir çoklu çizgi"));
                    }
                    rings.push((h.pts.clone(), true));
                }
                for part in p.parts.iter().flatten() {
                    if !straight(&part.bulges) {
                        return Err(refuse("yaylı bir çoklu çizgi"));
                    }
                    rings.push((part.pts.clone(), area));
                    for h in part.holes.iter().flatten() {
                        rings.push((h.pts.clone(), true));
                    }
                }
            }
            Entity::Arc(_) => return Err(refuse("bir yay")),
            Entity::Circle(_) => return Err(refuse("bir daire")),
            Entity::Text(_) => return Err(refuse("bir yazı")),
            Entity::Insert(_) => return Err(refuse("bir blok")),
            _ => return Err(refuse("bir çizgi ya da nokta değil")),
        }
        // A closed rectangle along the axes is the box the tile is drawn in, not its line work.
        if input.tile.is_none()
            && rings.len() == 1
            && rings[0].1
            && let Some(rect) = rectangle(&rings[0].0)
        {
            rectangles.push((at, rect));
            continue;
        }
        for (pts, closed) in rings {
            for w in pts.windows(2) {
                edges.push(([w[0].x, w[0].y], [w[1].x, w[1].y], at));
            }
            if closed
                && pts.len() > 2
                && let (Some(first), Some(last)) = (pts.first(), pts.last())
                && first != last
            {
                edges.push(([last.x, last.y], [first.x, first.y], at));
            }
        }
    }
    // The box: given, a rectangle drawn (the largest), else around what is drawn.
    let rect = match input.tile {
        Some(TileBox { min, max }) => {
            if ![min.x, min.y, max.x, max.y].iter().all(|v| v.is_finite())
                || max.x <= min.x
                || max.y <= min.y
            {
                return Err(fail(
                    codes::INVALID_TILE,
                    "Karonun kutusu (tile) sonlu sayılarla, min'i max'ın sol altında verilmeli.".into(),
                    "tile",
                ));
            }
            [min.x, min.y, max.x, max.y]
        }
        None => match rectangles
            .iter()
            .max_by(|a, b| area(&a.1).total_cmp(&area(&b.1)))
        {
            Some((_, r)) => *r,
            None => around(&edges, &dots).ok_or_else(|| {
                fail(
                    codes::INVALID_TILE,
                    "Seçimin kutusu bir doğrultuda sıfır. Karonun kutusunu bir dikdörtgenle çizip seçime katın ya da tile verin."
                        .into(),
                    "tile",
                )
            })?,
        },
    };
    // The other rectangles are line work of the tile.
    if input.tile.is_none() && rectangles.len() > 1 {
        let largest = rectangles
            .iter()
            .max_by(|a, b| area(&a.1).total_cmp(&area(&b.1)))
            .map(|(at, _)| *at);
        for (at, r) in &rectangles {
            if Some(*at) != largest {
                let c = [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]];
                for k in 0..4 {
                    edges.push((c[k], c[(k + 1) % 4], *at));
                }
            }
        }
    }
    let unit = input.unit.unwrap_or(HatchPatternUnit::Drawing);
    let unit_metres = Scale::from_unit(crate::units_change::unit_of(doc)).apply(1.0);
    let k = 1.0 / unit.metres(doc.settings().plot_scale, unit_metres);
    let local = |p: [f64; 2]| [(p[0] - rect[0]) * k, (p[1] - rect[1]) * k];
    let mut outside = 0usize;
    let mut segments = Vec::new();
    let mut owners = Vec::new();
    for (a, b, at) in &edges {
        match clip(*a, *b, &rect) {
            Some((ca, cb, cut)) => {
                if cut {
                    outside += 1;
                }
                segments.push((local(ca), local(cb)));
                owners.push(*at);
            }
            None => outside += 1,
        }
    }
    let mut points = Vec::new();
    for (p, _) in &dots {
        if p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3] {
            points.push(local(*p));
        } else {
            outside += 1;
        }
    }
    let (w, h) = ((rect[2] - rect[0]) * k, (rect[3] - rect[1]) * k);
    let families = tile_families(w, h, &segments, &points).map_err(|problem| match problem {
        TileProblem::Box => fail(
            codes::INVALID_TILE,
            "Karonun kutusu eni ve boyu sıfırdan büyük bir dikdörtgen olmalı.".into(),
            "tile",
        ),
        TileProblem::Empty => fail(
            codes::TILE_EMPTY,
            "Karonun kutusunun içinde desen olacak çizgi ya da nokta yok. Kutunun içine çizin ya da kutuyu büyütün."
                .into(),
            "uids",
        ),
        TileProblem::NotRepeating(i) => {
            let at = owners.get(i).copied().unwrap_or_default();
            Stop::failed(error(
                codes::TILE_NOT_REPEATING,
                format!(
                    "“{}” nesnesinin bir çizgisi karonun kendini tekrarladığı bir yönde değil: bir sonraki karoda sürmez. Çizginin uçlarını karonun köşelerine ya da kenarlarını eşit bölen noktalara koyun.",
                    uids.get(at).map_or("", String::as_str)
                ),
                Some(format!("uids[{at}]")),
            ))
        }
    })?;
    let def = HatchPatternDef {
        name: name.to_owned(),
        description: String::new(),
        unit,
        lines: families
            .into_iter()
            .map(|f| PatternLine {
                angle: f.angle,
                origin: f.origin,
                offset: f.offset,
                dashes: f.dashes,
            })
            .collect(),
        source: None,
        tile: None,
        category: None,
    };
    if let Some(problem) = hatch_patterns_problem(std::slice::from_ref(&def)) {
        return Err(fail(
            codes::INVALID_HATCH_PATTERN,
            format!("Karodan desen olmadı: {problem}."),
            "uids",
        ));
    }
    let mut warnings = Vec::new();
    if outside > 0 {
        warnings.push(CommandWarning {
            code: codes::TILE_OUTSIDE.into(),
            message: format!(
                "Karonun kutusunun dışında kalan {outside} çizgi ya da nokta (ya da parçası) desene alınmadı."
            ),
            path: Some("uids".into()),
        });
    }
    Ok(Made { def, warnings })
}

/// A closed ring of four corners along the axes (a fifth equal to the first allowed): its box.
fn rectangle(pts: &[Vec2]) -> Option<[f64; 4]> {
    let pts = match pts {
        [rest @ .., last] if pts.len() == 5 && Some(last) == rest.first() => rest,
        _ => pts,
    };
    if pts.len() != 4 {
        return None;
    }
    let along_axes = (0..4).all(|i| {
        let (a, b) = (pts[i], pts[(i + 1) % 4]);
        (a.x == b.x) != (a.y == b.y)
    });
    if !along_axes {
        return None;
    }
    let xs = pts.iter().map(|p| p.x);
    let ys = pts.iter().map(|p| p.y);
    let r = [
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    ];
    (r[2] > r[0] && r[3] > r[1]).then_some(r)
}

fn area(r: &[f64; 4]) -> f64 {
    (r[2] - r[0]) * (r[3] - r[1])
}

/// The box around the edges and dots; none when it is flat.
fn around(edges: &[Edge], dots: &[([f64; 2], usize)]) -> Option<[f64; 4]> {
    let mut r = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    let points = edges
        .iter()
        .flat_map(|(a, b, _)| [*a, *b])
        .chain(dots.iter().map(|(p, _)| *p));
    for p in points {
        r = [
            r[0].min(p[0]),
            r[1].min(p[1]),
            r[2].max(p[0]),
            r[3].max(p[1]),
        ];
    }
    (r[2] > r[0] && r[3] > r[1]).then_some(r)
}

/// The part of a→b inside the box (Liang–Barsky), and whether some of it was cut away; none when it is all outside.
fn clip(a: [f64; 2], b: [f64; 2], r: &[f64; 4]) -> Option<([f64; 2], [f64; 2], bool)> {
    let d = [b[0] - a[0], b[1] - a[1]];
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-d[0], a[0] - r[0]),
        (d[0], r[2] - a[0]),
        (-d[1], a[1] - r[1]),
        (d[1], r[3] - a[1]),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t0 >= t1 {
        return None;
    }
    let at = |t: f64| match t {
        0.0 => a,
        1.0 => b,
        _ => [a[0] + t * d[0], a[1] + t * d[1]],
    };
    Some((at(t0), at(t1), t0 > 0.0 || t1 < 1.0))
}
