//! The drawing's objects as DXF entities. Every kind has a DXF entity that
//! holds the same data (LWPOLYLINE keeps bulges, ELLIPSE its parameters,
//! XLINE and RAY their direction, HATCH its rings and a user-defined
//! pattern); what DXF cannot say rides along in KentOS's extended data
//! (labels, attributes, symbols, exact arc angles and hatch patterns).
//! Three kinds change form (and elevations, docs/adr/0142, change a fourth):
//! - a polygon's holes are closed polylines of their own, linked to it; a
//!   multi-part area's parts too, each carrying the object's data, its
//!   holes linked to it (DXF has no such object, docs/adr/0143);
//! - a spline is a cubic B-spline that is the app's curve span by span
//!   (the shared core's Bézier form), with the app's points as fit points;
//! - a dimension is a DXF DIMENSION drawn by an anonymous block of its own
//!   (the app's lines and ticks, the value as MTEXT), with the definition
//!   points another program measures from (`dimension.rs`); an ordinate a
//!   DIMENSION of type 6, an arc length an ARC_DIMENSION, a jogged radius a
//!   LARGE_RADIAL_DIMENSION, Semt and Eğim aligned ones; Zemin is DIMTFILL
//!   and the block's MTEXT over the background (docs/adr/0147 §8);
//! - a polyline or polygon with elevations is a 3D POLYLINE, one Z at each
//!   vertex (a LWPOLYLINE holds a single elevation); a line's are the Z of
//!   its LINE. A vertex with no elevation is written as 0 and KentOS's data
//!   says so, so a KentOS import gets the same drawing back.
//!
//! An insert is an INSERT of its block (docs/adr/0144 §5, `blocks.rs`); a
//! definition's objects are written by a writer of their own, into their
//! block. A leader is a LEADER and the MTEXT of its note (`leader.rs`,
//! docs/adr/0146 §8).

use std::collections::{BTreeMap, HashMap};

use kentos_contracts::blocks::turn_of;
use kentos_contracts::{
    BlockId, Bounds, DimensionArrow, DimensionEntity, DimensionStyle, Entity, EntityBase,
    GradientShape, HatchEntity, HatchGradient, HatchPatternType, InsertEntity, NurbsEntity,
    PathEntity, SplineEntity, TableAlign, TableEntity, TextAlign, TextEntity, Vec2,
};
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::geom::hatch_pattern::library_pattern;
use kentos_geometry_core::geom::intersect::Edge;
use kentos_geometry_core::geom::spline::{catmull_rom_beziers, catmull_rom_z};
use kentos_geometry_core::geom::table::{DROP, PAD, table_geom};

use super::super::aci;
use super::super::dimension::{self as dim, Definition};
use super::super::links::Link;
use super::super::xdata::{self, DimMeta, Meta};
use super::blocks::{self, Written};
use super::layers::Layers;
use super::{Handles, Justified, Out, attribute_lines};

mod curved;
mod kinds;
mod leader;
mod paragraph;
use crate::geom::{has_arcs, v};
use crate::math::{PI, TAU, atan, atan2, cos, deg, hypot, norm_angle, rad, sin, sin_cos_deg};
use crate::num::dxf_real;
use crate::report::Report;
use kentos_geometry_core::coords::Coords;
pub(crate) use paragraph::OneLine;
pub(super) use paragraph::{attachment, paragraph_value};

/// The elevation of each vertex of a run: none when no vertex has one, else one entry per vertex.
type Zs = Option<Vec<Option<f64>>>;

// The type's methods by topic.
mod annotations;
mod block_parts;
mod clips;
mod curves;
mod hatches;
mod pictures;
use kinds::{finite, kind_label};

/// A path's elevations when it has an elevation somewhere and as many
/// entries as vertices (else the path is flat).
fn elevations(zs: &Zs, vertices: usize) -> Option<&[Option<f64>]> {
    zs.as_deref()
        .filter(|z| z.len() == vertices && z.iter().any(Option::is_some))
}

/// What the elevations of an object's vertices need of KentOS's data: the
/// vertices without one (DXF says 0 for them), and that a 0 is data when
/// every elevation is 0 (a DXF reader takes 0 for none).
fn elevation_meta(m: &mut Meta, zs: &[Option<f64>]) {
    m.no_z = zs
        .iter()
        .enumerate()
        .filter_map(|(i, z)| z.is_none().then_some(i))
        .collect();
    m.z = zs.iter().flatten().all(|&z| z == 0.0);
}

fn core(p: Vec2) -> CoreVec2 {
    CoreVec2::new(p.x, p.y)
}

/// The seed a tied hatch is written with: its own while it lies in the hatched region; else (an island added over
/// it) a point inside the region, so a reader finds the region again and keeps the tie.
fn hatched_seed(h: &HatchEntity, seed: Vec2) -> Vec2 {
    use kentos_geometry_core::geom::arrangement::Ring;
    let ring = |r: &[Vec2]| r.iter().map(|p| core(*p)).collect::<Vec<_>>();
    let holes: Vec<Vec<CoreVec2>> = h
        .holes
        .iter()
        .flatten()
        .filter(|r| r.len() >= 3)
        .map(|r| ring(r))
        .collect();
    let rings: Vec<Vec<CoreVec2>> = std::iter::once(ring(&h.ring))
        .chain(holes.iter().cloned())
        .collect();
    if kentos_geometry_core::geom::rings::inside_rings(core(seed), &rings) {
        return seed;
    }
    let shape = kentos_geometry_core::entity::Shape::Polygon {
        pts: Coords::plane(ring(&h.ring)),
        bulges: None,
        holes: (!holes.is_empty()).then(|| {
            holes
                .into_iter()
                .map(|pts| Ring {
                    pts: Coords::plane(pts),
                    bulges: None,
                })
                .collect()
        }),
        parts: None,
    };
    kentos_geometry_core::ops::convert::points::interior_point(&shape)
        .map_or(seed, |p| Vec2 { x: p.x, y: p.y })
}

/// Running sums from 0: a table's grid lines from its rows' or columns' sizes.
fn edges(sizes: &[f64]) -> Vec<f64> {
    let mut out = Vec::with_capacity(sizes.len() + 1);
    let mut at = 0.0;
    out.push(at);
    for s in sizes {
        at += s;
        out.push(at);
    }
    out
}

