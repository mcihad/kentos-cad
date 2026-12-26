//! The DXF writer (CLAUDE.md §9.7, docs/adr/0009): the app's objects as an
//! ASCII DXF in the 2007 format (AC1021). That version is the
//! oldest one with UTF-8 text (every Turkish letter as it is, no code page
//! to guess); upright complex linetypes raise only that export to R2013
//! (AC1027). It has true colours (the app's hex colours exactly) and
//! line weights; the programs that read DXF 2007 and later
//! read it. The file has what a reader needs of a 2000+ drawing (handles,
//! owners, the symbol tables, the model and paper space blocks, the root
//! dictionary and layouts) and units in metres ($INSUNITS 6), or in a local
//! project's unit (4 millimetres, 5 centimetres; docs/adr/0165 §2), every
//! coordinate and length scaled.
//!
//! Coordinates are written as the shortest decimal that reads back to the
//! same float64 (`num::dxf_real`): this crate's reader gets every
//! coordinate back bit for bit, and with KentOS's extended data (`xdata`)
//! the same objects. What another program cannot show as KentOS does
//! (labels, attributes, symbols, layer styles) is counted in the report.
//! The blocks the objects place are BLOCKs, their inserts INSERTs
//! (docs/adr/0144 §5, `blocks.rs`).

mod attached;
mod attribute_lines;
mod blocks;
mod entities;
pub(crate) use entities::OneLine;
mod hatch_ties;
mod input;
mod layers;
mod layouts;
mod styles;
mod table_style_objects;

/// The line weight (mm) a DXF holds for `mm` once written: the nearest of
/// DXF's standard weights, read back as a reader reads group 370 (docs/adr/0139).
pub fn rounded_weight(mm: f64) -> f64 {
    layers::line_weight(mm).0 as f64 / 100.0
}
mod template;
pub(super) use template::FIRST_FREE;
mod viewport_layers;
mod views;
pub(in crate::dxf) use layers::valid_name;

pub use input::{WriteInput, input_from_json};

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

use kentos_contracts::{
    BlockId, Bounds, ClipFrame, DrawingUnit, DxfWriteInput, DxfWriteLayer, ExportReport, TextAlign,
    Vec2,
};

use super::justify;
use crate::num::dxf_real;
use crate::report::Report;
use crate::units;
use blocks::Written;
use entities::Writer;
use layers::Layers;
use template::MODEL_SPACE;

/// DXF text in its usual layout: the group code right-aligned in three
/// places, then the value, each on its own CRLF-ended line. The methods
/// stay out of line: they are called from a few hundred places, and the
/// formats module is loaded over the network (CLAUDE.md §20).
#[derive(Default)]
pub(crate) struct Out {
    pub(super) s: String,
}

impl Out {
    #[inline(never)]
    fn code(&mut self, code: i32) {
        let pad = match code {
            0..=9 => "  ",
            10..=99 => " ",
            _ => "",
        };
        self.s.push_str(pad);
        let _ = write!(self.s, "{code}\r\n");
    }

    #[inline(never)]
    pub fn str(&mut self, code: i32, value: &str) {
        self.code(code);
        self.s.push_str(value);
        self.s.push_str("\r\n");
    }

    #[inline(never)]
    pub fn int(&mut self, code: i32, value: i64) {
        self.code(code);
        let _ = write!(self.s, "{value}\r\n");
    }

    #[inline(never)]
    pub fn real(&mut self, code: i32, value: f64) {
        self.str(code, &dxf_real(value));
    }

    #[inline(never)]
    pub fn handle(&mut self, code: i32, h: u64) {
        self.code(code);
        let _ = write!(self.s, "{h:X}\r\n");
    }

    /// A forward STYLE reference: fixed width keeps every following slot
    /// stable while STYLE handles are allocated in their original order.
    fn forward_handle(&mut self, code: i32) -> usize {
        self.code(code);
        let at = self.s.len();
        self.s.push_str("0000000000000000\r\n");
        at
    }

    fn resolve_handle(&mut self, at: usize, handle: u64) {
        self.s.replace_range(at..at + 16, &format!("{handle:016X}"));
    }

    /// A 2D point (x in `code`, y in `code` + 10).
    pub fn xy(&mut self, code: i32, p: Vec2) {
        self.real(code, p.x);
        self.real(code + 10, p.y);
    }

    /// A point in the plane z = 0.
    pub fn xyz(&mut self, code: i32, p: Vec2) {
        self.xy(code, p);
        self.real(code + 20, 0.0);
    }

    /// A point at `z`, 0 when it has none: a DXF point always has a Z (docs/adr/9407 decision 27).
    pub fn xyz_at(&mut self, code: i32, p: Vec2, z: Option<f64>) {
        self.xy(code, p);
        self.real(code + 20, z.unwrap_or(0.0));
    }

    pub fn section(&mut self, name: &str) {
        self.str(0, "SECTION");
        self.str(2, name);
    }

    pub fn xdata(&mut self, groups: &[(i32, String)]) {
        for (code, v) in groups {
            self.str(*code, v);
        }
    }

    /// A text's AcDbText groups (a TEXT's, an ATTRIB's or an ATTDEF's;
    /// docs/adr/0145 §7): where it starts (10; `shown` measured, what a
    /// program that does not justify draws there), its height, its value,
    /// turn (none at 0) and width factor (41, none at 1); justified, its
    /// horizontal justification (72, none at 0) and its alignment point (11),
    /// where it stands. Its vertical justification is returned: it follows the
    /// next subclass marker (a TEXT's 73, an attribute's 74; none at 0).
    pub fn text(&mut self, value: &str, shown: &str, t: &Justified) -> i64 {
        // Its 41: a fitted text's (docs/adr/8046 §2) to six places, what a reader divides back by the fit (its KENTOS
        // data) to its own width factor.
        let factor = match (t.width_factor, t.fit) {
            (f, Some(fit)) => Some((f.unwrap_or(1.0) * fit * 1e6).round() / 1e6),
            (f, None) => f,
        };
        // Where it starts, its width measured in Arial (Arimo) as the file's 41 widens it: a program that does not
        // justify draws it from here to its alignment point, as wide as KentOS's line (docs/adr/8046 §2).
        let start = justify::start(t.p, shown, t.height, t.rotation, t.align, factor);
        self.xyz_at(10, start, t.z);
        // Its capitals' height, as other programs read 40 (docs/adr/8046 §3).
        self.real(40, super::capitals::written(t.height, t.share));
        self.str(1, value);
        if t.rotation != 0.0 {
            self.real(50, t.rotation);
        }
        if let Some(f) = factor {
            self.real(41, f);
        }
        let Some(a) = t.align else {
            return 0;
        };
        let (h, v) = justify::groups_of(a);
        if h != 0 {
            self.int(72, h);
        }
        // Where it stands, lowered so another program's baseline is KentOS's (docs/adr/8046 §3).
        self.xyz_at(11, file_point(t).unwrap_or(t.p), t.z);
        v
    }
}

