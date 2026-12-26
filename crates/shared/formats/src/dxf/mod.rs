//! ASCII DXF: the reader (HEADER, TABLES, BLOCKS, ENTITIES; everything else
//! is passed over) and the writer (`writer`). The drawing's code page
//! decides how strings decode; blocks are exploded into their objects with
//! the full insertion transform (nested, arrays); objects in paper space
//! and kinds the model cannot hold are counted and reported, never a reason
//! to stop. Heights are kept where the model has a place for them
//! (docs/adr/0142): a POINT's Z, a LINE's two, a 3D POLYLINE's at each vertex,
//! and a LWPOLYLINE's or 2D POLYLINE's elevation at every vertex (blocks give
//! them their insert's Z too); a Z of 0 is no elevation, as in any 2D
//! drawing, unless KentOS's data says it is one. The Z of a SPLINE, a
//! 3DFACE, a HATCH and the like is dropped. Units are reported and converted
//! according to explicit read options: native imports honour declared units;
//! the low-level `unit: None` mode explicitly keeps raw metres.
//! KentOS's own extended data (`xdata`) gives back
//! what a KentOS export could not say in DXF.

pub mod aci;
mod block_units;
pub(crate) mod capitals;
mod clips;
mod diagnostics;
mod dimension;
mod dimension_foreign;
mod emit;
mod entity;
mod groups;
mod hatch;
mod justify;
pub mod keep;
mod layer_data;
mod layouts;
mod leaders;
mod lexer;
mod links;
mod ordering;
pub mod own;
pub mod polyline_policy;
pub mod preflight;
mod raster;
mod spatial;
mod viewport_layers;
pub use polyline_policy::write_checked;
mod strings;
mod styles;
mod table_styles;
pub mod trace;
mod writer;
pub mod xdata;

/// The application whose data on an anonymous block's record names the block it is a copy of.
const COPY_OF: &str = "AcDbBlockRepBTag";

/// A dimension laid out as the drawing shows it (its measured value, prefix
/// and unit): the desktop's DXF export gives each dimension without its own
/// text the value it shows, as the web does with the same function.
pub use dimension::layout as dimension_layout;
pub use writer::{Named, Places, WriteInput, input_from_json, write, write_saved, write_with};

/// Current export keeps a dimension's measured geometry, but does not encode its object association.
/// Shared by the writer's loss report and the desktop's pre-export disclosure.
pub const DIMENSION_REFERENCE_LOSS: &str = "Ölçünün mevcut değeri ve çizimi korunur; ölçülen nesneye bağlı güncellenme ilişkisi aktarılmaz. Yeniden açıldığında geometri değişirse ölçü kendiliğinden izlemez. İlişkiyi Kaydet'in yazdığı DWG ve DXF dosyaları korur.";

use kentos_contracts::ImportDecisionTopic as Topic;
use std::collections::{BTreeMap, HashMap, HashSet};

use kentos_contracts::{
    BlockUnit, ClipFrame, DxfReadOptions, ImportLayer, ImportResult, LineType, UnitDecision,
    UnitSource,
};

use crate::num::{parse_int, parse_real};
use crate::report::Report;
use crate::text::Encoding;
use crate::units::{self, Scale};
use crate::watch::{Quiet, STOPPED, Watch};
use emit::{Block, Ctx, Emitter, Library, Out};
use entity::P3;
use lexer::{Lexer, Pair};
use strings::Decoder;

/// Objects read at most, unless the caller says otherwise.
const DEFAULT_LIMIT: usize = 1_000_000;
/// Objects visited while blocks are exploded, per object the limit allows:
/// nested inserts multiply, and a block whose content is all left out
/// (paper space, attribute definitions) would otherwise be walked without end.
const VISITS_PER_OBJECT: u64 = 8;

/// The z component of a normalised extrusion (±1 for the common planes).
pub(crate) fn extrusion_z(n: P3) -> f64 {
    let l = kentos_num::hypot3(n[0], n[1], n[2]);
    if l > 0.0 { n[2] / l } else { 1.0 }
}

/// A layer from the LAYER table.
struct LayerDef {
    name: String,
    color: String,
    visible: bool,
    locked: bool,
    line_type: LineType,
    /// The table's pattern it draws with (docs/adr/0313 §6).
    pattern: Option<String>,
    line_weight: Option<f64>,
    /// Frozen in new viewports: 70 bit 2 (docs/adr/9507 §7).
    viewport_frozen: bool,
    /// Its transparency and description, extended data of the format's own applications (docs/adr/9507 §7).
    transparency: Option<f64>,
    description: Option<String>,
    /// Printed: DXF's 290 (docs/adr/0260 §4); absent, printed.
    plot: bool,
    /// Frozen: 70 bit 1 (docs/adr/0311 §1); its eye is the colour's sign alone.
    frozen: bool,
    /// A reference's own layer (70 bit 16): the reference brings it when it is loaded.
    dependent: bool,
}

/// The product name of a DXF version.
fn version_name(v: &str) -> String {
    let name = match v {
        "AC1006" => "R10",
        "AC1009" => "R11/R12",
        "AC1012" => "R13",
        "AC1014" => "R14",
        "AC1015" => "2000",
        "AC1018" => "2004",
        "AC1021" => "2007",
        "AC1024" => "2010",
        "AC1027" => "2013",
        "AC1032" => "2018",
        _ => {
            return if v.is_empty() {
                "belirtilmemiş".to_string()
            } else {
                v.to_string()
            };
        }
    };
    format!("DXF {name} ({v})")
}

/// $INSUNITS as words.
fn units_name(u: i64) -> &'static str {
    match u {
        0 => "birimsiz",
        _ => crate::units::insunits(u).map_or("başka bir birim", |(_, name)| name),
    }
}

