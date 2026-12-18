//! `cad.zoning.parcels.layout` v1 (Parsellere böl, docs/adr/9255 §18): a block of the zoning plan laid out in parcels by
//! strips square to its front, one undo step “Parsellere böl”. The shared cases are
//! `fixtures/commands/v1/cad.zoning.parcels.layout.json`.
//!
//! - **Front:** an edge of the block's outer ring (absent: its longest); u runs along it, n into the block.
//! - **Strips:** the block's extent along u is cut square to it every `frontage`: `spread` shares the remainder out
//!   (n = ⌊extent / frontage⌋ equal parcels), `last` gives it to the last parcel, `separate` makes it a parcel of its
//!   own. With two rows the block is cut along the middle of its depth too. With `area` the cuts are where the block's
//!   area before them reaches k × rows × area (spread: k × total / n), found by halving the interval 64 times.
//! - **Numbers:** clockwise round the block (the front row along the front, the back row back), from the parcel
//!   farthest north-west (AADHY m.21), from 1.
//! - **Least (PAİY m.6):** for dwellings and commerce a frontage of 6 m (≤ 4 storeys; 6 + 0,60 a storey above 4; 12 m
//!   from 10), plus the side gardens the order asks (ayrık two, ikiz and blok one, bitişik none; 3 m, 0,50 a storey
//!   above 4), and a depth of 13 m plus the front garden (`OnCekme`, else 5 m); industry 30 m, a fuel station 40 m.
//!   A parcel below them is named in a warning and laid out all the same. A corner parcel (two of its edges facing a
//!   road) takes the front garden in place of the side garden on its road side (m.6/2): ayrık front + side + 6 m, ikiz
//!   and blok front + 6 m. With `cornerWider` the strips at an end of the block that faces a road are wider by the
//!   front garden less the side garden (docs/adr/9255 §34).

use std::collections::BTreeMap;

use kentos_commands::{
    CommandResult, CommandWarning, Entity, EntityBase, MAX_LAYOUT_PARCELS, ObjectLook,
    PARCEL_LAYER, ParcelMethod, ParcelRemainder, PathEntity, ZONING_USE_FIELD,
    ZoningParcelsLaidOut, ZoningParcelsLayout,
};
use kentos_domain::plan_sources::{area_geometry, areas_of};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::geom::arrangement::{Area, Source};
use kentos_geometry_core::geom::bulge::{bulge_arc, bulge_at, segment_mid};
use kentos_geometry_core::geom::centroid::shape_centroid;
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geom::region::{inside_area, net_area, split_area};
use kentos_geometry_core::ops::parcel_box::{box_parcels, road_frontage};
use kentos_geometry_core::ops::parcel_skeleton::{
    Remainder, SkeletonFail, SkeletonLayout, skeleton_parcels,
};
use kentos_geometry_core::vec2::Vec2;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::zoning_roads::number_text;
use crate::zoning_uses;

/// The undo step's name.
pub const STEP: &str = "Parsellere böl";

fn fail(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.to_owned())))
}

/// The least frontage and depth PAİY m.6 asks of a parcel of the block, m; none for a use it gives none for.
pub fn least(e: &Entity) -> Option<(f64, f64)> {
    let attr = |k: &str| {
        e.base()
            .attrs
            .get(k)
            .map(|v| v.trim().to_owned())
            .unwrap_or_default()
    };
    let usage = attr(ZONING_USE_FIELD);
    let number = |k: &str| {
        attr(k)
            .replace(',', ".")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
    };
    let front = number(zoning_uses::FRONT_FIELD).unwrap_or(5.0);
    let depth = 13.0 + front;
    if usage.starts_with("sanayi") || usage == "kucuk-sanayi" {
        return Some((30.0, depth));
    }
    if usage == "akaryakit" {
        return Some((40.0, depth));
    }
    let dwelling_or_trade = matches!(
        usage.as_str(),
        "konut"
            | "gelisme-konut"
            | "yerlesik-konut"
            | "ticaret"
            | "ticaret-konut"
            | "ticaret-turizm"
            | "ticaret-turizm-konut"
    );
    if !dwelling_or_trade {
        return None;
    }
    let storeys = number(zoning_uses::FLOORS_FIELD).unwrap_or(4.0).max(1.0);
    let above = (storeys - 4.0).max(0.0);
    let base = if storeys >= 10.0 {
        12.0
    } else {
        6.0 + 0.6 * above
    };
    let side = 3.0 + 0.5 * above;
    let sides = match attr(zoning_uses::ORDER_FIELD).as_str() {
        "B" => 0.0,
        "I" | "BL" => 1.0,
        _ => 2.0,
    };
    Some((base + sides * side, depth))
}