/// An aligned text's point in the file (docs/adr/8046 §3): `t.p` lowered by its alignment's share of its em less its
/// capitals' height; none for a text without an alignment.
pub(crate) fn file_point(t: &Justified) -> Option<Vec2> {
    let a = crate::blocks::core_align(t.align?)?;
    let drop = super::capitals::drop(a.up(), t.height, t.share);
    let (x, y) =
        super::capitals::lowered((t.p.x, t.p.y), crate::math::sin_cos_deg(t.rotation), drop);
    Some(Vec2 { x, y })
}

/// The point KentOS's data keeps for `t` (docs/adr/8046 §3): when the file's point raised back as the reader raises it
/// (its turn from 50, its height its em) does not give `t.p` exactly.
pub(crate) fn kept_point(t: &Justified) -> Option<(f64, f64)> {
    let at = file_point(t)?;
    let a = crate::blocks::core_align(t.align?)?;
    let drop = super::capitals::drop(a.up(), t.height, t.share);
    let back = super::capitals::raised((at.x, at.y), crate::math::sin_cos_deg(t.rotation), drop);
    (back != (t.p.x, t.p.y)).then_some((t.p.x, t.p.y))
}

/// Where a text stands and how (docs/adr/0145 §7), as `Out::text` writes it.
pub(crate) struct Justified {
    pub p: Vec2,
    pub height: f64,
    pub rotation: f64,
    pub align: Option<TextAlign>,
    pub width_factor: Option<f64>,
    /// A text in KentOS's own face written in Standard, whose typeface other programs take for Arial (docs/adr/8046
    /// §2): what its width factor is multiplied by so that Arial's line is as wide as KentOS's ([`arial_fit`]).
    pub fit: Option<f64>,
    /// The capital share of the face its STYLE names (docs/adr/8046 §3): its 40 is its height (an em) times it; none
    /// for an SHX font or a height that is the capitals' already.
    pub share: Option<f64>,
    /// Its plane's Z (docs/adr/9407 decision 27): its points' 30 and 31; none, 0. A text in a block's frame has none,
    /// its insert's Z places it.
    pub z: Option<f64>,
}

/// The width factor that makes Arial's line as wide as KentOS's default face (Barlow) draws it (docs/adr/8046 §2):
/// Barlow's advances as KentOS lays the line out (bold when KentOS draws it bold) over Arial's own (its metric twin
/// Arimo's), to three places. Arial's regular: Standard's file is arial.ttf, so a bold line goes out regular and only its
/// width is kept. None when a letter has no glyph or the line measures nothing.
pub(crate) fn arial_fit(line: &str, bold: bool) -> Option<f64> {
    use kentos_geometry_core::text::{Font, shaping::advance_em, width_em_in};
    let ours = width_em_in(line, Font::DEFAULT, bold);
    let arial = advance_em("arimo", 400, line)?;
    (ours > 0.0 && arial > 0.0).then(|| (ours / arial * 1000.0).round() / 1000.0)
}

/// Handles for the drawing's own records and entities, after the template's.
pub(crate) struct Handles {
    pub(super) next: u64,
}

impl Handles {
    pub fn take(&mut self) -> u64 {
        let h = self.next;
        self.next += 1;
        h
    }
}

/// The view a file opens with: the middle of the drawing, all of it on screen.
fn view(extent: Option<&Bounds>) -> ((f64, f64), f64) {
    match extent {
        Some(b) => {
            let (w, h) = (b.max_x - b.min_x, b.max_y - b.min_y);
            let height = (h.max(w / 1.34) * 1.1).max(1.0);
            (
                ((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0),
                height,
            )
        }
        None => ((0.0, 0.0), 100.0),
    }
}

struct Header<'a> {
    seed: u64,
    extent: Option<&'a Bounds>,
    decimals: u32,
    grads: bool,
    /// Size of point marks in drawing units, when the drawing has points.
    point_size: Option<f64>,
    /// $INSUNITS: metres, or a local project's unit (docs/adr/0165 §2).
    insunits: i64,
    /// $LTSCALE: the project's line type scale (docs/adr/0313 §6).
    ltscale: f64,
    /// $ATTMODE: which attributes show (docs/adr/9510).
    attributes: kentos_contracts::AttributeDisplay,
    /// Upright complex linetypes require R2013 (74 bit 8).
    upright_linetypes: bool,
    /// $XCLIPFRAME, when an insert is clipped (docs/adr/9503).
    clip_frame: Option<ClipFrame>,
    /// $CLAYER: the active layer's name in the file (docs/adr/9507 §2).
    clayer: &'a str,
}

