//! Blocks (docs/adr/0144): a definition's objects drawn once and placed many
//! times. A definition is flattened once: its nested inserts are expanded by
//! their similarity, and a nested object without its own colour or line
//! weight takes the nested insert's (the DXF's BYBLOCK). Every insert then
//! transforms the flattened pieces by its own similarity: the definition's
//! base point goes to the insertion point, the pieces are mirrored in the
//! definition's x axis when the insert says so, scaled and turned about it.
//!
//! The pieces are kept relative to the base point, so a definition drawn at
//! world coordinates (a block made from a drawing's objects) loses nothing
//! to cancellation, and an exact quarter turn is exact: a 90°, 180° or 270°
//! insert of whole-numbered geometry stays whole-numbered.
//!
//! Attribute definitions (docs/adr/0144 §7) are text pieces that carry their
//! tag: an insert shows its own value under that tag, else the definition's
//! default, which is the piece's text; the host picks the value where it
//! draws, the place, size and turn are the core's. A nested insert's
//! attributes are the definition's own: their values are taken in when the
//! definition is flattened.
//!
//! The documents keep the block rules (known blocks, no cycles, at most 16
//! levels; `kentos_contracts::blocks`); the core stays total all the same:
//! an unknown block expands to nothing and a cycle stops where it closes.
//!
//! An insert's own y factor (docs/adr/0315 §3) makes its placement an affine:
//! its pieces are then carried by that affine
//! (`ops::warp`): straight geometry exactly, a circle, an arc and an ellipse
//! the exact ellipse of their image, a path's arc segments straight vertices
//! within 0.1 mm.
//!
//! A piece's look (docs/adr/0315 §2): a part it has is its own; a part in its
//! `byLayer` follows a layer, its own, or for a piece on the block's layer
//! (`""`, the DXF's layer 0) the layer of the insert that draws it; any other
//! part is the insert's (BYBLOCK). A piece on a layer of its own shows only
//! while that layer does (`Piece::gates`), and a nested insert's pieces only
//! while its layer does.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use crate::api::json::Json;
use crate::block_dynamic::Dynamic;
use crate::coords::Coords;
use crate::entity::{Attrs, Entity, Places, Shape, entity_bounds_in};
use crate::geom::affine::{Affine, apply, compose, translation};
use crate::geometry::{Bounds, empty_bounds, extend_bounds};
use crate::ops::curve_cuts::Cut;
use crate::ops::transform::{TextPolicy, transform_shape, transform_shape_in};
use crate::ops::warp::{Warp, warp_in_space};
use crate::text::{Font, TextAlign};
use crate::vec2::Vec2;
use kentos_num::{PI, atan2, cos, hypot, maximum, minimum, sin};

/// Nested definitions followed at most this deep (`MAX_BLOCK_DEPTH` in the contracts).
pub const MAX_DEPTH: usize = 16;

/// An attribute definition (docs/adr/0144 §7): the text an insert shows of
/// its value under `tag`, in the definition's coordinates, as a text is.
#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub tag: String,
    /// The default value, shown when the insert has none ("" : none).
    pub value: String,
    pub p: Vec2,
    pub height: f64,
    /// Degrees, counter-clockwise from east, as a text's.
    pub rotation: f64,
    /// Which point of the text `p` is, and its width factor, as a text's (docs/adr/0145).
    pub align: Option<TextAlign>,
    pub width_factor: Option<f64>,
    /// Not drawn (docs/adr/0317 §1): no piece, nothing on Patlat.
    pub invisible: bool,
    /// Its value is `value` in every insert: the insert's own is not shown.
    pub constant: bool,
    /// An insert may show it elsewhere (its `attributePlaces`).
    pub movable: bool,
    /// Its value's line breaks are lines; a box width wraps them.
    pub multiline: bool,
    pub box_width: Option<f64>,
}

impl Attribute {
    /// Its text showing `text`, in the definition's coordinates.
    pub fn shape(&self, text: String) -> Shape {
        self.shape_at(self.p, text)
    }

    /// It with the text options an insert writes it with (docs/adr/9510).
    fn looking(&self, places: Option<&Places>) -> std::borrow::Cow<'_, Attribute> {
        let own = places.and_then(|p| p.look(&self.tag)).and_then(|l| l.text);
        match own {
            None => std::borrow::Cow::Borrowed(self),
            Some(t) => std::borrow::Cow::Owned(Attribute {
                height: t.height,
                rotation: t.rotation,
                align: t.align,
                width_factor: t.width_factor,
                ..self.clone()
            }),
        }
    }

    /// The text a value shows (docs/adr/0317 §1): a single-line attribute's line breaks are spaces.
    pub fn shown(&self, value: &str) -> String {
        if self.multiline {
            value.to_owned()
        } else {
            value.replace("\r\n", " ").replace(['\n', '\r'], " ")
        }
    }

    /// Its text showing `text` at `p` of the definition's coordinates (a moved attribute's place).
    pub fn shape_at(&self, p: Vec2, text: String) -> Shape {
        let text = self.shown(&text);
        Shape::Text {
            flow: None,
            p,
            text,
            height: self.height,
            rotation: self.rotation,
            align: self.align,
            width_factor: self.width_factor,
            mask: None,
            box_width: if self.multiline { self.box_width } else { None },
            line_spacing: None,
            runs: None,
            face: Default::default(),
            path: None,
            // In the definition's plane, at its base point's Z: Patlat puts it in its insert's (docs/adr/9407
            // decision 19).
            z: None,
        }
    }
}

/// An attribute piece's shape in its definition's coordinates relative to the base point (docs/adr/0317 §1): the
/// value the insert shows (`attrs`; a constant attribute's is the definition's), at the place the insert moved it to
/// (`places`; a movable attribute's only). Any other piece's shape as it is.
fn attribute_piece(
    flat: &Flat,
    piece: &Piece,
    attrs: Option<&Attrs>,
    places: Option<&Places>,
) -> Shape {
    let Some(tag) = &piece.attribute else {
        return piece.shape.clone();
    };
    let Some(a) = flat.attributes.iter().find(|a| &a.tag == tag) else {
        return piece.shape.clone();
    };
    let value = attrs.and_then(|v| v.shown(tag)).unwrap_or(&a.value);
    let at = places
        .and_then(|p| p.of(tag))
        .filter(|_| a.movable)
        .unwrap_or(a.p);
    let own = a.looking(places);
    transform_shape(
        &own.shape_at(at, value.to_owned()),
        &translation(-flat.base.x, -flat.base.y),
    )
}

/// The colour and the line weight a piece draws with: an attribute's own on the insert (docs/adr/9510), else the piece's.
fn piece_ink(piece: &Piece, places: Option<&Places>) -> (Option<String>, Option<f64>) {
    let own = piece.attribute.as_ref().and_then(|tag| places?.look(tag));
    (
        own.and_then(|l| l.color.clone())
            .or_else(|| piece.color.clone()),
        own.and_then(|l| l.line_weight).or(piece.line_weight),
    )
}

/// A definition as a host gives it: its id, its base point, its objects
/// (each its geometry and every other field, as the drawing holds them) and
/// its attribute definitions.
#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub id: String,
    pub base: Vec2,
    pub entities: Vec<Entity>,
    pub attributes: Vec<Attribute>,
    /// Its parameters and actions (docs/adr/0318): an insert with values draws a variant of it.
    pub dynamic: Option<Arc<Dynamic>>,
    /// A PDF underlay's look (docs/adr/0351 §2): its pieces faded and, monochrome, in their insert's ink.
    pub underlay: Option<Underlay>,
}

/// A PDF underlay's look as its pieces draw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Underlay {
    /// Its transparency, 0 to 0.8 (its fade).
    pub fade: f64,
    pub monochrome: bool,
}