/// A table's own fields as the contract's JSON, without the object's (its
/// layer, colour, label …, which the INSERT and KentOS's data say).
fn table_json(t: &TableEntity) -> String {
    let mut value = serde_json::to_value(t).unwrap_or_default();
    if let Some(map) = value.as_object_mut() {
        for k in [
            "kind",
            "id",
            "layerId",
            "color",
            "attrs",
            "label",
            "symbol",
            "lineWeight",
        ] {
            map.remove(k);
        }
    }
    value.to_string()
}

fn app(p: CoreVec2) -> Vec2 {
    v(p.x, p.y)
}

/// A TEXT value that reads back as `s`: one line (DXF text cannot break), a
/// caret in DXF's notation ("^ "), percent signs doubled into "%%%" when the
/// text holds "%%" (DXF's control codes). The bool: line breaks or
/// control characters became spaces.
fn text_value(s: &str) -> (String, bool) {
    let mut changed = false;
    let mut out = String::with_capacity(s.len());
    let percent = s.contains("%%");
    for c in s.chars() {
        match c {
            c if c.is_control() => {
                changed = true;
                out.push(' ');
            }
            '^' => out.push_str("^ "),
            '%' if percent => out.push_str("%%%"),
            c => out.push(c),
        }
    }
    (out, changed)
}

/// The architectural objects written as blocks (docs/adr/0347 §2): by their ids, their persistent ids in the drawing
/// (the references between them are written with these) and their pieces.
pub(super) type Wholes = BTreeMap<u32, (Option<String>, Vec<Entity>)>;

pub(super) struct Writer<'a> {
    pub out: &'a mut Out,
    pub uids: &'a BTreeMap<u32, kentos_contracts::EntityId>,
    /// The dimensions' own blocks (BLOCKS section), and their block records.
    pub blocks: &'a mut Out,
    pub records: &'a mut Vec<(u64, String, i64)>,
    /// The dimensions' blocks written so far: the next is *D and one more.
    pub dimensions: &'a mut usize,
    /// The tables' blocks written so far: the next is *U and one more (docs/adr/0184 §7).
    pub anonymous: &'a mut usize,
    /// What a dimension without a text of its own shows, by object id.
    pub values: &'a BTreeMap<u32, String>,
    /// The project's length decimals and angle unit (a redrawn dimension's text).
    pub decimals: u32,
    pub grads: bool,
    pub handles: &'a mut Handles,
    pub layers: &'a Layers,
    pub report: &'a mut Report,
    /// Extent of what was written (for the header and the opening view; a
    /// definition's in its own coordinates).
    pub extent: Option<Bounds>,
    pub points: bool,
    /// The block record the objects belong to: model space, or a definition's.
    pub owner: u64,
    pub paper: Option<&'a str>,
    /// A definition's objects are written (docs/adr/0144 §5): one without a
    /// layer of its own on 0, BYBLOCK where it has no colour or weight of
    /// its own; not counted (the drawing's objects are).
    pub defining: bool,
    /// The blocks' DXF names, and the definitions written so far.
    pub names: &'a HashMap<BlockId, String>,
    pub defined: &'a HashMap<BlockId, Written>,
    /// What an insert's attribute texts show, where (docs/adr/0144 §7).
    pub placing: &'a crate::blocks::Placing,
    /// The STYLE and DIMSTYLE records' names (docs/adr/0183 §7).
    pub styles: &'a super::styles::StyleNames,
    /// How many of the file's unit make a metre (a dimension's DIMLFAC).
    pub per_metre: f64,
    /// The LTYPE records given a handle before the table is written: the
    /// dashed types a dimension's lines take (docs/adr/0205 §6).
    pub ltypes: &'a mut Vec<(kentos_contracts::LineType, u64)>,
    /// the standard arrow blocks written for leaders' arrowheads, their block
    /// records (docs/adr/0205 §7).
    pub arrows: &'a mut Vec<(kentos_contracts::LeaderArrow, u64)>,
    /// What a block's objects are drawn with now (`block_head`).
    pub pen: Pen,
    /// How tables, dimensions and leaders are written (docs/adr/0327 §6).
    pub forms: kentos_contracts::DxfAnnotations,
    /// The associative hatches and their sources (docs/adr/0333 §3).
    pub ties: &'a super::hatch_ties::Ties,
    /// The handles each object of the model was written with, by its id (docs/adr/9508 §5).
    pub written: &'a mut HashMap<u32, Vec<u64>>,
    /// The architectural objects' pieces by their ids, drawn in an anonymous block whose INSERT carries the object
    /// (docs/adr/0347 §2); empty: the objects came as their pieces.
    pub wholes: &'a Wholes,
    /// The pictures' files (docs/adr/9503).
    pub pictures: &'a BTreeMap<String, kentos_contracts::DxfPicture>,
    /// The objects pictures, masks and clipped inserts need beside them (docs/adr/9503).
    pub attached: &'a mut super::attached::Attached,
    /// The extension dictionary of the next object written (`head`).
    pub dictionary: Option<u64>,
    /// The address (its hyperlink) of the object being written (docs/adr/9503).
    pub link: Option<Link>,
    /// Whether a multiline attribute's lines are embedded in its record.
    pub embeds: bool,
}