fn header(out: &mut Out, h: &Header) {
    out.section("HEADER");
    let var = |out: &mut Out, name: &str| out.str(9, name);
    var(out, "$ACADVER");
    out.str(
        1,
        if h.upright_linetypes {
            "AC1027"
        } else {
            "AC1021"
        },
    );
    var(out, "$ACADMAINTVER");
    out.int(70, if h.upright_linetypes { 0 } else { 25 });
    // Readers of DXF 2007 and later read text as UTF-8 whatever the code page says; Turkish is named for older tools.
    var(out, "$DWGCODEPAGE");
    out.str(3, "ANSI_1254");
    var(out, "$INSBASE");
    out.xyz(10, Vec2 { x: 0.0, y: 0.0 });
    let (min, max) = match h.extent {
        Some(b) => (
            Vec2 {
                x: b.min_x,
                y: b.min_y,
            },
            Vec2 {
                x: b.max_x,
                y: b.max_y,
            },
        ),
        None => (Vec2 { x: 1e20, y: 1e20 }, Vec2 { x: -1e20, y: -1e20 }),
    };
    var(out, "$EXTMIN");
    out.xyz(10, min);
    var(out, "$EXTMAX");
    out.xyz(10, max);
    if h.extent.is_some() {
        var(out, "$LIMMIN");
        out.xy(10, min);
        var(out, "$LIMMAX");
        out.xy(10, max);
    }
    var(out, "$LTSCALE");
    out.real(40, h.ltscale);
    var(out, "$ATTMODE");
    out.int(70, h.attributes.mode());
    var(out, "$TEXTSTYLE");
    out.str(7, "Standard");
    var(out, "$CLAYER");
    out.str(8, h.clayer);
    var(out, "$CELTYPE");
    out.str(6, "ByLayer");
    var(out, "$CECOLOR");
    out.int(62, 256);
    var(out, "$CELTSCALE");
    out.real(40, 1.0);
    var(out, "$DIMSTYLE");
    out.str(2, "Standard");
    // Decimal lengths with the project's decimals; angles in grads or degrees, from east, counter-clockwise.
    var(out, "$LUNITS");
    out.int(70, 2);
    var(out, "$LUPREC");
    out.int(70, i64::from(h.decimals.min(8)));
    var(out, "$AUNITS");
    out.int(70, if h.grads { 2 } else { 0 });
    var(out, "$AUPREC");
    out.int(70, 4);
    var(out, "$ANGBASE");
    out.real(50, 0.0);
    var(out, "$ANGDIR");
    out.int(70, 0);
    // Points as small crosses of a fixed size on paper (a dot is invisible on a map).
    var(out, "$PDMODE");
    out.int(70, if h.point_size.is_some() { 2 } else { 0 });
    var(out, "$PDSIZE");
    out.real(40, h.point_size.unwrap_or(0.0));
    var(out, "$HANDSEED");
    out.handle(5, h.seed);
    var(out, "$TILEMODE");
    out.int(70, 1);
    var(out, "$MEASUREMENT");
    out.int(70, 1);
    var(out, "$CELWEIGHT");
    out.int(370, -1);
    var(out, "$LWDISPLAY");
    out.int(290, 0);
    var(out, "$INSUNITS");
    out.int(70, h.insunits);
    var(out, "$PSTYLEMODE");
    out.int(290, 1);
    var(out, "$EXTNAMES");
    out.int(290, 1);
    // Clipped inserts' frames (docs/adr/9503): hidden or shown; from the 2010 format on, shown but not plotted too.
    if let Some(frame) = h.clip_frame {
        var(out, "$XCLIPFRAME");
        match (h.upright_linetypes, frame) {
            (true, ClipFrame::Hide) => out.int(280, 0),
            (true, ClipFrame::Show) => out.int(280, 2),
            (true, ClipFrame::Plot) => out.int(280, 1),
            (false, f) => out.int(290, i64::from(f != ClipFrame::Hide)),
        }
    }
    out.str(0, "ENDSEC");
}

/// Writes the objects and their layers as a DXF 2007 file, with what
/// was written by kind and what changed on the way (Turkish, for the user).
pub fn write(input: &DxfWriteInput) -> (Vec<u8>, ExportReport) {
    write_with(input, None)
}

/// Where the input's objects are in a file written: how many bytes each one's records take, in the file's order. What
/// a save that keeps another program's file compares and copies (`dxf::keep`).
#[derive(Clone, Debug, Default)]
pub struct Places {
    /// The drawing's objects by their ids.
    pub model: Vec<(u32, usize)>,
    /// A block's objects under its name in the file; its attribute definitions come after them.
    pub blocks: Vec<(String, Vec<usize>)>,
    /// A sheet's objects under its name; its view windows come after them.
    pub layouts: Vec<(String, Vec<usize>)>,
    /// The names the drawing's layers, styles and blocks have in the file.
    pub names: Vec<Named>,
}

/// A layer, a style or a block (by its id) in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    /// The symbol table: LAYER, STYLE, DIMSTYLE or BLOCK_RECORD.
    pub table: &'static str,
    pub id: String,
    pub name: String,
}

/// [`write`] with the KentOS document the file keeps beside its own drawing (`dxf::own`, docs/adr/9501).
pub fn write_with(input: &DxfWriteInput, own: Option<&super::own::Own>) -> (Vec<u8>, ExportReport) {
    write_all(input, own, (false, false), &mut Places::default())
}

/// The drawing's own file (Kaydet): [`write_with`] with the blocks nothing places too, and where each object is in it.
/// `embeds`: a multiline attribute's lines are embedded in its record, for a file of the 2018 format on or a DWG.
pub fn write_saved(
    input: &DxfWriteInput,
    own: Option<&super::own::Own>,
    embeds: bool,
) -> (Vec<u8>, ExportReport, Places) {
    let mut places = Places::default();
    let (bytes, report) = write_all(input, own, (true, embeds), &mut places);
    (bytes, report, places)
}