impl Underlay {
    /// A piece of the underlay: at least the fade's transparency; monochrome, its colours and layers' colours left
    /// aside (it draws in its insert's).
    fn apply(&self, piece: &Piece) -> Piece {
        let mut p = piece.clone();
        p.stroke.pdf_fill |= matches!(p.shape, Shape::Polygon { .. });
        if self.fade > 0.0 {
            p.stroke.transparency = Some(kentos_num::maximum(
                p.stroke.transparency.unwrap_or(0.0),
                self.fade,
            ));
        }
        if self.monochrome && p.color.as_deref() != Some("#ffffff") {
            p.color = None;
            p.by_layer.clear();
        }
        p
    }

    /// A block definition's `xref` field's underlay look: a PDF page's (`page`) with a look that changes it.
    fn of(xref: &Json) -> Option<Underlay> {
        if !matches!(xref.get("page"), Json::Num(_)) {
            return None;
        }
        let look = xref.get("underlay");
        let fade = match look.get("fade") {
            Json::Num(f) => (f / 100.0).clamp(0.0, 0.8),
            _ => 0.0,
        };
        let monochrome = matches!(look.get("monochrome"), Json::Bool(true));
        Some(Underlay { fade, monochrome })
    }
}

/// Native field inspection's source in an immutable definition. Dynamic
/// filtering keeps the original ordinal; rendering never reads field values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnnotationOrigin {
    pub definition: String,
    pub entity: usize,
}

/// One drawn piece of a block: a shape (never an insert), with the colour
/// and line weight it draws with when it has its own (or inherits a nested
/// insert's); `None` draws with the insert's, then its layer's. An
/// attribute's text carries its tag: the insert's value under it is shown,
/// else the text (the default).
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub annotation_origin: Option<Arc<AnnotationOrigin>>,
    pub shape: Shape,
    pub color: Option<String>,
    pub line_weight: Option<f64>,
    /// The layers its parts follow rather than the insert (`byLayer`, docs/adr/0260 §1, 0315 §2): each a layer
    /// (`""`: the layer of the insert that draws it) and a mask of [`BY_LAYER_COLOR`] …, at most one entry a layer.
    pub by_layer: Vec<(String, u8)>,
    /// The layers it shows only while they show (docs/adr/0315 §2): its own, and those of the nested inserts it is
    /// drawn through; none on the block's layer.
    pub gates: Vec<String>,
    /// Its line type, its pattern's scale and its transparency: its own, or a nested insert's (BYBLOCK, docs/adr/0312
    /// §4); none of a part draws with the insert's, then its layer's.
    pub stroke: PieceStroke,
    pub attribute: Option<String>,
}

/// A piece's line type (its name in the contract, `dashed`), its pattern's scale and its transparency, each when it
/// has its own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieceStroke {
    /// PDF underlay polygons are painted fills, even when the insert layer is outlines only.
    pub pdf_fill: bool,
    pub line_type: Option<String>,
    /// Its own project line type by its name (docs/adr/0313 §1).
    pub pattern: Option<String>,
    pub scale: Option<f64>,
    pub transparency: Option<f64>,
    /// The line's share of its object's pen (docs/adr/8009): ISO 128-23's narrow line is half its wide one, so a door's
    /// swing, a window's glass and a wall's boundaries between materials are drawn at 0.5 of the object's weight,
    /// whatever gives that weight (its layer, its own, a view's pen). None: the whole pen.
    pub weight_scale: Option<f64>,
    /// A symbol drawn over its object, as a hatch is (docs/adr/8014: TS 5319's insulation zigzag in a wall's layer):
    /// drawn and picked with it, never snapped to. Its corners every few centimetres would take the pointer from the
    /// wall's faces and axis.
    pub symbol: bool,
}

impl PieceStroke {
    /// A definition's object's own parts.
    fn of(rest: &[(String, Json)]) -> Self {
        Self {
            pdf_fill: false,
            line_type: text_field(rest, "lineType"),
            pattern: text_field(rest, "linePattern"),
            scale: number_field(rest, "lineTypeScale"),
            transparency: number_field(rest, "transparency"),
            weight_scale: None,
            symbol: false,
        }
    }
}

/// A definition ready to place: its base point, its own objects and
/// attribute definitions (what Patlat gives back) and its pieces relative
/// to the base point.
#[derive(Debug, PartialEq)]
pub struct Flat {
    pub base: Vec2,
    pub entities: Vec<Entity>,
    pub attributes: Vec<Attribute>,
    pub pieces: Vec<Piece>,
}

/// A drawing's definitions, flattened, by id; and a dynamic block's variants, made when an insert first draws them.
#[derive(Clone, Debug, Default)]
pub struct Blocks {
    by_id: HashMap<String, Arc<Flat>>,
    /// Font inherited by Unicode pieces; it affects reflected frame placement.
    font: Font,
    /// Small source metadata needed when rebuilding for another drawing font.
    underlays: Arc<HashMap<String, Underlay>>,
    /// The dynamic definitions as given, for their variants.
    dynamic: Arc<HashMap<String, Arc<Definition>>>,
    /// Their variants by block id and values (`Params::key`); emptied when it grows past `MAX_VARIANTS`.
    variants: Arc<Mutex<HashMap<String, Arc<Flat>>>>,
    /// The furniture: definitions whose library card's category is under "Mobilya/", drawn as their outline beyond
    /// 1:150 schematic (docs/adr/8011, [`outline_pieces`]).
    furniture: Arc<HashSet<String>>,
}

/// The library card category furniture is filed under (catalog/v1/blocks: Mobilya/Yatak, Mobilya/Oturma …).
pub const FURNITURE_CATEGORY: &str = "Mobilya/";

/// A furniture insert's pieces as its simplest view draws them (docs/adr/8011): the closed pieces round the whole, a
/// bed's frame without its pillows, a sofa's without its cushions; a closed piece is kept when its box is at least half
/// the pieces' box both ways. Pieces none of which goes round the whole are kept as they are.
pub fn outline_pieces(pieces: Vec<Piece>, font: crate::text::Font) -> Vec<Piece> {
    let boxes: Vec<Bounds> = pieces
        .iter()
        .map(|p| entity_bounds_in(&p.shape, font))
        .collect();
    let mut all = empty_bounds();
    for b in &boxes {
        if b.min_x <= b.max_x {
            extend_bounds(&mut all, Vec2::new(b.min_x, b.min_y), 0.0);
            extend_bounds(&mut all, Vec2::new(b.max_x, b.max_y), 0.0);
        }
    }
    let (w, h) = (all.max_x - all.min_x, all.max_y - all.min_y);
    let round = |p: &Piece, b: &Bounds| {
        let closed = match &p.shape {
            // Closed, or ending where it starts.
            Shape::Polyline { closed, pts, .. } => {
                *closed || (pts.len() > 3 && pts.first() == pts.last())
            }
            Shape::Polygon { .. } | Shape::Circle { .. } => true,
            Shape::Ellipse { t0, t1, .. } => (t1 - t0).abs() >= 2.0 * PI * 0.999,
            _ => false,
        };
        closed && b.max_x - b.min_x >= w / 2.0 && b.max_y - b.min_y >= h / 2.0
    };
    if !(w > 0.0 && h > 0.0 && pieces.iter().zip(&boxes).any(|(p, b)| round(p, b))) {
        return pieces;
    }
    pieces
        .into_iter()
        .zip(boxes)
        .filter(|(p, b)| round(p, b))
        .map(|(p, _)| p)
        .collect()
}

/// The most variants kept at once: a drawing's dynamic inserts draw few distinct values.
const MAX_VARIANTS: usize = 4096;

impl Blocks {
    /// The definitions flattened, each once whatever uses it.
    pub fn new(defs: Vec<Definition>) -> Blocks {
        Self::new_in(defs, Font::DEFAULT)
    }

    pub fn new_in(defs: Vec<Definition>, font: Font) -> Blocks {
        let sources: HashMap<&str, &Definition> = defs.iter().map(|d| (d.id.as_str(), d)).collect();
        let mut done: HashMap<String, Arc<Flat>> = HashMap::with_capacity(defs.len());
        let mut stack = Vec::new();
        for d in &defs {
            flatten(&d.id, &sources, &mut done, &mut stack, font);
        }
        let underlays = defs
            .iter()
            .filter_map(|d| d.underlay.map(|u| (d.id.clone(), u)))
            .collect();
        let dynamic = defs
            .iter()
            .filter(|d| d.dynamic.is_some())
            .map(|d| (d.id.clone(), Arc::new(d.clone())))
            .collect();
        Blocks {
            by_id: done,
            font,
            underlays: Arc::new(underlays),
            dynamic: Arc::new(dynamic),
            variants: Arc::default(),
            furniture: Arc::default(),
        }
    }