/// A parcel worked out: its area, how wide along the front and how deep it is.
struct Piece {
    area: Area,
    centroid: Vec2,
    wide: f64,
    deep: f64,
    /// Two of its edges face a road.
    corner: bool,
}

/// Whether the edge `a`–`b` faces a road of `roads`: its middle half the road's width from the axis (as Yapı yaklaşma
/// sınırı reads a front).
fn faces_road(a: Vec2, b: Vec2, roads: &[(Vec<Vec2>, f64)]) -> bool {
    let m = v((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    roads.iter().any(|(axis, w)| {
        axis.windows(2)
            .any(|s| (distance_to_segment(m, s[0], s[1]) - w / 2.0).abs() < 0.05)
    })
}

/// The least frontage of a corner parcel of the block (m.6/2): the front garden in place of one side garden; none
/// where `least` gives none.
pub fn least_corner(e: &Entity) -> Option<f64> {
    let (wide, _) = least(e)?;
    let attr = |k: &str| {
        e.base()
            .attrs
            .get(k)
            .map(|v| v.trim().replace(',', "."))
            .unwrap_or_default()
    };
    let usage = attr(ZONING_USE_FIELD);
    if usage.starts_with("sanayi") || usage == "kucuk-sanayi" || usage == "akaryakit" {
        return Some(wide);
    }
    let storeys = attr(zoning_uses::FLOORS_FIELD)
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(4.0)
        .max(1.0);
    let side = 3.0 + 0.5 * (storeys - 4.0).max(0.0);
    let front = attr(zoning_uses::FRONT_FIELD)
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(5.0);
    Some(match attr(zoning_uses::ORDER_FIELD).as_str() {
        "B" => wide,
        _ => wide - side + front,
    })
}

/// What may be written.
struct Laid {
    pieces: Vec<Piece>,
    removed: Vec<Slot>,
    attrs: BTreeMap<String, String>,
    short: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

fn check(doc: &Document, input: &ZoningParcelsLayout) -> Result<Laid, Stop> {
    checks::uids(
        std::slice::from_ref(&input.block),
        "Parsellenecek ada verilmedi.",
    )
    .map_err(|_| {
        fail(
            codes::INVALID_UID,
            format!(
                "“{}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir.",
                input.block
            ),
            "block",
        )
    })?;
    let Some((slot, e)) = Uuid::parse_str(&input.block)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .and_then(|s| Some((s, doc.get(s)?)))
    else {
        return Err(fail(
            codes::ENTITY_NOT_FOUND,
            format!("“{}” kimlikli nesne çizimde yok.", input.block),
            "block",
        ));
    };
    if !zoning_uses::is_decision(doc, e) {
        return Err(fail(
            codes::NOT_A_DECISION,
            "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; parsel adaya verilir.",
            "block",
        ));
    }
    match input.area {
        Some(a) => checks::finite(
            a,
            "Parsel alanı",
            "Metrekare olarak sonlu bir sayı verin.",
            "area",
        )?,
        None => checks::finite(
            input.frontage,
            "Cephe",
            "Metre olarak sonlu bir sayı verin.",
            "frontage",
        )?,
    }
    let boxed = input.method == ParcelMethod::Box;
    if boxed {
        if input.area.is_none() {
            return Err(fail(
                codes::INVALID_INPUT,
                "Kutu yöntemi parsel alanıyla böler; parsel alanını (area) verin.",
                "area",
            ));
        }
        checks::finite(
            input.frontage,
            "Cephe",
            "Metre olarak sonlu bir sayı verin.",
            "frontage",
        )?;
        if input.frontage < 0.0 {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "Kutu yönteminde cephe her parselin yola bakan en az boyudur; 0 ya da daha büyük olmalı, verilen {}.",
                    number_text(input.frontage)
                ),
                "frontage",
            ));
        }
    }
    let skeleton = input.method == ParcelMethod::Skeleton;
    if skeleton {
        if input.area.is_some() {
            return Err(fail(
                codes::INVALID_INPUT,
                "İskelet yöntemi parselleri cepheyle böler; parsel alanı verilmez. Alanla bölmek için şerit ya da kutu yöntemini seçin.",
                "area",
            ));
        }
        if input.frontage <= 0.0 {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "İskelet yönteminde cephe 0'dan büyük olmalı; verilen {}.",
                    number_text(input.frontage)
                ),
                "frontage",
            ));
        }
    }
    if input.rows != 1 && input.rows != 2 {
        return Err(fail(
            codes::INVALID_INPUT,
            format!("Sıra 1 ya da 2 olur; verilen {}.", input.rows),
            "rows",
        ));
    }
    let Some(area) = areas_of(e)
        .into_iter()
        .max_by(|a, b| net_area(a).total_cmp(&net_area(b)))
    else {
        return Err(fail(codes::NOT_A_DECISION, "Adanın alanı yok.", "block"));
    };
    let ring: Vec<Vec2> = (0..area.outer.pts.len())
        .map(|i| {
            let p = area.outer.pts[i];
            v(p.x, p.y)
        })
        .collect();
    let n = ring.len();
    let edge_len = |i: usize| {
        kentos_num::hypot(
            ring[(i + 1) % n].x - ring[i].x,
            ring[(i + 1) % n].y - ring[i].y,
        )
    };
    let front = match input.front {
        Some(i) if (i as usize) < n => i as usize,
        Some(i) => {
            return Err(fail(
                codes::INVALID_INPUT,
                format!("Adanın dış halkasında {n} kenar var; {i}. kenar yok (0'dan sayılır)."),
                "front",
            ));
        }
        // The longest edge that faces a road (its middle half the road's width from the axis), else the longest; the
        // first of equals.
        None => {
            let roads = road_axes(doc);
            let faces = |i: usize| {
                let (p, q) = (ring[i], ring[(i + 1) % n]);
                let m = v((p.x + q.x) / 2.0, (p.y + q.y) / 2.0);
                roads.iter().any(|(axis, w)| {
                    axis.windows(2)
                        .any(|s| (distance_to_segment(m, s[0], s[1]) - w / 2.0).abs() < 0.05)
                })
            };
            let longest = |of: &dyn Fn(usize) -> bool| {
                (0..n)
                    .filter(|i| of(*i))
                    .fold(None, |best: Option<usize>, i| match best {
                        Some(b) if edge_len(b) >= edge_len(i) => Some(b),
                        _ => Some(i),
                    })
            };
            longest(&faces).or_else(|| longest(&|_| true)).unwrap_or(0)
        }
    };
    let (a, b) = (ring[front], ring[(front + 1) % n]);
    let length = edge_len(front);
    let total = net_area(&area);
    if let Some(target) = input.area
        && !(target > 0.0 && target * f64::from(input.rows) <= total)
    {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "Parsel alanı 0'dan büyük, en çok adanın bir sırası kadar ({} m²) olmalı; verilen {}.",
                number_text(total / f64::from(input.rows)),
                number_text(target)
            ),
            "area",
        ));
    }
    if !skeleton && input.area.is_none() && (input.frontage <= 0.0 || input.frontage > length) {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "Cephe 0'dan büyük, en çok cephe kenarı kadar ({} m) olmalı; verilen {}.",
                number_text(length),
                number_text(input.frontage)
            ),
            "frontage",
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    crate::parcels::check_layer(doc)?;
    let (ux, uy) = ((b.x - a.x) / length, (b.y - a.y) / length);
    let centroid = shape_centroid(&crate::geometry::shape(e)).map_or(a, |c| v(c.x, c.y));
    // n points into the block.
    let inward = (centroid.x - a.x) * -uy + (centroid.y - a.y) * ux >= 0.0;
    let (nx, ny) = if inward { (-uy, ux) } else { (uy, -ux) };
    let s = |p: Vec2| (p.x - a.x) * ux + (p.y - a.y) * uy;
    let t = |p: Vec2| (p.x - a.x) * nx + (p.y - a.y) * ny;
    let (smin, smax) = ring
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(s(*p)), hi.max(s(*p)))
        });
    let (tmin, tmax) = ring
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(t(*p)), hi.max(t(*p)))
        });
    let span = smax - smin;
    let at = |ss: f64, tt: f64| v(a.x + ux * ss + nx * tt, a.y + uy * ss + ny * tt);
    // The road fronts: the block's edges that face a road (the box method keeps each parcel on one).
    let fronts: Vec<(Vec2, Vec2)> = {
        let roads = road_axes(doc);
        (0..n)
            .map(|i| (ring[i], ring[(i + 1) % n]))
            .filter(|(p, q)| faces_road(*p, *q, &roads))
            .collect()
    };
    let pieces_raw = if boxed {
        if fronts.is_empty() {
            return Err(fail(
                codes::INVALID_INPUT,
                "Adanın yola bakan kenarı yok; kutu yöntemi her parseli bir yola çıkarır.",
                "block",
            ));
        }
        box_parcels(&area, &fronts, input.area.unwrap_or(total), input.frontage)
            .into_iter()
            .map(|a| (a, None))
            .collect()
    } else if skeleton {
        skeleton_pieces(doc, e, &area, input)?
            .into_iter()
            .map(|p| (p.area, Some(p.wide)))
            .collect()
    } else {
        let cuts: Vec<f64> = if let Some(target) = input.area {
            area_cuts(
                &area,
                total,
                target * f64::from(input.rows),
                input.remainder,
                |c| {
                    // The block's area before the line s = c.
                    let slab = Area {
                        outer: kentos_geometry_core::geom::arrangement::Ring {
                            pts: kentos_geometry_core::coords::Coords::plane(vec![
                                at(smin - 1.0, tmin - 1.0),
                                at(c, tmin - 1.0),
                                at(c, tmax + 1.0),
                                at(smin - 1.0, tmax + 1.0),
                            ]),
                            bulges: None,
                        },
                        holes: Vec::new(),
                    };
                    kentos_geometry_core::geom::region::intersect_areas(&[area.clone(), slab])
                        .iter()
                        .map(net_area)
                        .sum()
                },
                (smin, smax),
            )
        } else {
            // A corner strip's extra width at each end that faces a road (cornerWider): the rest is cut as usual.
            let extra = if input.corner_wider {
                least(e)
                    .zip(least_corner(e))
                    .map_or(0.0, |((wide, _), corner)| (corner - wide).max(0.0))
            } else {
                0.0
            };
            let roads = road_axes(doc);
            let end_faces = |at_end: &dyn Fn(Vec2) -> bool| {
                (0..n).any(|i| {
                    let (p, q) = (ring[i], ring[(i + 1) % n]);
                    at_end(p) && at_end(q) && faces_road(p, q, &roads)
                })
            };
            let lead = if extra > 0.0 && end_faces(&|p| s(p) - smin < 1e-6) {
                extra
            } else {
                0.0
            };
            let tail = if extra > 0.0 && end_faces(&|p| smax - s(p) < 1e-6) {
                extra
            } else {
                0.0
            };
            let (from, span) = (smin + lead, (span - lead - tail).max(0.0));
            let whole = (span / input.frontage + 1e-9).floor().max(1.0);
            match input.remainder {
                ParcelRemainder::Spread => (1..whole as usize)
                    .map(|k| from + k as f64 * span / whole)
                    .collect(),
                ParcelRemainder::Last => (1..whole as usize)
                    .map(|k| from + k as f64 * input.frontage)
                    .collect(),
                ParcelRemainder::Separate => (1..=whole as usize)
                    .map(|k| from + k as f64 * input.frontage)
                    .filter(|c| from + span - c > 1e-6)
                    .collect(),
            }
        };
        let count = (cuts.len() + 1) * usize::from(input.rows);
        if count > MAX_LAYOUT_PARCELS {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "Ada {count} parsele bölünür; bir komutta en çok {MAX_LAYOUT_PARCELS}. Daha geniş bir cephe verin."
                ),
                "frontage",
            ));
        }
        let mut edges: Vec<Edge> = cuts
            .iter()
            .map(|c| Edge::Seg {
                a: at(*c, tmin - 1.0),
                b: at(*c, tmax + 1.0),
            })
            .collect();
        if input.rows == 2 {
            let mid = (tmin + tmax) / 2.0;
            edges.push(Edge::Seg {
                a: at(smin - 1.0, mid),
                b: at(smax + 1.0, mid),
            });
        }
        if edges.is_empty() {
            vec![(area.clone(), None)]
        } else {
            split_area(
                &area,
                &Source {
                    edges,
                    points: None,
                    cut: Some(true),
                    rise: None,
                },
            )
            .into_iter()
            .map(|a| (a, None))
            .collect()
        }
    };
    let block_c = centroid;
    let roads_all = road_axes(doc);
    let mut pieces: Vec<Piece> = pieces_raw
        .into_iter()
        .filter(|(p, _)| net_area(p) > 1e-6)
        .map(|(p, own_wide)| {
            let pts: Vec<Vec2> = (0..p.outer.pts.len())
                .map(|i| {
                    let q = p.outer.pts[i];
                    v(q.x, q.y)
                })
                .collect();
            let range = |f: &dyn Fn(Vec2) -> f64| {
                pts.iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| {
                        (lo.min(f(*q)), hi.max(f(*q)))
                    })
            };
            let (s0, s1) = range(&s);
            let (t0, t1) = range(&t);
            let (geometry_pts, _, _) = area_geometry(&p);
            let c = shape_of_points(&geometry_pts).unwrap_or(block_c);
            let corner = (0..pts.len())
                .filter(|&i| faces_road(pts[i], pts[(i + 1) % pts.len()], &roads_all))
                .count()
                >= 2;
            // The box method's parcel: its road frontage wide, as deep as its area over that; the skeleton's: along
            // its own front.
            let (wide, deep) = if let Some(wide) = own_wide {
                (wide, if wide > 0.0 { net_area(&p) / wide } else { 0.0 })
            } else if boxed {
                let wide = road_frontage(&p, &fronts);
                (wide, if wide > 0.0 { net_area(&p) / wide } else { 0.0 })
            } else {
                (s1 - s0, t1 - t0)
            };
            Piece {
                area: p,
                centroid: c,
                wide,
                deep,
                corner,
            }
        })
        .collect();
    // Clockwise round the block: the front row along the front against the ring's counter-clockwise run, the back row
    // back; the sequence starts at the parcel farthest north-west (AADHY m.21).
    let ccw = {
        let mut twice = 0.0;
        for i in 0..n {
            let (p, q) = (ring[i], ring[(i + 1) % n]);
            twice += p.x * q.y - q.x * p.y;
        }
        twice > 0.0
    };
    let mid = (tmin + tmax) / 2.0;
    let key = |p: &Piece| {
        let back = input.rows == 2 && t(p.centroid) > mid;
        let along = s(p.centroid);
        // Against the run on the front, with it on the back.
        let along = if back == ccw { along } else { -along };
        (u8::from(back), along)
    };
    if boxed || skeleton {
        // Clockwise round the block: by where the piece's longest road frontage lies along the block's ring (its
        // middle's place, counter-clockwise from the ring's first vertex), the farthest first.
        let ccw_ring: Vec<Vec2> = if ccw {
            ring.clone()
        } else {
            ring.iter().rev().copied().collect()
        };
        let place = |p: &Piece| -> f64 {
            let pts = p.area.outer.pts.as_slice();
            let m = pts.len();
            let len = |(a, b): &(Vec2, Vec2)| kentos_num::hypot(b.x - a.x, b.y - a.y);
            let mid = (0..m)
                .map(|i| (pts[i], pts[(i + 1) % m]))
                .filter(|(a, b)| {
                    fronts.iter().any(|(f, g)| {
                        distance_to_segment(*a, *f, *g) <= 1e-6
                            && distance_to_segment(*b, *f, *g) <= 1e-6
                    })
                })
                .max_by(|x, y| len(x).total_cmp(&len(y)))
                .map_or(p.centroid, |(a, b)| v((a.x + b.x) / 2.0, (a.y + b.y) / 2.0));
            let k = ccw_ring.len();
            let mut along = 0.0;
            let mut best = (f64::INFINITY, 0.0);
            for i in 0..k {
                let (a, b) = (ccw_ring[i], ccw_ring[(i + 1) % k]);
                let l = kentos_num::hypot(b.x - a.x, b.y - a.y);
                if l > 0.0 {
                    let tt = (((mid.x - a.x) * (b.x - a.x) + (mid.y - a.y) * (b.y - a.y))
                        / (l * l))
                        .clamp(0.0, 1.0);
                    let q = v(a.x + (b.x - a.x) * tt, a.y + (b.y - a.y) * tt);
                    let d = kentos_num::hypot(mid.x - q.x, mid.y - q.y);
                    if d < best.0 {
                        best = (d, along + tt * l);
                    }
                }
                along += l;
            }
            best.1
        };
        pieces.sort_by(|p, q| place(q).total_cmp(&place(p)));
    } else {
        pieces.sort_by(|p, q| {
            let (a1, b1) = key(p);
            let (a2, b2) = key(q);
            a1.cmp(&a2).then(b1.total_cmp(&b2))
        });
    }
    if let Some(first) = (0..pieces.len()).fold(None, |best: Option<usize>, i| {
        let nw = |k: usize| pieces[k].centroid.y - pieces[k].centroid.x;
        match best {
            Some(b) if nw(b) >= nw(i) - 1e-9 => Some(b),
            _ => Some(i),
        }
    }) {
        pieces.rotate_left(first);
    }
    // The parcels of before: on the parcel layer, their centroid in the block.
    let removed: Vec<Slot> = doc
        .layer_slots(PARCEL_LAYER)
        .map(|(_, s)| s)
        .filter(|s| *s != slot)
        .filter(|s| {
            doc.get(*s).is_some_and(|p| {
                shape_centroid(&crate::geometry::shape(p)).is_some_and(|c| {
                    inside_area(&area, kentos_geometry_core::vec2::Vec2::new(c.x, c.y))
                })
            })
        })
        .collect();
    let mut attrs: BTreeMap<String, String> = crate::parcels::ATTRS
        .iter()
        .map(|k| ((*k).to_owned(), String::new()))
        .collect();
    attrs.insert("Nitelik".into(), "Arsa".into());
    for k in ["Ada", "Mahalle", "Pafta"] {
        if let Some(val) = e.base().attrs.get(k) {
            attrs.insert(k.into(), val.clone());
        }
    }
    let mut short = Vec::new();
    let mut warnings = Vec::new();
    if let Some((least_wide, least_deep)) = least(e) {
        let corner_wide = least_corner(e).unwrap_or(least_wide);
        let has_corner = pieces.iter().any(|p| p.corner);
        for (i, p) in pieces.iter().enumerate() {
            let wide = if p.corner { corner_wide } else { least_wide };
            if p.wide + 1e-6 < wide || p.deep + 1e-6 < least_deep {
                short.push((i + 1).to_string());
            }
        }
        if !short.is_empty() {
            let frontage = if has_corner && corner_wide != least_wide {
                format!(
                    "{} m, köşe parselde {} m",
                    number_text(least_wide),
                    number_text(corner_wide)
                )
            } else {
                format!("{} m", number_text(least_wide))
            };
            warnings.push(CommandWarning {
                code: codes::PARCEL_BELOW_LEAST.into(),
                message: format!(
                    "{} parsel Planlı Alanlar İmar Yönetmeliği m.6'nın en küçük cephesini ({frontage}) ya da derinliğini ({} m) tutmuyor: {}. Yine bölündü.",
                    short.len(),
                    number_text(least_deep),
                    short.join(", ")
                ),
                path: Some("frontage".into()),
            });
        }
    }
    Ok(Laid {
        pieces,
        removed,
        attrs,
        short,
        warnings,
    })
}

