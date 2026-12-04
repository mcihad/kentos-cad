//! Tile hatches written to DXF (docs/adr/9388). DXF's HATCH holds line families only, so a tile pattern goes another
//! way and is said in the report:
//!
//! - **an SVG drawing's tiles:** the drawing as one block (`KARO-<asset>-<size in mm>`, its lines and filled areas from
//!   `kentos_style_library::drawing`, centred on its base), inserted at every tile of the pattern's rows whose middle
//!   lies in the region, turned with the pattern; the hatch's boundary as closed polylines. Tiles are not cut at the
//!   boundary;
//! - **a raster image's tiles:** the boundary alone.
//!
//! The drawing is found in the project's style library, else KentOS's.

use std::collections::HashMap;

use kentos_commands::{
    BlockDefinition, BlockId, Entity, EntityBase, HatchEntity, HatchPattern, HatchPatternType,
    InsertEntity, PathEntity, PatternTileKind, ReportItem, ReportSeverity, Vec2,
};
use kentos_domain::{Document, Uuid};
use kentos_style_library::drawing::{PieceShape, symbol_drawing};
use serde_json::{Value, json};

/// The most tiles one hatch is written with; past it the boundary alone, said.
pub const MOST_TILES: usize = 100_000;

/// `entities`' tile hatches made what DXF holds: each SVG tile hatch its boundary and its tiles' inserts, its drawing a
/// block added to `blocks` (once per drawing and size); each raster tile hatch its boundary. What was done said.
pub fn for_export(
    doc: &Document,
    entities: &mut Vec<Entity>,
    blocks: &mut Vec<BlockDefinition>,
) -> Vec<ReportItem> {
    if !entities
        .iter()
        .any(|e| matches!(e, Entity::Hatch(h) if h.pattern.tile.is_some()))
    {
        return Vec::new();
    }
    let mut next = entities.iter().map(|e| e.base().id).max().unwrap_or(0) + 1;
    let mut made: HashMap<(String, u64), BlockId> = HashMap::new();
    let (mut svg, mut raster, mut tiles, mut too_many) = (0u32, 0u32, 0usize, 0u32);
    let mut out = Vec::with_capacity(entities.len());
    for e in std::mem::take(entities) {
        let Entity::Hatch(h) = &e else {
            out.push(e);
            continue;
        };
        let Some(tile) = h.pattern.tile.as_deref() else {
            out.push(e);
            continue;
        };
        let mut boundary = |out: &mut Vec<Entity>| {
            for ring in std::iter::once(&h.ring).chain(h.holes.iter().flatten()) {
                out.push(Entity::Polyline(PathEntity {
                    space_separator: None,
                    base: EntityBase {
                        id: next,
                        ..h.base.clone()
                    },
                    pts: ring.clone(),
                    bulges: None,
                    holes: None,
                    // In the hatch's plane (docs/adr/9407 decision 18), as its tiles.
                    zs: h.z.map(|z| vec![Some(z); ring.len()]),
                    ms: None,
                    parts: None,
                    closed: true,
                    widths: None,
                }));
                next += 1;
            }
        };
        boundary(&mut out);
        if tile.kind == PatternTileKind::Raster {
            raster += 1;
            continue;
        }
        let k = h.pattern.scale.unwrap_or(1.0);
        let size = tile.size * k;
        let places = places(
            h,
            tile.spacing.unwrap_or([tile.size, tile.size]),
            k,
            tile.stagger,
        );
        let Some(places) = places else {
            too_many += 1;
            continue;
        };
        let key = (tile.asset.clone(), (size * 1.0e6).round() as u64);
        let block = match made.get(&key) {
            Some(id) => *id,
            None => match tile_block(doc, &tile.asset, size, blocks) {
                Some(b) => {
                    let id = b.id;
                    blocks.push(b);
                    made.insert(key, id);
                    id
                }
                None => {
                    svg += 1;
                    continue;
                }
            },
        };
        svg += 1;
        tiles += places.len();
        for p in places {
            out.push(Entity::Insert(InsertEntity {
                arch: Default::default(),
                clipping: None,
                parameters: Default::default(),
                attribute_places: Default::default(),
                base: EntityBase {
                    id: next,
                    ..h.base.clone()
                },
                block,
                p,
                scale: 1.0,
                y_scale: None,
                rotation: h.pattern.angle.to_radians(),
                mirror: false,
                annotative: None,
                z: h.z,
            }));
            next += 1;
        }
    }
    *entities = out;
    let mut notes = Vec::new();
    if svg > 0 {
        notes.push(ReportItem {
            severity: Some(ReportSeverity::Warning),
            details: Vec::new(),
            what: "Sembol karolu tarama".into(),
            count: svg,
            reason: format!(
                "DXF'in taraması yalnız çizgi ailesi taşır: karonun çizimi bir blok olarak {tiles} yerleştirmeyle, taramanın sınırı çoklu çizgi olarak yazıldı; karolar sınırda kesilmedi."
            ),
            lines: Vec::new(),
        });
    }
    if raster > 0 {
        notes.push(ReportItem {
            severity: Some(ReportSeverity::Warning),
            details: Vec::new(),
            what: "Görüntü karolu tarama".into(),
            count: raster,
            reason: "Görüntü DXF'in taramasına girmez: taramanın yalnız sınırı çoklu çizgi olarak yazıldı.".into(),
            lines: Vec::new(),
        });
    }
    if too_many > 0 {
        notes.push(ReportItem {
            severity: Some(ReportSeverity::Warning),
            details: Vec::new(),
            what: "Çok karolu tarama".into(),
            count: too_many,
            reason: format!(
                "{MOST_TILES} karodan çoğunu tutan taramanın yalnız sınırı yazıldı; karoyu büyütün ya da taramayı bölün."
            ),
            lines: Vec::new(),
        });
    }
    notes
}