    /// The same definitions, `ids` the furniture among them (docs/adr/8011).
    pub fn with_furniture(mut self, ids: impl IntoIterator<Item = String>) -> Blocks {
        self.furniture = Arc::new(ids.into_iter().collect());
        self
    }

    /// Whether definition `id` is furniture: drawn as its outline beyond 1:150 schematic.
    pub fn is_furniture(&self, id: &str) -> bool {
        self.furniture.contains(id)
    }

    /// The font pieces are measured in.
    pub fn font(&self) -> crate::text::Font {
        self.font
    }

    /// Rebuild rare project-font changes from the retained original entities,
    /// not the already flattened pieces. No second copy of static source
    /// geometry is retained solely for this operation.
    pub fn with_font(self, font: Font) -> Blocks {
        if self.font == font {
            return self;
        }
        let defs = self
            .by_id
            .iter()
            .map(|(id, f)| Definition {
                id: id.clone(),
                base: f.base,
                entities: f.entities.clone(),
                attributes: f.attributes.clone(),
                dynamic: self.dynamic.get(id).and_then(|d| d.dynamic.clone()),
                underlay: self.underlays.get(id).copied(),
            })
            .collect();
        let furniture = self.furniture.clone();
        Blocks {
            furniture,
            ..Self::new_in(defs, font)
        }
    }

    /// The flat an insert draws: its definition's, or the variant its parameter values make (docs/adr/0318 §2).
    fn flat_for(&self, block: &str, params: Option<&crate::entity::Params>) -> Option<Arc<Flat>> {
        let flat = self.by_id.get(block)?;
        let Some(def) = self.dynamic.get(block) else {
            return Some(flat.clone());
        };
        let dynamic = def.dynamic.as_ref()?;
        if dynamic.is_default(params) {
            return Some(flat.clone());
        }
        let key = format!("{block}|{}", params.map(|p| p.key()).unwrap_or_default());
        if let Ok(cache) = self.variants.lock()
            && let Some(f) = cache.get(&key)
        {
            return Some(f.clone());
        }
        let varied = Definition {
            entities: dynamic.vary(&def.entities, params),
            ..(**def).clone()
        };
        let variant = variant_flat(&varied, &self.by_id, &self.dynamic, self.font);
        if let Ok(mut cache) = self.variants.lock() {
            if cache.len() >= MAX_VARIANTS {
                cache.clear();
            }
            cache.insert(key, variant.clone());
        }
        Some(variant)
    }

    /// A piece of the insert's effective definition, before placement. Its index matches the expanded
    /// geometry, including visibility and array actions; the unvaried definition's index may not.
    pub fn piece_for(&self, insert: &Shape, index: usize) -> Option<Piece> {
        let Shape::Insert { block, params, .. } = insert else {
            return None;
        };
        self.flat_for(block, params.as_ref())?
            .pieces
            .get(index)
            .cloned()
    }

    /// The definitions read from their JSON: the contract's `BlockDefinition`
    /// list (`[{ id, base, entities, attributes?, … }]`; other fields are the documents').
    pub fn from_json(v: &Json) -> Result<Blocks, String> {
        Self::read_json(v, crate::api::json::FromJson::from_json)
    }

    /// Native document definitions retain typed polyline closure/widths on every nesting level.
    /// Other definition fields, local identities and dynamic data use the same reader.
    pub fn from_document_json(v: &Json) -> Result<Blocks, String> {
        Self::read_json(v, Entity::from_document_json)
    }

    fn read_json(
        v: &Json,
        read_entity: fn(&Json) -> Result<Entity, String>,
    ) -> Result<Blocks, String> {
        let Json::Arr(list) = v else {
            return Err("blok tanımları bir dizi olmalı".into());
        };
        let mut defs = Vec::with_capacity(list.len());
        let mut furniture = Vec::new();
        for (i, d) in list.iter().enumerate() {
            let Json::Str(id) = d.get("id") else {
                return Err(format!("[{i}].id: metin bekleniyordu"));
            };
            let base = crate::api::json::read_field::<Vec2>(d, "base")
                .map_err(|e| format!("[{i}].base: {e}"))?;
            let Json::Arr(entities) = d.get("entities") else {
                return Err(format!("[{i}].entities: dizi bekleniyordu"));
            };
            let entities = entities
                .iter()
                .enumerate()
                .map(|(k, e)| read_entity(e).map_err(|m| format!("[{i}].entities[{k}]: {m}")))
                .collect::<Result<Vec<Entity>, String>>()?;
            let attributes = match d.get("attributes") {
                Json::Arr(list) => list
                    .iter()
                    .enumerate()
                    .map(|(k, a)| {
                        attribute_of(a).map_err(|m| format!("[{i}].attributes[{k}]: {m}"))
                    })
                    .collect::<Result<Vec<Attribute>, String>>()?,
                _ => Vec::new(),
            };
            let dynamic = match d.get("dynamic") {
                Json::Obj(_) => Some(Arc::new(Dynamic::from_json(d.get("dynamic")))),
                _ => None,
            };
            if let Json::Str(category) = d.get("card").get("category")
                && category.starts_with(FURNITURE_CATEGORY)
            {
                furniture.push(id.clone());
            }
            defs.push(Definition {
                id: id.clone(),
                base,
                entities,
                attributes,
                dynamic,
                underlay: Underlay::of(d.get("xref")),
            });
        }
        Ok(Blocks::new(defs).with_furniture(furniture))
    }

    /// A dynamic definition's parameters and actions (docs/adr/0318); none for a plain one.
    pub fn dynamic_of(&self, id: &str) -> Option<&Dynamic> {
        self.dynamic.get(id)?.dynamic.as_deref()
    }

    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// A definition by id.
    pub fn get(&self, id: &str) -> Option<&Arc<Flat>> {
        self.by_id.get(id)
    }

    /// An insert's pieces in the drawing's coordinates, in its plane as Patlat puts them ([`lifted`]), an attribute's
    /// text the value the insert shows (an empty text when it shows none); none for an unknown block or a shape that
    /// is not an insert.
    pub fn expand(&self, insert: &Shape) -> Vec<Piece> {
        self.expand_parts(insert)
    }