/// The plan's road axes, each with its width.
pub(crate) fn road_axes(doc: &Document) -> Vec<(Vec<Vec2>, f64)> {
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(kentos_commands::PlanPart::Road))
        .filter_map(|e| {
            let (w, _, _) = crate::zoning_roads::road_values(e)?;
            let axis = match e {
                Entity::Polyline(l) => flat_axis(&l.pts, l.bulges.as_deref()),
                _ => crate::zoning_roads::centre_line(e)
                    .into_iter()
                    .map(|p| v(p.x, p.y))
                    .collect(),
            };
            Some((axis, w))
        })
        .collect()
}

/// A road's axis as points: an arc by points no farther than 5 mm from it (a front is read 5 cm from half the width).
fn flat_axis(pts: &[kentos_commands::Vec2], bulges: Option<&[f64]>) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(pts.len());
    for i in 0..pts.len() {
        let a = v(pts[i].x, pts[i].y);
        out.push(a);
        let Some(b) = pts.get(i + 1).map(|q| v(q.x, q.y)) else {
            break;
        };
        if let Some(arc) = bulge_arc(a, b, bulge_at(bulges, i)) {
            let step = 2.0 * kentos_num::acos(1.0 - kentos_num::minimum(0.005 / arc.r, 1.0));
            let pieces = ((arc.sweep.abs() / step).ceil() as usize).clamp(1, 256);
            for k in 1..pieces {
                let t = arc.a0 + arc.sweep * k as f64 / pieces as f64;
                out.push(v(
                    arc.c.x + arc.r * kentos_num::cos(t),
                    arc.c.y + arc.r * kentos_num::sin(t),
                ));
            }
        }
    }
    out
}

