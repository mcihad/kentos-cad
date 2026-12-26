//! What the sheet mode needs of the drawing to draw a sheet
//! (docs/sheet/design.md §8 `RenderInputs`): the coordinate lists' points (the
//! chosen objects', or a layer's), the meridian convergence at each viewport's
//! centre (a north arrow's true north), and the legends' rows: the layers their
//! viewport shows, as the Lejant window lists them (`kentos_native_style::legend`),
//! each symbol drawn as a patch, a line or a marker of its colours. The core
//! lays out and writes them; this only reads the drawing. “Inside the viewport” is
//! asked of the drawing's index with the ground each viewport covers, which
//! the core gives (`ViewportPrim.extent`).

use std::collections::{BTreeMap, HashSet};

use kentos_contracts::Entity;
use kentos_domain::{Document, Slot};
use kentos_geometry_core::Vec2;
use kentos_native_style::legend::{LegendLayer, LegendSources, legend_layers, legend_of};
use kentos_native_style::library::StyleLibrary;
use kentos_scene_query::{Spatial, spatial};
use kentos_sheet::display::{
    CoordPoint, CoordinateInput, DisplayList, LegendEntryInput, LegendInput, LegendSymbol,
    LineSymbol, MarkerShape, MarkerSymbol, PatchSymbol, Prim, ViewportInput,
};
use kentos_sheet::kinds::{CoordSource, ItemKind, ViewportLayers};
use kentos_sheet::model::{Item, Sheet, SheetBook, VarValue};
use kentos_sheet::style::Stroke;
use serde_json::Value;

/// The host's part of a sheet's inputs: its viewports' convergence, coordinate lists, legends.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SheetData {
    pub viewports: Vec<ViewportInput>,
    pub coordinates: Vec<CoordinateInput>,
    pub legends: Vec<LegendInput>,
}

/// A drawing's variable as a sheet keeps one: the same shape.
pub fn sheet_variable(v: &kentos_contracts::ProjectVariable) -> kentos_sheet::model::Variable {
    use kentos_contracts::{VariableKind, VariableValue};
    use kentos_sheet::model::VarKind;
    kentos_sheet::model::Variable {
        name: v.name.clone(),
        label: v.label.clone(),
        kind: match v.kind {
            VariableKind::Text => VarKind::Text,
            VariableKind::Number => VarKind::Number,
            VariableKind::Bool => VarKind::Bool,
            VariableKind::Date => VarKind::Date,
        },
        value: match &v.value {
            VariableValue::Null => VarValue::Null,
            VariableValue::Bool(b) => VarValue::Bool(*b),
            VariableValue::Number(x) => VarValue::Number(*x),
            VariableValue::Text(t) => VarValue::Text(t.clone()),
        },
    }
}

/// The drawing's own variables and, after them, what it says of itself for a title block (docs/adr/8037: arsa alanı,
/// emsale konu alan, yapı inşaat alanı, kat adedi, bağımsız bölüm sayısı, kullanım amacı …): a sheet reads them after
/// its book's, a drawing variable of the same name first.
pub fn drawing_variables(doc: &kentos_domain::Document) -> Vec<kentos_sheet::model::Variable> {
    use kentos_sheet::model::{VarKind, Variable};
    let mut out: Vec<Variable> = doc
        .settings()
        .variables
        .iter()
        .map(sheet_variable)
        .collect();
    let fold = |s: &str| kentos_sheet::expr::fold(s);
    for f in doc.title_facts() {
        if !out.iter().any(|v| fold(&v.name) == fold(f.name)) {
            out.push(Variable {
                name: f.name.to_owned(),
                label: f.label.to_owned(),
                kind: VarKind::Text,
                value: VarValue::Text(f.value),
            });
        }
    }
    out
}

/// A layer a list names: by its id, else by its name (Turkish letters folded).
pub(crate) fn layer_of(doc: &Document, name: &str) -> Option<String> {
    let layers = doc.layers();
    if layers
        .get(name)
        .is_some_and(|l| l.kind == kentos_contracts::LayerNodeType::Layer)
    {
        return Some(name.to_owned());
    }
    let want = kentos_sheet::text::fold(name);
    layers
        .leaves()
        .into_iter()
        .find(|l| kentos_sheet::text::fold(&l.name) == want)
        .map(|l| l.id.clone())
}

