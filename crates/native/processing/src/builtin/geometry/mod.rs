//! Geometri işlemleri (docs/adr/0201): Tampon, Kırp, Gruplayarak birleştir, Kesişim, Fark, Simetrik fark, Birleşim,
//! Geçerliliği denetle, Onar, Sadeleştir and Koordinat sistemine dönüştür. The geometry is the shared core's
//! (`ops::geoprocess::calls`), the same functions; what the tools share is here: the kinds they take, their output
//! layers' look, a result as a new object and the notes every run gives about its inputs.

pub mod buffer;
pub mod clip;
pub mod dissolve;
pub mod overlay;
pub mod reproject;
pub mod simplify;
pub mod topology;
pub mod validity;
pub mod zoning;

use std::collections::BTreeMap;

use kentos_commands::{Entity, EntityBase};
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::ops::z_places::{Lifted, ZPlaces};
use kentos_native_application::geometry::{edit_geometry, entity_of, shape};

use crate::types::{Feedback, NewLayerStyle, ScopeKind};

/// The kinds that are areas: a closed area, a circle, a whole ellipse, a
/// closed curve (an open ellipse or curve is a path).
pub const AREA_KINDS: [&str; 4] = ["polygon", "circle", "ellipse", "spline"];

/// What the geometry tools take: areas, paths and points.
pub const GEO_KINDS: [&str; 8] = [
    "polygon", "circle", "ellipse", "spline", "line", "polyline", "arc", "point",
];

/// What has written vertices to check and to repair: areas, polylines and lines.
pub const VERTEX_KINDS: [&str; 3] = ["polygon", "polyline", "line"];

/// What Sadeleştir thins: areas and polylines.
pub const SIMPLIFY_KINDS: [&str; 2] = ["polygon", "polyline"];

/// The scopes the geometry tools offer, a layer first.
pub fn geo_scopes() -> Option<Vec<ScopeKind>> {
    Some(vec![
        ScopeKind::Layer,
        ScopeKind::Selection,
        ScopeKind::Visible,
        ScopeKind::All,
    ])
}

/// An output layer's look when the tool makes it: its colour, a 0.25 mm
/// line, the colour faint inside areas.
pub fn output_style(color: &str) -> NewLayerStyle {
    NewLayerStyle {
        color: Some(color.to_owned()),
        line_weight: Some(0.25),
        fill: Some(format!("{color}26")),
        ..NewLayerStyle::default()
    }
}

/// Objects as the core takes them.
pub fn shapes(list: &[&Entity]) -> Vec<Shape> {
    list.iter().map(|e| shape(e)).collect()
}

/// A result as a new object on the output layer, with its attributes; none
/// for a shape the contract does not know (never one of these tools').
pub fn new_object(s: Shape, layer_id: &str, attrs: BTreeMap<String, String>) -> Option<Entity> {
    let geometry = edit_geometry(s)?;
    Some(entity_of(
        &geometry,
        EntityBase {
            look: Default::default(),
            id: 0,
            layer_id: layer_id.to_owned(),
            color: None,
            attrs,
            label: None,
            symbol: None,
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        },
    ))
}

fn held(zs: Option<&Vec<Option<f64>>>) -> bool {
    zs.is_some_and(|z| z.iter().any(Option::is_some))
}

/// Whether an object has elevations: a point's, a line's ends', a path's or
/// an area's vertices' (docs/adr/0142), a circle's, an arc's or an
/// ellipse's plane, a curve's points' (docs/adr/9407 decisions 18 and 21).
pub fn has_elevation(e: &Entity) -> bool {
    match e {
        Entity::Point(p) => p.z.is_some() || p.parts.iter().flatten().any(|q| q.z.is_some()),
        Entity::Line(l) => l.za.is_some() || l.zb.is_some(),
        Entity::Circle(c) => c.z.is_some(),
        Entity::Arc(a) => a.z.is_some(),
        Entity::Ellipse(e) => e.z.is_some(),
        Entity::Spline(s) => held(s.zs.as_ref()),
        Entity::Nurbs(n) => held(n.zs.as_ref()) || held(n.fit_zs.as_ref()),
        Entity::Polyline(p) | Entity::Polygon(p) => {
            held(p.zs.as_ref())
                || p.holes.iter().flatten().any(|h| held(h.zs.as_ref()))
                || p.parts.iter().flatten().any(|q| {
                    held(q.zs.as_ref()) || q.holes.iter().flatten().any(|h| held(h.zs.as_ref()))
                })
        }
        _ => false,
    }
}

