//! The layers frozen or drawn otherwise in one viewport (docs/adr/9507 §8), as the format keeps them:
//!
//! ```text
//! VIEWPORT   331 <a frozen layer's handle> …
//! LAYER      102 {ACAD_XDICTIONARY 360 → DICTIONARY
//!   3 ADSK_XREC_LAYER_COLOR_OVR     → XRECORD  102 {ADSK_LYR_COLOR_OVERRIDE     335 <viewport>  420 <colour>  102 }
//!   3 ADSK_XREC_LAYER_LINETYPE_OVR  → XRECORD  102 {ADSK_LYR_LINETYPE_OVERRIDE  335 <viewport>  343 <LTYPE>   102 }
//!   3 ADSK_XREC_LAYER_LINEWT_OVR    → XRECORD  102 {ADSK_LYR_LINEWT_OVERRIDE    335 <viewport>  91  <weight>  102 }
//!   3 ADSK_XREC_LAYER_ALPHA_OVR     → XRECORD  102 {ADSK_LYR_ALPHA_OVERRIDE     335 <viewport>  440 <alpha>   102 }
//! ```
//!
//! One record holds a group for each viewport. The colour is a colour number's raw value (its high byte 0xC3) or a
//! true colour's (0xC2).

use std::collections::HashMap;

use kentos_contracts::{CadViewportLayer, LineType};

use super::emit::Library;
use super::lexer::Pair;
use super::strings::Decoder;
use super::{aci, layer_data};
use crate::num::parse_int;

/// One kind of override: its record's name in the layer's dictionary, its group's and its value's code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    Color,
    LineType,
    Weight,
    Alpha,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Color, Kind::LineType, Kind::Weight, Kind::Alpha];

    pub fn record(self) -> &'static str {
        match self {
            Kind::Color => "ADSK_XREC_LAYER_COLOR_OVR",
            Kind::LineType => "ADSK_XREC_LAYER_LINETYPE_OVR",
            Kind::Weight => "ADSK_XREC_LAYER_LINEWT_OVR",
            Kind::Alpha => "ADSK_XREC_LAYER_ALPHA_OVR",
        }
    }

    pub fn group(self) -> &'static str {
        match self {
            Kind::Color => "{ADSK_LYR_COLOR_OVERRIDE",
            Kind::LineType => "{ADSK_LYR_LINETYPE_OVERRIDE",
            Kind::Weight => "{ADSK_LYR_LINEWT_OVERRIDE",
            Kind::Alpha => "{ADSK_LYR_ALPHA_OVERRIDE",
        }
    }

    pub fn code(self) -> i32 {
        match self {
            Kind::Color => 420,
            Kind::LineType => 343,
            Kind::Weight => 91,
            Kind::Alpha => 440,
        }
    }
}

/// The code of the viewport an override is for.
pub(super) const VIEWPORT: i32 = 335;

/// A colour as an override's record keeps it, a signed 32-bit number.
pub(super) fn raw_color(color: aci::DxfColor) -> i64 {
    let raw: u32 = match color.rgb {
        Some(rgb) => 0xC200_0000 | (u32::try_from(rgb).unwrap_or(0) & 0x00FF_FFFF),
        None => 0xC300_0000 | u32::from(color.aci),
    };
    i64::from(raw as i32)
}

fn color_of(raw: i64) -> Option<String> {
    let raw = raw as u32;
    match raw >> 24 {
        0xC3 => u8::try_from(raw & 0xFFFF)
            .ok()
            .filter(|n| *n != 0)
            .map(aci::color),
        0xC2 => Some(aci::true_color(i64::from(raw & 0x00FF_FFFF))),
        _ => None,
    }
}

fn handle(p: &Pair<'_>) -> Option<u64> {
    u64::from_str_radix(p.text().trim(), 16).ok()
}

/// What the file says of its layers in its viewports, gathered record by record.
#[derive(Default)]
pub(super) struct ViewportLayers {
    /// The layers by their handles, in the table's order.
    layers: Vec<(u64, String)>,
    /// A layer's extension dictionary → the layer.
    dictionaries: HashMap<u64, u64>,
    ltypes: HashMap<u64, String>,
    /// An override's record → its dictionary.
    owners: HashMap<u64, u64>,
    /// (record, viewport, value).
    values: Vec<(u64, u64, Value)>,
}

enum Value {
    Color(String),
    LineType(u64),
    Weight(f64),
    Transparency(f64),
}

