//! The drawing's layers as DXF layers. KentOS layers live in a tree and
//! their names may repeat in different groups; DXF layers are flat, their
//! names ignore case and exclude a few characters. Each layer keeps its
//! own name when it can; a name that repeats takes its groups in front
//! ("Kadastro - Sınır"), a character DXF refuses becomes "_", and every
//! change is reported. Line types are written with their dashes sized for
//! paper at the plot scale; line weights as DXF's nearest weight.

use std::collections::{HashMap, HashSet};

use kentos_contracts::{DxfWriteLayer, LineType};

use super::super::aci::{self, DxfColor};
use super::super::layer_data;
use super::super::xdata::{self, Meta};
use super::Out;
use super::template::{self, LAYER_TABLE, LAYER_ZERO, LTYPE_TABLE, MATERIAL, PLOT_STYLE};
use crate::report::Report;

/// Characters DXF refuses in a symbol name.
pub(super) use kentos_contracts::layer_name::REFUSED;

/// A dashed line type: DXF name, description and pattern in paper millimetres
/// (positive dash, negative gap, zero a dot).
struct Dashes {
    name: &'static str,
    description: &'static str,
    mm: &'static [f64],
}

fn dashes(t: LineType) -> Option<Dashes> {
    match t {
        LineType::Continuous => None,
        LineType::Dashed => Some(Dashes {
            name: "DASHED",
            description: "Kesikli __ __ __",
            mm: &[2.5, -1.25],
        }),
        LineType::Dashdot => Some(Dashes {
            name: "DASHDOT",
            description: "Noktalı kesik __ . __ .",
            mm: &[4.0, -1.0, 0.0, -1.0],
        }),
        LineType::Dotted => Some(Dashes {
            name: "DOT",
            description: "Noktalı . . . .",
            mm: &[0.0, -1.0],
        }),
    }
}

pub(super) fn ltype_name(t: LineType) -> &'static str {
    dashes(t).map_or("Continuous", |d| d.name)
}

