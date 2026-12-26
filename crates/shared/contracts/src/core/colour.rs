//! A colour as the drawing holds it (docs/adr/9507 §6), a text of one of four forms:
//!
//! - `#RRGGBB`: a true colour;
//! - `aci:1` … `aci:255`: a number of the CAD colour index. It stays the number it is through read, edit and write (a
//!   plot style by colour goes by the number, never by the look). Number 7 is written `ink`: black on a light ground,
//!   white on a dark one;
//! - a theme token (`fg`, `fg-dim`, `ink`, `paper`), drawn as the theme draws it;
//! - `byBlock`, an object's only: the colour of the insert it is drawn through, `ink` outside a block.
//!
//! Whoever draws a colour asks [`drawn`] first and then reads a hex colour or a theme token.

use std::sync::OnceLock;

/// The colour of the insert an object is drawn through (DXF's 62 0).
pub const BY_BLOCK: &str = "byBlock";
/// What an index colour's text starts with.
const INDEX: &str = "aci:";
/// Index 7's text: the theme's CAD ink.
const INK: &str = "ink";

/// The number of an index colour, 1–255; none for another colour.
pub fn index_of(color: &str) -> Option<u8> {
    if color == INK {
        return Some(7);
    }
    let digits = color.strip_prefix(INDEX)?;
    // One text a number: no sign, no leading zero.
    (!digits.starts_with(['0', '+']))
        .then(|| digits.parse::<u8>().ok())
        .flatten()
}

/// The text of index colour `index`; 0, which is no colour of the index, is `byBlock`.
pub fn from_index(index: u8) -> String {
    match index {
        0 => BY_BLOCK.to_owned(),
        7 => INK.to_owned(),
        n => format!("{INDEX}{n}"),
    }
}

/// The one text a colour is kept as: `ink` for `aci:7`, any other as it is.
pub fn canonical(color: &str) -> &str {
    if index_of(color) == Some(7) {
        INK
    } else {
        color
    }
}

/// What a colour is drawn with: an index colour's `#RRGGBB`, `ink` for `byBlock`, any other as it is.
pub fn drawn(color: &str) -> &str {
    static HEX: OnceLock<Vec<String>> = OnceLock::new();
    if color == BY_BLOCK {
        return INK;
    }
    let Some(index) = index_of(color).filter(|_| color != INK) else {
        return color;
    };
    if index == 7 {
        return INK;
    }
    HEX.get_or_init(|| {
        (0..=255u8)
            .map(|i| {
                let [r, g, b] = rgb(i);
                format!("#{r:02X}{g:02X}{b:02X}")
            })
            .collect()
    })
    .get(usize::from(index))
    .map_or(color, String::as_str)
}

/// Whether a text is a colour a layer or an object may have; `byBlock` is an object's alone.
pub fn is_colour(color: &str) -> bool {
    matches!(color, "fg" | "fg-dim" | "ink" | "paper")
        || index_of(color).is_some()
        || crate::is_hex_colour(color)
}

/// RGB of an index colour 1–255 (0 and 256 are BYBLOCK and BYLAYER, not colours): 1–9 named colours, 10–249 hues in
/// five shades and two saturations, 250–255 greys.
pub fn rgb(index: u8) -> [u8; 3] {
    match index {
        1 => [255, 0, 0],
        2 => [255, 255, 0],
        3 => [0, 255, 0],
        4 => [0, 255, 255],
        5 => [0, 0, 255],
        6 => [255, 0, 255],
        7 | 0 => [255, 255, 255],
        8 => [128, 128, 128],
        9 => [192, 192, 192],
        10..=249 => {
            let hue = u32::from((index - 10) / 10);
            let k = (index - 10) % 10;
            // Full-saturation hue at 255, in 24 steps round the wheel.
            let step = |s: u32| -> f64 { f64::from(s) / 4.0 };
            let sextant = hue / 4;
            let f = step(hue % 4);
            let (r, g, b) = match sextant {
                0 => (1.0, f, 0.0),
                1 => (1.0 - f, 1.0, 0.0),
                2 => (0.0, 1.0, f),
                3 => (0.0, 1.0 - f, 1.0),
                4 => (f, 0.0, 1.0),
                _ => (1.0, 0.0, 1.0 - f),
            };
            let value = [255.0, 204.0, 153.0, 127.0, 76.0][usize::from(k / 2)];
            let pastel = k % 2 == 1;
            let ch = |c: f64| -> u8 {
                let x = if pastel {
                    value * (1.0 + c) / 2.0
                } else {
                    value * c
                };
                x.floor().clamp(0.0, 255.0) as u8
            };
            [ch(r), ch(g), ch(b)]
        }
        _ => {
            // From dark to white, not evenly spaced.
            let g = [51, 80, 105, 130, 190, 255][usize::from(index - 250).min(5)];
            [g, g, g]
        }
    }
}

/// The name of one of the first seven index colours, as the interface says it.
pub fn index_name(index: u8) -> Option<&'static str> {
    Some(match index {
        1 => "Kırmızı",
        2 => "Sarı",
        3 => "Yeşil",
        4 => "Camgöbeği",
        5 => "Mavi",
        6 => "Eflatun",
        7 => "Siyah/beyaz",
        _ => return None,
    })
}

/// An index colour in the interface's words: its name, or “Renk 30”; none for another colour.
pub fn index_words(color: &str) -> Option<String> {
    let index = index_of(color)?;
    Some(index_name(index).map_or_else(|| format!("Renk {index}"), str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_stays_the_number_it_is() {
        for n in 1..=255u8 {
            assert_eq!(index_of(&from_index(n)), Some(n));
            assert!(is_colour(&from_index(n)));
        }
        assert_eq!(from_index(7), "ink");
        assert_eq!(canonical("aci:7"), "ink");
        assert_eq!(canonical("aci:8"), "aci:8");
        assert_eq!(from_index(1), "aci:1");
        assert_eq!(from_index(0), BY_BLOCK);
        for no in [
            "aci:0", "aci:256", "aci:", "aci:01", "aci:+1", "aci:-3", "#FF0000", "fg", BY_BLOCK,
        ] {
            assert_eq!(index_of(no), None, "{no}");
        }
    }

    #[test]
    fn a_colour_is_drawn_as_a_hex_colour_or_a_theme_token() {
        assert_eq!(drawn("aci:1"), "#FF0000");
        assert_eq!(drawn("aci:20"), "#FF3F00");
        assert_eq!(drawn("aci:252"), "#696969");
        assert_eq!(drawn("aci:7"), "ink");
        assert_eq!(drawn(BY_BLOCK), "ink");
        for same in [
            "ink",
            "fg",
            "fg-dim",
            "paper",
            "#7FB2E5",
            "aci:0",
            "kırmızı",
        ] {
            assert_eq!(drawn(same), same);
        }
        assert!(!is_colour(BY_BLOCK) && !is_colour("aci:0"));
    }
}
