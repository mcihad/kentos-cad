//! Where a point's name is written beside it (`cad.point.create`'s `nameText`).

use crate::api::Op;
use crate::op;
use crate::text::{Font, width_em};
use crate::vec2::Vec2;

/// Where the text beside a corner goes: outside the corner along
/// its bisector, shifted left by its width (`text` measured in the drawing's
/// typeface, `crate::text`) when outside is to the west and down by its
/// height when outside is to the south.
pub fn corner_text_at(p: Vec2, out: Vec2, text: &str, height: f64, font: Font) -> Vec2 {
    let w = width_em(text, font) * height;
    Vec2::new(
        p.x + out.x * height * 1.2 - (if out.x < 0.0 { w } else { 0.0 }),
        p.y + out.y * height * 1.2 - (if out.y < 0.0 { height } else { 0.0 }),
    )
}

/// A corner and the direction outside it, as `cornerTextAt` takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerAt {
    pub p: Vec2,
    pub out: Vec2,
}

crate::json_struct!(CornerAt { p, out });

pub(crate) static OPS: &[Op] = &[op!(
    "cornerTextAt",
    |c: CornerAt, text: String, height: f64, font: Option<String>| {
        corner_text_at(
            c.p,
            c.out,
            &text,
            height,
            font.as_deref().map_or(Font::DEFAULT, Font::from_id),
        )
    }
)];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_text_clears_the_corner() {
        let v = Vec2::new;
        let mono = Font::from_id("plex-mono");
        let at = corner_text_at(v(0.0, 0.0), v(-1.0, -1.0), "100001", 2.0, mono);
        assert_eq!(
            at,
            v(
                -2.4 - crate::text::width_em("100001", mono) * 2.0,
                -2.4 - 2.0
            )
        );
        // East of the corner nothing is measured: the text starts there.
        assert_eq!(
            corner_text_at(v(0.0, 0.0), v(1.0, 0.0), "100001", 2.0, mono),
            v(2.4, 0.0)
        );
    }
}