/// The items of a sheet and of its master page (both are drawn, both get their inputs).
fn items_of<'a>(book: &'a SheetBook, sheet: &'a Sheet) -> Vec<&'a Item> {
    let master = sheet
        .master
        .as_deref()
        .and_then(|m| book.masters.iter().find(|x| x.id == m));
    master
        .into_iter()
        .flat_map(|m| m.items.iter())
        .chain(sheet.items.iter())
        .collect()
}

/// The ground each viewport covers, by item id (from a list drawn before).
pub fn extents_of(list: Option<&DisplayList>) -> BTreeMap<String, [f64; 4]> {
    list.into_iter()
        .flat_map(|l| l.prims.iter())
        .filter_map(|p| match p {
            Prim::Viewport(m) => m.extent.map(|e| (m.item.clone(), e)),
            _ => None,
        })
        .collect()
}

/// The drawing and the library, as the legend reads them (the Lejant window's).
struct Sources<'a> {
    doc: &'a Document,
    library: &'a StyleLibrary,
    /// The drawing's index: an object the view does not show (its layer's filter, the time) is no row of a legend.
    spatial: &'a Spatial,
}

impl LegendSources for Sources<'_> {
    fn entities(&self, layer: &str) -> Vec<&Entity> {
        self.doc
            .by_layer(layer)
            .filter(|e| self.spatial.view_shown(Slot(e.base().id)))
            .collect()
    }

    fn symbol(&self, id: &str) -> Option<Value> {
        self.library.symbol(id).cloned()
    }

    fn item_name(&self, id: &str) -> Option<String> {
        self.library.get(id).map(|(i, _)| i.name().to_owned())
    }
}

/// A symbol's colour as the paper draws it (docs/adr/0312 §5): a theme colour the paper's, as the viewport beside it
/// draws it; a true colour as it is; any other word the paper's ink.
fn ink(v: Option<&Value>) -> Option<String> {
    match v.and_then(Value::as_str) {
        None | Some("" | "none" | "transparent") => None,
        Some(c) => {
            let on_paper = kentos_contracts::print_color(c);
            Some(if on_paper.starts_with('#') {
                on_paper.to_owned()
            } else {
                kentos_contracts::paper::INK.to_owned()
            })
        }
    }
}

/// A line width of a symbol layer in micrometres (mm by default; a pixel a quarter millimetre).
fn width_um(layer: &Value, key: &str) -> i32 {
    let w = layer.get(key).and_then(Value::as_f64).unwrap_or(0.25);
    let mm = match layer.get("unit").and_then(Value::as_str) {
        Some("px") => w * 0.25,
        _ => w,
    };
    ((mm * 1000.0).round() as i32).clamp(50, 3000)
}