    /// Visit annotation leaves in bounded batches using the renderer's placement and clipping.
    /// `None` is a work checkpoint, including for unrelated pieces. Returning false
    /// stops normally; an error propagates cancellation without retaining a partial result.
    pub fn try_visit_annotations<E>(
        &self,
        insert: &Shape,
        mut visit: impl FnMut(Option<Piece>) -> Result<bool, E>,
    ) -> Result<bool, E> {
        if !visit(None)? {
            return Ok(false);
        }
        let Some((flat, m, similar)) = self.placed(insert) else {
            return Ok(true);
        };
        let (values, places) = insert_attrs(insert);
        let plane = insert.plane_z();
        let clip = match insert {
            Shape::Insert { clip: Some(c), .. } => {
                Some((crate::block_clip::placed_ring(c, flat.base, &m), c.inverted))
            }
            _ => None,
        };
        let mut batch = Vec::with_capacity(64);
        let flush = |batch: &mut Vec<Piece>,
                     visit: &mut dyn FnMut(Option<Piece>) -> Result<bool, E>| {
            let pieces = std::mem::take(batch);
            let pieces = match &clip {
                Some((ring, inverted)) => {
                    crate::block_clip::clipped(pieces, ring, *inverted, false, plane)
                }
                None => pieces,
            };
            for piece in pieces {
                if !visit(Some(piece))? {
                    return Ok(false);
                }
            }
            Ok(true)
        };
        for piece in &flat.pieces {
            if !visit(None)? {
                return Ok(false);
            }
            if piece.annotation_origin.is_none() {
                continue;
            }
            let (color, line_weight) = piece_ink(piece, places);
            batch.push(Piece {
                shape: lifted(
                    plane,
                    place_in(
                        &attribute_piece(&flat, piece, values, places),
                        &m,
                        similar,
                        self.font,
                    ),
                ),
                color,
                line_weight,
                by_layer: piece.by_layer.clone(),
                gates: piece.gates.clone(),
                stroke: piece.stroke.clone(),
                attribute: piece.attribute.clone(),
                annotation_origin: piece.annotation_origin.clone(),
            });
            if batch.len() == 64 && !flush(&mut batch, &mut visit)? {
                return Ok(false);
            }
        }
        flush(&mut batch, &mut visit)
    }
    fn expand_parts(&self, insert: &Shape) -> Vec<Piece> {
        let Some((flat, m, similar)) = self.placed(insert) else {
            return Vec::new();
        };
        let (values, places) = insert_attrs(insert);
        let plane = insert.plane_z();
        let pieces = flat
            .pieces
            .iter()
            .map(|piece| {
                let shape = lifted(
                    plane,
                    place_in(
                        &attribute_piece(&flat, piece, values, places),
                        &m,
                        similar,
                        self.font,
                    ),
                );
                let (color, line_weight) = piece_ink(piece, places);
                Piece {
                    shape,
                    color,
                    line_weight,
                    by_layer: piece.by_layer.clone(),
                    gates: piece.gates.clone(),
                    stroke: piece.stroke.clone(),
                    attribute: piece.attribute.clone(),
                    annotation_origin: piece.annotation_origin.clone(),
                }
            })
            .collect();
        // Its clipping (docs/adr/0351 §1): the boundary placed as the pieces are.
        match insert {
            Shape::Insert { clip: Some(c), .. } => {
                let ring = crate::block_clip::placed_ring(c, flat.base, &m);
                crate::block_clip::clipped(pieces, &ring, c.inverted, c.plot_frame, plane)
            }
            _ => pieces,
        }
    }

    /// An insert's clipping boundary in the drawing (docs/adr/0351 §1), for its frame on the screen; none for an
    /// insert without one.
    pub fn clip_ring(&self, insert: &Shape) -> Option<Vec<Vec2>> {
        let Shape::Insert { clip: Some(c), .. } = insert else {
            return None;
        };
        let (flat, m, _) = self.placed(insert)?;
        Some(crate::block_clip::placed_ring(c, flat.base, &m))
    }

    /// The object a block path names inside an insert (docs/adr/0263 §3), placed in the drawing and in the planes of
    /// the inserts above it, the innermost first ([`lifted`]): each number its object's place in that level's
    /// definition (`entities`), every one but the last an insert; none when the path is empty, deeper than
    /// [`MAX_DEPTH`], leaves a definition or ends on an insert.
    pub fn piece(&self, insert: &Shape, path: &[u32]) -> Option<Shape> {
        if path.is_empty() || path.len() > MAX_DEPTH {
            return None;
        }
        let mut cur = insert.clone();
        let mut m: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
        let mut similar = true;
        let mut planes = Vec::with_capacity(path.len());
        for (depth, &i) in path.iter().enumerate() {
            let (flat, placed, alike) = self.placed(&cur)?;
            similar &= alike;
            planes.push(cur.plane_z());
            m = compose(
                &m,
                &compose(&placed, &translation(-flat.base.x, -flat.base.y)),
            );
            let e = flat.entities.get(i as usize)?;
            let inner = matches!(e.shape, Shape::Insert { .. });
            if depth + 1 < path.len() {
                if !inner {
                    return None;
                }
                cur = e.shape.clone();
            } else {
                return (!inner).then(|| {
                    let placed = place_in(&e.shape, &m, similar, self.font);
                    planes.iter().rev().fold(placed, |s, z| lifted(*z, s))
                });
            }
        }
        None
    }

    /// The unflattened local entities along a picked path, including nested inserts and the final leaf.
    /// Uses the same placed/dynamic definitions as `piece`; retains each entity's own look metadata.
    pub fn piece_chain(&self, insert: &Shape, path: &[u32]) -> Option<Vec<Entity>> {
        if path.is_empty() || path.len() > MAX_DEPTH {
            return None;
        }
        let mut cur = insert.clone();
        let mut out = Vec::with_capacity(path.len());
        for (depth, &i) in path.iter().enumerate() {
            let (flat, _, _) = self.placed(&cur)?;
            let e = flat.entities.get(i as usize)?;
            let inner = matches!(e.shape, Shape::Insert { .. });
            if inner != (depth + 1 < path.len()) {
                return None;
            }
            cur = e.shape.clone();
            out.push(e.clone());
        }
        Some(out)
    }

    /// A block path through an insert under these definitions, made a path through `after_insert` under `after`
    /// (docs/adr/0315 §1): each step's object found again by its local id, which a definition keeps through its
    /// edits; a step whose id is not once in the old definition, or more than once in the new, keeps its place. None
    /// when a step leaves either, or its object's id is not in the new definition (the object is gone).
    pub fn path_in(
        &self,
        insert: &Shape,
        after: &Blocks,
        after_insert: &Shape,
        path: &[u32],
    ) -> Option<Vec<u32>> {
        let local = |e: &Entity| number_field(&e.rest, "id");
        let once = |list: &[Entity], id: f64| {
            let mut found = list
                .iter()
                .enumerate()
                .filter(|(_, e)| local(e) == Some(id));
            match (found.next(), found.next()) {
                (Some((i, _)), None) => Some(i),
                _ => None,
            }
        };
        let (mut was, mut now) = (insert.clone(), after_insert.clone());
        let mut out = Vec::with_capacity(path.len());
        for &i in path {
            let (old, _, _) = self.placed(&was)?;
            let (new, _, _) = after.placed(&now)?;
            let e = old.entities.get(i as usize)?;
            // An object known by its local id (once in its definition) is found by it; the new definition without
            // that id has it no more, and its place is another object's: none, never that other one
            // (docs/adr/1060 §3). An id there more than once cannot say which: the place stays.
            let j = match local(e).filter(|&id| once(&old.entities, id) == Some(i as usize)) {
                Some(id) => match new.entities.iter().filter(|n| local(n) == Some(id)).count() {
                    0 => return None,
                    1 => once(&new.entities, id).unwrap_or(i as usize),
                    _ => i as usize,
                },
                None => i as usize,
            };
            let next = new.entities.get(j)?;
            out.push(j as u32);
            was = e.shape.clone();
            now = next.shape.clone();
        }
        Some(out)
    }

    /// Every block path of an insert's objects (docs/adr/0263 §3), in the order the flattening places them (a nested
    /// insert's objects where it stands); an unknown block has none.
    pub fn piece_paths(&self, insert: &Shape) -> Vec<Vec<u32>> {
        fn walk(blocks: &Blocks, shape: &Shape, prefix: &mut Vec<u32>, out: &mut Vec<Vec<u32>>) {
            let Some((flat, _, _)) = blocks.placed(shape) else {
                return;
            };
            if prefix.len() >= MAX_DEPTH {
                return;
            }
            for (i, e) in flat.entities.iter().enumerate() {
                prefix.push(i as u32);
                if matches!(e.shape, Shape::Insert { .. }) {
                    walk(blocks, &e.shape, prefix, out);
                } else {
                    out.push(prefix.clone());
                }
                prefix.pop();
            }
        }
        let mut out = Vec::new();
        walk(self, insert, &mut Vec::new(), &mut out);
        out
    }