/// The notes about a run's inputs (§1): ellipses and curves that entered as
/// chords within 0.1 mm (the inputs' and the other side's, each object once),
/// and, when the results do not carry the inputs' elevations (`carried`
/// false: Tampon, whose places stand off the object, and the generalizing
/// tools), the inputs that have them. A tool that keeps a vertex or puts one
/// on an edge carries them (docs/adr/9407 §3).
pub fn input_notes(
    feedback: &mut dyn Feedback,
    inputs: &[&Entity],
    others: &[&Entity],
    carried: bool,
) {
    let mut seen = std::collections::BTreeSet::new();
    let chorded = inputs
        .iter()
        .chain(others)
        .filter(|e| seen.insert(e.base().id))
        .filter(|e| matches!(e, Entity::Ellipse(_) | Entity::Spline(_) | Entity::Nurbs(_)))
        .count();
    if chorded > 0 {
        feedback.warn(format!(
            "{chorded} elips ya da eğri 0,1 mm içinde doğru parçalarına çevrildi."
        ));
    }
    if carried {
        return;
    }
    let heights = inputs.iter().filter(|e| has_elevation(e)).count();
    if heights > 0 {
        feedback.warn(format!("{heights} nesnenin kotları sonuca taşınmadı."));
    }
}

/// Results given their inputs' Zs by place (docs/adr/9407 decision 51, `ops::z_places`), and how many could not take
/// them.
#[derive(Default)]
pub struct Lifts {
    missing: usize,
}

impl Lifts {
    /// `s` with the Zs of `places` where every vertex finds one; else as made, counted.
    pub fn lift(&mut self, places: &ZPlaces, s: Shape) -> Shape {
        match places.lift(s) {
            Lifted::Missing(s) => {
                self.missing += 1;
                s
            }
            l => l.shape(),
        }
    }

    /// The note about the results written XY although their inputs have Zs.
    pub fn note(&self, feedback: &mut dyn Feedback) {
        if self.missing > 0 {
            feedback.warn(format!(
                "{} sonucun bir köşesi girdinin bir köşesinde ya da düz kenarında değil ve girdi tek kotta değil; kot uydurulmadığından Z'siz yazıldı.",
                self.missing
            ));
        }
    }
}

/// The note about inputs whose geometry is invalid as written (docs/adr/9179): they are taken as drawn, nothing is
/// repaired, and the run says how many, what is wrong with them and where to look, so a result made from them is not
/// trusted unawares.
pub fn invalid_note(feedback: &mut dyn Feedback, inputs: &[&Entity], what: &str) {
    use kentos_geometry_core::ops::geoprocess::validity::{Kind, problems};
    let mut kinds: Vec<Kind> = Vec::new();
    let mut count = 0;
    for s in shapes(inputs) {
        let found = problems(&s);
        if found.is_empty() {
            continue;
        }
        count += 1;
        for p in found {
            if !kinds.contains(&p.kind) {
                kinds.push(p.kind);
            }
        }
    }
    if count > 0 {
        let kinds: Vec<String> = kinds
            .iter()
            .map(|k| crate::text::tr_lower(k.text()))
            .collect();
        feedback.warn(format!(
            "{count} nesnenin geometrisi geçersiz ({}): {what} çizildiği hâliyle alındı, onarılmadı. Geçerliliği \
             denetle ile yerlerini görün; gerekiyorsa Onar ile düzeltip yeniden çalıştırın.",
            kinds.join(", ")
        ));
    }
}

