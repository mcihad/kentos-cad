//! Writes the layers' looks in single viewports (docs/adr/9507 §8): each layer's extension dictionary and its records,
//! after the drawing's other objects. The reader is `dxf/viewport_layers.rs`, which has the format's description.

use kentos_contracts::{CadViewportLayer, LineType};

use super::super::viewport_layers::{Kind, VIEWPORT, raw_color};
use super::super::{aci, layer_data};
use super::layers::{Layers, key, line_weight, ltype_name, valid_name};
use super::template::LTYPE_CONTINUOUS;
use super::{Handles, Out};

/// Whether a viewport draws the layer otherwise, beside freezing it.
pub(super) fn has_look(o: &CadViewportLayer) -> bool {
    Kind::ALL.iter().any(|k| has(o, *k))
}

fn has(o: &CadViewportLayer, kind: Kind) -> bool {
    match kind {
        Kind::Color => o.color.is_some(),
        Kind::LineType => o.line_type.is_some() || o.line_pattern.is_some(),
        Kind::Weight => o.line_weight.is_some(),
        Kind::Alpha => o.transparency.is_some(),
    }
}

/// The dictionaries `Layers::dictionaries` numbered, with their records; `overrides` as (viewport, its layer's look).
pub(super) fn write(
    out: &mut Out,
    handles: &mut Handles,
    layers: &Layers,
    dictionaries: &[(usize, u64)],
    overrides: &[(u64, &CadViewportLayer)],
) {
    for (at, dictionary) in dictionaries {
        let Some(layer) = layers.number_of(*at) else {
            continue;
        };
        let own: Vec<&(u64, &CadViewportLayer)> = overrides
            .iter()
            .filter(|(_, o)| layers.place_of(&o.layer) == Some(*at))
            .collect();
        let records: Vec<(Kind, u64)> = Kind::ALL
            .into_iter()
            .filter(|k| own.iter().any(|(_, o)| has(o, *k)))
            .map(|k| (k, handles.take()))
            .collect();
        out.str(0, "DICTIONARY");
        out.handle(5, *dictionary);
        out.handle(330, layer);
        out.str(100, "AcDbDictionary");
        out.int(280, 1);
        out.int(281, 1);
        for (kind, record) in &records {
            out.str(3, kind.record());
            out.handle(360, *record);
        }
        for (kind, record) in &records {
            out.str(0, "XRECORD");
            out.handle(5, *record);
            out.handle(330, *dictionary);
            out.str(100, "AcDbXrecord");
            out.int(280, 1);
            for (viewport, o) in &own {
                if !has(o, *kind) {
                    continue;
                }
                out.str(102, kind.group());
                out.handle(VIEWPORT, *viewport);
                match kind {
                    Kind::Color => {
                        let color = aci::from_app(o.color.as_deref().unwrap_or("fg")).0;
                        out.int(kind.code(), raw_color(color));
                    }
                    Kind::LineType => {
                        let name = match &o.line_pattern {
                            Some(p) => valid_name(p),
                            None => {
                                ltype_name(o.line_type.unwrap_or(LineType::Continuous)).to_owned()
                            }
                        };
                        let ltype = layers.ltypes.get(&key(&name)).copied();
                        out.handle(kind.code(), ltype.unwrap_or(LTYPE_CONTINUOUS));
                    }
                    Kind::Weight => {
                        out.int(kind.code(), line_weight(o.line_weight.unwrap_or(0.0)).0);
                    }
                    Kind::Alpha => {
                        out.int(
                            kind.code(),
                            layer_data::alpha_of(o.transparency.unwrap_or(0.0)),
                        );
                    }
                }
                out.str(102, "}");
            }
        }
    }
}