/// The unit the file's values are read in, the scale from them to metres
/// and what the report says of it (docs/adr/0257 §1, docs/adr/0165 §2):
///
/// - a unit chosen (`fileUnit`) is the values' unit, whatever the file says;
/// - an explicit known-length reference calibrates model values to metres;
/// - low-level raw mode (`unit` none) reads metres and reports other declarations;
/// - native callers always supply a project unit and honour declared units;
/// - a file that declares none, or a code no one defines, is not scaled: its
///   numbers are in the local project's unit (metres with a system), assumed.
///
/// `records` are the block records' units (BLOCK_RECORD's group 70, docs/adr/0257
/// §2): those other than the file's are listed; an insert's scale holds the
/// ratio. Definitions are normalised in their own units and insert factors
/// compensated, preserving the source drawing while making blocks reusable.
fn decide_units(
    declared: Option<i64>,
    opts: &DxfReadOptions,
    records: &[(String, i64)],
    report: &mut Report,
) -> (Scale, UnitDecision) {
    if let Some(u) = declared {
        report.fact("Birim ($INSUNITS)", units_name(u));
    }
    let known = declared.and_then(|u| units::insunits(u).map(|(s, name)| (u, s, name)));
    let (used, scale, name, source, assumed) = if let Some((reference, factor)) = opts
        .scale_reference
        .and_then(|r| r.factor().map(|f| (r, f)))
    {
        let code = kentos_contracts::FileUnit::ALL
            .into_iter()
            .find(|u| units::insunits(u.code()).is_some_and(|(s, _)| s.factor() == factor))
            .map_or(0, |u| u.code());
        report.decide(Topic::Unit, "unit_scale_reference", "Ölçek doğrulaması", &format!("Dosyadaki {} birim = {} m; kaynak uzunlukları ×{factor} ile metreye çevrildi. Blokların kendi fiziksel birimi korunur.",reference.source_length,reference.real_length), 0);
        (
            code,
            units::insunits(code).map_or(
                Scale {
                    mul: factor,
                    div: 1.,
                },
                |(s, _)| s,
            ),
            if code == 0 {
                "özel ölçü"
            } else {
                units_name(code)
            },
            UnitSource::Chosen,
            false,
        )
    } else {
        match (opts.file_unit, opts.unit) {
            (Some(chosen), project) => {
                let code = chosen.code();
                let (scale, name) = units::insunits(code).unwrap_or((Scale::ONE, "metre"));
                let said = match known {
                    Some((u, _, declared_name)) if u != code => Some(format!(
                        "dosya {declared_name} bildiriyor; değerler seçilen birimde, {name} okundu"
                    )),
                    Some(_) => None,
                    None => Some(format!(
                        "dosya birim bildirmiyor; değerler seçilen birimde, {name} okundu"
                    )),
                };
                // A local project in the chosen unit itself has nothing more to say.
                let declared_other = matches!(known, Some((u, _, _)) if u != code);
                match said.filter(|_| {
                    project.is_none_or(|p| units::insunits_of(p) != code) || known.is_some()
                }) {
                    Some(said) => {
                        let code = if declared_other {
                            "unit_chosen_over_declared"
                        } else {
                            "unit_chosen_undeclared"
                        };
                        report.decide(Topic::Unit, code, "Birim", &said, 0);
                    }
                    None => report.decide_quiet(
                        Topic::Unit,
                        "unit_chosen",
                        "Birim",
                        &format!("değerler seçilen birimde, {name} okundu"),
                        0,
                    ),
                }
                (code, scale, name, UnitSource::Chosen, false)
            }
            (None, None) => {
                if let Some(u) = declared.filter(|u| *u != 0 && *u != 6) {
                    report.decide(
                    Topic::Unit,
                    "unit_declared_not_scaled",
                    "Birim",
                    &format!("dosya birimini {} olarak bildiriyor; koordinatlar ölçeklenmeden alındı (metre sayıldı)", units_name(u)),
                    0,
                );
                } else {
                    let why = if declared == Some(6) {
                        "dosya metre bildiriyor"
                    } else {
                        "dosya birim bildirmiyor"
                    };
                    report.decide_quiet(
                        Topic::Unit,
                        "unit_metres",
                        "Birim",
                        &format!("{why}; koordinatlar metre sayıldı"),
                        0,
                    );
                }
                (6, Scale::ONE, "metre", UnitSource::Metres, known.is_none())
            }
            (None, Some(project)) => {
                let own = units::name_of(project);
                match known {
                    Some((u, scale, name)) => {
                        if name != own {
                            report.decide(
                            Topic::Unit,
                            "unit_converted",
                            "Birim",
                            &format!("dosya {name} biriminde; değerler çizimin birimine, {own}ye çevrildi"),
                            0,
                        );
                        } else {
                            report.decide_quiet(
                            Topic::Unit,
                            "unit_declared_same",
                            "Birim",
                            &format!("dosya {name} biriminde; çizimin birimiyle aynı, değerler çevrilmeden alındı"),
                            0,
                        );
                        }
                        (u, scale, name, UnitSource::Declared, false)
                    }
                    None => {
                        let why = match declared {
                            Some(0) | None => "dosya birim bildirmiyor".to_owned(),
                            Some(u) => format!("dosyanın bildirdiği birim ({u}) tanınmıyor"),
                        };
                        report.decide(
                            Topic::Unit,
                            "unit_assumed_project",
                            "Birim",
                            &format!("{why}; değerler çizimin biriminde ({own}) sayıldı"),
                            0,
                        );
                        (
                            units::insunits_of(project),
                            units::from_unit(project),
                            own,
                            UnitSource::Project,
                            true,
                        )
                    }
                }
            }
        }
    };
    // the format's own blocks (model and paper space, a dimension's or a table's) are in the drawing's unit.
    let file = declared.unwrap_or(0);
    let blocks: Vec<BlockUnit> = records
        .iter()
        .filter(|(name, code)| *code != 0 && *code != file && !name.starts_with('*'))
        .map(|(name, code)| BlockUnit {
            name: name.clone(),
            code: *code,
        })
        .collect();
    if !blocks.is_empty() {
        let listed: Vec<String> = blocks
            .iter()
            .map(|b| format!("{} ({})", b.name, units_name(b.code)))
            .collect();
        report.decide(
            Topic::Block,
            "block_own_unit",
            "Blok birimi",
            &format!(
                "{}: blok kendi birimiyle metreye çevrildi; mevcut yerleştirmelerin boyu ölçek oranı düzeltilerek korundu",
                listed.join(", ")
            ),
            0,
        );
    }
    let decision = UnitDecision {
        scale_reference: opts.scale_reference,
        declared: declared.filter(|u| *u != 0),
        used,
        name: name.to_owned(),
        source,
        factor: scale.factor(),
        assumed,
        blocks,
    };
    (scale, decision)
}