/// A result that joins vertices with Zs and vertices without (docs/adr/9407 §4: the other side's vertex inside an
/// area stands on none of its edges, so it has no Z there), written without Zs, as the run has no choice to ask by;
/// `true` when so. A result of objects that `already` mixed is left as it came: that is old data, which the drawing
/// check lists (decision 12).
pub fn unmixed(e: &mut Entity, already: bool) -> bool {
    if already || !e.mixes_z() {
        return false;
    }
    kentos_native_application::mixed_dimensions::settle(
        e,
        kentos_commands::MixedDimensions::Drop,
        0.0,
    );
    true
}

/// The note about results written without Zs ([`unmixed`]).
pub fn unmixed_note(count: usize, feedback: &mut dyn Feedback) {
    if count > 0 {
        feedback.warn(format!(
            "{count} sonuç Z'siz yazıldı: Z'li ve Z'siz köşeleri birleşiyordu."
        ));
    }
}

/// The note about objects whose result is nothing (§1).
pub fn empty_note(count: usize, feedback: &mut dyn Feedback) {
    if count > 0 {
        feedback.warn(format!("{count} nesnenin sonucu boş; yazılmadı."));
    }
}

/// An object's attributes, copied.
pub fn attrs_of(e: &Entity) -> BTreeMap<String, String> {
    e.base().attrs.clone()
}

/// The output layer's parameter. A new one goes right above the layer of the
/// input's first object, so a result drawn inside its source (an inward buffer, a clip) is not hidden under the
/// source's fill; a tool without an `input` puts it last, as before.
pub fn layer_param(name: &str, color: &str) -> crate::types::ParamDef {
    crate::types::ParamDef::new(
        "layer",
        "Çıktı katmanı",
        crate::types::ParamKind::Layer {
            new_layer_style: output_style(color),
            above: Some("input".to_owned()),
            below: None,
        },
    )
    .default_value(serde_json::json!({ "newName": name }))
    .describe("Bu adda katman yoksa oluşturulur.")
}

/// A result's geometry as a new object on the output layer, with its attributes (Ağ analizi's ways and lines).
pub fn edit_object(
    geometry: &kentos_commands::EntityGeometry,
    layer_id: &str,
    attrs: BTreeMap<String, String>,
) -> Option<Entity> {
    Some(entity_of(
        geometry,
        EntityBase {
            look: Default::default(),
            id: 0,
            layer_id: layer_id.to_owned(),
            color: None,
            attrs,
            label: None,
            symbol: None,
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        },
    ))
}

/// A layer parameter whose new layer has its own look: `color`, `weight` mm and an area `fill` (Ağ analizi's).
pub fn layer_param_styled(
    name: &str,
    label: &str,
    new_name: &str,
    color: &str,
    weight: f64,
    fill: Option<&str>,
    description: Option<&str>,
) -> crate::types::ParamDef {
    let p = crate::types::ParamDef::new(
        name,
        label,
        crate::types::ParamKind::Layer {
            new_layer_style: NewLayerStyle {
                color: Some(color.to_owned()),
                line_weight: Some(weight),
                fill: fill.map(str::to_owned),
                ..NewLayerStyle::default()
            },
            above: None,
            below: None,
        },
    )
    .default_value(serde_json::json!({ "newName": new_name }));
    match description {
        Some(d) => p.describe(d),
        None => p,
    }
}

/// A features parameter of the geometry tools.
pub fn features_param(
    name: &str,
    label: &str,
    kinds: &[&str],
    scopes: Option<Vec<ScopeKind>>,
    description: &str,
) -> crate::types::ParamDef {
    crate::types::ParamDef::new(
        name,
        label,
        crate::types::ParamKind::Features {
            kinds: Some(kinds.iter().map(|k| (*k).to_owned()).collect()),
            scopes,
            writes: false,
        },
    )
    .describe(description)
}