    /// An insert's box (docs/adr/0186 §4): its pieces' box in its
    /// definition's frame, placed as the insert places them; none for an
    /// unknown block or one without pieces.
    pub fn outline(&self, insert: &Shape, font: Font) -> Option<Vec<Vec2>> {
        let (flat, m, _) = self.placed(insert)?;
        let mut b = empty_bounds();
        for piece in &flat.pieces {
            let pb = entity_bounds_in(&piece.shape, font);
            if pb.min_x <= pb.max_x && pb.min_y <= pb.max_y {
                for q in [Vec2::new(pb.min_x, pb.min_y), Vec2::new(pb.max_x, pb.max_y)] {
                    extend_bounds(&mut b, q, 0.0);
                }
            }
        }
        if !(b.min_x <= b.max_x && b.min_y <= b.max_y) {
            return None;
        }
        Some(
            [
                Vec2::new(b.min_x, b.min_y),
                Vec2::new(b.max_x, b.min_y),
                Vec2::new(b.max_x, b.max_y),
                Vec2::new(b.min_x, b.max_y),
            ]
            .into_iter()
            .map(|q| apply(&m, q))
            .collect(),
        )
    }

    /// [`Self::placed`] for a host that draws a definition once and its inserts by their placement (the screen's
    /// instanced blocks, docs/adr/1063 §2): the definition (a dynamic insert's own variant), the placement and
    /// whether it is a similarity. Its pieces are what [`Self::expand`] places, an attribute's text left as defined.
    pub fn placement_of(&self, insert: &Shape) -> Option<(Arc<Flat>, Affine, bool)> {
        self.placed(insert)
    }

    /// An insert's definition, its placement from the base-relative pieces to the drawing, and whether that is a
    /// similarity (no y factor of its own).
    fn placed(&self, insert: &Shape) -> Option<(Arc<Flat>, Affine, bool)> {
        let Shape::Insert {
            block,
            p,
            scale,
            y_scale,
            rotation,
            mirror,
            params,
            ..
        } = insert
        else {
            return None;
        };
        let flat = self.flat_for(block, params.as_ref())?;
        let sy = y_scale.unwrap_or(*scale);
        Some((
            flat,
            placement_xy(*p, *scale, sy, *rotation, mirror.unwrap_or(false)),
            uniform(*scale, *y_scale),
        ))
    }

    /// Patlat (docs/adr/0144 §3): the insert's definition one level open,
    /// its objects placed as the insert places them; a nested insert stays
    /// an insert, its own similarity composed. An object keeps its own
    /// fields; one without a colour or line weight takes the insert's, one
    /// without a layer (`""`, the block's) the insert's layer. The
    /// definition's attributes become texts of the values the insert shows
    /// (§7; an empty one none). The objects come without ids (they are new
    /// objects). An insert's plane carries its pieces (docs/adr/9407 decision
    /// 19): see [`lifted`].
    pub fn explode(&self, insert: &Entity) -> Cut {
        self.explode_counted(insert).0
    }

    /// [`Self::explode`], and how many of its paths with arcs became NURBS under unequal factors (docs/adr/1008),
    /// and how many could not and were drawn as vertices within 0.1 mm (a closed, wide or tilted one): Patlat says
    /// both.
    pub fn explode_counted(&self, insert: &Entity) -> (Cut, usize, usize) {
        let (mut arcs_as_nurbs, mut arcs_sampled) = (0, 0);
        let cut = self.explode_with_count(insert, &mut arcs_as_nurbs, &mut arcs_sampled);
        (cut, arcs_as_nurbs, arcs_sampled)
    }

    fn explode_with_count(
        &self,
        insert: &Entity,
        arcs_as_nurbs: &mut usize,
        arcs_sampled: &mut usize,
    ) -> Cut {
        let Some((flat, m, similar)) = self.placed(&insert.shape) else {
            return Cut::Error("Yerleştirilen blok çizimde tanımlı değil; patlatılamadı.".into());
        };
        let (values, places) = insert_attrs(&insert.shape);
        // The attributes that show (docs/adr/0317 §1): an invisible one gives nothing, a constant one its own value,
        // a moved one stands where the insert put it.
        let shown: Vec<(&Attribute, Vec2, String)> = flat
            .attributes
            .iter()
            .filter(|a| !a.invisible)
            .filter_map(|a| {
                let v = if a.constant {
                    &a.value
                } else {
                    values.and_then(|v| v.shown(&a.tag)).unwrap_or(&a.value)
                };
                let at = places
                    .and_then(|p| p.of(&a.tag))
                    .filter(|_| a.movable)
                    .unwrap_or(a.p);
                (!v.is_empty()).then(|| (a, at, v.to_owned()))
            })
            .collect();
        if flat.entities.is_empty() && shown.is_empty() {
            return Cut::Error("Blokta patlatılacak nesne yok.".into());
        }
        // The definition's objects are in its own coordinates: to the base point first.
        let m = compose(&m, &translation(-flat.base.x, -flat.base.y));
        let field = |name: &str| {
            insert
                .rest
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| v.clone())
        };
        let (color, weight, layer) = (field("color"), field("lineWeight"), field("layerId"));
        let plane = insert.shape.plane_z();
        // Under a y factor a nested insert stays one only while its axes stay square (docs/adr/0315 §3).
        let mut nested = Vec::with_capacity(flat.entities.len());
        for e in &flat.entities {
            nested.push(lifted(plane, if similar || !matches!(e.shape, Shape::Insert { .. }) {
                match (!similar).then(|| exact_path(e, &m)).flatten() {
                    Some(exact) => {
                        if matches!(exact, Shape::Nurbs { .. }) {
                            *arcs_as_nurbs += 1;
                        }
                        exact
                    }
                    None => {
                        let arcs = |b: &Option<Vec<f64>>| b.as_ref().is_some_and(|b| b.iter().any(|x| *x != 0.0));
                        if !similar
                            && matches!(&e.shape, Shape::Polyline { bulges, .. } | Shape::Polygon { bulges, .. } if arcs(bulges))
                        {
                            *arcs_sampled += 1;
                        }
                        place_in(&e.shape, &m, similar, self.font)
                    }
                }
            } else {
                match insert_through(&e.shape, &m) {
                    Some(s) => s,
                    None => {
                        return Cut::Error(
                            "Eşit olmayan ölçekli bu yerleştirmenin içindeki döndürülmüş blok, eksenleri eğileceği için blok olarak kalamaz; önce içteki bloğu patlatın ya da ölçekleri eşitleyin.".into(),
                        );
                    }
                }
            }));
        }
        let pieces = flat
            .entities
            .iter()
            .zip(nested)
            .map(|(e, placed)| {
                let mut rest: Vec<(String, Json)> = e
                    .rest
                    .iter()
                    .filter(|(k, _)| k != "id" && k != "uid" && k != "_annotationIndex")
                    .cloned()
                    .collect();
                let has = |rest: &[(String, Json)], k: &str| rest.iter().any(|(n, _)| n == k);
                for (key, value) in [("color", &color), ("lineWeight", &weight)] {
                    if let Some(v) = value
                        && !has(&rest, key)
                    {
                        rest.push((key.to_owned(), v.clone()));
                    }
                }
                let blank = rest
                    .iter()
                    .find(|(k, _)| k == "layerId")
                    .is_none_or(|(_, v)| matches!(v, Json::Str(s) if s.is_empty()));
                if blank && let Some(l) = &layer {
                    rest.retain(|(k, _)| k != "layerId");
                    rest.push(("layerId".into(), l.clone()));
                }
                // The parts that followed the layer now are their layer's own: an object of the drawing has no
                // `byLayer` (docs/adr/0315 §2).
                rest.retain(|(k, _)| k != "byLayer");
                Entity {
                    shape: placed,
                    rest,
                }
            })
            .chain(shown.into_iter().map(|(a, at, text)| {
                // An attribute's text on the insert's layer, in its colour and line weight.
                let mut rest = vec![("attrs".to_owned(), Json::Obj(Vec::new()))];
                let own = places.and_then(|p| p.look(&a.tag));
                let own_color = own.and_then(|l| l.color.clone()).map(Json::Str);
                let own_weight = own.and_then(|l| l.line_weight).map(Json::Num);
                for (key, value) in [
                    ("layerId", &layer),
                    (
                        "color",
                        if own_color.is_some() {
                            &own_color
                        } else {
                            &color
                        },
                    ),
                    (
                        "lineWeight",
                        if own_weight.is_some() {
                            &own_weight
                        } else {
                            &weight
                        },
                    ),
                ] {
                    if let Some(v) = value {
                        rest.push((key.to_owned(), v.clone()));
                    }
                }
                Entity {
                    shape: lifted(
                        plane,
                        place_in(
                            &a.looking(places).shape_at(at, text),
                            &m,
                            similar,
                            self.font,
                        ),
                    ),
                    rest,
                }
            }))
            .collect();
        Cut::Pieces(pieces)
    }
}