pub(super) enum PatternStyle {
    Text(String),
    Shape(String),
}
pub(super) fn shape_number(shape: &kentos_contracts::PatternShape) -> Option<u16> {
    shape
        .name
        .strip_prefix('#')
        .unwrap_or(&shape.name)
        .parse()
        .ok()
        .filter(|n| *n > 0 && !shape.file.is_empty())
}
enum Complex<'a> {
    Text(&'a kentos_contracts::PatternText),
    Shape(&'a kentos_contracts::PatternShape, u16),
}

/// A project line type's LTYPE record (docs/adr/0313 §6): its elements' lengths in drawing units (a paper pattern's
/// millimetres at the plot scale); text attached to the element before it, referencing its own STYLE;
/// numeric SHX shapes reference an anonymous shape STYLE; unresolved names are
/// omitted with an explicit loss note.
#[allow(clippy::too_many_arguments)]
fn pattern_record(
    out: &mut Out,
    handle: u64,
    p: &kentos_contracts::LineTypeDef,
    name: &str,
    scale: f64,
    styles: &[kentos_contracts::TextStyleDef],
    report: &mut crate::report::Report,
) -> Vec<(usize, PatternStyle)> {
    let mut references = Vec::new();
    let length = |l: f64| match p.unit {
        kentos_contracts::PatternUnit::Paper => l * scale / 1000.0,
        kentos_contracts::PatternUnit::Drawing => l,
    };
    // Each drawn element with the complex one that follows it.
    let mut parts: Vec<(f64, Option<Complex<'_>>)> = Vec::new();
    for e in &p.elements {
        if let Some(t) = &e.text {
            match parts.last_mut() {
                Some(last) if last.1.is_none() => last.1 = Some(Complex::Text(t)),
                _ => parts.push((0.0, Some(Complex::Text(t)))),
            }
        } else if let Some(shape) = &e.shape {
            if let Some(number) = shape_number(shape) {
                let complex = Some(Complex::Shape(shape, number));
                match parts.last_mut() {
                    Some(last) if last.1.is_none() => last.1 = complex,
                    _ => parts.push((0., complex)),
                }
                continue;
            }
            report.note(
                "Çizgi tipi",
                &format!(
                    "“{}”: SHX şekli yazılmadı (DXF şekli yalnız dosyasının numarasıyla tutar)",
                    p.name
                ),
                0,
            );
        } else {
            parts.push((length(e.length), None));
        }
    }
    template::record(out, "LTYPE", handle, LTYPE_TABLE, "AcDbLinetypeTableRecord");
    out.str(2, name);
    out.int(70, 0);
    out.str(3, &p.description);
    out.int(72, 65);
    out.int(73, parts.len() as i64);
    out.real(40, parts.iter().map(|(l, _)| l.abs()).sum());
    for (l, text) in parts {
        out.real(49, l);
        match text {
            None => out.int(74, 0),
            Some(Complex::Shape(shape, number)) => {
                let place = &shape.place;
                out.int(
                    74,
                    4 | i64::from(place.absolute) | (i64::from(place.upright) << 3),
                );
                out.int(75, i64::from(number));
                references.push((
                    out.forward_handle(340),
                    PatternStyle::Shape(shape.file.clone()),
                ));
                out.real(46, length(place.scale));
                out.real(50, place.rotation);
                out.real(44, length(place.x));
                out.real(45, length(place.y));
                report.note("SHX kaynağı",&format!("“{}” şekil dosyası CAD çiziminin yanında bulunmalıdır; dosyayı çizimle birlikte iletin.",shape.file),0);
            }
            Some(Complex::Text(t)) => {
                let place = &t.place;
                out.int(
                    74,
                    2 | i64::from(place.absolute) | (i64::from(place.upright) << 3),
                );
                out.int(75, 0);
                let style = styles
                    .iter()
                    .find(|s| s.name.eq_ignore_ascii_case(&t.style));
                if let Some(style) = style {
                    references.push((
                        out.forward_handle(340),
                        PatternStyle::Text(style.id.clone()),
                    ));
                } else {
                    out.handle(340, template::STYLE);
                    if !t.style.eq_ignore_ascii_case("STANDARD") {
                        report.note("Çizgi tipi", &format!("“{}”: “{}” yazı stili bulunamadı; DXF metni Standard stiline bağlandı.", p.name, t.style), 0);
                    }
                }
                let fixed = style.is_some_and(|s| s.height.is_some_and(|h| h > 0.));
                out.real(
                    46,
                    if fixed {
                        place.scale
                    } else {
                        length(place.scale)
                    },
                );
                out.real(50, place.rotation);
                out.real(44, length(place.x));
                out.real(45, length(place.y));
                out.str(9, &t.text);
            }
        }
    }
    references
}

/// The DXF weight nearest to `mm`, and whether it differs (the shared rule, docs/adr/9369).
pub(super) fn line_weight(mm: f64) -> (i64, bool) {
    kentos_contracts::line_weights::dxf_nearest(mm)
        .map_or((-3, true), |(w, differs)| (i64::from(w), differs))
}

/// A name DXF accepts: refused and control characters as "_", no outer spaces, at most 255 characters.
pub(in crate::dxf) fn valid_name(name: &str) -> String {
    let s: String = name
        .trim()
        .chars()
        .map(|c| {
            if c.is_control() || REFUSED.contains(&c) {
                '_'
            } else {
                c
            }
        })
        .take(255)
        .collect();
    if s.is_empty() {
        "Katman".to_string()
    } else {
        s
    }
}

pub(super) fn key(name: &str) -> String {
    name.to_uppercase()
}

pub(super) struct Layer {
    pub name: String,
    pub color: DxfColor,
    /// The app's colour when DXF does not read back as it (kept in KENTOS data).
    pub app_color: Option<String>,
    pub visible: bool,
    pub locked: bool,
    pub line_type: LineType,
    /// The project line type it draws with, by its DXF name (docs/adr/0313 §6).
    pub pattern: Option<String>,
    pub weight: i64,
    /// Printed (DXF's 290; docs/adr/0260 §4).
    pub plot: bool,
    /// Frozen (70 bit 1; docs/adr/0311 §1).
    pub frozen: bool,
    /// Frozen in new viewports (70 bit 2), its transparency and description (docs/adr/9507 §7).
    pub viewport_frozen: bool,
    pub transparency: Option<f64>,
    pub description: Option<String>,
    /// The exact weight when its 370 rounds it (kept in KENTOS data).
    pub app_weight: Option<f64>,
}

pub(super) struct Layers {
    pub list: Vec<Layer>,
    by_id: HashMap<String, usize>,
    /// The layer written as DXF layer "0", if the drawing has one of that name.
    zero: Option<usize>,
    /// The records' handles, given before the table when a viewport names a layer (docs/adr/9507 §8).
    numbers: Vec<u64>,
    /// The LTYPE records' handles by their names (`key`), once the table is written.
    pub ltypes: HashMap<String, u64>,
}

impl Layers {
    pub fn new(input: &[DxfWriteLayer], report: &mut Report) -> Layers {
        let bases: Vec<String> = input.iter().map(|l| valid_name(&l.name)).collect();
        let mut repeats: HashMap<String, usize> = HashMap::new();
        for b in &bases {
            *repeats.entry(key(b)).or_insert(0) += 1;
        }
        let mut taken: HashSet<String> = HashSet::new();
        let mut list = Vec::with_capacity(input.len());
        let mut by_id = HashMap::new();
        let mut zero = None;
        for (i, l) in input.iter().enumerate() {
            let base = &bases[i];
            let unique = repeats.get(&key(base)).copied().unwrap_or(0) == 1;
            let name = if (unique || base == "0") && !taken.contains(&key(base)) {
                base.clone()
            } else {
                // The groups in front, innermost first, until the name is free; then a number.
                let mut name = base.clone();
                let mut found = false;
                for g in l.path.iter().rev() {
                    name = format!("{} - {name}", valid_name(g));
                    if !taken.contains(&key(&name)) && !repeats.contains_key(&key(&name)) {
                        found = true;
                        break;
                    }
                }
                if !found {
                    let stem = name.clone();
                    let mut k = 2;
                    while taken.contains(&key(&name)) || repeats.contains_key(&key(&name)) {
                        name = format!("{stem} ({k})");
                        k += 1;
                    }
                }
                name
            };
            if name != l.name {
                let path: Vec<&str> = l
                    .path
                    .iter()
                    .map(String::as_str)
                    .chain([l.name.as_str()])
                    .collect();
                let mut why: Vec<&str> = Vec::new();
                if l.name
                    .chars()
                    .any(|c| c.is_control() || REFUSED.contains(&c))
                {
                    why.push("DXF'in kabul etmediği karakterler “_” oldu");
                }
                if l.name.trim() != l.name
                    || l.name.trim().is_empty()
                    || l.name.trim().chars().count() > 255
                {
                    why.push("boşlukları ya da uzunluğu düzeltildi");
                }
                if name != *base {
                    why.push("aynı adlı başka bir katman var; DXF katmanları ağaçsızdır ve adları büyük/küçük harf ayırmaz");
                }
                report.note(
                    "Katman adı",
                    &format!(
                        "“{}” katmanı “{name}” adıyla yazıldı ({})",
                        path.join(" / "),
                        why.join("; ")
                    ),
                    0,
                );
            }
            taken.insert(key(&name));
            if name == "0" && zero.is_none() {
                zero = Some(list.len());
            }
            let (color, note) = aci::from_app(&l.color);
            if let Some(n) = note {
                report.note("Katman rengi", &format!("“{name}”: {n}"), 0);
            }
            let (weight, moved) = if l.line_weight_default {
                (-3, false)
            } else {
                line_weight(l.line_weight)
            };
            if moved {
                report.note(
                    "Çizgi kalınlığı",
                    &format!(
                        "“{name}”: {} mm, DXF'in en yakın kalınlığı {} mm olarak yazıldı",
                        l.line_weight,
                        weight as f64 / 100.0
                    ),
                    0,
                );
            }
            by_id.entry(l.id.clone()).or_insert(list.len());
            list.push(Layer {
                app_color: (color.read_back() != l.color).then(|| l.color.clone()),
                name,
                color,
                visible: l.visible,
                locked: l.locked,
                line_type: l.line_type,
                pattern: l.line_pattern.as_deref().map(valid_name),
                weight,
                plot: l.plot != Some(false),
                frozen: l.frozen == Some(true),
                viewport_frozen: l.viewport_frozen == Some(true),
                transparency: l.transparency.filter(|t| *t > 0.0),
                description: l.description.clone(),
                app_weight: moved.then_some(l.line_weight),
            });
        }
        Layers {
            list,
            by_id,
            zero,
            numbers: Vec::new(),
            ltypes: HashMap::new(),
        }
    }

    /// Gives every layer its record's handle now.
    pub fn number(&mut self, handles: &mut super::Handles) {
        self.numbers = (0..self.list.len())
            .map(|i| {
                if Some(i) == self.zero {
                    LAYER_ZERO
                } else {
                    handles.take()
                }
            })
            .collect();
    }

    /// The handles of the layers a viewport freezes, in the table's order, each once.
    pub fn frozen_in(&self, view: &kentos_contracts::CadViewport) -> Vec<u64> {
        let mut at: Vec<usize> = view
            .layers
            .iter()
            .filter(|l| l.frozen)
            .filter_map(|l| self.by_id.get(&l.layer).copied())
            .collect();
        at.sort_unstable();
        at.dedup();
        at.iter()
            .filter_map(|i| self.numbers.get(*i).copied())
            .collect()
    }

    /// The layers with a look of their own in some viewport: each its place in the list and the handle of the
    /// dictionary that keeps it.
    pub fn dictionaries(
        &self,
        overrides: &[(u64, &kentos_contracts::CadViewportLayer)],
        handles: &mut super::Handles,
    ) -> Vec<(usize, u64)> {
        let mut at: Vec<usize> = overrides
            .iter()
            .filter(|(_, o)| super::viewport_layers::has_look(o))
            .filter_map(|(_, o)| self.by_id.get(&o.layer).copied())
            .collect();
        at.sort_unstable();
        at.dedup();
        at.into_iter().map(|i| (i, handles.take())).collect()
    }

    /// A layer's place in the list.
    pub fn place_of(&self, id: &str) -> Option<usize> {
        self.by_id.get(id).copied()
    }

    /// The handle of the layer at `at`, when the layers were numbered.
    pub fn number_of(&self, at: usize) -> Option<u64> {
        self.numbers.get(at).copied()
    }

    /// The DXF layer name of an object's `layerId`; None when the drawing has no such layer.
    pub fn name_of(&self, id: &str) -> Option<&str> {
        self.by_id.get(id).map(|&i| self.list[i].name.as_str())
    }

    /// The colour a layer's objects take by layer.
    pub fn colour_of(&self, id: &str) -> Option<DxfColor> {
        self.by_id.get(id).map(|&i| self.list[i].color)
    }

    /// LTYPE: the built-in three and the dashed ones the layers use, sized
    /// for paper at `scale`, then those only dimensions' lines take; `given`
    /// the records given a handle before (docs/adr/0205 §6).
    #[allow(clippy::too_many_arguments)]
    pub fn ltype_table(
        &mut self,
        out: &mut Out,
        handles: &mut super::Handles,
        scale: f64,
        given: &[(LineType, u64)],
        patterns: &[kentos_contracts::LineTypeDef],
        styles: &[kentos_contracts::TextStyleDef],
        report: &mut crate::report::Report,
    ) -> Vec<(usize, PatternStyle)> {
        let mut references = Vec::new();
        let names: Vec<String> = patterns.iter().map(|p| valid_name(&p.name)).collect();
        let taken = |n: &str| names.iter().any(|x| x.eq_ignore_ascii_case(n));
        let mut used: Vec<LineType> = Vec::new();
        for l in &self.list {
            if dashes(l.line_type).is_some() && !used.contains(&l.line_type) {
                used.push(l.line_type);
            }
        }
        for (t, _) in given {
            if dashes(*t).is_some() && !used.contains(t) {
                used.push(*t);
            }
        }
        // A project type of a built-in's name is that one (docs/adr/0313 §6).
        used.retain(|t| !taken(ltype_name(*t)));
        template::table(out, "LTYPE", LTYPE_TABLE, 3 + used.len() + patterns.len());
        template::builtin_ltypes(out);
        for (p, name) in patterns.iter().zip(&names) {
            let handle = handles.take();
            self.ltypes.insert(key(name), handle);
            references.extend(pattern_record(out, handle, p, name, scale, styles, report));
        }
        for t in used {
            let Some(d) = dashes(t) else { continue };
            let metres: Vec<f64> = d.mm.iter().map(|m| m * scale / 1000.0).collect();
            let handle = given
                .iter()
                .find(|(x, _)| *x == t)
                .map_or_else(|| handles.take(), |(_, h)| *h);
            self.ltypes.insert(key(d.name), handle);
            template::record(out, "LTYPE", handle, LTYPE_TABLE, "AcDbLinetypeTableRecord");
            out.str(2, d.name);
            out.int(70, 0);
            out.str(3, d.description);
            out.int(72, 65);
            out.int(73, metres.len() as i64);
            out.real(40, metres.iter().map(|m| m.abs()).sum());
            for m in metres {
                out.real(49, m);
                out.int(74, 0);
            }
        }
        out.str(0, "ENDTAB");
        references
    }

    /// LAYER: "0" first (the drawing's own "0" when it has one), then the layers in the drawing's order.
    /// A distinct nonplotting layer for viewport borders; never reuse a user's plotting layer.
    pub fn viewport_frame_layer(&mut self, plot: bool) -> String {
        if plot
            && self.zero.is_none_or(|i| {
                let l = &self.list[i];
                l.plot && l.visible && !l.frozen
            })
        {
            return "0".into();
        }
        let base = if plot {
            "KENTOS_VIEWPORT_PLOT"
        } else {
            "KENTOS_VIEWPORT_NOPLOT"
        };
        let mut n = 0;
        let name = loop {
            let name = if n == 0 {
                base.to_owned()
            } else {
                format!("{base}_{n}")
            };
            if !self.list.iter().any(|l| key(&l.name) == key(&name)) {
                break name;
            }
            n += 1;
        };
        self.list.push(Layer {
            name: name.clone(),
            color: DxfColor { aci: 7, rgb: None },
            app_color: None,
            visible: true,
            locked: false,
            line_type: LineType::Continuous,
            pattern: None,
            weight: 25,
            plot,
            frozen: false,
            viewport_frozen: false,
            transparency: None,
            description: None,
            app_weight: None,
        });
        name
    }

    pub fn layer_table(
        &self,
        out: &mut Out,
        handles: &mut super::Handles,
        dictionaries: &[(usize, u64)],
    ) {
        let dictionary = |i: usize| {
            dictionaries
                .iter()
                .find(|(at, _)| *at == i)
                .map(|(_, h)| *h)
        };
        let count = self.list.len() + usize::from(self.zero.is_none());
        template::table(out, "LAYER", LAYER_TABLE, count);
        match self.zero {
            Some(i) => self.record(out, LAYER_ZERO, dictionary(i), &self.list[i]),
            None => self.record(
                out,
                LAYER_ZERO,
                None,
                &Layer {
                    name: "0".into(),
                    color: DxfColor { aci: 7, rgb: None },
                    app_color: None,
                    visible: true,
                    locked: false,
                    line_type: LineType::Continuous,
                    pattern: None,
                    weight: -3,
                    plot: true,
                    frozen: false,
                    viewport_frozen: false,
                    transparency: None,
                    description: None,
                    app_weight: None,
                },
            ),
        }
        for (i, l) in self.list.iter().enumerate() {
            if Some(i) != self.zero {
                let handle = self.number_of(i).unwrap_or_else(|| handles.take());
                self.record(out, handle, dictionary(i), l);
            }
        }
        out.str(0, "ENDTAB");
    }

    fn record(&self, out: &mut Out, handle: u64, dictionary: Option<u64>, l: &Layer) {
        match dictionary {
            None => template::record(out, "LAYER", handle, LAYER_TABLE, "AcDbLayerTableRecord"),
            Some(dictionary) => {
                out.str(0, "LAYER");
                out.handle(5, handle);
                out.str(102, "{ACAD_XDICTIONARY");
                out.handle(360, dictionary);
                out.str(102, "}");
                out.handle(330, LAYER_TABLE);
                out.str(100, "AcDbSymbolTableRecord");
                out.str(100, "AcDbLayerTableRecord");
            }
        }
        out.str(2, &l.name);
        out.int(
            70,
            i64::from(l.frozen)
                | if l.viewport_frozen { 2 } else { 0 }
                | if l.locked { 4 } else { 0 },
        );
        let aci = i64::from(l.color.aci);
        out.int(62, if l.visible { aci } else { -aci });
        if let Some(rgb) = l.color.rgb {
            out.int(420, rgb);
        }
        match &l.pattern {
            Some(name) => out.str(6, name),
            None => out.str(6, ltype_name(l.line_type)),
        }
        if !l.plot {
            out.int(290, 0);
        }
        out.int(370, l.weight);
        out.handle(390, PLOT_STYLE);
        out.handle(347, MATERIAL);
        out.xdata(&xdata::groups(&Meta {
            color: l.app_color.clone(),
            line_weight: l.app_weight,
            ..Meta::default()
        }));
        layer_data::write(out, l.transparency, l.description.as_deref());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layer(id: &str, name: &str, path: &[&str]) -> DxfWriteLayer {
        DxfWriteLayer {
            line_weight_default: false,
            transparency: None,
            description: None,
            viewport_frozen: None,
            line_pattern: None,
            frozen: None,
            plot: None,
            id: id.into(),
            name: name.into(),
            path: path.iter().map(|s| s.to_string()).collect(),
            color: "ink".into(),
            visible: true,
            locked: false,
            line_type: LineType::Continuous,
            line_weight: 0.25,
        }
    }

    #[test]
    fn names_stay_unless_they_repeat_or_hold_what_dxf_refuses() {
        let mut report = Report::default();
        let l = Layers::new(
            &[
                layer("a", "Sınır", &["Kadastro"]),
                layer("b", "sınır", &["İmar"]),
                layer("c", "Yol ekseni", &["Ulaşım"]),
                layer("d", "a/b: c?", &[]),
                layer("e", "Sınır", &[]),
                layer("f", "0", &[]),
            ],
            &mut report,
        );
        let names: Vec<&str> = l.list.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Kadastro - Sınır",
                "İmar - sınır",
                "Yol ekseni",
                "a_b_ c_",
                "Sınır (2)",
                "0"
            ]
        );
        assert_eq!(l.name_of("c"), Some("Yol ekseni"));
        assert_eq!(l.name_of("x"), None);
        assert_eq!(l.zero, Some(5));
        let notes = report.export().notes;
        assert_eq!(notes.iter().filter(|n| n.what == "Katman adı").count(), 4);
        assert!(notes.iter().any(|n| n.reason.contains(
            "“a/b: c?” katmanı “a_b_ c_” adıyla yazıldı (DXF'in kabul etmediği karakterler"
        )));
    }

    #[test]
    fn line_weights_snap_to_dxf_weights() {
        assert_eq!(line_weight(0.35), (35, false));
        assert_eq!(line_weight(0.13), (13, false));
        assert_eq!(line_weight(0.7), (70, false));
        assert_eq!(line_weight(0.33), (35, true));
        assert_eq!(line_weight(5.0), (211, true));
        assert_eq!(line_weight(f64::NAN), (-3, true));
    }

    #[test]
    fn viewport_frame_layers_preserve_plotting_when_zero_is_frozen_nonplot_and_names_collide() {
        let mut zero = layer("zero", "0", &[]);
        zero.plot = Some(false);
        zero.frozen = Some(true);
        zero.visible = false;
        let reserved = layer("reserved", "KENTOS_VIEWPORT_PLOT", &[]);
        let mut layers = Layers::new(&[zero, reserved], &mut Report::default());
        let yes = layers.viewport_frame_layer(true);
        let no = layers.viewport_frame_layer(false);
        assert_ne!(yes, "0");
        assert_ne!(yes, "KENTOS_VIEWPORT_PLOT");
        assert_ne!(yes, no);
        let plotted = layers.list.iter().find(|l| l.name == yes).unwrap();
        assert!(plotted.plot && plotted.visible && !plotted.frozen);
        let unplotted = layers.list.iter().find(|l| l.name == no).unwrap();
        assert!(!unplotted.plot && unplotted.visible && !unplotted.frozen);
    }
}