/// The road an edge of a block faces (its middle, an arc's on the arc, half the road's width from the axis): its place
/// among `roads` and its width.
fn road_faced(mid: Vec2, roads: &[(Vec<Vec2>, f64)]) -> Option<(usize, f64)> {
    roads
        .iter()
        .position(|(axis, w)| {
            axis.windows(2)
                .any(|s| (distance_to_segment(mid, s[0], s[1]) - w / 2.0).abs() < 0.05)
        })
        .map(|k| (k, roads[k].1))
}

/// The block's parcels by its skeleton (docs/adr/9255 §54), refused with the reason.
fn skeleton_pieces(
    doc: &Document,
    e: &Entity,
    area: &Area,
    input: &ZoningParcelsLayout,
) -> Result<Vec<kentos_geometry_core::ops::parcel_skeleton::SkeletonParcel>, Stop> {
    let roads = road_axes(doc);
    let pts = area.outer.pts.as_slice();
    let n = pts.len();
    let bulges = area.outer.bulges.as_deref();
    let edge_roads = (0..n)
        .map(|i| {
            road_faced(
                segment_mid(pts[i], pts[(i + 1) % n], bulge_at(bulges, i)),
                &roads,
            )
        })
        .collect();
    let corner_extra = if input.corner_wider {
        least(e)
            .zip(least_corner(e))
            .map_or(0.0, |((wide, _), corner)| (corner - wide).max(0.0))
    } else {
        0.0
    };
    // The plan's corner rule's largest measure: a cut corner's ends lie no farther from the sharp corner.
    let rule =
        crate::zoning_roads::design_of(doc).map_or_else(Default::default, |d| d.corners.clone());
    let corner_measure = rule
        .steps
        .iter()
        .fold(rule.beyond, |m, s| kentos_num::maximum(m, s.size));
    let layout = SkeletonLayout {
        roads: edge_roads,
        frontage: input.frontage,
        corner_extra,
        remainder: match input.remainder {
            ParcelRemainder::Spread => Remainder::Spread,
            ParcelRemainder::Last => Remainder::Last,
            ParcelRemainder::Separate => Remainder::Separate,
        },
        corner_measure,
    };
    skeleton_parcels(area, &layout).map_err(|f| match f {
        SkeletonFail::Holes => fail(
            codes::INVALID_INPUT,
            "Delikli ada iskelet yöntemiyle bölünmez; şerit ya da kutu yöntemini seçin.",
            "block",
        ),
        SkeletonFail::NoRoad => fail(
            codes::INVALID_INPUT,
            "Adanın yola bakan kenarı yok; iskelet yöntemi her parseli bir yola çıkarır.",
            "block",
        ),
        SkeletonFail::Collinear => fail(
            codes::INVALID_INPUT,
            "Adanın yola bakan bir kenarı, yola bakmayan bir kenarla bir doğru üstünde sürüyor; iskelet bu adayı \
             bölemez. Kutu yöntemini seçin.",
            "block",
        ),
        SkeletonFail::Stuck => fail(
            codes::INVALID_INPUT,
            "Adanın iskeleti çıkarılamadı; kutu yöntemini seçin.",
            "block",
        ),
        SkeletonFail::TooMany(count) => fail(
            codes::INVALID_INPUT,
            format!(
                "Ada {count} parsele bölünür; bir komutta en çok {MAX_LAYOUT_PARCELS}. Daha geniş bir cephe verin."
            ),
            "frontage",
        ),
    })
}