/// A block's piece placed by an insert in the level plane at `plane` (docs/adr/9407 decision 19): its own Zs are its
/// definition's, from the base point, so they rise by the insert's Z (a scale does not scale Z, decision 3); a piece
/// without any lies in the insert's plane ([`Shape::put_in_plane`]). An insert without a Z leaves its pieces' Zs as they
/// are. Patlat, the pieces an insert draws (a nested insert's in its definition too) and a block path's object alike
/// (decision 27).
fn lifted(plane: Option<f64>, mut piece: Shape) -> Shape {
    if let Some(z) = plane {
        if piece.has_z() {
            piece.raise_z(z);
        } else {
            piece.put_in_plane(Some(z));
        }
    }
    piece
}

/// A path exploded out of a non-similar insert kept exact (docs/adr/1008, the reader's rule of docs/adr/1061 §3):
/// an open, flat, widthless polyline with arcs as one rational quadratic NURBS (its arcs' images are elliptic arcs,
/// not vertices within 0.1 mm); a polyline of straight edges with widths, its widths measured again across each
/// mapped edge. None for anything else (a closed or multi-part path with arcs, an arc path with widths or
/// elevations): the warp's own way.
fn exact_path(e: &Entity, m: &Affine) -> Option<Shape> {
    let Shape::Polyline {
        pts,
        bulges,
        holes: None,
        parts: None,
        closed,
        widths,
    } = &e.shape
    else {
        return None;
    };
    let level = pts
        .zs()
        .is_none_or(|zs| zs.windows(2).all(|w| w[0] == w[1]));
    let arcs = bulges.as_ref().is_some_and(|b| b.iter().any(|b| *b != 0.0));
    let wide = widths
        .as_ref()
        .is_some_and(|w| w.iter().flatten().any(|w| *w != 0.0));
    if arcs {
        let flat = !pts.has_z();
        if *closed || wide || !flat {
            return None;
        }
        let (ctrl, weights, knots) =
            crate::geom::affine_path::arcs_as_nurbs(m, pts, bulges.as_deref().unwrap_or(&[]))?;
        // A flat path's curve: in the plane.
        return Some(Shape::Nurbs {
            degree: 2,
            ctrl: Coords::plane(ctrl),
            knots,
            weights: Some(weights),
            closed: false,
            periodic: false,
            fit: None,
            fit_tolerance: None,
            tangents: None,
        });
    }
    if !wide || !level {
        return None;
    }
    let widths = crate::geom::affine_path::exact_widths(m, pts, widths.as_deref()?, *closed)?;
    // The placement is in plan: each vertex keeps its Z.
    let mut placed = pts.clone();
    placed.map_xy(|p| apply(m, p));
    Some(Shape::Polyline {
        pts: placed,
        bulges: bulges.clone(),
        holes: None,
        parts: None,
        closed: *closed,
        widths: Some(widths),
    })
}

/// An attribute definition from its JSON (the contract's `AttributeDefinition`).
fn attribute_of(v: &Json) -> Result<Attribute, String> {
    let Json::Str(tag) = v.get("tag") else {
        return Err("tag: metin bekleniyordu".into());
    };
    let value = match v.get("value") {
        Json::Str(s) => s.clone(),
        _ => String::new(),
    };
    let p = crate::api::json::read_field::<Vec2>(v, "p").map_err(|e| format!("p: {e}"))?;
    let Json::Num(height) = v.get("height") else {
        return Err("height: sayı bekleniyordu".into());
    };
    let Json::Num(rotation) = v.get("rotation") else {
        return Err("rotation: sayı bekleniyordu".into());
    };
    Ok(Attribute {
        tag: tag.clone(),
        value,
        p,
        height: *height,
        rotation: *rotation,
        align: crate::api::json::read_field(v, "align")?,
        width_factor: crate::api::json::read_field(v, "widthFactor")?,
        invisible: matches!(v.get("invisible"), Json::Bool(true)),
        constant: matches!(v.get("constant"), Json::Bool(true)),
        movable: matches!(v.get("movable"), Json::Bool(true)),
        multiline: matches!(v.get("multiline"), Json::Bool(true)),
        box_width: crate::api::json::read_field(v, "boxWidth")?,
    })
}

/// Whether a piece is an attribute's text that shows nothing (§7: neither
/// the insert's value nor a default): it keeps its place among the pieces,
/// but draws, picks, snaps and measures nothing.
pub fn shows_nothing(piece: &Shape) -> bool {
    matches!(piece, Shape::Text { text, .. } if text.is_empty())
}

/// An insert's box with its placed pieces, as the geometry store keeps it:
/// `own` (the insertion point's box) widened by the box of every piece that
/// shows something, in the drawing's typeface (Hizala ve dağıt measures
/// with it too, docs/adr/0194 §2).
pub fn pieces_bounds(own: Bounds, pieces: &[Piece], font: Font) -> Bounds {
    let mut b = own;
    for piece in pieces.iter().filter(|p| !shows_nothing(&p.shape)) {
        let pb = entity_bounds_in(&piece.shape, font);
        b.min_x = minimum(b.min_x, pb.min_x);
        b.min_y = minimum(b.min_y, pb.min_y);
        b.max_x = maximum(b.max_x, pb.max_x);
        b.max_y = maximum(b.max_y, pb.max_y);
    }
    b
}

/// An insert's attributes (docs/adr/0144 §7) and where it moved them (docs/adr/0317 §1).
fn insert_attrs(shape: &Shape) -> (Option<&Attrs>, Option<&Places>) {
    match shape {
        Shape::Insert { attrs, places, .. } => (attrs.as_ref(), places.as_ref()),
        _ => (None, None),
    }
}

/// The similarity an insert places its base-relative pieces with:
/// x' = p + scale·R(rotation)·M·x, where M mirrors in the x axis when
/// `mirror`. A rotation that is exactly the double of a quarter turn
/// (0, π/2, π, 3π/2 and their negatives) has an exact sine and cosine.
pub fn placement(p: Vec2, scale: f64, rotation: f64, mirror: bool) -> Affine {
    placement_xy(p, scale, scale, rotation, mirror)
}

/// [`placement`] with its own y factor (docs/adr/0315 §3): x' = p + R(rotation)·S·M·x, S = diag(sx, sy). With
/// `sx == sy` it is [`placement`]'s similarity, bit for bit.
pub fn placement_xy(p: Vec2, sx: f64, sy: f64, rotation: f64, mirror: bool) -> Affine {
    let (s, c) = quarter_turn(rotation).unwrap_or_else(|| (sin(rotation), cos(rotation)));
    let k = if mirror { -1.0 } else { 1.0 };
    [sx * c, sx * s, -sy * k * s, sy * k * c, p.x, p.y]
}

/// Whether an insert's factors are one (no y factor of its own, or the same): its placement a similarity.
pub fn uniform(scale: f64, y_scale: Option<f64>) -> bool {
    y_scale.is_none_or(|y| y == scale)
}

/// A shape placed by `m`: moved, turned and scaled when `m` is a similarity (`similar`), else warped as an affine
/// (docs/adr/0315 §3): curves the exact ellipse of their image, a path's arcs straight vertices within 0.1 mm. The
/// placement is in plan: each vertex keeps its Z (docs/adr/9407 §3).
pub fn place(shape: &Shape, m: &Affine, similar: bool) -> Shape {
    place_in(shape, m, similar, Font::DEFAULT)
}

pub fn place_in(shape: &Shape, m: &Affine, similar: bool, font: Font) -> Shape {
    if similar {
        return transform_shape_in(shape, m, TextPolicy::Readable, font);
    }
    let warp = Warp {
        from: Vec2::new(0.0, 0.0),
        to: Vec2::new(m[4], m[5]),
        m: [m[0], m[1], m[2], m[3]],
    };
    let mut placed = warp_in_space(shape, &warp).shape;
    crate::ops::transform::keep_unicode_mirror_center(
        shape,
        &mut placed,
        m,
        TextPolicy::Readable,
        font,
    );
    placed
}