/// An LTYPE record's pattern (docs/adr/0313 §6): each 49 an element, its 74 a text (2) or a shape (4) after it, its
/// 75 a shape's number, 340 its STYLE record's handle (`#2A`, its name taken once the table is read), 46 its size,
/// 50 its turn (74 bit 1 absolute), 44 and 45 its shift, 9 a text; lengths in the file's unit. None for ByBlock,
/// ByLayer, Continuous and a type without a gap.
fn ltype_pattern(
    groups: &[lexer::Pair<'_>],
    name: &str,
    dec: Decoder,
) -> Option<kentos_contracts::LineTypeDef> {
    use kentos_contracts::{PatternElement, PatternPlace, PatternShape, PatternText};
    if ["BYBLOCK", "BYLAYER", "CONTINUOUS"].contains(&name.to_uppercase().as_str()) {
        return None;
    }
    let description = groups
        .iter()
        .find(|x| x.code == 3)
        .map(|x| dec.string(x.value))
        .unwrap_or_default();
    struct Part {
        length: f64,
        flags: i64,
        shape: i64,
        style: Option<String>,
        place: PatternPlace,
        text: String,
    }
    let mut parts: Vec<Part> = Vec::new();
    for g in groups {
        let real = || parse_real(g.text()).unwrap_or(0.0);
        match (g.code, parts.last_mut()) {
            (49, _) => parts.push(Part {
                length: real(),
                flags: 0,
                shape: 0,
                style: None,
                place: PatternPlace {
                    scale: 1.0,
                    rotation: 0.0,
                    absolute: false,
                    upright: false,
                    x: 0.0,
                    y: 0.0,
                },
                text: String::new(),
            }),
            (74, Some(p)) => p.flags = parse_int(g.text()).unwrap_or(0),
            (75, Some(p)) => p.shape = parse_int(g.text()).unwrap_or(0),
            (340, Some(p)) => p.style = Some(format!("#{}", g.text().trim().to_uppercase())),
            (46, Some(p)) => p.place.scale = real(),
            // DXF angles are degrees; the codec converts its internal radians.
            (50, Some(p)) => p.place.rotation = real(),
            (44, Some(p)) => p.place.x = real(),
            (45, Some(p)) => p.place.y = real(),
            (9, Some(p)) => p.text = dec.string(g.value),
            _ => {}
        }
    }
    if !parts.iter().any(|p| p.length < 0.0) {
        return None;
    }
    let mut elements = Vec::new();
    for p in parts {
        elements.push(PatternElement {
            length: p.length,
            text: None,
            shape: None,
        });
        let mut place = p.place;
        place.absolute = p.flags & 1 != 0;
        place.upright = p.flags & 8 != 0;
        if !(place.scale.is_finite() && place.scale > 0.0) {
            place.scale = 1.0;
        }
        let style = p.style.unwrap_or_default();
        if p.flags & 2 != 0 {
            elements.push(PatternElement {
                length: 0.0,
                text: Some(PatternText {
                    text: p.text,
                    style,
                    place,
                }),
                shape: None,
            });
        } else if p.flags & 4 != 0 {
            elements.push(PatternElement {
                length: 0.0,
                text: None,
                shape: Some(PatternShape {
                    name: p.shape.to_string(),
                    file: style,
                    place,
                }),
            });
        }
    }
    // A drawing keeps up to 256 elements (docs/adr/1001 §2); a longer pattern is cut and the caller says so.
    elements.truncate(kentos_contracts::MAX_STORED_PATTERN_ELEMENTS);
    Some(kentos_contracts::LineTypeDef {
        name: name.to_owned(),
        description,
        elements,
        unit: kentos_contracts::PatternUnit::Drawing,
        source: Some("DXF".to_owned()),
    })
}

/// A line type from its LTYPE pattern (dash lengths: positive dash, negative gap, zero dot).
fn classify_pattern(elements: &[f64]) -> LineType {
    let dots = elements.contains(&0.0);
    let dashes = elements.iter().any(|&e| e > 0.0);
    match (dashes, dots) {
        (false, false) => LineType::Continuous,
        (true, true) => LineType::Dashdot,
        (false, true) => LineType::Dotted,
        (true, false) => LineType::Dashed,
    }
}

/// A line type from its name, where the LTYPE table does not say.
pub(crate) fn classify_name(name: &str) -> LineType {
    let n = name.to_uppercase();
    if n.contains("DASHDOT")
        || n.contains("CENTER")
        || n.contains("PHANTOM")
        || n.contains("DIVIDE")
    {
        LineType::Dashdot
    } else if n.contains("DOT") {
        LineType::Dotted
    } else if n.contains("DASH") || n.contains("HIDDEN") {
        LineType::Dashed
    } else {
        LineType::Continuous
    }
}

struct Reader<'a> {
    lex: Lexer<'a>,
    dec: Decoder,
    version: String,
    codepage: String,
    units: Option<i64>,
    /// $LTSCALE (docs/adr/0313 §6).
    ltscale: Option<f64>,
    /// $ATTMODE (docs/adr/9510).
    attributes: Option<i64>,
    /// $CLAYER: the active layer's name.
    clayer: Option<Vec<u8>>,
    /// How clipped inserts' frames show ($XCLIPFRAME, docs/adr/9503).
    clip_frame: ClipFrame,
    layers: Vec<LayerDef>,
    ltypes: HashMap<String, LineType>,
    lib: Library,
}

impl<'a> Reader<'a> {
    /// Takes groups up to the section's ENDSEC.
    fn skip_section(&mut self) -> Result<(), String> {
        while let Some(p) = self.lex.next()? {
            if p.is(0, "ENDSEC") {
                break;
            }
        }
        Ok(())
    }