/// How far `p` is from the segment `a`–`b`: the core's.
pub(crate) fn distance_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    kentos_geometry_core::geometry::dist_to_segment(p, a, b)
}

/// The centroid of a ring's points (the parcel's), for its number's place.
fn shape_of_points(pts: &[kentos_commands::Vec2]) -> Option<Vec2> {
    let ring: Vec<[f64; 2]> = pts.iter().map(|p| [p.x, p.y]).collect();
    kentos_geometry_core::geometry::ring_centroid(&ring).map(|[x, y]| v(x, y))
}

/// A straight ring run counter-clockwise from its lowest vertex (the least x, then the least y), as a block's is.
pub(crate) fn lowest_first(pts: &mut [kentos_commands::Vec2]) {
    let twice: f64 = (0..pts.len())
        .map(|i| {
            let (p, q) = (pts[i], pts[(i + 1) % pts.len()]);
            p.x * q.y - q.x * p.y
        })
        .sum();
    if twice < 0.0 {
        pts.reverse();
    }
    if let Some(low) = (0..pts.len()).min_by(|a, b| {
        pts[*a]
            .x
            .total_cmp(&pts[*b].x)
            .then(pts[*a].y.total_cmp(&pts[*b].y))
    }) {
        pts.rotate_left(low);
    }
}