/// `every`: the blocks nothing places too; `embeds` as [`write_saved`] says it.
fn write_all(
    input: &DxfWriteInput,
    own: Option<&super::own::Own>,
    (every, embeds): (bool, bool),
    places: &mut Places,
) -> (Vec<u8>, ExportReport) {
    // A local project's drawing is written in its unit (docs/adr/0165 §2).
    let unit = input.unit.unwrap_or(DrawingUnit::M);
    let to = units::to_unit(unit);
    let scaled;
    let input = if to.is_one() {
        input
    } else {
        scaled = in_unit(input, to);
        &scaled
    };
    let mut report = Report::default();
    // The caller's notes first (docs/adr/0319 §5).
    for n in &input.notes {
        report.note_item(n.clone());
    }
    // A wall goes as the lines and hatches it draws at its detail (docs/adr/0339 §4): DXF has no wall of KentOS's.
    let plain;
    let mut wholes = BTreeMap::new();
    let input = match plain_walls(input, &mut report) {
        Some((p, w)) => {
            plain = p;
            wholes = w;
            &plain
        }
        None => input,
    };
    let scale = if input.scale.is_finite() && input.scale > 0.0 {
        input.scale
    } else {
        report.note(
            "Çizim ölçeği",
            "geçersizdi; çizgi tipi desenleri 1:1000'e göre boyutlandı",
            0,
        );
        1000.0
    };
    let mut handles = Handles {
        next: template::FIRST_FREE,
    };
    let papers = layouts::allocate(&input.layouts, &mut handles);
    // The associative hatches and their sources take their handles first (docs/adr/0333 §3).
    let ties = hatch_ties::ties_of(input, &mut handles);
    // The model's objects' handles, taken down as they are written, for the groups naming them (docs/adr/9508 §5).
    let mut written: HashMap<u32, Vec<u64>> = HashMap::new();
    let mut layers = Layers::new(&input.layers, &mut report);
    places.names.extend(input.layers.iter().filter_map(|l| {
        Some(Named {
            table: "LAYER",
            id: l.id.clone(),
            name: layers.name_of(&l.id)?.to_owned(),
        })
    }));
    let viewport_no_plot = if input
        .layouts
        .iter()
        .flat_map(|p| &p.viewports)
        .any(|v| !v.frame_plot)
    {
        layers.viewport_frame_layer(false)
    } else {
        "0".to_owned()
    };
    let viewport_plot = if input
        .layouts
        .iter()
        .flat_map(|p| &p.viewports)
        .any(|v| v.frame_plot)
    {
        layers.viewport_frame_layer(true)
    } else {
        "0".to_owned()
    };
    // A viewport names the layers it freezes by their handles: known before the viewports are written (docs/adr/9507 §8).
    if input
        .layouts
        .iter()
        .flat_map(|p| &p.viewports)
        .any(|v| !v.layers.is_empty())
    {
        layers.number(&mut handles);
    }
    // Each viewport's own layer looks with the viewport's handle.
    let mut overrides: Vec<(u64, &kentos_contracts::CadViewportLayer)> = Vec::new();
    let mut body = Out::default();
    // The blocks (the drawing's and the dimensions' own) and their block records.
    let mut blocks = Out::default();
    let mut records = Vec::new();
    // The blocks the objects place, each written before the inserts of it (docs/adr/0144 §5).
    let order = blocks::order(&input.blocks, &input.entities, every);
    let names = blocks::names(order.iter().copied(), &mut report);
    let mut defined: HashMap<BlockId, Written> = HashMap::new();
    // The objects pictures, masks and clipped inserts need beside them (docs/adr/9503).
    let mut attached = attached::Attached::default();
    let mut points = false;
    let no_values = BTreeMap::new();
    let no_wholes = BTreeMap::new();
    // The dimensions' own blocks are numbered on their own: *D1, *D2 … after the drawing's;
    // the tables' (docs/adr/0184 §7) too: *U1, *U2 ….
    let mut dimensions = 0usize;
    let mut anonymous = 0usize;
    // The line types dimensions' lines take, their LTYPE records' handles given as they are met (docs/adr/0205 §6).
    let mut ltypes: Vec<(kentos_contracts::LineType, u64)> = Vec::new();
    // The arrow blocks leaders' arrowheads need, by the names DXF readers know, written as they are met (docs/adr/0205 §7).
    let mut arrows: Vec<(kentos_contracts::LeaderArrow, u64)> = Vec::new();
    // What an insert's attribute texts show, where (docs/adr/0144 §7): the shared core's.
    let placing = crate::blocks::Placing::with_attributes(&input.blocks);
    // The STYLE and DIMSTYLE records' names: the project's styles, the styleless faces' (docs/adr/0183 §7).
    let mut style_names = styles::StyleNames::new(
        &input.text_styles,
        &input.dimension_styles,
        input
            .entities
            .iter()
            .chain(input.blocks.iter().flat_map(|b| b.entities.iter())),
    );
    // The table styles' TABLESTYLE objects take their handles before the tables that name them (docs/adr/1128 §3).
    style_names.tables = input
        .table_styles
        .iter()
        .map(|s| (s.id.clone(), handles.take()))
        .collect();
    places.names.extend(style_names.named());
    for def in order {
        let Some(name) = names.get(&def.id) else {
            continue;
        };
        places.names.push(Named {
            table: "BLOCK_RECORD",
            id: def.id.to_text(),
            name: name.clone(),
        });
        let record = handles.take();
        let mut objects = Out::default();
        let extent = {
            let mut w = Writer {
                out: &mut objects,
                uids: &input.uids,
                blocks: &mut blocks,
                records: &mut records,
                dimensions: &mut dimensions,
                anonymous: &mut anonymous,
                values: &no_values,
                decimals: input.length_decimals,
                grads: input.grads,
                handles: &mut handles,
                layers: &layers,
                report: &mut report,
                extent: None,
                points: false,
                owner: record,
                paper: None,
                defining: true,
                names: &names,
                defined: &defined,
                placing: &placing,
                styles: &style_names,
                per_metre: unit.per_metre(),
                ltypes: &mut ltypes,
                arrows: &mut arrows,
                pen: entities::Pen::default(),
                forms: Default::default(),
                ties: &ties,
                written: &mut written,
                wholes: &no_wholes,
                pictures: &input.pictures,
                attached: &mut attached,
                dictionary: None,
                link: None,
                embeds,
            };
            let mut lengths = Vec::with_capacity(def.entities.len());
            for e in &def.entities {
                let from = w.out.s.len();
                w.entity(e);
                lengths.push(w.out.s.len() - from);
            }
            places.blocks.push((name.clone(), lengths));
            points |= w.points;
            w.extent
        };
        let tags = blocks::tags(def, name, &mut report);
        blocks::block(
            &mut blocks,
            &mut handles,
            &mut report,
            (record, name),
            def,
            &objects,
            (&tags, embeds),
        );
        // Its insertion unit (docs/adr/0315 §4): the file's, its numbers being in it; 0 for a unitless block.
        let code = if def.units == Some(kentos_contracts::BlockUnits::Unitless) {
            0
        } else {
            units::insunits_of(unit)
        };
        records.push((record, name.clone(), code));
        let heights = blocks::carries_heights(def, &defined);
        defined.insert(
            def.id,
            Written {
                base: def.base,
                extent,
                tags,
                modes: def.attributes.iter().map(|a| a.options.clone()).collect(),
                widths: def.attributes.iter().map(|a| a.width_factor).collect(),
                heights,
            },
        );
    }
    let extent = {
        let mut w = Writer {
            out: &mut body,
            uids: &input.uids,
            blocks: &mut blocks,
            records: &mut records,
            dimensions: &mut dimensions,
            anonymous: &mut anonymous,
            values: &input.dimension_values,
            decimals: input.length_decimals,
            grads: input.grads,
            handles: &mut handles,
            layers: &layers,
            report: &mut report,
            extent: None,
            points: false,
            owner: MODEL_SPACE,
            paper: None,
            defining: false,
            names: &names,
            defined: &defined,
            placing: &placing,
            styles: &style_names,
            per_metre: unit.per_metre(),
            ltypes: &mut ltypes,
            arrows: &mut arrows,
            pen: entities::Pen::default(),
            forms: input.annotations,
            ties: &ties,
            written: &mut written,
            wholes: &wholes,
            pictures: &input.pictures,
            attached: &mut attached,
            dictionary: None,
            link: None,
            embeds,
        };
        // In their drawing order (docs/adr/0260 §5): a DXF reader draws a file's objects in its order.
        let mut drawn: Vec<&kentos_contracts::Entity> = input.entities.iter().collect();
        if drawn.iter().any(|e| e.base().look.order.is_some()) {
            drawn.sort_by_key(|e| e.base().look.order.unwrap_or(0));
        }
        places.model.reserve(drawn.len());
        for e in drawn {
            let from = w.out.s.len();
            w.entity(e);
            places.model.push((e.base().id, w.out.s.len() - from));
        }
        points |= w.points;
        w.extent
    };
    let mut paper_body = Out::default();
    for paper in &papers {
        let mut objects = paper.data.entities.clone();
        for e in &mut objects {
            units::entity(
                e,
                units::Scale {
                    mul: 1000.,
                    div: 1.,
                },
            );
        }
        {
            let mut w = Writer {
                out: &mut paper_body,
                uids: &input.uids,
                blocks: &mut blocks,
                records: &mut records,
                dimensions: &mut dimensions,
                anonymous: &mut anonymous,
                values: &no_values,
                decimals: input.length_decimals,
                grads: input.grads,
                handles: &mut handles,
                layers: &layers,
                report: &mut report,
                extent: None,
                points: false,
                owner: paper.record,
                paper: Some(&paper.data.name),
                defining: false,
                names: &names,
                defined: &defined,
                placing: &placing,
                styles: &style_names,
                per_metre: 1000.,
                ltypes: &mut ltypes,
                arrows: &mut arrows,
                pen: entities::Pen::default(),
                forms: input.annotations,
                ties: &ties,
                written: &mut written,
                wholes: &no_wholes,
                pictures: &input.pictures,
                attached: &mut attached,
                dictionary: None,
                link: None,
                embeds,
            };
            let mut lengths = Vec::with_capacity(objects.len());
            for e in &objects {
                let from = w.out.s.len();
                w.entity(e);
                lengths.push(w.out.s.len() - from);
            }
            places.layouts.push((paper.data.name.clone(), lengths));
        }
        // The overall paper editor is viewport 1. DWG does not persist DXF
        // viewport IDs; a real first record keeps model frames numbered >=2.
        let editor = kentos_contracts::CadViewport {
            locked: false,
            paper_clip_mm: Vec::new(),
            frame_plot: true,
            paper_center_mm: Vec2 {
                x: paper.data.width_mm / 2.,
                y: paper.data.height_mm / 2.,
            },
            width_mm: paper.data.width_mm,
            height_mm: paper.data.height_mm,
            view_center: Vec2 { x: 0., y: 0. },
            view_height: paper.data.height_mm / 1000.,
            twist: 0.,
            layers: Vec::new(),
        };
        layouts::viewport(
            &mut paper_body,
            &mut handles,
            paper,
            &editor,
            1,
            unit.per_metre(),
            (&viewport_plot, &viewport_no_plot),
            &[],
        );
        for (id, view) in paper.data.viewports.iter().enumerate() {
            let frozen = layers.frozen_in(view);
            let own = layouts::viewport(
                &mut paper_body,
                &mut handles,
                paper,
                view,
                id + 2,
                unit.per_metre(),
                (&viewport_plot, &viewport_no_plot),
                &frozen,
            );
            for l in &view.layers {
                if let (Some(t), None) = (l.line_type, &l.line_pattern) {
                    entities::ltype_handle(&mut ltypes, &mut handles, t);
                }
                overrides.push((own, l));
            }
        }
    }

    let overridden = layers.dictionaries(&overrides, &mut handles);
    let mut tables = Out::default();
    tables.section("TABLES");
    let (centre, height) = view(extent.as_ref());
    template::vport_table(&mut tables, centre, height);
    // Sizes on paper (line type patterns, point marks) in drawing units: metres at the plot scale, in the unit.
    let paper = scale * unit.per_metre();
    // The dimension styles' line types too (docs/adr/0205 §6).
    for s in &input.dimension_styles {
        for t in [s.dim_line_type, s.ext_line_type].into_iter().flatten() {
            entities::ltype_handle(&mut ltypes, &mut handles, t);
        }
    }
    let pattern_styles = layers.ltype_table(
        &mut tables,
        &mut handles,
        paper,
        &ltypes,
        &input.line_types,
        &input.text_styles,
        &mut report,
    );
    layers.layer_table(&mut tables, &mut handles, &overridden);
    // A style's paper mm in drawing units (docs/adr/0183 §7).
    let length = |mm: f64| mm / 1000.0 * paper;
    let mut shape_files = BTreeMap::new();
    for (_, reference) in &pattern_styles {
        if let layers::PatternStyle::Shape(file) = reference {
            shape_files
                .entry(file.to_lowercase())
                .or_insert_with(|| file.clone());
        }
    }
    let shape_files: Vec<_> = shape_files.into_values().collect();
    let style_handles = styles::style_table(
        &mut tables,
        &mut handles,
        &style_names,
        &input.text_styles,
        &shape_files,
        &length,
    );
    for (at, reference) in pattern_styles {
        let handle = match reference {
            layers::PatternStyle::Text(id) => style_handles.0.get(&id),
            layers::PatternStyle::Shape(file) => style_handles.1.get(&file.to_lowercase()),
        }
        .copied()
        .unwrap_or(template::STYLE);
        tables.resolve_handle(at, handle);
    }
    template::view_ucs(&mut tables, |out| {
        views::records(out, &mut handles, &input.views, unit.per_metre())
    });
    // A hatch's background is extended data of an application of its own (docs/adr/9382): registered only then.
    let backgrounds = input
        .entities
        .iter()
        .chain(input.blocks.iter().flat_map(|b| b.entities.iter()))
        .any(
            |e| matches!(e, kentos_contracts::Entity::Hatch(h) if h.base.look.background.is_some()),
        );
    // Which applications have data in the file beside KentOS's: registered only then (docs/adr/9503 the links).
    let apps: Vec<(u64, &str)> = [
        (backgrounds, super::xdata::HATCH_BACKGROUND_APP),
        (
            layers.list.iter().any(|l| l.transparency.is_some()),
            super::layer_data::TRANSPARENCY,
        ),
        (
            layers.list.iter().any(|l| l.description.is_some()),
            super::layer_data::DESCRIPTION,
        ),
        (attached.links(), super::links::APP),
    ]
    .into_iter()
    .filter(|(there, _)| *there)
    .map(|(_, name)| (handles.take(), name))
    .collect();
    template::appid_table(&mut tables, &apps);
    styles::dimstyle_table(
        &mut tables,
        &mut handles,
        &style_names,
        &input.dimension_styles,
        &length,
        unit.per_metre(),
        &ltypes,
        // A project text style by its name: its STYLE record's handle and its face's capital share (docs/adr/8046 §3).
        &|name: &str| {
            let t = input
                .text_styles
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(name))?;
            let handle = style_handles.0.get(&t.id).copied()?;
            let record = style_names
                .text_named(&input.text_styles, name)
                .unwrap_or("Standard");
            Some((handle, style_names.share(record)))
        },
    );
    template::block_record_table(&mut tables, &records, &papers);
    tables.str(0, "ENDSEC");

    let own = own.map(|o| super::own::write(o, &mut handles));

    let clip_frame = attached.clip_frame();
    if attached.clip_frames_differ() {
        report.note(
            "Kırpma çerçevesi",
            "DXF kırpma çerçevelerini çizimin bütünü için gösterir ya da gizler; biri görünür olduğundan başka programlar hepsini gösterir",
            0,
        );
    }
    if attached.frames_differ() {
        report.note(
            "Maske çerçevesi",
            "DXF maske çerçevelerini çizimin bütünü için gösterir ya da gizler; biri görünür olduğundan başka programlar hepsini gösterir",
            0,
        );
    }
    let classes = attached.classes();
    let (attached_entries, mut attached) = attached.finish(template::ROOT, unit);
    viewport_layers::write(
        &mut attached,
        &mut handles,
        &layers,
        &overridden,
        &overrides,
    );

    let by_id: HashMap<kentos_contracts::EntityId, Vec<u64>> = if input.groups.is_empty() {
        HashMap::new()
    } else {
        written
            .into_iter()
            .filter_map(|(id, handles)| Some((*input.uids.get(&id)?, handles)))
            .collect()
    };
    let groups = super::groups::write(&input.groups, &by_id, &mut || handles.take());

    // The header is written last: it holds the next free handle.
    let mut out = Out::default();
    header(
        &mut out,
        &Header {
            seed: handles.next,
            extent: extent.as_ref(),
            decimals: input.length_decimals,
            grads: input.grads,
            point_size: points.then_some(1.5 * paper / 1000.0),
            insunits: units::insunits_of(unit),
            ltscale: input.line_type_scale.unwrap_or(1.0),
            attributes: input.attribute_display.unwrap_or_default(),
            upright_linetypes: input.line_types.iter().flat_map(|p| &p.elements).any(|e| {
                e.text.as_ref().is_some_and(|t| t.place.upright)
                    || e.shape
                        .as_ref()
                        .is_some_and(|s| s.place.upright && layers::shape_number(s).is_some())
            }),
            clip_frame,
            clayer: input
                .active_layer
                .as_deref()
                .and_then(|id| layers.name_of(id))
                .unwrap_or("0"),
        },
    );
    template::classes(&mut out, &classes);
    out.s.push_str(&tables.s);
    template::blocks(&mut out, &blocks.s, &papers);
    out.section("ENTITIES");
    out.s.push_str(&body.s);
    out.s.push_str(&paper_body.s);
    out.str(0, "ENDSEC");
    let mut table_styles = Out::default();
    table_style_objects::write(
        &mut table_styles,
        &input.table_styles,
        &style_names,
        &input.text_styles,
        paper,
        &mut report,
    );
    template::objects(
        &mut out,
        &papers,
        &table_styles.s,
        &table_style_objects::entries(&input.table_styles, &style_names),
        own.as_ref()
            .map(|(dictionary, objects)| (*dictionary, objects.as_str())),
        (&attached_entries, &attached.s),
        (&groups.0, &groups.1),
    );
    out.str(0, "EOF");
    (out.s.into_bytes(), report.export())
}