    fn header(&mut self) -> Result<(), String> {
        let mut var = String::new();
        while let Some(p) = self.lex.next()? {
            match p.code {
                0 if p.is(0, "ENDSEC") => break,
                9 => var = p.text().to_uppercase(),
                1 if var == "$ACADVER" => self.version = p.text().to_uppercase(),
                3 if var == "$DWGCODEPAGE" => self.codepage = p.text().to_uppercase(),
                70 if var == "$INSUNITS" => self.units = parse_int(p.text()),
                40 if var == "$LTSCALE" => self.ltscale = parse_real(p.text()),
                70 if var == "$ATTMODE" => self.attributes = parse_int(p.text()),
                8 if var == "$CLAYER" => self.clayer = Some(p.value.to_vec()),
                // 0 hidden, 1 shown and plotted, 2 shown only (docs/adr/9503); 290 in a 2007 file.
                280 | 290 if var == "$XCLIPFRAME" => {
                    self.clip_frame = match parse_int(p.text()) {
                        Some(1) => ClipFrame::Plot,
                        Some(2) => ClipFrame::Show,
                        _ => ClipFrame::Hide,
                    };
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn tables(&mut self) -> Result<(), String> {
        while let Some(p) = self.lex.next()? {
            if p.code != 0 {
                continue;
            }
            let record = p.text().to_uppercase();
            if record == "ENDSEC" {
                break;
            }
            let groups = self.lex.until_zero()?;
            let g = |code: i32| groups.iter().find(|x| x.code == code);
            let name = || g(2).map(|x| self.dec.string(x.value)).unwrap_or_default();
            match record.as_str() {
                "LAYER" => {
                    let flags = g(70).and_then(|x| parse_int(x.text())).unwrap_or(0);
                    let aci_ = g(62).and_then(|x| parse_int(x.text())).unwrap_or(7);
                    let mut color = match g(420).and_then(|x| parse_int(x.text())) {
                        Some(rgb) => aci::true_color(rgb),
                        None => {
                            aci::color(u8::try_from(aci_.unsigned_abs().clamp(1, 255)).unwrap_or(7))
                        }
                    };
                    // KentOS data names the app's colour (a theme token) while the number is still what it names.
                    if let Some(app) = entity::xdata_of(&groups, self.dec).and_then(|m| m.color)
                        && aci::from_app(&app).0.read_back() == color
                    {
                        color = app;
                    }
                    let ltype = g(6).map(|x| self.dec.string(x.value)).unwrap_or_default();
                    let line_type = self
                        .ltypes
                        .get(&ltype.to_uppercase())
                        .copied()
                        .unwrap_or_else(|| classify_name(&ltype));
                    let weight = g(370)
                        .and_then(|x| parse_int(x.text()))
                        .filter(|&w| w >= 0)
                        .map(|w| w as f64 / 100.0);
                    // KentOS data keeps the exact weight while the number is still the one it rounds to.
                    let weight = entity::xdata_of(&groups, self.dec)
                        .and_then(|m| m.line_weight)
                        .filter(|w| Some(writer::rounded_weight(*w)) == weight)
                        .or(weight);
                    let (transparency, description) = layer_data::read(&groups, self.dec);
                    // A pattern of the table (docs/adr/0313 §6), by the name it has there.
                    let pattern = self
                        .lib
                        .patterns
                        .iter()
                        .find(|p| p.name.eq_ignore_ascii_case(&ltype))
                        .map(|p| p.name.clone());
                    let def = LayerDef {
                        name: name(),
                        color,
                        visible: aci_ >= 0,
                        frozen: flags & 1 != 0,
                        dependent: flags & 16 != 0,
                        locked: flags & 4 != 0,
                        line_type,
                        pattern,
                        line_weight: weight,
                        viewport_frozen: flags & 2 != 0,
                        transparency,
                        description,
                        plot: g(290).and_then(|x| parse_int(x.text())) != Some(0),
                    };
                    let key = def.name.to_uppercase();
                    self.lib.layer_colors.insert(key.clone(), def.color.clone());
                    self.lib.layer_line_types.insert(key.clone(), def.line_type);
                    if let Some(p) = &def.pattern {
                        self.lib.layer_patterns.insert(key.clone(), p.clone());
                    }
                    if let Some(w) = def.line_weight {
                        self.lib.layer_weights.insert(key.clone(), w);
                    }
                    self.lib.layer_names.insert(key, def.name.clone());
                    self.layers.push(def);
                }
                "LTYPE" => {
                    let elements: Vec<f64> = groups
                        .iter()
                        .filter(|x| x.code == 49)
                        .filter_map(|x| parse_real(x.text()))
                        .collect();
                    let n = name();
                    let t = if elements.is_empty() {
                        classify_name(&n)
                    } else {
                        classify_pattern(&elements)
                    };
                    self.ltypes.insert(n.to_uppercase(), t);
                    self.lib.ltypes.insert(n.to_uppercase(), t);
                    // Its pattern as the project keeps it (docs/adr/0313 §6): a type with a gap, not a built-in name.
                    if let Some(p) = ltype_pattern(&groups, &n, self.dec) {
                        let had = groups.iter().filter(|x| x.code == 49).count();
                        if had > p.elements.len() {
                            self.lib.cut_patterns.push((n.clone(), had));
                        }
                        self.lib.patterns.push(p);
                    }
                    // By its handle too: a DIMSTYLE names its lines' types so (docs/adr/0205 §6).
                    if let Some(h) = g(5).and_then(|x| u64::from_str_radix(x.text(), 16).ok()) {
                        self.lib.ltype_handles.insert(h, t);
                    }
                }
                "STYLE" => {
                    let h = g(40).and_then(|x| parse_real(x.text())).unwrap_or(0.0);
                    self.lib.style_heights.insert(name().to_uppercase(), h);
                    // The style itself (docs/adr/0183 §7), and its handle for a DIMSTYLE's DIMTXSTY.
                    if let Some(handle) = g(5).and_then(|x| u64::from_str_radix(x.text(), 16).ok())
                    {
                        self.lib.style_handles.insert(handle, name().to_uppercase());
                        if g(70).and_then(|x| parse_int(x.text())).unwrap_or(0) & 1 != 0
                            && let Some(file) = g(3)
                        {
                            self.lib
                                .shape_files
                                .insert(handle, self.dec.string(file.value));
                        }
                    }
                    self.lib.text_records.insert(
                        name().to_uppercase(),
                        styles::style_record(&groups, self.dec),
                    );
                }
                // A leader's arrow size and arrow block (docs/adr/0146 §8); the style itself (docs/adr/0183 §7).
                "DIMSTYLE" => {
                    let style = leaders::table_style(&groups);
                    self.lib.dim_styles.insert(name().to_uppercase(), style);
                    self.lib.dim_records.insert(
                        name().to_uppercase(),
                        (name(), styles::dim_record(&groups, self.dec)),
                    );
                }
                "BLOCK_RECORD" => {
                    if let Some(h) = g(5).and_then(|x| u64::from_str_radix(x.text(), 16).ok()) {
                        self.lib.block_records.insert(h, name());
                    }
                    // A dynamic block's copy names the block it was made of (docs/adr/9518).
                    if let Some(at) = groups
                        .iter()
                        .position(|p| p.code == 1001 && p.text().eq_ignore_ascii_case(COPY_OF))
                        && let Some(h) = groups[at + 1..]
                            .iter()
                            .take_while(|p| p.code != 1001)
                            .find(|p| p.code == 1005)
                            .and_then(|p| u64::from_str_radix(p.text(), 16).ok())
                    {
                        self.lib.copies.insert(name().to_uppercase(), h);
                    }
                    // The block's insertion unit (docs/adr/0257 §2).
                    if let Some(code) = g(70).and_then(|x| parse_int(x.text()))
                        && code != 0
                    {
                        self.lib.block_units.push((name(), code));
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Reads the entity whose type was just taken (with the VERTEX or ATTRIB entities that follow it).
    fn entity(
        &mut self,
        name: &str,
        line: u32,
    ) -> Result<Result<entity::Parsed, (String, u32)>, String> {
        let groups = self.lex.until_zero()?;
        let mut after: Vec<(u32, Vec<Pair<'a>>)> = Vec::new();
        let follows = name == "POLYLINE"
            || (name == "INSERT"
                && groups
                    .iter()
                    .any(|g| g.code == 66 && parse_int(g.text()) == Some(1)));
        if follows {
            while let Some(p) = self.lex.peek()? {
                if p.is(0, "VERTEX") || p.is(0, "ATTRIB") {
                    self.lex.next()?;
                    let g = self.lex.until_zero()?;
                    after.push((p.line, g));
                } else if p.is(0, "SEQEND") {
                    self.lex.next()?;
                    self.lex.until_zero()?;
                    break;
                } else {
                    break;
                }
            }
        }
        let fit_data = self.version.as_str() >= "AC1024";
        Ok(
            entity::parse(name, line, &groups, self.dec, after, fit_data)
                .map_err(|u| (u.reason, line)),
        )
    }

    fn blocks(&mut self, skipped: &mut Vec<(String, String, u32)>) -> Result<(), String> {
        while let Some(p) = self.lex.next()? {
            if p.code != 0 {
                continue;
            }
            if p.is(0, "ENDSEC") {
                break;
            }
            if !p.is(0, "BLOCK") {
                continue;
            }
            let head = self.lex.until_zero()?;
            let g = |code: i32| head.iter().find(|x| x.code == code);
            let name = g(2).map(|x| self.dec.string(x.value)).unwrap_or_default();
            let description = g(4).map(|x| self.dec.string(x.value)).unwrap_or_default();
            let coord = |code: i32| g(code).and_then(|x| parse_real(x.text())).unwrap_or(0.0);
            let flags = g(70).and_then(|x| parse_int(x.text())).unwrap_or(0);
            let base = [coord(10), coord(20), coord(30)];
            let mut entities = Vec::new();
            while let Some(q) = self.lex.peek()? {
                if q.code != 0 {
                    self.lex.next()?;
                    continue;
                }
                if q.is(0, "ENDBLK") {
                    self.lex.next()?;
                    self.lex.until_zero()?;
                    break;
                }
                if q.is(0, "ENDSEC") {
                    break;
                }
                self.lex.next()?;
                let kind = q.text().to_uppercase();
                match self.entity(&kind, q.line)? {
                    Ok(e) => entities.push(e),
                    Err((reason, line)) => skipped.push((kind, reason, line)),
                }
            }
            let key = name.to_uppercase();
            if !self.lib.blocks.contains_key(&key) {
                self.lib.order.push(key.clone());
            }
            self.lib.blocks.insert(
                key,
                Block {
                    name,
                    description,
                    base,
                    entities,
                    xref: flags & 4 != 0 && g(1).is_some_and(|p| !p.text().trim().is_empty()),
                    xref_path: g(1).map(|p| self.dec.string(p.value)).unwrap_or_default(),
                    overlay: flags & 8 != 0,
                },
            );
        }
        Ok(())
    }
}

/// The encoding of the drawing's strings: UTF-8 from DXF R2007 on or
/// when an older file's non-ASCII bytes are UTF-8 (some programs write it
/// whatever the version), else the declared code page (Turkish when none).
/// An ASCII-only file reads the same either way; the report then names the
/// declared code page, not UTF-8.
fn encoding(bytes: &[u8], version: &str, codepage: &str, out: &mut Out) -> Encoding {
    if version >= "AC1021" || (!bytes.is_ascii() && std::str::from_utf8(bytes).is_ok()) {
        return Encoding::Utf8;
    }
    match codepage {
        "UTF-8" | "UTF8" => Encoding::Utf8,
        "ANSI_1254" | "" => Encoding::Windows1254,
        "ANSI_1252" => Encoding::Windows1252,
        other => {
            out.report.note("Kod sayfası", &format!("{other} desteklenmiyor; yazılar Windows-1252 olarak okundu, Latin dışı harfler bozuk görünebilir"), 0);
            Encoding::Windows1252
        }
    }
}

/// Objects read between two looks at the watch.
const WATCH_EVERY: u32 = 2048;

/// Reads an ASCII DXF file.
pub fn read(bytes: &[u8], opts: &DxfReadOptions) -> Result<ImportResult, String> {
    read_watched(bytes, opts, &mut Quiet)
}

/// How many constraint groups a DXF holds: the objects named `ACDBASSOC2DCONSTRAINTGROUP` (docs/adr/0338 §4). Only an
/// object's record counts, the name on a line of its own after the group code 0: CLASSES declares the class by the same
/// name (group code 1) and its program name (group code 2) in files that hold no constraint at all.
fn constraint_groups(bytes: &[u8]) -> usize {
    const NAME: &[u8] = b"ACDBASSOC2DCONSTRAINTGROUP";
    // Only where an `A` stands: a large file is read once, byte by byte, without a window at every place.
    let mut count = 0;
    let mut i = 0;
    while let Some(k) = bytes[i..]
        .iter()
        .position(|b| b.eq_ignore_ascii_case(&b'A'))
    {
        let at = i + k;
        if bytes
            .get(at..at + NAME.len())
            .is_some_and(|w| w.eq_ignore_ascii_case(NAME))
            && record_at(bytes, at, NAME.len())
        {
            count += 1;
        }
        i = at + 1;
    }
    count
}

/// Whether the value at `at..at + len` is a record's type: a line of its own (but for spaces) after a line that says
/// the group code 0.
fn record_at(bytes: &[u8], at: usize, len: usize) -> bool {
    let blank = |b: &[u8]| b.iter().all(u8::is_ascii_whitespace);
    let start = bytes[..at]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |p| p + 1);
    let rest = &bytes[at + len..];
    let end = rest.iter().position(|&b| b == b'\n').unwrap_or(rest.len());
    if start == 0 || !blank(&bytes[start..at]) || !blank(&rest[..end]) {
        return false;
    }
    let code = &bytes[..start - 1];
    let from = code.iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    code[from..].trim_ascii() == b"0"
}

/// A count as the report writes it: digits in threes, a point between (“2.199.464”).
fn grouped(n: u64) -> String {
    kentos_num::text::thousands(n)
}

/// Reads an ASCII DXF file, telling `watch` how far it is (thousandths of
/// the file's bytes) and stopping when it says so (`Err(STOPPED)`).
pub fn read_watched(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
) -> Result<ImportResult, String> {
    read_checked_watched(bytes, opts, watch).map_err(|e| e.message)
}

pub fn read_checked(
    bytes: &[u8],
    opts: &DxfReadOptions,
) -> Result<ImportResult, preflight::ReadError> {
    read_checked_watched(bytes, opts, &mut Quiet)
}

/// One validation pass; parser errors and cancellation keep their structured code.
pub fn read_checked_watched(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
) -> Result<ImportResult, preflight::ReadError> {
    read_checked_watched_within(bytes, opts, watch, preflight::MAX_BYTES)
}

/// [`read_checked_watched`] with its own size limit: a DWG's in-memory bridge (kentos-dwg) is not a file a user chose
/// and is several times its DWG (a 32 MB DWG wrote 270 MB of DXF), so it has a larger one than a DXF file's.
pub fn read_checked_watched_within(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
    max_bytes: usize,
) -> Result<ImportResult, preflight::ReadError> {
    read_within(bytes, opts, watch, max_bytes, None)
}

fn read_within(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
    max_bytes: usize,
    trace: Option<&mut trace::Trace>,
) -> Result<ImportResult, preflight::ReadError> {
    if opts.scale_reference.is_some_and(|r| r.factor().is_none())
        || (opts.scale_reference.is_some() && opts.file_unit.is_some())
    {
        return Err(preflight::ReadError{code:"invalid_scale",message:"Ölçek doğrulamasında iki uzunluk da sıfırdan büyük ve sonlu olmalı; dosya birimi ile ölçü doğrulamasından yalnız birini seçin.".into()});
    }
    preflight::check_within(bytes, max_bytes, watch)?;
    let read = (|| {
        let mut result = match read_once(bytes, opts, watch, false, trace)? {
            Some(result) => result,
            None => {
                let opened = DxfReadOptions {
                    explode_blocks: true,
                    ..opts.clone()
                };
                read_once(bytes, &opened, watch, true, None)?
                    .ok_or_else(|| "Bloklar açılarak da okunamadı.".to_owned())?
            }
        };
        diagnostics::enrich(&mut result.report, bytes, watch)?;
        Ok(result)
    })();
    let result = read.map_err(|message: String| preflight::ReadError {
        code: if message == STOPPED {
            "cancelled"
        } else {
            "import_unreadable"
        },
        message,
    })?;
    if !opts.allow_polyline_loss
        && let Some(error) =
            polyline_policy::refusal(result.report.notes.iter().chain(&result.report.skipped))
    {
        return Err(error);
    }
    Ok(result)
}

/// [`read_checked_watched_within`] with the records behind the objects read (`keep`); no trace when the blocks nest
/// too deep to keep, since their objects are then not the file's.
pub fn read_traced(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
    max_bytes: usize,
) -> Result<(ImportResult, Option<trace::Trace>), preflight::ReadError> {
    let mut trace = trace::Trace::default();
    let result = read_within(bytes, opts, watch, max_bytes, Some(&mut trace))?;
    let whole = trace.model.len() == result.entities.len()
        && trace.blocks.len() == result.blocks.len()
        && trace.layouts.len() == result.layouts.len();
    Ok((result, whole.then_some(trace)))
}

/// One reading; none when the blocks nest too deep to keep (the caller reads
/// again with them opened). `deep`: this is that reading (said in the report).
fn read_once(
    bytes: &[u8],
    opts: &DxfReadOptions,
    watch: &mut dyn Watch,
    deep: bool,
    mut trace: Option<&mut trace::Trace>,
) -> Result<Option<ImportResult>, String> {
    let total = bytes.len().max(1) as u64;
    let mut ask = |pos: usize| watch.step((pos as u64).min(total) * 950 / total, 1000);
    if bytes.starts_with(b"AutoCAD Binary DXF") {
        return Err("Bu dosya ikili (binary) DXF. KentOS ASCII DXF okur: dosyayı çizim programında DXF olarak, “ASCII” seçeneğiyle kaydedip yeniden deneyin.".into());
    }
    if bytes.len() >= 6 && bytes.starts_with(b"AC1") && bytes[3..6].iter().all(u8::is_ascii_digit) {
        return Err("Bu bir DWG dosyası. DWG kapalı (tescilli) bir biçimdir ve KentOS okuyamaz; dosyayı çizim programında DXF olarak kaydedip onu açın.".into());
    }
    let limit = if opts.max_entities == 0 {
        DEFAULT_LIMIT
    } else {
        opts.max_entities as usize
    };
    let mut out = Out::new(limit, (limit as u64).saturating_mul(VISITS_PER_OBJECT));
    // Until the header says otherwise: UTF-8 when the bytes are, else Turkish Windows.
    let initial = encoding(bytes, "", "", &mut out);
    let mut rd = Reader {
        lex: Lexer::new(bytes),
        dec: Decoder { enc: initial },
        version: String::new(),
        codepage: String::new(),
        units: None,
        ltscale: None,
        attributes: None,
        clayer: None,
        clip_frame: ClipFrame::Hide,
        layers: Vec::new(),
        ltypes: HashMap::new(),
        lib: Library::default(),
    };
    let mut saw_section = false;
    let mut block_skips: Vec<(String, String, u32)> = Vec::new();
    // The ENTITIES section streams through the emitter; it needs the library, so it is read last (DXF order).
    let mut pending_entities = false;
    while let Some(p) = rd.lex.next()? {
        if p.code == 999 {
            continue;
        }
        if p.code != 0 {
            if !saw_section {
                return Err(format!(
                    "Satır {}: bu bir DXF dosyası değil (ilk grup “0 SECTION” olmalı).",
                    p.line
                ));
            }
            continue;
        }
        if p.is(0, "EOF") {
            break;
        }
        if !p.is(0, "SECTION") {
            if !saw_section {
                return Err(format!(
                    "Satır {}: bu bir DXF dosyası değil (ilk grup “0 SECTION” olmalı).",
                    p.line
                ));
            }
            continue;
        }
        saw_section = true;
        if !ask(rd.lex.position()) {
            return Err(STOPPED.into());
        }
        let Some(name) = rd.lex.next()? else { break };
        match name.text().to_uppercase().as_str() {
            "HEADER" => {
                rd.header()?;
                rd.dec = Decoder {
                    enc: encoding(bytes, &rd.version, &rd.codepage, &mut out),
                };
            }
            "TABLES" => rd.tables()?,
            "BLOCKS" => rd.blocks(&mut block_skips)?,
            "ENTITIES" => {
                pending_entities = true;
                break;
            }
            _ => rd.skip_section()?,
        }
    }
    if !saw_section {
        return Err("Dosyada DXF bölümü yok; bir ASCII DXF dosyası seçin.".into());
    }
    let objects = ordering::mapping(bytes, rd.dec)?;
    let order = objects.order;
    let mut lib = std::mem::take(&mut rd.lib);
    for block in lib.blocks.values_mut() {
        ordering::reorder(&mut block.entities, &order);
    }
    out.trace = trace.is_some().then(Default::default);
    let mut em = Emitter::new(&lib, out, opts.explode_blocks);
    // Asked again when the report is written: the values of the dimensions are compared in it (docs/adr/9517).
    let (scale, _) = decide_units(rd.units, opts, &lib.block_units, &mut Report::default());
    let file_units = styles::FileUnits {
        metres: scale.factor(),
        project: opts.unit.unwrap_or(kentos_contracts::DrawingUnit::M),
    };
    em.units = Some((file_units, rd.units.unwrap_or(0)));
    // Without WIPEOUTVARIABLES the frames show, the format's default (docs/adr/9227).
    em.wipeout_frames = objects.wipeout_frames.unwrap_or(true);
    em.images = objects.images;
    em.filters = objects.filters;
    em.clip_frame = rd.clip_frame;
    em.project_font = opts
        .drawing_font
        .unwrap_or(kentos_contracts::DrawingFont::Barlow);
    em.closed_lines = !opts.closed_polylines.is_area();
    for (kind, reason, line) in block_skips {
        em.out.report.skip(&kind, &reason, line);
    }
    // A pattern longer than a drawing keeps (docs/adr/1001 §2): cut, and said.
    for (name, had) in &lib.cut_patterns {
        em.out.report.note(
            "Çizgi tipi deseni",
            &format!(
                "“{name}” deseninin {had} öğesinden ilk {} öğesi alındı; geri kalanı çizilmez. Deseni kısaltın ya da bölün",
                kentos_contracts::MAX_STORED_PATTERN_ELEMENTS
            ),
            0,
        );
    }
    // The format's constraints (docs/adr/0338 §4): their objects are not read; the geometry comes as drawn.
    let groups = constraint_groups(bytes);
    if groups > 0 {
        em.out.report.note(
            "Kısıt",
            &format!(
                "dosyadaki {groups} kısıt grubu (ACDBASSOC2DCONSTRAINTGROUP) okunmadı; geometri kısıtsız alındı"
            ),
            0,
        );
    }
    if deep {
        em.out.report.decide(
            Topic::Block,
            "block_exploded_too_deep",
            "Blok",
            &format!(
                "bloklar {} düzeyden derin iç içe; bloklar patlatılarak alındı",
                kentos_contracts::MAX_BLOCK_DEPTH
            ),
            0,
        );
    }
    // Blocks kept as definitions, read before the drawing's objects place them (docs/adr/0144 §5).
    let mut defs = Vec::new();
    if !opts.explode_blocks {
        match em.define_blocks() {
            Some(d) => defs = d,
            None => return Ok(None),
        }
    }
    let model = Ctx::model();
    let mut buffered = Vec::new();
    let mut paper_entities = Vec::new();
    if pending_entities {
        let mut seen = 0u32;
        while let Some(p) = rd.lex.next()? {
            if p.code != 0 {
                continue;
            }
            if p.is(0, "ENDSEC") {
                break;
            }
            seen += 1;
            if seen.is_multiple_of(WATCH_EVERY) && !ask(rd.lex.position()) {
                return Err(STOPPED.into());
            }
            let kind = p.text().to_uppercase();
            match rd.entity(&kind, p.line)? {
                Ok(e) if e.common.paper => paper_entities.push(e),
                Ok(e) if !order.is_empty() => {
                    if buffered.len() >= limit {
                        return Err("Çizim sırası için nesne sınırı aşıldı; dosyayı bölün.".into());
                    }
                    buffered.push(e);
                }
                Ok(e) => em.emit(&e, &model),
                Err((reason, line)) => em.out.report.skip(&kind, &reason, line),
            }
        }
    }
    if !order.is_empty() {
        ordering::reorder(&mut buffered, &order);
        for e in &buffered {
            em.emit(e, &model);
        }
    }
    em.notes_done();
    em.merge_holes();
    // After the holes: the associative hatches are tied to their objects by place (docs/adr/0333 §2).
    em.tie_hatches();
    // And the architectural objects' references to each other (docs/adr/0347 §2).
    em.tie_arch();
    let blocks = if opts.explode_blocks {
        Vec::new()
    } else {
        em.keep_used(defs)
    };
    let lent = std::mem::take(&mut em.lent);
    if let (Some(to), Some(marks)) = (trace.as_deref_mut(), em.out.trace.take()) {
        *to = marks.finish(&mut em.out.entities, &blocks);
    }
    let (mut text_used, dim_used, project_font) = (
        std::mem::take(&mut em.text_used),
        std::mem::take(&mut em.dim_used),
        em.project_font,
    );
    // A linetype can be the only user of a STYLE. Keep its original font,
    // fixed height, width factor and slant even when no TEXT was imported.
    for text in lib
        .patterns
        .iter()
        .flat_map(|p| &p.elements)
        .filter_map(|e| e.text.as_ref())
    {
        let key = text
            .style
            .strip_prefix('#')
            .and_then(|h| u64::from_str_radix(h, 16).ok())
            .and_then(|h| lib.style_handles.get(&h))
            .cloned()
            .unwrap_or_else(|| text.style.to_uppercase());
        if !text_used.contains(&key) {
            text_used.push(key);
        }
    }
    // A dimension style's text style (DIMTXSTY, docs/adr/1023) is kept with it, Standard aside: the value is written
    // in that style (an SHX style's embedded font draws it).
    for key in &dim_used {
        if let Some(key) = lib
            .dim_records
            .get(key)
            .and_then(|(_, v)| v.dimtxsty)
            .and_then(|h| lib.style_handles.get(&h))
            .filter(|k| {
                lib.text_records
                    .get(*k)
                    .is_some_and(|r| !styles::is_standard(&r.name))
            })
            && !text_used.contains(key)
        {
            text_used.push(key.clone());
        }
    }
    let mut out = em.out;
    // Layers the objects landed on: the table's (in its order), then any it lacked. A drawing opened as it is keeps the
    // table's empty layers too (docs/adr/9507 §1); a reference's own come with the reference.
    let mut layers: Vec<ImportLayer> = Vec::new();
    let mut listed: HashSet<String> = HashSet::new();
    for l in &rd.layers {
        let count = out.per_layer.get(&l.name).copied();
        if let Some(count) = count.or((opts.empty_layers && !l.dependent).then_some(0)) {
            listed.insert(l.name.clone());
            layers.push(ImportLayer {
                line_pattern: l.pattern.clone(),
                name: l.name.clone(),
                color: l.color.clone(),
                visible: l.visible,
                locked: l.locked,
                line_type: l.line_type,
                line_weight: l.line_weight,
                viewport_frozen: l.viewport_frozen.then_some(true),
                transparency: l.transparency,
                description: l.description.clone(),
                plot: (!l.plot).then_some(false),
                frozen: l.frozen.then_some(true),
                count,
                kinds: BTreeMap::new(),
                bounds: None,
                fields: Vec::new(),
            });
        }
    }
    let mut extra: Vec<(&String, &u32)> = out
        .per_layer
        .iter()
        .filter(|(n, _)| !listed.contains(*n))
        .collect();
    extra.sort();
    // What came of the layers (docs/adr/1010): those the table lists with nothing on them stay out, those the objects
    // name and the table lacks come with the defaults.
    let unused: Vec<&str> = rd
        .layers
        .iter()
        .filter(|l| !listed.contains(&l.name))
        .map(|l| l.name.as_str())
        .collect();
    if !unused.is_empty() {
        let shown: Vec<&str> = unused.iter().copied().take(10).collect();
        let more = if unused.len() > shown.len() {
            format!(" ve {} katman daha", unused.len() - shown.len())
        } else {
            String::new()
        };
        out.report.decide_quiet(
            Topic::Layer,
            "layer_unused_left_out",
            "Katman",
            &format!(
                "{} katmanda nesne yok; alınmadı: {}{more}",
                unused.len(),
                shown.join(", ")
            ),
            0,
        );
    }
    for (name, _) in &extra {
        out.report.decide_quiet(
            Topic::Layer,
            "layer_missing_created",
            name,
            "katman tablosunda yok; nesneleri için varsayılan görünüşle (mürekkep rengi, sürekli, görünür) oluşturuldu",
            0,
        );
    }
    for l in rd.layers.iter().filter(|l| listed.contains(&l.name)) {
        let mut said = Vec::new();
        if !l.visible {
            said.push("kapalı");
        }
        if l.frozen {
            said.push("dondurulmuş");
        }
        if l.locked {
            said.push("kilitli");
        }
        if !l.plot {
            said.push("basılmaz");
        }
        if !said.is_empty() {
            out.report.decide_quiet(
                Topic::Layer,
                "layer_state_kept",
                &l.name,
                &format!("katman {} olarak alındı, durumu korundu", said.join(", ")),
                0,
            );
        }
    }
    let active_layer = rd.clayer.as_deref().and_then(|name| {
        let name = rd.dec.string(name);
        layers
            .iter()
            .find(|l| l.name.to_uppercase() == name.trim().to_uppercase())
            .map(|l| l.name.clone())
    });
    for (name, &count) in extra {
        layers.push(ImportLayer {
            line_pattern: None,
            frozen: None,
            plot: None,
            name: name.clone(),
            color: "ink".to_string(),
            visible: true,
            locked: false,
            line_type: LineType::Continuous,
            line_weight: None,
            viewport_frozen: None,
            transparency: None,
            description: None,
            count,
            kinds: BTreeMap::new(),
            bounds: None,
            fields: Vec::new(),
        });
    }
    if out.truncated > 0 {
        // As many as were left out (docs/adr/9211): a 657 MB city plan DXF holds 3.2 M objects and opens with its first
        // million.
        out.report.skip_n(
            "Nesne sınırı",
            &format!(
                "ilk {} nesne alındı, kalan {} nesne alınmadı (dosyayı katmanlara bölün)",
                grouped(limit as u64),
                grouped(u64::from(out.truncated))
            ),
            0,
            out.truncated,
        );
    }
    if out.exhausted {
        out.report.skip(
            "Blok (INSERT)",
            &format!("iç içe bloklar {} nesneden fazlasını dolaştırdı; kalan eklemeler açılmadı (blokları çizim programında patlatıp ya da dosyayı bölüp yeniden kaydedin)", out.visit_limit),
            0,
        );
    }
    if !ask(bytes.len()) {
        return Err(STOPPED.into());
    }
    out.report.fact("Sürüm", version_name(&rd.version));
    out.report.fact("Karakter kodlaması", rd.dec.enc.label());
    let (scale, unit) = decide_units(rd.units, opts, &lib.block_units, &mut out.report);
    let mut blocks = blocks;
    // Each block's unit (docs/adr/0315 §4): its record's insertion unit, else the file's when the file says one.
    for b in &mut blocks {
        let code = lib
            .block_units
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(&b.name))
            .map(|(_, c)| *c)
            .or((!unit.assumed).then_some(unit.used));
        use kentos_contracts::BlockUnits as B;
        b.units = match code {
            Some(1) => Some(B::In),
            Some(2) => Some(B::Ft),
            Some(4) => Some(B::Mm),
            Some(5) => Some(B::Cm),
            Some(6) => Some(B::M),
            _ => None,
        };
    }
    block_units::normalize(&mut out.entities, &mut blocks, scale, &lib.block_units);
    let block_names = blocks
        .iter()
        .map(|b| (b.id, b.name.as_str()))
        .collect::<std::collections::HashMap<_, _>>();
    let mut reuse_scales = std::collections::BTreeMap::new();
    for entity in &out.entities {
        if let kentos_contracts::Entity::Insert(i) = entity {
            let sx = i.scale.abs();
            let sy = i.y_scale.unwrap_or(i.scale).abs();
            if let Some(name) = block_names.get(&i.block)
                && !lent.contains(&i.block)
                && (!(0.5..=2.).contains(&sx) || !(0.5..=2.).contains(&sy))
            {
                reuse_scales.entry((*name).to_owned()).or_insert((sx, sy));
            }
        }
    }
    if !reuse_scales.is_empty() {
        let samples = reuse_scales
            .iter()
            .take(5)
            .map(|(name, (x, y))| format!("{name}: X ×{x:.6}, Y ×{y:.6}"))
            .collect::<Vec<_>>()
            .join("; ");
        out.report.decide(Topic::Block, "block_insert_scale_differs", "Blok ölçeği",&format!("Mevcut blok örnekleri tanımlarından farklı boyutta: {samples}. Yeni blok ölçek 1 ile tanımın fiziksel boyutunda eklenir. Bu fark beklenmiyorsa dosya birimini veya bilinen gerçek uzunluğu denetleyin."), 0);
    }

    if !scale.is_one()
        && let Some(b) = &mut out.bounds
    {
        units::bounds(b, scale);
    }
    // The styles the objects follow (docs/adr/0183 §7): their sizes paper mm at the project's scale.
    let plot = opts
        .scale
        .filter(|s| s.is_finite() && *s > 0.0)
        .unwrap_or(1000.0);
    let metres = |x: f64| scale.apply(x);
    // The table styles (docs/adr/1128 §4), and the text styles their cell styles name, kept with them.
    // A cell style's height is its capitals' in its text style's face (docs/adr/8046 §3).
    let share = |name: &str| {
        let key = if name.trim().is_empty() {
            "STANDARD".to_owned()
        } else {
            name.trim().to_uppercase()
        };
        lib.text_records
            .get(&key)
            .and_then(styles::StyleRecord::capitals)
    };
    let tables = table_styles::read(bytes, rd.dec, &metres, plot, &share, &mut out.report)?;
    for key in &tables.text_styles {
        if lib
            .text_records
            .get(key)
            .is_some_and(|r| !styles::is_standard(&r.name))
            && !text_used.contains(key)
        {
            text_used.push(key.clone());
        }
    }
    let mut text_styles = Vec::new();
    for (i, key) in text_used.iter().enumerate() {
        let Some(r) = lib.text_records.get(key) else {
            continue;
        };
        let (style, unmapped) = styles::text_style(
            r,
            format!("dxf-text-{}", i + 1),
            project_font,
            &metres,
            plot,
        );
        if let Some(face) = unmapped {
            out.report.note(
                "Yazı stili (STYLE)",
                &format!(
                    "“{}” stilinin yazı tipi “{face}” KentOS'ta yok; projenin yazı tipiyle alındı",
                    r.name
                ),
                0,
            );
        }
        text_styles.push(style);
    }
    let mut dimension_styles = Vec::new();
    for (i, key) in dim_used.iter().enumerate() {
        let Some((name, vars)) = lib.dim_records.get(key) else {
            continue;
        };
        let record = vars
            .dimtxsty
            .and_then(|h| lib.style_handles.get(&h))
            .and_then(|n| lib.text_records.get(n))
            .filter(|r| !styles::is_standard(&r.name));
        let text_style = record.map(|r| r.name.clone());
        let font = record.and_then(|r| {
            r.kentos.as_ref().map(|k| k.font).or_else(|| {
                styles::family_of(r.family.as_deref().unwrap_or(&r.file))
                    .or_else(|| styles::family_of(&r.file))
            })
        });
        let (style, said) = styles::dimension_style(
            vars,
            format!("dxf-dim-{}", i + 1),
            name,
            &lib.block_records,
            &lib.ltype_handles,
            font,
            &metres,
            file_units,
            plot,
            styles::dim_share(vars, &lib.style_handles, &lib.text_records),
        );
        let style = kentos_contracts::DimensionStyleDef {
            text_style,
            ..style
        };
        if let Some(block) = said.arrow {
            out.report.note(
                "Ölçü stili (DIMSTYLE)",
                &format!("“{name}” stilinin ok bloğu “{block}” KentOS'ta yok; dolu ok alındı"),
                0,
            );
        }
        if let Some(f) = said.lfac {
            out.report.note(
                "Ölçü stili (DIMSTYLE)",
                &format!("“{name}” stilinin ölçü çarpanı (DIMLFAC) {f}; KentOS milimetre, santimetre, metre, inç ve ayak yazar, bu stille çizilenin değeri projenin birimindedir"),
                0,
            );
        }
        dimension_styles.push(style);
    }
    // The table's patterns (docs/adr/0313 §6): lengths in the project's unit, a complex element's style its name.
    let per = opts
        .unit
        .unwrap_or(kentos_contracts::DrawingUnit::M)
        .per_metre();
    let to_project = |x: f64| metres(x) * per;
    let line_types: Vec<kentos_contracts::LineTypeDef> = lib
        .patterns
        .iter()
        .map(|t| {
            let mut t = t.clone();
            for e in &mut t.elements {
                e.length = to_project(e.length);
                if let Some(text) = &mut e.text {
                    if let Some(key) = text
                        .style
                        .strip_prefix('#')
                        .and_then(|h| u64::from_str_radix(h, 16).ok())
                        .and_then(|h| lib.style_handles.get(&h))
                    {
                        text.style = key.clone();
                    }
                    // With a fixed STYLE height S multiplies that height;
                    // otherwise S itself is a drawing length.
                    if !lib
                        .style_heights
                        .get(&text.style.to_uppercase())
                        .is_some_and(|h| *h > 0.)
                    {
                        text.place.scale = to_project(text.place.scale);
                    }
                    text.place.x = to_project(text.place.x);
                    text.place.y = to_project(text.place.y);
                } else if let Some(shape) = &mut e.shape {
                    if let Some(file) = shape
                        .file
                        .strip_prefix('#')
                        .and_then(|h| u64::from_str_radix(h, 16).ok())
                        .and_then(|h| lib.shape_files.get(&h))
                    {
                        shape.file = file.clone();
                    }
                    shape.place.scale = to_project(shape.place.scale);
                    shape.place.x = to_project(shape.place.x);
                    shape.place.y = to_project(shape.place.y);
                }
            }
            t
        })
        .collect();
    let groups = groups::read(bytes, rd.dec, &out.handles, &mut out.report)?;
    let mut source_handles = vec![None; out.entities.len()];
    for (handle, index) in &out.handles {
        if let Some(slot) = source_handles.get_mut(*index) {
            *slot = Some(format!("{handle:X}"));
        }
    }
    let layouts = layouts::read(
        bytes,
        &lib,
        paper_entities,
        rd.dec,
        opts,
        scale,
        &mut out.report,
        watch,
        trace,
    )?;
    let mut result = ImportResult {
        source_handles,
        layouts,
        attribute_display: rd
            .attributes
            .and_then(kentos_contracts::AttributeDisplay::from_mode)
            .filter(|d| *d != kentos_contracts::AttributeDisplay::Normal),
        line_type_scale: rd
            .ltscale
            .filter(|s| s.is_finite() && *s > 0.0 && *s != 1.0),
        line_types,
        entities: out.entities,
        layers,
        active_layer,
        report: out.report.import(),
        bounds: out.bounds,
        declared_crs: None,
        view: None,
        blocks,
        text_styles,
        dimension_styles,
        table_styles: tables.styles,
        groups,
        unit: Some(unit),
    };
    crate::import::summarise_cad(&mut result);
    Ok(Some(result))
}