/// The middles of a tile hatch's tiles in its region (none past [`MOST_TILES`]): its rows `spacing` × `k` apart turned
/// by the pattern's angle about its origin (the world's when it has none), every other row shifted half when `stagger`.
fn places(h: &HatchEntity, spacing: [f64; 2], k: f64, stagger: bool) -> Option<Vec<Vec2>> {
    let (sx, sy) = (spacing[0] * k, spacing[1] * k);
    if !(sx > 0.0 && sy > 0.0) {
        return Some(Vec::new());
    }
    let anchor = h.pattern.origin.unwrap_or(Vec2 { x: 0.0, y: 0.0 });
    let (s, c) = kentos_num::sin_cos(h.pattern.angle.to_radians());
    // The region's box in the rows' frame.
    let local = |p: &Vec2| {
        let (dx, dy) = (p.x - anchor.x, p.y - anchor.y);
        (c * dx + s * dy, -s * dx + c * dy)
    };
    let (mut u0, mut v0, mut u1, mut v1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in &h.ring {
        let (u, v) = local(p);
        (u0, v0, u1, v1) = (u0.min(u), v0.min(v), u1.max(u), v1.max(v));
    }
    let (i0, i1) = ((u0 / sx).floor() as i64 - 1, (u1 / sx).ceil() as i64 + 1);
    let (j0, j1) = ((v0 / sy).floor() as i64, (v1 / sy).ceil() as i64);
    let count = (i1 - i0 + 1).max(0) as usize * (j1 - j0 + 1).max(0) as usize;
    if count > MOST_TILES * 4 {
        return None;
    }
    let ring: Vec<[f64; 2]> = h.ring.iter().map(|p| [p.x, p.y]).collect();
    let holes: Vec<Vec<[f64; 2]>> = h
        .holes
        .iter()
        .flatten()
        .map(|r| r.iter().map(|p| [p.x, p.y]).collect())
        .collect();
    let mut out = Vec::new();
    for j in j0..=j1 {
        let shift = if stagger && j.rem_euclid(2) == 1 {
            sx / 2.0
        } else {
            0.0
        };
        for i in i0..=i1 {
            let (u, v) = (i as f64 * sx + shift, j as f64 * sy);
            let p = [anchor.x + c * u - s * v, anchor.y + s * u + c * v];
            let inside = kentos_geometry_core::geometry::point_in_ring(p, &ring)
                && !holes
                    .iter()
                    .any(|r| kentos_geometry_core::geometry::point_in_ring(p, r));
            if inside {
                out.push(Vec2 { x: p[0], y: p[1] });
                if out.len() > MOST_TILES {
                    return None;
                }
            }
        }
    }
    Some(out)
}

/// The drawing `asset` as a block `size` metres wide, centred on its base: its lines as lines and polylines, its filled
/// areas as solid hatches on layer 0 (they take the inserts' layer and colour).
fn tile_block(
    doc: &Document,
    asset: &str,
    size: f64,
    blocks: &[BlockDefinition],
) -> Option<BlockDefinition> {
    let item = |id: &str| -> Option<Value> {
        doc.styles()
            .items
            .iter()
            .find(|i| i.get("id").and_then(Value::as_str) == Some(id))
            .cloned()
            .or_else(|| kentos_style_library::system::item(id).map(|i| i.value().clone()))
    };
    let svg = |id: &str| {
        item(id)?
            .get("data")
            .and_then(Value::as_str)
            .map(str::to_owned)
    };
    // Its size in its own millimetres is the block's in metres.
    let marker = json!({ "type": "marker", "layers": [
        { "id": "m", "type": "svg", "asset": asset, "size": size }
    ] });
    let drawing = symbol_drawing(&marker, &svg, &Default::default()).ok()?;
    let mut entities = Vec::new();
    let base = |id: u32| EntityBase {
        look: Default::default(),
        id,
        layer_id: String::new(),
        color: None,
        attrs: Default::default(),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    };
    for piece in &drawing.pieces {
        let id = entities.len() as u32 + 1;
        match &piece.shape {
            PieceShape::Line { pts, closed } if pts.len() >= 2 => {
                entities.push(Entity::Polyline(PathEntity {
                    space_separator: None,
                    base: base(id),
                    pts: pts.iter().map(|p| Vec2 { x: p[0], y: p[1] }).collect(),
                    bulges: None,
                    holes: None,
                    zs: None,
                    ms: None,
                    parts: None,
                    closed: *closed,
                    widths: None,
                }));
            }
            PieceShape::Fill { rings } => {
                let mut rings = rings.iter().filter(|r| r.len() >= 3).map(|r| {
                    r.iter()
                        .map(|p| Vec2 { x: p[0], y: p[1] })
                        .collect::<Vec<_>>()
                });
                let Some(ring) = rings.next() else {
                    continue;
                };
                let holes: Vec<Vec<Vec2>> = rings.collect();
                entities.push(Entity::Hatch(HatchEntity {
                    base: base(id),
                    ring,
                    holes: (!holes.is_empty()).then_some(holes),
                    pattern: Box::new(HatchPattern::user(HatchPatternType::Solid, 0.0, 1.0)),
                    assoc: None,
                    boundary: None,
                    annotative: None,
                    z: None,
                }));
            }
            _ => {}
        }
    }
    if entities.is_empty() {
        return None;
    }
    let short: String = asset
        .rsplit('.')
        .next()
        .unwrap_or(asset)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let mut name = format!("KARO-{short}-{}", (size * 1000.0).round());
    let mut n = 2;
    while blocks.iter().any(|b| b.name.eq_ignore_ascii_case(&name)) {
        name = format!("KARO-{short}-{}-{n}", (size * 1000.0).round());
        n += 1;
    }
    Some(BlockDefinition {
        id: BlockId(Uuid::now_v7().into_bytes()),
        name,
        base: Vec2 { x: 0.0, y: 0.0 },
        entities,
        attributes: Vec::new(),
        description: Some(format!(
            "Tarama karosu: kitaplığın “{asset}” çizimi, DXF'e yazılırken"
        )),
        units: None,
        card: None,
        dynamic: None,
        xref: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Document {
        let snapshot = kentos_kcad::decode(include_bytes!(
            "../../../../../fixtures/kcad/v2/minimal.kcad"
        ))
        .expect("the example");
        Document::from_snapshot_v2(snapshot).expect("opens")
    }

    /// KentOS's tree in 2 m tiles over a 10 m square in TM coordinates, in a plane or in plan.
    fn hatch(z: Option<f64>) -> Entity {
        let at = |x: f64, y: f64| json!({"x": 486_512.0 + x, "y": 4_412_334.0 + y});
        let mut v = json!({"kind": "hatch", "id": 1, "layerId": "0", "attrs": {},
            "ring": [at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0)],
            "pattern": {"type": "pattern", "angle": 0, "spacing": 1, "name": "AGACLIK", "scale": 1,
                "tile": {"kind": "svg", "asset": "genel.svg.agac", "size": 2}}});
        if let Some(z) = z {
            v["z"] = json!(z);
        }
        serde_json::from_value(v).expect("a tile hatch")
    }

    /// A tile hatch in a plane is written there (docs/adr/9407 decision 18): its boundary's vertices and its tiles'
    /// inserts at its Z; one in plan stays in plan.
    #[test]
    fn a_tile_hatch_is_written_in_its_plane() {
        let doc = doc();
        for z in [Some(1043.25), None] {
            let mut entities = vec![hatch(z)];
            let mut blocks = Vec::new();
            let notes = for_export(&doc, &mut entities, &mut blocks);
            assert_eq!(notes.len(), 1, "said once");
            assert_eq!(blocks.len(), 1, "the tree's block");
            let (mut rings, mut tiles) = (0, 0);
            for e in &entities {
                match e {
                    Entity::Polyline(p) => {
                        rings += 1;
                        assert_eq!(p.zs, z.map(|z| vec![Some(z); p.pts.len()]));
                    }
                    Entity::Insert(i) => {
                        tiles += 1;
                        assert_eq!(i.z, z);
                    }
                    other => panic!("a boundary or a tile, not {other:?}"),
                }
            }
            assert_eq!(rings, 1);
            assert!(tiles >= 16, "a tree a tile: {tiles}");
        }
    }
}
