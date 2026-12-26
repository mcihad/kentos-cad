//! A multiline attribute's lines (docs/adr/9510): the MTEXT embedded in an ATTDEF or ATTRIB of the 2018 format, after
//! the record's own one line. Older formats have no place for it in the record; the codec splits it there.
use kentos_contracts::{TextAlign, Vec2};
use kentos_geometry_core::Vec2 as CoreVec2;
use kentos_geometry_core::entity::TextPlace;
use kentos_geometry_core::text::Font;

use super::Out;
use super::entities::{attachment, mtext_chunks, paragraph_value};
use crate::blocks::core_align;
use crate::dxf::capitals;
use crate::geom::v;
use crate::math::sin_cos_deg;

/// Whether a record is a block's definition or an insert's own: what its MTEXT flag (71) says.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Of {
    Insert,
    Definition,
}

/// A multiline attribute as KentOS draws it.
pub(super) struct Lines<'a> {
    pub text: &'a str,
    pub p: Vec2,
    pub height: f64,
    pub rotation: f64,
    pub align: Option<TextAlign>,
    pub width_factor: Option<f64>,
    pub box_width: Option<f64>,
    pub z: Option<f64>,
}

/// The embedded MTEXT, last of the record's own groups.
pub(super) fn embedded(out: &mut Out, of: Of, l: &Lines<'_>) {
    let share = Some(capitals::ARIAL);
    let (attach, p) = match attachment(l.align) {
        Some(n) => (n, l.p),
        None => {
            let (n, top) = match l.align {
                Some(TextAlign::BaselineCenter) => (2, TextAlign::TopCenter),
                Some(TextAlign::BaselineRight) => (3, TextAlign::TopRight),
                _ => (1, TextAlign::TopLeft),
            };
            let place = TextPlace {
                p: CoreVec2::new(l.p.x, l.p.y),
                text: l.text,
                height: l.height,
                rotation: l.rotation,
                align: l.align.and_then(core_align),
                width_factor: l.width_factor,
                box_width: l.box_width,
                line_spacing: None,
                runs: &[],
                flow: None,
                font: None,
                bold: false,
                italic: false,
                lean: 0.0,
                path: None,
            };
            let q = place.realigned(core_align(top), Font::from_id("arimo"));
            (n, v(q.x, q.y))
        }
    };
    let turn = sin_cos_deg(l.rotation);
    let drop = capitals::drop(capitals::attach_up(attach), l.height, share);
    let (x, y) = capitals::lowered((p.x, p.y), turn, drop);
    let (value, _) = paragraph_value(l.text, &[], l.width_factor, None, share);
    out.int(
        71,
        match of {
            Of::Insert => 2,
            Of::Definition => 4,
        },
    );
    out.int(72, 0);
    out.xyz_at(11, v(x, y), l.z);
    out.str(101, "Embedded Object");
    out.xyz_at(10, v(x, y), l.z);
    out.real(40, capitals::written(l.height, share));
    out.real(41, l.box_width.unwrap_or(0.0));
    out.real(46, 0.0);
    out.int(71, attach);
    out.int(72, 1);
    mtext_chunks(out, &value);
    out.str(7, "Standard");
    if l.rotation != 0.0 {
        out.xyz(11, v(turn.1, turn.0));
        out.real(50, l.rotation);
    }
    out.int(73, 1);
    out.real(44, 1.0);
}