/// A legend symbol of the core from a library symbol: its fill and outline, its line, or its marker.
fn symbol_of(symbol: Option<&Value>) -> LegendSymbol {
    let Some(s) = symbol else {
        return LegendSymbol::Patch(PatchSymbol {
            fill: Some("#e6e6e6".into()),
            stroke: Some(Stroke::solid("#000000", 180)),
            hatch: None,
        });
    };
    let layers: Vec<&Value> = s
        .get("layers")
        .and_then(Value::as_array)
        .map(|a| a.iter().collect())
        .unwrap_or_default();
    let of = |t: &str| {
        layers
            .iter()
            .find(|l| l.get("type").and_then(Value::as_str) == Some(t))
    };
    let line = |l: &Value| {
        ink(l.get("color")).map(|c| Stroke {
            dash: l
                .get("dash")
                .and_then(Value::as_array)
                .map(|d| {
                    d.iter()
                        .filter_map(Value::as_f64)
                        .map(|x| (x * 1000.0).round() as i32)
                        .collect()
                })
                .unwrap_or_default(),
            ..Stroke::solid(&c, width_um(l, "width"))
        })
    };
    match s.get("type").and_then(Value::as_str) {
        Some("line") => match of("simpleLine").and_then(|l| line(l)) {
            Some(stroke) => LegendSymbol::Line(LineSymbol { stroke }),
            None => LegendSymbol::Line(LineSymbol {
                stroke: Stroke::solid("#000000", 250),
            }),
        },
        Some("marker") => {
            let m = of("shape").or_else(|| layers.first());
            let shape = match m.and_then(|m| m.get("shape")).and_then(Value::as_str) {
                Some("square" | "diamond") => MarkerShape::Square,
                Some("triangle") => MarkerShape::Triangle,
                Some("cross" | "x" | "plus") => MarkerShape::Cross,
                _ => MarkerShape::Circle,
            };
            let size = m
                .and_then(|m| m.get("size"))
                .and_then(Value::as_f64)
                .unwrap_or(2.0);
            let mm = match m.and_then(|m| m.get("unit")).and_then(Value::as_str) {
                Some("px") => size * 0.25,
                _ => size,
            };
            LegendSymbol::Marker(MarkerSymbol {
                shape,
                size: ((mm * 1000.0).round() as i32).clamp(800, 6000),
                fill: m.and_then(|m| ink(m.get("fill"))),
                stroke: m
                    .and_then(|m| ink(m.get("stroke")))
                    .map(|c| Stroke::solid(&c, m.map_or(250, |m| width_um(m, "strokeWidth")))),
            })
        }
        _ => LegendSymbol::Patch(PatchSymbol {
            fill: of("simpleFill").and_then(|l| ink(l.get("color"))),
            stroke: of("simpleLine").and_then(|l| line(l)),
            hatch: of("hatch")
                .or_else(|| of("lineHatch"))
                .and_then(|l| ink(l.get("color"))),
        }),
    }
}

/// The objects whose boxes touch the ground of a viewport, or none (no viewport named, or it is not drawn yet).
fn inside(
    spatial: &Spatial,
    extents: &BTreeMap<String, [f64; 4]>,
    viewport: Option<&str>,
) -> Option<HashSet<Slot>> {
    let e = extents.get(viewport?)?;
    Some(
        spatial
            .in_rect(Vec2::new(e[0], e[1]), Vec2::new(e[2], e[3]), true)
            .into_iter()
            .collect(),
    )
}

/// A coordinate list's objects (docs/adr/0206 §2): the drawing's
/// chosen ones now (live), a layer's, or the ones taken by their lasting ids, and how many of
/// those the drawing no longer has.
pub fn coordinate_objects(
    doc: &Document,
    selection: &[Slot],
    source: &CoordSource,
) -> (Vec<Slot>, u32) {
    match source {
        CoordSource::Selection(_) => (
            selection
                .iter()
                .copied()
                .filter(|s| doc.get(*s).is_some())
                .collect(),
            0,
        ),
        CoordSource::Layer(l) => (
            layer_of(doc, &l.layer)
                .map(|layer| doc.by_layer(&layer).map(|e| Slot(e.base().id)).collect())
                .unwrap_or_default(),
            0,
        ),
        CoordSource::Objects(o) => {
            let slots: Vec<Slot> = o
                .uids
                .iter()
                .filter_map(|u| kentos_domain::Uuid::parse_str(u).ok())
                .filter_map(|u| doc.slot_of(u))
                .collect();
            let missing = o.uids.len().saturating_sub(slots.len()) as u32;
            (slots, missing)
        }
    }
}