/// An object on an EK-4 layer has its hatches on that layer's "-T" (the 2026 Dijital Hazırlama Yönetmeliği's EK-4
/// 4.14.5; docs/adr/8008): MM-DUVA-TUGLA's brick hatch on MM-DUVA-TUGLA-T, a layer the file gets beside it (the
/// drawing's Tarama look). Objects on other layers keep their hatches with them, as before.
fn hatches_aside(
    out: &mut DxfWriteInput,
    e: &kentos_contracts::Entity,
    mut pieces: Vec<kentos_contracts::Entity>,
) -> Vec<kentos_contracts::Entity> {
    if !pieces
        .iter()
        .any(|p| matches!(p, kentos_contracts::Entity::Hatch(_)))
    {
        return pieces;
    }
    let Some(layer) = out.layers.iter().find(|l| l.id == e.base().layer_id) else {
        return pieces;
    };
    if !kentos_contracts::is_ek4_layer(&layer.name) || layer.name.ends_with("-T") {
        return pieces;
    }
    let name = kentos_contracts::ek4_hatch_layer(&layer.name);
    let id = name.to_ascii_lowercase();
    if !out.layers.iter().any(|l| l.id == id) {
        let aside = DxfWriteLayer {
            id: id.clone(),
            name,
            color: "#8C9AAA".into(),
            line_weight: 0.13,
            ..layer.clone()
        };
        out.layers.push(aside);
    }
    for p in &mut pieces {
        if matches!(p, kentos_contracts::Entity::Hatch(_)) {
            p.base_mut().layer_id = id.clone();
        }
    }
    pieces
}