/// A nested insert placed by an affine `m` (docs/adr/0315 §3): its point moved, its own placement composed with
/// `m` and read back as a turn, two factors and a mirror; none when the composition shears (its axes are no
/// longer square) and no insert can hold it.
pub fn insert_through(shape: &Shape, m: &Affine) -> Option<Shape> {
    let Shape::Insert {
        params,
        block,
        p,
        scale,
        y_scale,
        rotation,
        mirror,
        attrs,
        places,
        clip,
        z,
    } = shape
    else {
        return None;
    };
    let own = placement_xy(
        Vec2::new(0.0, 0.0),
        *scale,
        y_scale.unwrap_or(*scale),
        *rotation,
        mirror.unwrap_or(false),
    );
    let l = compose(m, &own);
    let (u, v) = (Vec2::new(l[0], l[1]), Vec2::new(l[2], l[3]));
    let (su, sv) = (hypot(u.x, u.y), hypot(v.x, v.y));
    if !(su > 0.0 && sv > 0.0) || (u.x * v.x + u.y * v.y).abs() > 1e-12 * su * sv {
        return None;
    }
    let flip = u.x * v.y - u.y * v.x < 0.0;
    let sy = if (su - sv).abs() <= 1e-15 * su {
        su
    } else {
        sv
    };
    Some(Shape::Insert {
        params: params.clone(),
        block: block.clone(),
        p: apply(m, *p),
        scale: su,
        y_scale: (sy != su).then_some(sy),
        rotation: atan2(u.y, u.x),
        mirror: flip.then_some(true),
        // `m` is in plan: the insert keeps its plane's Z.
        z: *z,
        attrs: attrs.clone(),
        places: places.clone(),
        clip: clip.clone(),
    })
}

/// The whole matrix of an insert of a definition whose base point is `base` (`placement` after moving the base point
/// to the origin), with an own y factor (docs/adr/0315 §3).
pub fn insert_matrix_xy(
    base: Vec2,
    p: Vec2,
    (sx, sy): (f64, f64),
    rotation: f64,
    mirror: bool,
) -> Affine {
    compose(
        &placement_xy(p, sx, sy, rotation, mirror),
        &translation(-base.x, -base.y),
    )
}

/// Where a drawing point falls in a definition's own coordinates for an
/// insert of it: `insert_matrix` undone. The Bloklar panel's new base point
/// is shown on an insert and taken back into the definition. A scale of
/// zero (or one not finite) has no inverse: `None`. Quarter turns are exact,
/// as `placement` makes them.
pub fn insert_local(
    base: Vec2,
    p: Vec2,
    scale: f64,
    rotation: f64,
    mirror: bool,
    at: Vec2,
) -> Option<Vec2> {
    insert_local_xy(base, p, (scale, scale), rotation, mirror, at)
}

/// [`insert_local`] with an own y factor (docs/adr/0315 §3).
pub fn insert_local_xy(
    base: Vec2,
    p: Vec2,
    (sx, sy): (f64, f64),
    rotation: f64,
    mirror: bool,
    at: Vec2,
) -> Option<Vec2> {
    if !(sx.is_finite() && sx != 0.0 && sy.is_finite() && sy != 0.0) {
        return None;
    }
    let (s, c) = quarter_turn(rotation).unwrap_or_else(|| (sin(rotation), cos(rotation)));
    // R⁻¹ is R's transpose, then S⁻¹; M is its own inverse. One factor divides first, as it always did.
    let (x, y) = if sx == sy {
        let (dx, dy) = ((at.x - p.x) / sx, (at.y - p.y) / sx);
        (c * dx + s * dy, -s * dx + c * dy)
    } else {
        let (dx, dy) = (at.x - p.x, at.y - p.y);
        ((c * dx + s * dy) / sx, (-s * dx + c * dy) / sy)
    };
    let k = if mirror { -1.0 } else { 1.0 };
    Some(Vec2::new(base.x + x, base.y + k * y))
}

/// `(sin, cos)` of an exact quarter turn, as its double is written.
fn quarter_turn(a: f64) -> Option<(f64, f64)> {
    const HALF: f64 = PI / 2.0;
    const THREE_HALVES: f64 = 3.0 * (PI / 2.0);
    if a == 0.0 {
        Some((0.0, 1.0))
    } else if a == HALF || a == -THREE_HALVES {
        Some((1.0, 0.0))
    } else if a == PI || a == -PI {
        Some((0.0, -1.0))
    } else if a == THREE_HALVES || a == -HALF {
        Some((-1.0, 0.0))
    } else {
        None
    }
}

/// Flattens `id` into `done` (and every definition it uses first).
fn flatten(
    id: &str,
    sources: &HashMap<&str, &Definition>,
    done: &mut HashMap<String, Arc<Flat>>,
    stack: &mut Vec<String>,
    font: Font,
) {
    if done.contains_key(id) {
        return;
    }
    let Some(def) = sources.get(id) else { return };
    if let Some(flat) = flat_of(def, sources, done, stack, font) {
        done.insert(id.to_owned(), flat);
    }
}

/// A dynamic definition's variant, its objects already varied (docs/adr/0318 §2): flattened over the drawing's
/// flats, nested dynamic inserts drawing their own variants.
fn variant_flat(
    def: &Definition,
    flats: &HashMap<String, Arc<Flat>>,
    dynamic: &HashMap<String, Arc<Definition>>,
    font: Font,
) -> Arc<Flat> {
    let sources: HashMap<&str, &Definition> =
        dynamic.iter().map(|(k, d)| (k.as_str(), &**d)).collect();
    let mut done = flats.clone();
    flat_of(def, &sources, &mut done, &mut Vec::new(), font).unwrap_or_else(|| {
        Arc::new(Flat {
            base: def.base,
            entities: Vec::new(),
            attributes: Vec::new(),
            pieces: Vec::new(),
        })
    })
}