/// A coordinate list's points: one closed figure's corners (with its area), or the points and vertices of all.
fn coordinates_of(item: &str, list: &[&Entity]) -> CoordinateInput {
    if let [Entity::Polygon(p)] = list {
        let (area, _) = spatial::measures(list[0]);
        return CoordinateInput {
            item: item.to_owned(),
            points: p
                .pts
                .iter()
                .map(|v| CoordPoint {
                    name: None,
                    x: v.x,
                    y: v.y,
                    z: None,
                })
                .collect(),
            closed: true,
            area: area.filter(|a| *a > 0.0),
            objects: None,
            missing: None,
        };
    }
    let mut points = Vec::new();
    for e in list {
        match e {
            Entity::Point(p) => points.push(CoordPoint {
                name: p.base.label.clone().filter(|l| !l.is_empty()),
                x: p.p.x,
                y: p.p.y,
                z: p.z,
            }),
            Entity::Polygon(_) | Entity::Polyline(_) | Entity::Line(_) => {
                for v in spatial::vertices(e) {
                    points.push(CoordPoint {
                        name: None,
                        x: v.x,
                        y: v.y,
                        z: None,
                    });
                }
            }
            _ => {}
        }
    }
    CoordinateInput {
        item: item.to_owned(),
        points,
        closed: false,
        area: None,
        objects: None,
        missing: None,
    }
}