/// The parcels as entities, numbered.
fn entities(laid: &Laid) -> Vec<Entity> {
    laid.pieces
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let number = (i + 1).to_string();
            let mut attrs = laid.attrs.clone();
            attrs.insert("Parsel".into(), number.clone());
            let (mut pts, mut bulges, holes) = area_geometry(&p.area);
            if bulges.is_none() {
                lowest_first(&mut pts);
            } else {
                bulges = bulges.filter(|b| b.iter().any(|v| *v != 0.0));
            }
            Entity::Polygon(PathEntity {
                space_separator: None,
                base: EntityBase {
                    id: 0,
                    layer_id: PARCEL_LAYER.to_owned(),
                    color: None,
                    attrs,
                    label: Some(number),
                    symbol: None,
                    line_weight: None,
                    label_pins: Vec::new(),
                    attachments: Vec::new(),
                    look: ObjectLook::default(),
                },
                pts,
                bulges,
                holes,
                zs: None,
                ms: None,
                parts: None,
                closed: false,
                widths: None,
            })
        })
        .collect()
}

fn answer(
    laid: &Laid,
    uids: Vec<String>,
    entities: Vec<Entity>,
    revision: String,
) -> ZoningParcelsLaidOut {
    ZoningParcelsLaidOut {
        uids,
        numbers: (1..=laid.pieces.len()).map(|i| i.to_string()).collect(),
        areas: laid.pieces.iter().map(|p| net_area(&p.area)).collect(),
        short: laid.short.clone(),
        removed: laid.removed.len() as u32,
        entities,
        revision,
    }
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningParcelsLayout) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|l| l.warnings))
}