/// An object with a tadilat durumu has its pieces on its layer's state layer (docs/adr/8039 §4;
/// `kentos_contracts::ek4_state_layer`): a wall to be removed on MM-DUVA-TUGLA-IPTAL, drawn dashed (Mimarlar Odası's iptal
/// technique), its hatch on MM-DUVA-TUGLA-IPTAL-T; a new door on MM-KAPI-GENEL-ILAVE. The layers the file gets beside
/// their layers, as renovation drawings' layers are; freezing *-IPTAL shows the state after the works. The object with
/// KentOS's data stays on its own layer, so it reads back where it was. `hatches_aside` has put the hatches on "-T".
fn renovation_aside(
    out: &mut DxfWriteInput,
    phase: Option<kentos_contracts::ArchPhase>,
    e: &kentos_contracts::Entity,
    mut pieces: Vec<kentos_contracts::Entity>,
) -> Vec<kentos_contracts::Entity> {
    let Some(phase) = phase else {
        return pieces;
    };
    let Some(layer) = out
        .layers
        .iter()
        .find(|l| l.id == e.base().layer_id)
        .cloned()
    else {
        return pieces;
    };
    // An object with no lines of its own (a passage, a gap in its wall) makes no layer.
    if pieces.is_empty() {
        return pieces;
    }
    let hatch_id = kentos_contracts::ek4_hatch_layer(&layer.name).to_ascii_lowercase();
    let hatch = out
        .layers
        .iter()
        .find(|l| l.id == hatch_id && pieces.iter().any(|p| p.base().layer_id == hatch_id))
        .cloned();
    // The piece's layer: its object's, or its object's "-T"; the state layer of each, made once.
    let aside = |from: &kentos_contracts::DxfWriteLayer, out: &mut DxfWriteInput| {
        let name = kentos_contracts::ek4_state_layer(&from.name, phase);
        let id = name.to_ascii_lowercase();
        if !out.layers.iter().any(|l| l.id == id) {
            let mut made = kentos_contracts::DxfWriteLayer {
                id: id.clone(),
                name,
                ..from.clone()
            };
            if phase == kentos_contracts::ArchPhase::Demolish {
                made.line_type = kentos_contracts::LineType::Dashed;
                made.line_pattern = None;
            }
            out.layers.push(made);
        }
        id
    };
    let own = aside(&layer, out);
    let hatched = hatch.as_ref().map(|h| {
        // The state's hatch layer: the state layer's "-T" (EK-4 4.14.5 after the state).
        let name = kentos_contracts::ek4_hatch_layer(&kentos_contracts::ek4_state_layer(
            &layer.name,
            phase,
        ));
        let id = name.to_ascii_lowercase();
        if !out.layers.iter().any(|l| l.id == id) {
            out.layers.push(kentos_contracts::DxfWriteLayer {
                id: id.clone(),
                name,
                ..h.clone()
            });
        }
        (h.id.clone(), id)
    });
    for p in &mut pieces {
        let at = p.base().layer_id.clone();
        if at == layer.id {
            p.base_mut().layer_id = own.clone();
        } else if let Some((from, to)) = &hatched
            && at == *from
        {
            p.base_mut().layer_id = to.clone();
        }
    }
    pieces
}