/// A legend's rows: the layers its viewport shows, as the Lejant window lists them.
fn legend_entries(
    doc: &Document,
    library: &StyleLibrary,
    spatial: &Spatial,
    layers: &ViewportLayers,
    shown: Option<&HashSet<Slot>>,
) -> Vec<LegendEntryInput> {
    let tree = doc.layers();
    let leaves: Vec<(LegendLayer<'_>, bool)> = tree
        .leaves()
        .into_iter()
        .filter(|l| match layers {
            ViewportLayers::List(list) => list.layers.contains(&l.id),
            _ => true,
        })
        .map(|n| {
            (
                LegendLayer {
                    id: &n.id,
                    name: &n.name,
                    style: &n.style,
                },
                tree.is_visible(&n.id),
            )
        })
        .collect();
    let groups = legend_of(
        &legend_layers(&leaves, true),
        &Sources {
            doc,
            library,
            spatial,
        },
    );
    let mut out = Vec::new();
    for g in groups {
        let parent = tree
            .parent(&g.layer_id)
            .filter(|p| p.kind == kentos_contracts::LayerNodeType::Group)
            .map(|p| p.name.clone());
        let in_viewport = shown.is_none_or(|s| {
            doc.by_layer(&g.layer_id)
                .any(|e| s.contains(&Slot(e.base().id)))
        });
        let many = g.entries.len() > 1;
        for entry in &g.entries {
            out.push(LegendEntryInput {
                layer: g.layer_id.clone(),
                label: if many {
                    entry.label.clone()
                } else {
                    g.layer_name.clone()
                },
                group: if many {
                    Some(g.layer_name.clone())
                } else {
                    parent.clone()
                },
                symbol: symbol_of(entry.symbol.as_ref()),
                in_viewport,
            });
        }
    }
    out
}

/// The meridian convergence at each placed viewport's centre, degrees, positive where the plan's north is east of true
/// north; none for a project without a coordinate system.
fn convergences(doc: &Document, list: Option<&DisplayList>) -> Vec<ViewportInput> {
    let Some(system) = kentos_project::systems::own(doc.settings()).and_then(|n| n.system) else {
        return Vec::new();
    };
    list.into_iter()
        .flat_map(|l| l.prims.iter())
        .filter_map(|p| match p {
            Prim::Viewport(m) => {
                let c = m.view.center?;
                let north = system.true_north(Vec2::new(c.x, c.y))?;
                Some(ViewportInput {
                    item: m.item.clone(),
                    convergence: Some(north.to_degrees()),
                })
            }
            _ => None,
        })
        .collect()
}

/// The host's data for a sheet's viewports, coordinate lists and legends.
pub fn sheet_data(
    doc: &Document,
    spatial: &Spatial,
    library: &StyleLibrary,
    selection: &[Slot],
    book: &SheetBook,
    sheet: &Sheet,
    list: Option<&DisplayList>,
) -> SheetData {
    let items = items_of(book, sheet);
    let extents = extents_of(list);
    let mut out = SheetData {
        viewports: convergences(doc, list),
        ..SheetData::default()
    };
    for it in &items {
        match &it.kind {
            ItemKind::CoordinateList(c) => {
                let (slots, missing) = coordinate_objects(doc, selection, &c.source);
                let list: Vec<&Entity> = slots.iter().filter_map(|s| doc.get(*s)).collect();
                out.coordinates.push(CoordinateInput {
                    objects: Some(list.len() as u32),
                    missing: (missing > 0).then_some(missing),
                    ..coordinates_of(&it.id, &list)
                });
            }
            ItemKind::Legend(l) => {
                let viewport = l
                    .viewport
                    .as_deref()
                    .and_then(|m| items.iter().find(|x| x.id == m));
                let layers = match viewport.map(|m| &m.kind) {
                    Some(ItemKind::Viewport(m)) => m.layers.clone(),
                    _ => ViewportLayers::default(),
                };
                let shown = inside(spatial, &extents, l.viewport.as_deref());
                out.legends.push(LegendInput {
                    item: it.id.clone(),
                    entries: legend_entries(doc, library, spatial, &layers, shown.as_ref()),
                });
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web's sample drawing (fixtures/document/v1/sample.json), as the desktop's tests open it.
    fn sample() -> Document {
        let snapshot = kentos_contracts::DocumentSnapshotV1::from_json(include_str!(
            "../../../../fixtures/document/v1/sample.json"
        ))
        .expect("reads");
        Document::from_snapshot(snapshot).expect("opens")
    }

    #[test]
    fn a_library_symbol_becomes_a_patch_a_line_or_a_marker() {
        let fill: Value = serde_json::json!({"type": "fill", "layers": [
            {"id": "f", "type": "simpleFill", "color": "#E1575933"},
            {"id": "o", "type": "simpleLine", "color": "fg", "width": 0.35, "unit": "mm"}]});
        let LegendSymbol::Patch(p) = symbol_of(Some(&fill)) else {
            panic!("a patch");
        };
        assert_eq!(p.fill.as_deref(), Some("#E1575933"));
        // The theme's ink as the viewport beside it draws it (docs/adr/0312 §5).
        assert_eq!(
            p.stroke.map(|s| (s.color, s.width)),
            Some(("#111111".into(), 350))
        );
        let dim = |c: &str| ink(Some(&Value::from(c)));
        assert_eq!(dim("fg-dim").as_deref(), Some("#555555"));
        assert_eq!(dim("paper").as_deref(), Some("#ffffff"));
        assert_eq!(dim("ink").as_deref(), Some("#000000"));
        let ring: Value = serde_json::json!({"type": "marker", "layers": [
            {"id": "p", "type": "shape", "shape": "ring", "size": 7, "unit": "px", "stroke": "#E15759", "strokeWidth": 1.3}]});
        assert!(matches!(
            symbol_of(Some(&ring)),
            LegendSymbol::Marker(MarkerSymbol {
                shape: MarkerShape::Circle,
                size: 1750,
                ..
            })
        ));
    }

    /// A coordinate list's objects (docs/adr/0206 §2): the ones taken by their
    /// lasting ids, those the drawing no longer has counted; a layer's; the
    /// drawing's choice now.
    #[test]
    fn a_coordinate_list_reads_its_objects_by_their_ids() {
        use kentos_sheet::kinds::{CoordLayer, CoordObjects, Empty};
        let doc = &sample();
        let parcels: Vec<Slot> = doc.entities().map(|e| Slot(e.base().id)).take(2).collect();
        assert_eq!(parcels.len(), 2, "the sample has objects");
        let mut uids: Vec<String> = parcels
            .iter()
            .map(|s| doc.uid(*s).expect("a uid").to_string())
            .collect();
        uids.push("0192f6a0-0000-7000-8000-00000000dead".into());
        let (slots, missing) =
            coordinate_objects(doc, &[], &CoordSource::Objects(CoordObjects { uids }));
        assert_eq!((slots, missing), (parcels.clone(), 1));
        let (layer, _) = coordinate_objects(
            doc,
            &[],
            &CoordSource::Layer(CoordLayer {
                layer: "parsel".into(),
            }),
        );
        assert_eq!(layer.len(), doc.by_layer("parsel").count());
        let (live, _) = coordinate_objects(
            doc,
            &[parcels[1], Slot(999_999)],
            &CoordSource::Selection(Empty {}),
        );
        assert_eq!(
            live,
            [parcels[1]],
            "an object the drawing lacks is left out"
        );
    }
}