/// What the report says of a table, a dimension or a leader as `forms` writes it (docs/adr/0327 §6).
pub(super) fn form_words(what: &str, block: bool, metadata: bool) -> String {
    let native = match what {
        "Ölçü" => "DIMENSION olarak (yerel nesne)",
        _ => "LEADER ve MTEXT olarak (yerel nesneler)",
    };
    let form = if block || what == "Tablo" {
        "blok görünüşü olarak (adsız blok ve INSERT)"
    } else {
        native
    };
    let kind = match what {
        "Tablo" => "tablo",
        "Ölçü" => "ölçü",
        _ => "kılavuz",
    };
    let back = match (block || what == "Tablo", metadata) {
        (_, true) if what == "Ölçü" => {
            "KentOS verisiyle: KentOS ölçü olarak stili ve görünüş seçenekleriyle geri okur"
                .to_owned()
        }
        (_, true) => format!("KentOS verisiyle: KentOS {kind} olarak bütün alanlarıyla geri okur"),
        (true, false) => "KentOS verisi olmadan: KentOS da blok olarak geri okur".to_owned(),
        (false, false) => format!(
            "KentOS verisi olmadan: KentOS {kind} olarak DXF'in söylediği kadarıyla geri okur"
        ),
    };
    let edit = if block || what == "Tablo" {
        format!("; başka programlar gösterir ama {kind} olarak düzenleyemez")
    } else {
        String::new()
    };
    let table = if what == "Tablo" {
        " (DXF'in ACAD_TABLE'ı yazılmaz)"
    } else {
        ""
    };
    format!("{form}{table} yazıldı, {back}{edit}")
}

/// What a block's object is drawn with (docs/adr/0205 §6): a colour, a line
/// type and a weight of its own; by default BYBLOCK's colour and none of the
/// others (the dimension's own).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Pen {
    pub color: Option<aci::DxfColor>,
    pub ltype: Option<&'static str>,
    pub weight: Option<i64>,
}

/// The LTYPE record's handle of `t` in `ltypes`, given one from `handles`
/// the first time; none for a continuous line.
pub(super) fn ltype_handle(
    ltypes: &mut Vec<(kentos_contracts::LineType, u64)>,
    handles: &mut super::Handles,
    t: kentos_contracts::LineType,
) -> Option<u64> {
    if t == kentos_contracts::LineType::Continuous {
        return None;
    }
    if let Some((_, h)) = ltypes.iter().find(|(x, _)| *x == t) {
        return Some(*h);
    }
    let h = handles.take();
    ltypes.push((t, h));
    Some(h)
}