/// The objects and definitions to write in a local project's unit: every
/// coordinate and length scaled, the rest as it is.
/// `input` with every wall as its plain pieces at the input's detail and scale, said in the report; none without walls.
/// With KentOS's data (`annotations.metadata`, docs/adr/0347 §2) each architectural object stays and its pieces go in
/// `wholes` by its id: the writer draws them in an anonymous block whose INSERT carries the object.
fn plain_walls(
    input: &DxfWriteInput,
    report: &mut Report,
) -> Option<(DxfWriteInput, entities::Wholes)> {
    let walls = input
        .entities
        .iter()
        .filter(|e| matches!(e, kentos_contracts::Entity::Wall(_)))
        .count();
    let openings = input
        .entities
        .iter()
        .filter(|e| matches!(e, kentos_contracts::Entity::Opening(_)))
        .count();
    let spaces = input
        .entities
        .iter()
        .filter(|e| matches!(e, kentos_contracts::Entity::Space(_)))
        .count();
    let elements = input
        .entities
        .iter()
        .filter(|e| crate::arch_elements::core_of(e).is_some())
        .count();
    let separators = input
        .entities
        .iter()
        .filter(|e| {
            matches!(e,
        kentos_contracts::Entity::Polyline(p) if p.space_separator.is_some())
        })
        .count();
    let slabs = input
        .entities
        .iter()
        .filter(|e| matches!(e, kentos_contracts::Entity::Slab(_)))
        .count();
    if walls == 0 && openings == 0 && spaces == 0 && elements == 0 && separators == 0 && slabs == 0
    {
        return None;
    }
    let scale = if input.scale.is_finite() && input.scale > 0.0 {
        input.scale
    } else {
        100.0
    };
    let detail = input
        .wall_detail
        .unwrap_or_else(|| kentos_contracts::WallDetail::at_scale(scale));
    let view = kentos_geometry_core::geom::wall::View {
        detail: crate::walls::detail(detail),
        scale,
        cut: input
            .cut_height
            .unwrap_or(kentos_contracts::PLAN_CUT_HEIGHT),
        // A DXF line keeps its object's own weight (docs/adr/8013): a plot style gives a reader its weight by scale.
        pens: 1.0,
    };
    let mut out = input.clone();
    out.entities = Vec::with_capacity(input.entities.len() + walls * 6);
    let mut left = 0;
    // Each object's tadilat durumu (docs/adr/8039 §4): its own, an opening's else its wall's.
    let by_id: std::collections::HashMap<u32, &kentos_contracts::Entity> =
        input.entities.iter().map(|e| (e.base().id, e)).collect();
    let by_uid: std::collections::HashMap<String, &kentos_contracts::Entity> = input
        .uids
        .iter()
        .filter_map(|(id, u)| by_id.get(id).map(|e| (u.to_text(), *e)))
        .collect();
    let state_of = |e: &kentos_contracts::Entity| e.phase(|u| by_uid.get(u).copied());
    // The spaces a tag names: their tag is their label (docs/adr/0344's 27 October addendum).
    let tagged: std::collections::HashSet<String> = input
        .entities
        .iter()
        .filter_map(|e| match e {
            kentos_contracts::Entity::Tag(t) => Some(t.tag.of.clone()),
            _ => None,
        })
        .collect();
    let mut stated = 0u32;
    let keep = input.annotations.metadata;
    let mut wholes = entities::Wholes::new();
    let mut put = |out: &mut DxfWriteInput,
                   e: &kentos_contracts::Entity,
                   pieces: Vec<kentos_contracts::Entity>| {
        if keep {
            out.entities.push(e.clone());
            let uid = input.uids.get(&e.base().id).map(|u| u.to_text());
            wholes.insert(e.base().id, (uid, pieces));
        } else {
            out.entities.extend(pieces);
        }
    };
    // Joined as the drawing shows them (docs/adr/0340 §5).
    let plain = crate::walls::plain_joined(&input.entities, view, |id| {
        input.uids.get(&id).map(|u| u.to_text())
    });
    for (e, pieces) in input.entities.iter().zip(plain) {
        match (e, pieces) {
            (
                kentos_contracts::Entity::Wall(_)
                | kentos_contracts::Entity::Opening(_)
                | kentos_contracts::Entity::Column(_),
                Some(pieces),
            ) => {
                let pieces = hatches_aside(&mut out, e, pieces);
                let state = state_of(e);
                stated += u32::from(state.is_some());
                let pieces = renovation_aside(&mut out, state, e, pieces);
                put(&mut out, e, pieces)
            }
            (kentos_contracts::Entity::Wall(_), None) => left += 1,
            // Keep the explicit role in the architectural whole; the anonymous
            // block's plain analytic path carries the same visible linework.
            (kentos_contracts::Entity::Polyline(p), _) if p.space_separator.is_some() => {
                let mut plain = p.clone();
                plain.space_separator = None;
                let state = state_of(e);
                stated += u32::from(state.is_some());
                let pieces = renovation_aside(
                    &mut out,
                    state,
                    e,
                    vec![kentos_contracts::Entity::Polyline(plain)],
                );
                put(&mut out, e, pieces);
            }
            // A space as the drawing shows it (docs/adr/0342, 8046 §1): its rings, a void's cross and its label's text
            // (number, name, area), a tagged space's label its tag.
            (kentos_contracts::Entity::Space(s), _) => {
                let label = input
                    .uids
                    .get(&s.base.id)
                    .is_none_or(|u| !tagged.contains(&u.to_text()));
                let pieces = crate::spaces::space_pieces_in(s, view, label);
                let state = state_of(e);
                stated += u32::from(state.is_some());
                let pieces = renovation_aside(&mut out, state, e, pieces);
                put(&mut out, e, pieces);
            }
            // A slab's rings and its edge's lines (docs/adr/0722 §6).
            (kentos_contracts::Entity::Slab(s), _) => {
                let state = state_of(e);
                stated += u32::from(state.is_some());
                let pieces =
                    renovation_aside(&mut out, state, e, crate::spaces::slab_pieces_in(s, view));
                put(&mut out, e, pieces)
            }
            // A grid's, column's, stair's or ramp's pieces (docs/adr/0343 §5).
            (e, _) if crate::arch_elements::core_of(e).is_some() => {
                let pieces = crate::arch_elements::plain_pieces_in(e, view).unwrap_or_default();
                let pieces = hatches_aside(&mut out, e, pieces);
                let state = state_of(e);
                stated += u32::from(state.is_some());
                let pieces = renovation_aside(&mut out, state, e, pieces);
                put(&mut out, e, pieces);
            }
            _ => out.entities.push(e.clone()),
        }
    }
    if stated > 0 {
        report.note_n(
            "Tadilat durumu",
            "tadilat durumu olan nesnelerin çizgileri katmanlarının durum katmanına yazıldı (…-MEVCUT, -IPTAL kesikli, -ILAVE, -GECICI; taramaları onların -T'sine)",
            0,
            stated,
        );
    }
    if keep {
        if left > 0 {
            report.skip(
                "Duvar",
                "çizilemeyen duvar (yayı duvarın genişliğinden dar) yazılmadı",
                0,
            );
        }
        return Some((out, wholes));
    }
    if separators > 0 {
        report.note_n("Mahal ayırıcı",
            "KentOS verisi kapalı: ayırıcılar analitik çoklu çizgi olarak yazıldı; mahal ayırıcı rolü, kat ve tadilat durumu geri okunmaz",
            0, u32::try_from(separators).unwrap_or(u32::MAX));
    }
    if elements > 0 {
        report.note_n(
            "Mimari nesne",
            "DXF'te KentOS'un aksı, kolonu, merdiveni, rampası, etiketi ve görünüm işareti yoktur: çizimlerinin çizgileri, daireleri, yazıları ve taramaları olarak yazıldı; etiketlerin ve işaretlerin bağları, ölçüleri ve aks bağları taşınmaz, geri okunmaz",
            0,
            u32::try_from(elements).unwrap_or(u32::MAX),
        );
    }
    if spaces > 0 {
        report.note_n(
            "Mahal",
            "DXF'te KentOS'un mahali yoktur: mahaller sınırlarının kapalı çoklu çizgileri, boşluğun çaprazı ve etiketsiz mahalin yazısı (numara, ad, alan) olarak yazıldı; ölçme yöntemleri ve kaplamaları taşınmaz, mahal olarak geri okunmaz",
            0,
            u32::try_from(spaces).unwrap_or(u32::MAX),
        );
    }
    if slabs > 0 {
        report.note_n(
            "Döşeme",
            "DXF'te KentOS'un döşemesi yoktur: döşemeler halkalarının kapalı çoklu çizgileri ve kenarlarının (korkuluk, parapet) çizgileri olarak yazıldı; türleri, kalınlıkları, kata göre kotları, malzemeleri ve metraj seçimi taşınmaz, döşeme olarak geri okunmaz",
            0,
            u32::try_from(slabs).unwrap_or(u32::MAX),
        );
    }
    if openings > 0 {
        report.note_n(
            "Açıklık",
            "DXF'te KentOS'un açıklığı yoktur: kapılar, pencereler ve boşluklar simgelerinin çizgileri ve yayları olarak yazıldı, duvarlar onların yerinde açık; türleri, numaraları ve yükseklikleri taşınmaz, açıklık olarak geri okunmaz",
            0,
            u32::try_from(openings).unwrap_or(u32::MAX),
        );
    }
    if walls > 0 {
        report.note_n(
            "Duvar",
            &format!(
                "DXF'te KentOS'un duvarı yoktur: duvarlar {} ayrıntıda, birleşimleriyle çizgiler ve taramalar olarak yazıldı; stilleri, bileşenleri, katları, yükseklikleri ve birleşimleri taşınmaz, duvar olarak geri okunmaz",
                detail.label().to_lowercase()
            ),
            0,
            u32::try_from(walls - left).unwrap_or(u32::MAX),
        );
    }
    if left > 0 {
        report.skip(
            "Duvar",
            "çizilemeyen duvar (yayı duvarın genişliğinden dar) yazılmadı",
            0,
        );
    }
    Some((out, wholes))
}

fn in_unit(input: &DxfWriteInput, to: units::Scale) -> DxfWriteInput {
    let mut scaled = input.clone();
    for e in &mut scaled.entities {
        units::entity(e, to);
        // A clipping and moved attributes are in the block's coordinates, which scale as its own objects do.
        details(e, to);
    }
    for e in scaled.layouts.iter_mut().flat_map(|l| &mut l.entities) {
        details(e, to);
    }
    for b in &mut scaled.blocks {
        units::block(b, to);
        for e in &mut b.entities {
            details(e, to);
        }
    }
    scaled
}

/// What an insert keeps in its block's coordinates (its clipping's boundary, its moved attributes) in the file's unit.
fn details(e: &mut kentos_contracts::Entity, to: units::Scale) {
    if let kentos_contracts::Entity::Insert(i) = e {
        kentos_contracts::units::scale_insert_details(i, to);
    }
}