/// The parcels it would write; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningParcelsLayout,
) -> CommandResult<ZoningParcelsLaidOut> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Parsellere böl's preview).
pub fn plan_in(doc: &Document, input: &ZoningParcelsLayout) -> CommandResult<ZoningParcelsLaidOut> {
    match check(doc, input) {
        Ok(laid) => {
            let es = entities(&laid);
            CommandResult::Completed {
                output: answer(&laid, Vec::new(), es, doc.revision().to_string()),
                warnings: laid.warnings,
            }
        }
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the parcels as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningParcelsLayout,
) -> CommandResult<ZoningParcelsLaidOut> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_PARCELS_LAYOUT,
        kentos_commands::CAD_ZONING_PARCELS_LAYOUT_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningParcelsLayout,
) -> CommandResult<ZoningParcelsLaidOut> {
    let laid = match check(cx.doc, &input) {
        Ok(l) => l,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    if cx.doc.layers().get(PARCEL_LAYER).is_none() {
        let layer = crate::parcels::parcel_layer(cx.doc);
        if let Err(refusal) = cx.doc.add_layer(layer, None, false) {
            return Stop::failed(error(codes::LAYER_NOT_FOUND, refusal.to_string(), None)).into();
        }
    }
    if !laid.removed.is_empty() {
        cx.doc.remove(&laid.removed);
    }
    let slots = match cx.doc.add_many(entities(&laid), STEP) {
        Ok(s) => s,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    let uids = slots
        .iter()
        .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
        .collect();
    let mut out = answer(&laid, uids, Vec::new(), String::new());
    out.revision = cx.doc.revision().to_string();
    CommandResult::Completed {
        output: out,
        warnings: laid.warnings,
    }
}

/// The cuts along u for parcels of `strip` m² a strip (rows × area): where `before(c)`, the block's area before the line
/// s = c, reaches each running total, found by halving `range` 64 times (the area grows with c).
fn area_cuts(
    _block: &Area,
    total: f64,
    strip: f64,
    remainder: ParcelRemainder,
    before: impl Fn(f64) -> f64,
    range: (f64, f64),
) -> Vec<f64> {
    let whole = (total / strip + 1e-9).floor().max(1.0) as usize;
    let targets: Vec<f64> = match remainder {
        ParcelRemainder::Spread => (1..whole)
            .map(|k| k as f64 * total / whole as f64)
            .collect(),
        ParcelRemainder::Last => (1..whole).map(|k| k as f64 * strip).collect(),
        ParcelRemainder::Separate => (1..=whole)
            .map(|k| k as f64 * strip)
            .filter(|a| total - a > 1e-6 * total)
            .collect(),
    };
    targets
        .into_iter()
        .map(|goal| {
            let (mut lo, mut hi) = range;
            for _ in 0..64 {
                let mid = (lo + hi) / 2.0;
                if before(mid) < goal {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            (lo + hi) / 2.0
        })
        .collect()
}