/// A definition flattened (every definition it uses flattened into `done` first); none for a cycle or past the depth.
fn flat_of(
    def: &Definition,
    sources: &HashMap<&str, &Definition>,
    done: &mut HashMap<String, Arc<Flat>>,
    stack: &mut Vec<String>,
    font: Font,
) -> Option<Arc<Flat>> {
    let id = def.id.as_str();
    // A cycle, or deeper than the documents allow: nothing more below here.
    if stack.iter().any(|s| s == id) || stack.len() >= MAX_DEPTH {
        return None;
    }
    stack.push(id.to_owned());
    let to_base = translation(-def.base.x, -def.base.y);
    let mut pieces = Vec::new();
    for e in &def.entities {
        let own_color = text_field(&e.rest, "color");
        let own_weight = number_field(&e.rest, "lineWeight");
        let own_stroke = PieceStroke::of(&e.rest);
        let own_layer = text_field(&e.rest, "layerId").unwrap_or_default();
        let own_follows = by_layer(&e.rest);
        if let Shape::Insert {
            params,
            block,
            p,
            scale,
            y_scale,
            rotation,
            mirror,
            attrs,
            places,
            clip: _,
            z,
        } = &e.shape
        {
            flatten(block, sources, done, stack, font);
            // A nested dynamic insert draws its own variant (docs/adr/0318 §2).
            let varied = sources
                .get(block.as_str())
                .and_then(|d| d.dynamic.as_ref().map(|dy| (d, dy)))
                .filter(|(_, dy)| !dy.is_default(params.as_ref()))
                .and_then(|(d, dy)| {
                    let varied = Definition {
                        entities: dy.vary(&d.entities, params.as_ref()),
                        ..(**d).clone()
                    };
                    flat_of(&varied, sources, done, stack, font)
                });
            let Some(inner) = varied.or_else(|| done.get(block.as_str()).cloned()) else {
                continue;
            };
            // The nested pieces: placed in this definition, then relative to its base point.
            let m = compose(
                &to_base,
                &placement_xy(
                    *p,
                    *scale,
                    y_scale.unwrap_or(*scale),
                    *rotation,
                    mirror.unwrap_or(false),
                ),
            );
            let similar = uniform(*scale, *y_scale);
            // What the nested insert's own `byLayer` parts follow: its layer (docs/adr/0315 §2).
            let insert_mask = own_follows.as_ref().map_or(0, |(_, m)| *m);
            for piece in &inner.pieces {
                // The nested insert's own look of its attribute (docs/adr/9510).
                let (color, line_weight) = piece_ink(piece, places.as_ref());
                let piece = &Piece {
                    color,
                    line_weight,
                    ..piece.clone()
                };
                // A nested insert's attribute shows its value where it put it, fixed in this definition; its pieces
                // in its plane.
                let shape = lifted(
                    *z,
                    place_in(
                        &attribute_piece(&inner, piece, attrs.as_ref(), places.as_ref()),
                        &m,
                        similar,
                        font,
                    ),
                );
                if matches!(&shape, Shape::Text { text, .. } if text.is_empty()) {
                    continue;
                }
                // A part that follows a layer takes nothing from the nested insert.
                let follows = |bit: u8| piece.by_layer.iter().any(|(_, m)| m & bit != 0);
                // A part the piece takes from the nested insert (BYBLOCK) and the insert has none of its own:
                // the insert's own `byLayer` part follows the insert's layer.
                let mut via = 0u8;
                let mut from_insert = |bit: u8, has: bool| {
                    if !follows(bit) && !has && insert_mask & bit != 0 {
                        via |= bit;
                    }
                };
                from_insert(BY_LAYER_COLOR, piece.color.is_some() || own_color.is_some());
                from_insert(
                    BY_LAYER_WEIGHT,
                    piece.line_weight.is_some() || own_weight.is_some(),
                );
                from_insert(
                    BY_LAYER_LINE_TYPE,
                    piece.stroke.line_type.is_some()
                        || piece.stroke.pattern.is_some()
                        || own_stroke.line_type.is_some()
                        || own_stroke.pattern.is_some(),
                );
                from_insert(
                    BY_LAYER_TRANSPARENCY,
                    piece.stroke.transparency.is_some() || own_stroke.transparency.is_some(),
                );
                // The block's layer of the nested definition is the nested insert's layer here.
                let mut layers: Vec<(String, u8)> = Vec::with_capacity(2);
                for (layer, mask) in piece
                    .by_layer
                    .iter()
                    .cloned()
                    .chain((via != 0).then(|| (String::new(), via)))
                {
                    let layer = if layer.is_empty() {
                        own_layer.clone()
                    } else {
                        layer
                    };
                    match layers.iter_mut().find(|(l, _)| *l == layer) {
                        Some((_, m)) => *m |= mask,
                        None => layers.push((layer, mask)),
                    }
                }
                let mut gates = piece.gates.clone();
                if !own_layer.is_empty() && !gates.contains(&own_layer) {
                    gates.push(own_layer.clone());
                }
                pieces.push(Piece {
                    shape,
                    color: piece.color.clone().or_else(|| {
                        (!follows(BY_LAYER_COLOR))
                            .then(|| own_color.clone())
                            .flatten()
                    }),
                    line_weight: piece
                        .line_weight
                        .or_else(|| (!follows(BY_LAYER_WEIGHT)).then_some(own_weight).flatten()),
                    by_layer: layers,
                    gates,
                    // The nested insert's line type, scale and transparency, as its colour (BYBLOCK).
                    stroke: PieceStroke {
                        pdf_fill: piece.stroke.pdf_fill,
                        line_type: piece.stroke.line_type.clone().or_else(|| {
                            (!follows(BY_LAYER_LINE_TYPE))
                                .then(|| own_stroke.line_type.clone())
                                .flatten()
                        }),
                        // A pattern as its line type: the piece's own, else the nested insert's when the piece has
                        // no type of its own.
                        pattern: piece.stroke.pattern.clone().or_else(|| {
                            (!follows(BY_LAYER_LINE_TYPE) && piece.stroke.line_type.is_none())
                                .then(|| own_stroke.pattern.clone())
                                .flatten()
                        }),
                        scale: piece.stroke.scale.or(own_stroke.scale),
                        transparency: piece.stroke.transparency.or_else(|| {
                            (!follows(BY_LAYER_TRANSPARENCY))
                                .then_some(own_stroke.transparency)
                                .flatten()
                        }),
                        weight_scale: piece.stroke.weight_scale,
                        symbol: piece.stroke.symbol,
                    },
                    attribute: None,
                    annotation_origin: piece.annotation_origin.clone(),
                });
            }
        } else {
            pieces.push(Piece {
                shape: transform_shape(&e.shape, &to_base),
                color: own_color,
                line_weight: own_weight,
                gates: if own_layer.is_empty() {
                    Vec::new()
                } else {
                    vec![own_layer]
                },
                by_layer: own_follows.into_iter().collect(),
                stroke: own_stroke,
                attribute: None,
                annotation_origin: number_field(&e.rest, "_annotationIndex")
                    .filter(|n| {
                        n.is_finite() && *n >= 0. && n.fract() == 0. && *n <= u32::MAX as f64
                    })
                    .map(|n| {
                        Arc::new(AnnotationOrigin {
                            definition: id.to_owned(),
                            entity: n as usize,
                        })
                    }),
            });
        }
    }
    // Its own attributes: texts of the default, the tag telling the host to show the insert's value; an invisible
    // one draws nothing, a constant one is its definition's text alone (docs/adr/0317 §1).
    for a in def.attributes.iter().filter(|a| !a.invisible) {
        pieces.push(Piece {
            shape: transform_shape(&a.shape(a.value.clone()), &to_base),
            color: None,
            line_weight: None,
            by_layer: Vec::new(),
            gates: Vec::new(),
            stroke: PieceStroke::default(),
            attribute: (!a.constant).then(|| a.tag.clone()),
            annotation_origin: None,
        });
    }
    if let Some(underlay) = &def.underlay {
        pieces = pieces.iter().map(|p| underlay.apply(p)).collect();
    }
    stack.pop();
    Some(Arc::new(Flat {
        base: def.base,
        entities: def.entities.clone(),
        attributes: def.attributes.clone(),
        pieces,
    }))
}

/// A piece's colour follows its own layer (docs/adr/0260 §1).
pub const BY_LAYER_COLOR: u8 = 1;
/// Its line type does.
pub const BY_LAYER_LINE_TYPE: u8 = 2;
/// Its line weight does.
pub const BY_LAYER_WEIGHT: u8 = 4;
/// Its transparency does.
pub const BY_LAYER_TRANSPARENCY: u8 = 8;

/// A definition's object's own layer and the mask of its `byLayer` parts; none without them.
fn by_layer(rest: &[(String, Json)]) -> Option<(String, u8)> {
    let parts = rest.iter().find_map(|(k, v)| match v {
        Json::Arr(list) if k == "byLayer" => Some(list),
        _ => None,
    })?;
    let mask = parts.iter().fold(0, |m, p| {
        m | match p {
            Json::Str(s) if s == "color" => BY_LAYER_COLOR,
            Json::Str(s) if s == "lineType" => BY_LAYER_LINE_TYPE,
            Json::Str(s) if s == "lineWeight" => BY_LAYER_WEIGHT,
            Json::Str(s) if s == "transparency" => BY_LAYER_TRANSPARENCY,
            _ => 0,
        }
    });
    (mask != 0).then(|| (text_field(rest, "layerId").unwrap_or_default(), mask))
}

fn text_field(rest: &[(String, Json)], name: &str) -> Option<String> {
    rest.iter().find_map(|(k, v)| match v {
        Json::Str(s) if k == name => Some(s.clone()),
        _ => None,
    })
}

fn number_field(rest: &[(String, Json)], name: &str) -> Option<f64> {
    rest.iter().find_map(|(k, v)| match v {
        Json::Num(x) if k == name => Some(*x),
        _ => None,
    })
}

#[cfg(test)]
#[path = "block_tests.rs"]
mod tests;