impl ViewportLayers {
    /// Takes a record's groups, whatever its kind.
    pub fn take(&mut self, kind: &str, groups: &[Pair<'_>], dec: Decoder) {
        let own = || groups.iter().find(|p| p.code == 5).and_then(handle);
        match kind {
            "LAYER" | "LTYPE" => {
                let (Some(own), Some(name)) = (own(), groups.iter().find(|p| p.code == 2)) else {
                    return;
                };
                let name = dec.string(name.value);
                if kind == "LTYPE" {
                    self.ltypes.insert(own, name);
                    return;
                }
                self.layers.push((own, name));
                let dictionary = groups
                    .iter()
                    .position(|p| p.is(102, "{ACAD_XDICTIONARY"))
                    .and_then(|at| groups.get(at + 1))
                    .filter(|p| p.code == 360)
                    .and_then(handle);
                if let Some(dictionary) = dictionary {
                    self.dictionaries.insert(dictionary, own);
                }
            }
            "DICTIONARY" => {
                let Some(own) = own() else { return };
                let mut named = false;
                for p in groups {
                    match p.code {
                        3 => named = Kind::ALL.iter().any(|k| p.text() == k.record()),
                        350 | 360 if named => {
                            if let Some(record) = handle(p) {
                                self.owners.insert(record, own);
                            }
                        }
                        _ => {}
                    }
                }
            }
            "XRECORD" => {
                let Some(own) = own() else { return };
                let mut kind = None;
                let mut viewport = None;
                for p in groups {
                    if p.code == 102 {
                        kind = Kind::ALL.into_iter().find(|k| p.text() == k.group());
                        viewport = None;
                    } else if let Some(k) = kind {
                        if p.code == VIEWPORT {
                            viewport = handle(p);
                        } else if p.code == k.code()
                            && let Some(viewport) = viewport
                            && let Some(value) = value(k, p)
                        {
                            self.values.push((own, viewport, value));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    /// The layers a VIEWPORT record freezes and draws otherwise, by the names the drawing takes them in with.
    pub fn of(&self, groups: &[Pair<'_>], lib: &Library) -> Vec<CadViewportLayer> {
        let own = groups.iter().find(|p| p.code == 5).and_then(handle);
        let mut out: Vec<(u64, CadViewportLayer)> = Vec::new();
        let entry = |out: &mut Vec<(u64, CadViewportLayer)>, layer: u64| -> Option<usize> {
            if let Some(at) = out.iter().position(|(h, _)| *h == layer) {
                return Some(at);
            }
            let name = &self.layers.iter().find(|(h, _)| *h == layer)?.1;
            let layer_name = lib.layer_names.get(&name.to_uppercase())?.clone();
            out.push((
                layer,
                CadViewportLayer {
                    layer: layer_name,
                    ..CadViewportLayer::default()
                },
            ));
            Some(out.len() - 1)
        };
        for p in groups.iter().filter(|p| p.code == 331) {
            if let Some(at) = handle(p).and_then(|layer| entry(&mut out, layer)) {
                out[at].1.frozen = true;
            }
        }
        for (record, viewport, value) in &self.values {
            if own != Some(*viewport) {
                continue;
            }
            let layer = self
                .owners
                .get(record)
                .and_then(|d| self.dictionaries.get(d));
            let Some(at) = layer.and_then(|layer| entry(&mut out, *layer)) else {
                continue;
            };
            let o = &mut out[at].1;
            match value {
                Value::Color(c) => o.color = Some(c.clone()),
                Value::Weight(w) => o.line_weight = Some(*w),
                Value::Transparency(t) => o.transparency = Some(*t),
                Value::LineType(h) => {
                    let name = self.ltypes.get(h);
                    o.line_pattern = name.and_then(|n| {
                        lib.patterns
                            .iter()
                            .find(|p| p.name.eq_ignore_ascii_case(n))
                            .map(|p| p.name.clone())
                    });
                    o.line_type = match &o.line_pattern {
                        Some(_) => None,
                        None => name.map(|n| {
                            lib.ltypes
                                .get(&n.to_uppercase())
                                .copied()
                                .unwrap_or(LineType::Continuous)
                        }),
                    };
                }
            }
        }
        out.into_iter().map(|(_, o)| o).collect()
    }
}

fn value(kind: Kind, p: &Pair<'_>) -> Option<Value> {
    match kind {
        Kind::LineType => handle(p).map(Value::LineType),
        Kind::Color => parse_int(p.text()).and_then(color_of).map(Value::Color),
        Kind::Weight => parse_int(p.text()).map(|w| {
            Value::Weight(if w >= 0 {
                w as f64 / 100.0
            } else {
                kentos_contracts::line_weights::DEFAULT_LINE_WEIGHT
            })
        }),
        Kind::Alpha => {
            parse_int(p.text()).map(|a| Value::Transparency(layer_data::of_alpha(a).unwrap_or(0.0)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_goes_to_its_raw_number_and_back() {
        for (text, raw) in [
            ("aci:1", -1_023_410_175_i64),
            ("aci:255", -1_023_409_921),
            ("#102030", -1_039_130_576),
        ] {
            let color = aci::from_app(text).0;
            assert_eq!(raw_color(color), raw, "{text}");
            assert_eq!(color_of(raw).as_deref(), Some(text));
        }
        // By layer (0xC0) is no override.
        assert_eq!(color_of(-1_073_741_824), None);
    }
}