impl Writer<'_> {
    /// A dimension's part's pen (docs/adr/0205 §6): its colour, its line
    /// type (its LTYPE record written with the table) and its weight.
    fn dimension_pen(
        &mut self,
        color: Option<&str>,
        weight: Option<f64>,
        line_type: Option<kentos_contracts::LineType>,
    ) -> Pen {
        let ltype = line_type.and_then(|t| {
            ltype_handle(self.ltypes, self.handles, t).map(|_| super::layers::ltype_name(t))
        });
        Pen {
            color: color.map(|c| aci::from_app(c).0),
            ltype,
            weight: weight.map(|w| super::layers::line_weight(w).0),
        }
    }

    fn grow(&mut self, p: Vec2) {
        let b = self.extent.get_or_insert(Bounds {
            min_x: p.x,
            min_y: p.y,
            max_x: p.x,
            max_y: p.y,
        });
        b.min_x = b.min_x.min(p.x);
        b.min_y = b.min_y.min(p.y);
        b.max_x = b.max_x.max(p.x);
        b.max_y = b.max_y.max(p.y);
    }

    fn grow_round(&mut self, c: Vec2, r: f64) {
        self.grow(v(c.x - r, c.y - r));
        self.grow(v(c.x + r, c.y + r));
    }

    /// The entity's head: type, handle, owner, layer and colour. Returns its handle.
    fn begin(&mut self, kind: &str, base: &EntityBase) -> u64 {
        // An associative hatch and its sources took their handles before (docs/adr/0333 §3); a source reacts to its
        // hatches.
        let (h, reactors) = if self.defining {
            (self.handles.take(), Vec::new())
        } else {
            (
                self.ties
                    .handles
                    .get(&base.id)
                    .copied()
                    .unwrap_or_else(|| self.handles.take()),
                self.ties
                    .reactors
                    .get(&base.id)
                    .cloned()
                    .unwrap_or_default(),
            )
        };
        self.head(kind, base, h, &reactors);
        h
    }

    /// `begin` with the handle `h` taken before, and the object this one
    /// reacts to, when there is one (a leader's MTEXT its LEADER, docs/adr/0146 §8).
    fn head(&mut self, kind: &str, base: &EntityBase, h: u64, reactors: &[u64]) {
        if self.owner == super::MODEL_SPACE && !self.defining {
            self.written.entry(base.id).or_default().push(h);
        }
        self.link = Link::of(&base.attachments);
        self.out.str(0, kind);
        self.out.handle(5, h);
        if !reactors.is_empty() {
            self.out.str(102, "{ACAD_REACTORS");
            for r in reactors {
                self.out.handle(330, *r);
            }
            self.out.str(102, "}");
        }
        if let Some(d) = self.dictionary.take() {
            self.out.str(102, "{ACAD_XDICTIONARY");
            self.out.handle(360, d);
            self.out.str(102, "}");
        }
        self.out.handle(330, self.owner);
        self.out.str(100, "AcDbEntity");
        let layers = self.layers;
        let layer = match layers.name_of(&base.layer_id) {
            Some(name) => name,
            // A definition's object without a layer of its own (or one not written) floats on 0; so does an object
            // that names layer 0 itself, a sheet's paper objects (UR-021): no layer is lost there.
            None if self.defining || base.layer_id == "0" => "0",
            None => {
                // Counted by its kind, so the report says what went to 0 (UR-021).
                self.report.note(
                    "Katman",
                    &format!(
                        "katmanı çizimde bulunmayan {kind} nesneleri 0 katmanına yazıldı; katmanlarını atayıp yeniden aktarın"
                    ),
                    0,
                );
                "0"
            }
        };
        self.out.str(8, layer);
        if let Some(name) = self.paper.filter(|_| !self.defining) {
            self.out.int(67, 1);
            self.out.str(410, &super::blocks::one_line(name));
        }
        let follows =
            |p: kentos_contracts::LookPart| self.defining && base.look.by_layer.contains(&p);
        // Its own line type (docs/adr/0260 §2), its LTYPE record written with the table; a definition's object
        // without one draws with the insert's, BYBLOCK, unless it follows its layer (docs/adr/0312 §4).
        if let Some(p) = &base.look.line_pattern {
            // Its own project line type, an LTYPE record of the table (docs/adr/0313 §6).
            self.out.str(6, &super::layers::valid_name(p));
        } else if let Some(t) = base.look.line_type {
            ltype_handle(self.ltypes, self.handles, t);
            self.out.str(6, super::layers::ltype_name(t));
        } else if self.defining && !follows(kentos_contracts::LookPart::LineType) {
            self.out.str(6, "ByBlock");
        }
        if follows(kentos_contracts::LookPart::Color) {
            // A block's object that follows its own layer: BYLAYER (docs/adr/0260 §1).
            self.out.int(62, 256);
        } else if let Some(c) = &base.color {
            let (dc, note) = aci::from_app(c);
            if let Some(n) = note {
                self.report.note("Nesne rengi", n, 0);
            }
            self.out.int(62, i64::from(dc.aci));
            if let Some(rgb) = dc.rgb {
                self.out.int(420, rgb);
            }
        } else if self.defining {
            // BYBLOCK: the insert's colour, as KentOS draws a block's object without one.
            self.out.int(62, 0);
        }
        if self.defining && base.line_weight.is_none() {
            let by_layer = base
                .look
                .by_layer
                .contains(&kentos_contracts::LookPart::LineWeight);
            self.out.int(370, if by_layer { -1 } else { -2 });
        }
        // Its own line weight as the nearest one DXF has; the exact one goes in KentOS's data.
        if let Some(w) = base.line_weight {
            let (dxf, rounded) = if kentos_contracts::default_weight(&base.look, Some(w)) {
                (-3, false)
            } else {
                super::layers::line_weight(w)
            };
            if rounded {
                self.report.note(
                    "Nesne kalınlığı",
                    "DXF'in kalınlıklarından en yakınına yuvarlandı; KentOS kendi değerini geri okur",
                    0,
                );
            }
            self.out.int(370, dxf);
        }
        // Its pattern's scale and its transparency (docs/adr/0260 §2, §3): 48, and 440 as 0x02000000 with the alpha.
        if let Some(s) = base.look.line_type_scale {
            self.out.real(48, s);
        }
        if let Some(t) = base.look.transparency {
            self.out.int(440, super::super::layer_data::alpha_of(t));
        } else if self.defining && !follows(kentos_contracts::LookPart::Transparency) {
            // BYBLOCK: the insert's transparency (docs/adr/0312 §4).
            self.out.int(440, 0x0100_0000);
        }
    }

    /// What of the object's base DXF cannot hold.
    fn base_meta(base: &EntityBase) -> Meta {
        Meta {
            label: base.label.clone(),
            attrs: base.attrs.clone(),
            symbol: base.symbol.clone(),
            symbol_place: base
                .look
                .symbol_place
                .and_then(|p| serde_json::to_string(&p).ok()),
            color: base
                .color
                .as_ref()
                .filter(|c| aci::from_app(c).0.read_back() != **c)
                .cloned(),
            line_weight: base
                .line_weight
                .filter(|w| super::layers::line_weight(*w).1),
            ..Meta::default()
        }
    }

    /// The object's extended data, last of its groups (without the attributes if they are too large for DXF readers).
    fn end(&mut self, mut meta: Meta) {
        let mut groups = xdata::groups(&meta);
        if xdata::size(&groups) > xdata::MAX_BYTES {
            self.report.note(
                "Öznitelikler",
                "bir nesnenin etiketi, öznitelikleri ve sembolü DXF'in nesne başına genişletilmiş veri sınırını (16 KB) aştığı için yazılmadı",
                0,
            );
            meta.label = None;
            meta.attrs = Default::default();
            meta.symbol = None;
            meta.symbol_place = None;
            groups = xdata::groups(&meta);
            // The vertices without an elevation are the last thing to go.
            if xdata::size(&groups) > xdata::MAX_BYTES && !meta.no_z.is_empty() {
                self.report.note(
                    "Kotsuz köşe",
                    "köşe sayısı KentOS verisinin sığacağından çok; kotsuz köşeler KentOS'a geri okununca 0 kotlu olur",
                    0,
                );
                meta.no_z = Vec::new();
                groups = xdata::groups(&meta);
            }
        }
        self.out.xdata(&groups);
        // Its web address, extended data of an application of its own (docs/adr/9503).
        let Some(link) = self.link.take() else {
            return;
        };
        match link.groups() {
            Some(own) if xdata::size(&groups) + xdata::size(&own) <= xdata::MAX_BYTES => {
                self.attached.link();
                self.out.xdata(&own);
            }
            _ => self.report.note(
                "Web adresi",
                "DXF'in genişletilmiş veri sınırına sığmadığı için bağlantı olarak yazılmadı",
                0,
            ),
        }
    }

    pub fn entity(&mut self, e: &Entity) {
        if !finite(e) {
            return self.report.skip(
                kind_label(e),
                "sayı olmayan (sonsuz ya da tanımsız) bir değeri var; yazılmadı",
                0,
            );
        }
        let written = match e {
            Entity::Polyline(p)
                if p.space_separator.is_some() && self.wholes.contains_key(&p.base.id) =>
            {
                self.arch_whole(e)
            }
            Entity::Point(p) => {
                // A multi-point object's every point a POINT with the object's data (docs/adr/0174).
                let points = std::iter::once((p.p, p.z))
                    .chain(p.parts.iter().flatten().map(|q| (q.p, q.z)))
                    .collect::<Vec<_>>();
                for (at, z) in points {
                    self.begin("POINT", &p.base);
                    self.out.str(100, "AcDbPoint");
                    self.out.xy(10, at);
                    self.out.real(30, z.unwrap_or(0.0));
                    self.grow(at);
                    let mut m = Self::base_meta(&p.base);
                    // DXF points always have a Z; the reader takes 0 as "none" unless told.
                    m.z = z == Some(0.0);
                    self.end(m);
                }
                self.points = true;
                if p.parts.as_ref().is_some_and(|ps| !ps.is_empty()) {
                    self.report.note(
                        "Çok noktalı nesne",
                        "DXF'te çok noktalı nesne yok: her noktası nesnenin verisini taşıyan ayrı nokta (POINT) olarak yazıldı (KentOS'a geri okununca ayrı noktalar olur)",
                        0,
                    );
                }
                true
            }
            Entity::Line(l) => {
                self.begin("LINE", &l.base);
                self.out.str(100, "AcDbLine");
                self.out.xy(10, l.a);
                self.out.real(30, l.za.unwrap_or(0.0));
                self.out.xy(11, l.b);
                self.out.real(31, l.zb.unwrap_or(0.0));
                self.grow(l.a);
                self.grow(l.b);
                let mut m = Self::base_meta(&l.base);
                if l.za.is_some() || l.zb.is_some() {
                    elevation_meta(&mut m, &[l.za, l.zb]);
                    self.report.note(
                        "Kot (Z)",
                        "çizgilerin uç kotları LINE'ın Z'si (30, 31) olarak yazıldı",
                        0,
                    );
                    self.without_elevation(&m);
                }
                self.end(m);
                true
            }
            Entity::Polyline(p) => self.path(p, false),
            // A mask is a WIPEOUT (docs/adr/9503).
            Entity::Polygon(p) if p.base.look.wipeout.is_some() => self.mask(p),
            Entity::Polygon(p) => self.path(p, true),
            // A mass (docs/adr/8178): its footprint's rings as closed polylines; its height and bottom are KentOS's.
            Entity::Mass(m) => {
                self.report.note("Kütle", "oturumunun halkaları kapalı çoklu çizgi olarak yazıldı; yüksekliği ve tabanı yazılmadı", 0);
                self.path(&m.as_polygon(), true)
            }
            Entity::Circle(c) => {
                if !(c.r > 0.0) {
                    return self
                        .report
                        .skip("Daire", "yarıçapı sıfır ya da negatif; yazılmadı", 0);
                }
                self.begin("CIRCLE", &c.base);
                self.out.str(100, "AcDbCircle");
                // Its plane's Z is its centre's (docs/adr/9407 decision 27).
                self.out.xyz_at(10, c.c, c.z);
                self.out.real(40, c.r);
                self.grow_round(c.c, c.r);
                let mut m = Self::base_meta(&c.base);
                m.z = c.z == Some(0.0);
                self.end(m);
                true
            }
            Entity::Arc(a) => {
                if !(a.r > 0.0) {
                    return self
                        .report
                        .skip("Yay", "yarıçapı sıfır ya da negatif; yazılmadı", 0);
                }
                let mut m = Self::base_meta(&a.base);
                self.arc(&a.base, (a.c, a.z), a.r, a.a0, a.a1, &mut m);
                self.end(m);
                true
            }
            Entity::Ellipse(el) => self.ellipse(e, el),
            Entity::Spline(s) => self.spline(s),
            Entity::Nurbs(n) => self.nurbs(n),
            Entity::Xline(x) | Entity::Ray(x) => {
                if x.dir.x == 0.0 && x.dir.y == 0.0 {
                    return self
                        .report
                        .skip(kind_label(e), "doğrultusu yok; yazılmadı", 0);
                }
                let (kind, class) = match e {
                    Entity::Ray(_) => ("RAY", "AcDbRay"),
                    _ => ("XLINE", "AcDbXline"),
                };
                self.begin(kind, &x.base);
                self.out.str(100, class);
                self.out.xyz(10, x.p);
                self.out.xyz(11, x.dir);
                self.grow(x.p);
                self.end(Self::base_meta(&x.base));
                true
            }
            // A text along a curve is a block of its letters (docs/adr/0196 §5).
            Entity::Text(t) if t.path.is_some() => self.curved(t),
            // A multi-line text is an MTEXT (docs/adr/0182 §5); a text of one line a TEXT.
            Entity::Text(t) if t.text.contains('\n') || !t.paragraph.is_plain() => {
                self.paragraph(t, Self::base_meta(&t.base))
            }
            // A text over a mask is an MTEXT with its background too: a TEXT has none (docs/adr/9503).
            Entity::Text(t) if t.mask => self.masked_line(t),
            Entity::Text(t) => self.text(t, &t.base, Self::base_meta(&t.base)),
            Entity::Dimension(d) => self.dimension(d),
            Entity::Hatch(h) => self.hatch(h),
            Entity::Insert(i) => self.insert(i),
            Entity::Leader(l) => self.leader(l),
            Entity::Table(t) => self.table(t),
            // An architectural object with KentOS's data: its pieces' block and the INSERT carrying it
            // (docs/adr/0347 §2).
            Entity::Wall(_)
            | Entity::Opening(_)
            | Entity::Space(_)
            | Entity::Slab(_)
            | Entity::Grid(_)
            | Entity::Column(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Beam(_)
            | Entity::Roof(_)
            | Entity::Railing(_)
            | Entity::Tag(_)
            | Entity::ViewMark(_)
                if self.wholes.contains_key(&e.base().id) =>
            {
                self.arch_whole(e)
            }
            // A wall reaches here as its pieces (`writer::plain_walls`, docs/adr/0339 §4).
            Entity::Wall(_) => {
                self.report
                    .skip("Duvar", "duvar çizgilerine açılmadan yazılamaz", 0);
                false
            }
            // A space: its rings as closed polylines (`writer::plain_walls`, docs/adr/0342).
            Entity::Space(_) => {
                self.report
                    .skip("Mahal", "mahal halkalarına açılmadan yazılamaz", 0);
                false
            }
            // A slab: its rings and edge as lines (`writer::plain_walls`, docs/adr/0722).
            Entity::Slab(_) => {
                self.report.skip(
                    "Döşeme",
                    "döşeme halkalarına ve kenarına açılmadan yazılamaz",
                    0,
                );
                false
            }
            // Nor a grid, column, stair or ramp: its pieces (`writer::plain_walls`, docs/adr/0343 §5).
            Entity::Grid(_)
            | Entity::Column(_)
            | Entity::Stair(_)
            | Entity::Ramp(_)
            | Entity::Beam(_)
            | Entity::Roof(_)
            | Entity::Railing(_)
            | Entity::Tag(_)
            | Entity::ViewMark(_) => {
                self.report
                    .skip("Mimari nesne", "parçalarına açılmadan yazılamaz", 0);
                false
            }
            // Nor an opening: its symbol's pieces (docs/adr/0341 §2).
            Entity::Opening(_) => {
                self.report.skip(
                    "Açıklık",
                    "açıklık simgesinin çizgilerine açılmadan yazılamaz",
                    0,
                );
                false
            }
            // A picture is an IMAGE naming its file (docs/adr/9503).
            Entity::Image(i) => self.image(i),
        };
        if written && !self.defining {
            self.report.count(e.kind());
        }
    }

    /// An INSERT (docs/adr/0144 §5): its block's name, its point, its scale
    /// in X, Y (−Y when mirrored: the definition's x axis) and Z (1 when its
    /// block's objects carry heights, docs/adr/9407 decision 27), its turn in
    /// degrees (the exact radians in KentOS's data when degrees lose a bit).
    /// Its extent is its block's, placed. With attribute definitions its
    /// block's (§7): an ATTRIB for each, its text as the insert shows it (its
    /// value, else the default) where KentOS shows it, then SEQEND. Its other
    /// attributes (no definition holds them; docs/adr/3980) follow as
    /// invisible ATTRIBs when their values are one line, tagged by their names
    /// (white space "_", a tag taken before "_2" …, the name kept in KentOS's
    /// data: docs/adr/4380); the rest stay in KentOS's data, said.
    fn insert(&mut self, i: &InsertEntity) -> bool {
        let (names, defined) = (self.names, self.defined);
        let Some(name) = names.get(&i.block) else {
            self.report.skip(
                "Blok",
                "bloğunun tanımı dışa aktarılanlarda yok; yazılmadı",
                0,
            );
            return false;
        };
        // Only a block that holds itself (through others) is not written before its inserts.
        let Some(block) = defined.get(&i.block) else {
            self.report.skip(
                "Blok",
                &format!("“{name}” bloğu kendini içeriyor; o yerleştirme yazılmadı"),
                0,
            );
            return false;
        };
        if !(i.scale > 0.0) {
            self.report
                .skip("Blok", "ölçeği sıfır ya da negatif; yazılmadı", 0);
            return false;
        }
        let extra = self.extra_attributes(i, &block.tags);
        // Its clipping (docs/adr/9503): a filter in its extension dictionary.
        let clipped = self.clipping(i, block.extent.as_ref());
        let dictionary = clipped.as_ref().map(|_| self.handles.take());
        self.dictionary = dictionary;
        let h = self.begin("INSERT", &i.base);
        // Attributes follow.
        let attributed = !block.tags.is_empty() || !extra.is_empty();
        let mut m = Self::base_meta(&i.base);
        self.insert_groups(i, name, block, attributed, &mut m);
        // Its attributes' values go out once, as ATTRIBs (§7): another program edits those.
        for (tag, _) in &block.tags {
            m.attrs.remove(tag);
        }
        for (name, tag, _) in &extra {
            m.attrs.remove(name);
            // Docs/adr/4380: a name its tag does not hold is kept in KentOS's data, read back under the tag.
            if tag != name {
                m.tag_names.insert(tag.clone(), name.clone());
            }
        }
        match block.extent {
            Some(b) => {
                for (x, y) in [
                    (b.min_x, b.min_y),
                    (b.max_x, b.min_y),
                    (b.max_x, b.max_y),
                    (b.min_x, b.max_y),
                ] {
                    self.grow(blocks::placed(i, block.base, v(x, y)));
                }
            }
            None => self.grow(i.p),
        }
        if let Some(c) = &clipped {
            m.clip.clone_from(&c.kept);
            if !xdata::fits(&m) {
                m.clip = None;
            }
        }
        let kept = m.clip.is_some();
        self.end(m);
        if attributed {
            self.attributes(i, h, block, &extra);
        }
        if let (Some(c), Some(d)) = (clipped, dictionary) {
            self.attached.filter(self.handles, d, h, &c.ring);
            if let Some(ring) = &c.other {
                // The other half: a second insert, which a reader of KentOS's data takes with the first.
                let (d, h) = (self.handles.take(), self.handles.take());
                self.dictionary = Some(d);
                self.head("INSERT", &i.base, h, &[]);
                let mut m = Meta {
                    arm: kept,
                    ..Meta::default()
                };
                self.insert_groups(i, name, block, false, &mut m);
                self.end(m);
                self.attached.filter(self.handles, d, h, ring);
            }
        }
        true
    }

    /// An INSERT's own groups, its exact turn in `m` when degrees lose a bit of it.
    fn insert_groups(
        &mut self,
        i: &InsertEntity,
        name: &str,
        block: &Written,
        attributed: bool,
        m: &mut Meta,
    ) {
        self.out.str(100, "AcDbBlockReference");
        if attributed {
            self.out.int(66, 1);
        }
        self.out.str(2, name);
        // At its plane's Z (docs/adr/9407 decision 27): the block's own Zs are raised by it, as DXF's insert raises them.
        self.out.xyz_at(10, i.p, i.z);
        // Its own y factor (docs/adr/0315 §3); the mirror in its x axis is a negative y.
        let sy = i.y_scale.unwrap_or(i.scale);
        self.out.real(41, i.scale);
        self.out.real(42, if i.mirror { -sy } else { sy });
        // KentOS's scale does not scale Z (docs/adr/9407 decision 3): a block whose objects carry heights is placed
        // with Z scale 1, so a reader puts them where KentOS does; a flat block keeps its scale in Z, as before.
        self.out.real(43, if block.heights { 1.0 } else { i.scale });
        let degrees = deg(i.rotation);
        self.out.real(50, degrees);
        m.z = i.z == Some(0.0);
        if turn_of(degrees) != i.rotation {
            m.turn = Some(i.rotation);
        }
    }

    /// An insert's attributes no definition of its block holds (docs/adr/3980) that go out as invisible ATTRIBs: each
    /// with a value of one line, so it comes back as it was. Its tag is its name where DXF's tags hold it; else, as a
    /// definition's tag is written (docs/adr/0144 §7), its white space and control characters "_" (DXF
    /// reference: a tag “cannot contain spaces”), and a tag the insert already has but for case gets "_2", "_3" …
    /// (docs/adr/4380): the name is then kept in KentOS's data under the tag, and said. A value on more lines stays in
    /// KentOS's data alone, and that is said. Answers each one's name, tag and value.
    fn extra_attributes(
        &mut self,
        i: &InsertEntity,
        tags: &[(String, String)],
    ) -> Vec<(String, String, String)> {
        let mut taken: std::collections::BTreeSet<String> =
            tags.iter().map(|(_, dxf)| dxf.to_uppercase()).collect();
        let mut out = Vec::new();
        for (name, value) in &i.base.attrs {
            if tags.iter().any(|(own, _)| own == name) {
                continue;
            }
            if name.is_empty() || blocks::one_line(value) != *value {
                self.report.note(
                    "Öznitelik",
                    "tanımı olmayan özniteliğin değeri birden çok satır olduğundan yalnız KentOS verisinde kaldı; başka program onu görmez",
                    0,
                );
                continue;
            }
            let base: String = name
                .chars()
                .map(|c| {
                    if c.is_whitespace() || c.is_control() {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            let mut tag = base.clone();
            let mut k = 2;
            while !taken.insert(tag.to_uppercase()) {
                tag = format!("{base}_{k}");
                k += 1;
            }
            if tag != *name {
                self.report.note(
                    "Öznitelik etiketi",
                    &format!(
                        "tanımı olmayan “{name}” özniteliği “{tag}” etiketiyle yazıldı (DXF'te etiket boşluk içermez, büyük küçük harf ayırmaz); adı KentOS verisinde, KentOS geri okurken düzeltir"
                    ),
                    0,
                );
            }
            out.push((name.clone(), tag, value.clone()));
        }
        out
    }

    /// An insert's ATTRIBs and their SEQEND, owned by the insert `owner` (§7); after its definitions' ones, its
    /// other attributes' (`extra`, docs/adr/3980): invisible (70 = 1), at the insert's point, 2.5 mm high at true size
    /// (ISO 3098's lettering height; shown only if a program shows invisible attributes).
    fn attributes(
        &mut self,
        i: &InsertEntity,
        owner: u64,
        block: &blocks::Written,
        extra: &[(String, String, String)],
    ) {
        let layers = self.layers;
        let layer = layers.name_of(&i.base.layer_id).unwrap_or("0").to_owned();
        let placing = self.placing;
        for (tag, t) in placing.attribute_texts(i) {
            let Some(at) = block.tags.iter().position(|(own, _)| *own == tag) else {
                continue;
            };
            let ((_, dxf), modes) = (&block.tags[at], &block.modes[at]);
            // A constant one's text is the definition's: no insert has an ATTRIB of it.
            if modes.constant {
                continue;
            }
            let h = self.handles.take();
            self.out.str(0, "ATTRIB");
            self.out.handle(5, h);
            self.out.handle(330, owner);
            self.out.str(100, "AcDbEntity");
            self.out.str(8, &layer);
            // Its own look (docs/adr/9510), else the insert's.
            let own = i.attribute_looks.get(&tag);
            if let Some(c) = own.and_then(|l| l.color.as_ref()).or(i.base.color.as_ref()) {
                let (dc, _) = aci::from_app(c);
                self.out.int(62, i64::from(dc.aci));
                if let Some(rgb) = dc.rgb {
                    self.out.int(420, rgb);
                }
            }
            if let Some(w) = own.and_then(|l| l.line_weight) {
                self.out.int(370, super::layers::line_weight(w).0);
            }
            let value = blocks::one_line(&t.text);
            // The insert's own value says what was lost: a single-line attribute shows its breaks as spaces.
            let raw = i.base.attrs.get(&tag);
            let lines = self.embeds && modes.multiline;
            if !lines && (value != t.text || raw.is_some_and(|v| blocks::one_line(v) != *v)) {
                self.report.note("Öznitelik", blocks::ONE_LINE, 0);
            }
            self.out.str(100, "AcDbText");
            // An attribute names no style: Standard, KentOS's own face (docs/adr/8046 §2), Arial's capitals (§3). A
            // width factor of its own, not the definition's, goes out as it is: nothing in the file says the fit.
            let own_width = own
                .and_then(|l| l.text.as_ref())
                .is_some_and(|t| t.width_factor != block.widths[at]);
            let fit = super::arial_fit(&value, false).filter(|_| !own_width);
            let vertical = self.out.text(
                &value,
                &value,
                &Justified {
                    p: t.p,
                    height: t.height,
                    rotation: t.rotation,
                    align: t.align,
                    width_factor: t.width_factor,
                    fit,
                    share: Some(super::super::capitals::ARIAL),
                    // In its insert's plane.
                    z: i.z,
                },
            );
            self.out.str(100, "AcDbAttribute");
            self.out.str(2, dxf);
            self.out.int(70, blocks::attribute_flags(modes));
            if vertical != 0 {
                self.out.int(74, vertical);
            }
            self.out.int(280, i64::from(!modes.movable));
            if lines {
                let lines = attribute_lines::Lines {
                    text: &t.text,
                    p: t.p,
                    height: t.height,
                    rotation: t.rotation,
                    align: t.align,
                    width_factor: t.width_factor,
                    box_width: t.paragraph.box_width,
                    z: i.z,
                };
                attribute_lines::embedded(self.out, attribute_lines::Of::Insert, &lines);
            }
        }
        let height = 0.0025 * self.per_metre;
        for (_, tag, value) in extra {
            let h = self.handles.take();
            self.out.str(0, "ATTRIB");
            self.out.handle(5, h);
            self.out.handle(330, owner);
            self.out.str(100, "AcDbEntity");
            self.out.str(8, &layer);
            self.out.str(100, "AcDbText");
            // 2.5 mm is ISO 3098's lettering height, its capitals' already (docs/adr/8046 §3).
            let justified = Justified {
                p: i.p,
                height,
                rotation: 0.0,
                align: None,
                width_factor: None,
                fit: None,
                share: None,
                z: i.z,
            };
            self.out.text(value, value, &justified);
            self.out.str(100, "AcDbAttribute");
            self.out.str(2, tag);
            self.out.int(70, 1);
            self.out.int(280, 0);
        }
        let h = self.handles.take();
        self.out.str(0, "SEQEND");
        self.out.handle(5, h);
        self.out.handle(330, owner);
        self.out.str(100, "AcDbEntity");
        self.out.str(8, &layer);
    }
}

/// An MTEXT's text: 250-byte pieces in group 3, the rest in group 1 (never splitting a character or a caret pair).
pub(super) fn mtext_chunks(o: &mut Out, text: &str) {
    let mut rest = text;
    while rest.len() > 250 {
        let mut cut = 250;
        while !rest.is_char_boundary(cut) || rest[..cut].ends_with('^') {
            cut -= 1;
        }
        o.str(3, &rest[..cut]);
        rest = &rest[cut..];
    }
    o.str(1, rest);
}

/// Standard's sizes overridden to the app's for one dimension (the format's
/// DSTYLE data): text height, oblique ticks, the extension lines' gap and
/// overshoot, the text above the line with the app's gap, aligned with it,
/// and the project's decimals and angle unit, for a program that redraws it;
/// a jogged radius's 45° jog, and the value's fill when it has Zemin
/// (docs/adr/0147 §8).
#[allow(clippy::too_many_arguments)]
fn dim_overrides(
    height: f64,
    share: Option<f64>,
    decimals: u32,
    grads: bool,
    mask: bool,
    jogged: bool,
    look: &kentos_contracts::DimensionLook,
    per_metre: f64,
    types: [Option<u64>; 2],
) -> Vec<(i32, String)> {
    let mut g: Vec<(i32, String)> = vec![
        (1001, "ACAD".into()),
        (1000, "DSTYLE".into()),
        (1002, "{".into()),
    ];
    let mut real = |code: &str, x: f64| {
        g.push((1070, code.into()));
        g.push((1040, dxf_real(x)));
    };
    // Its look's sizes (docs/adr/0183 §7); a plain look's are the ones dimensions always had. DIMTXT is the value's
    // capitals' height (docs/adr/8046 §3), the others lengths of its em.
    real("140", crate::dxf::capitals::written(height, share));
    let size = look.arrow_size_or_default() * height;
    match look.arrow {
        // Oblique ticks: DIMTSZ is half a 45° tick's length along the line.
        None => real("142", size * std::f64::consts::FRAC_1_SQRT_2),
        // Arrowheads (DIMBLK's filled arrow): their size; none, 0 (a reader then draws none).
        Some(arrow) => {
            real("142", 0.0);
            real(
                "41",
                if arrow == DimensionArrow::None {
                    0.0
                } else {
                    size
                },
            );
        }
    }
    real("42", look.ext_offset_or_default() * height);
    real("44", look.ext_beyond_or_default() * height);
    real("147", look.text_gap_or_default() * height);
    // A jogged radius's jog: 45° (DIMJOGANG, radians; docs/adr/0147 §2).
    if jogged {
        real("50", std::f64::consts::FRAC_PI_4);
    }
    // Zemin: the value over the drawing's background (DIMTFILL 1).
    if mask {
        g.push((1070, "69".into()));
        g.push((1070, "1".into()));
    }
    let centre = look.text_place == Some(kentos_contracts::DimensionTextPlace::Centre);
    for (code, value) in [
        ("77", if centre { 0 } else { 1 }),
        ("73", 0),
        ("74", 0),
        ("271", i64::from(look.decimals.unwrap_or(decimals).min(8))),
        ("275", if grads { 2 } else { 0 }),
        (
            "179",
            i64::from(
                look.options
                    .as_deref()
                    .and_then(|o| o.angle_decimals)
                    .unwrap_or(4),
            ),
        ),
    ] {
        g.push((1070, code.into()));
        g.push((1070, value.to_string()));
    }
    // How its number is written (docs/adr/9517); the decimals are above.
    let factor = super::styles::dimlfac(look.unit, per_metre).unwrap_or(1.0);
    for (code, value) in super::styles::number_vars(look.options.as_deref(), &|r| r * factor) {
        if code != 179 {
            g.push((1070, code.to_string()));
            g.push((if code == 45 { 1040 } else { 1070 }, value));
        }
    }
    // The value's prefix and suffix around the number (DIMPOST), its unit (DIMLFAC).
    if let Some(post) = super::styles::dimpost(look.prefix.as_deref(), look.suffix.as_deref()) {
        g.push((1070, "3".into()));
        g.push((1000, post));
    }
    if let Some(f) = super::styles::dimlfac(look.unit, per_metre) {
        g.push((1070, "144".into()));
        g.push((1040, dxf_real(f)));
    }
    // Its lines (docs/adr/0205 §6): colours as ACI numbers (DIMCLRD, DIMCLRE, DIMCLRT), weights
    // (DIMLWD, DIMLWE), types by their LTYPE records (DIMLTYPE, DIMLTEX1, DIMLTEX2); only those it names.
    for (code, color) in [
        ("176", &look.dim_line_color),
        ("177", &look.ext_color),
        ("178", &look.text_color),
    ] {
        if let Some(c) = color {
            g.push((1070, code.into()));
            g.push((1070, aci::from_app(c).0.aci.to_string()));
        }
    }
    for (code, weight) in [("371", look.dim_line_weight), ("372", look.ext_weight)] {
        if let Some(w) = weight {
            g.push((1070, code.into()));
            g.push((1070, super::layers::line_weight(w).0.to_string()));
        }
    }
    let [line, ext] = types;
    for (code, h) in [("345", line), ("346", ext), ("347", ext)] {
        if let Some(h) = h {
            g.push((1070, code.into()));
            g.push((1005, format!("{h:X}")));
        }
    }
    g.push((1002, "}".into()));
    g
}

/// A text's face as its KENTOS data writes it (docs/adr/0183 §7); none for a styleless, faceless text.
fn face_json(face: &kentos_contracts::TextFace) -> Option<String> {
    (!face.is_plain())
        .then(|| serde_json::to_string(face).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_values_read_back_as_written() {
        assert_eq!(text_value("Ada 12"), ("Ada 12".into(), false));
        assert_eq!(text_value("x^2 %5"), ("x^ 2 %5".into(), false));
        assert_eq!(text_value("%%d yok"), ("%%%%%%d yok".into(), false));
        assert_eq!(text_value("iki\nsatır"), ("iki satır".into(), true));
    }
}
