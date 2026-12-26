//! A layer's name (docs/adr/9507 §14): one trimmed line of at most 255 letters without the characters the drawing files
//! refuse, one of its kind whatever the case. Groups are not in the files, so their names are only not empty. Two layers
//! have rules of their own: `0`, which every drawing has, and Defpoints.

use crate::layer::{DEFPOINTS_LAYER, LAYER_ZERO};

/// The longest name, letters.
pub const MAX: usize = 255;

/// The characters DXF and DWG refuse in a name.
pub const REFUSED: &[char] = &[
    '<', '>', '/', '\\', '"', ':', ';', '?', '*', '|', '=', '`', '\'',
];

/// What two names are compared by: the files hold no two that differ only in case.
pub fn key(name: &str) -> String {
    name.trim().to_uppercase()
}

/// Whether it is the layer every drawing has.
pub fn is_zero(name: &str) -> bool {
    name.trim() == LAYER_ZERO
}

/// Whether it is the dimensions' defining points' layer, which is never printed.
pub fn is_defpoints(name: &str) -> bool {
    name.trim().eq_ignore_ascii_case(DEFPOINTS_LAYER)
}

/// What is wrong with a layer's name, when anything is; `name` is trimmed first.
pub fn problem(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("Katmanın adı boş olamaz; bir ad yazın.".to_owned());
    }
    if let Some(c) = name.chars().find(|c| REFUSED.contains(c)) {
        return Some(format!(
            "Katmanın adında “{c}” olamaz: DXF ve DWG < > / \\ \" : ; ? * | = ` ' karakterlerini kabul etmez. Adı onlarsız yazın."
        ));
    }
    if name.chars().any(char::is_control) {
        return Some("Katmanın adı tek satırdır; satır sonu ve sekme olmadan yazın.".to_owned());
    }
    let long = name.chars().count();
    (long > MAX)
        .then(|| format!("Katmanın adı en çok {MAX} harf olur; bu {long}. Kısa bir ad yazın."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_one_line_the_files_take() {
        for ok in [
            "0",
            " Duvar ",
            "A-WALL_1",
            "Çizim (eski)",
            "x$0$y",
            &"a".repeat(255),
        ] {
            assert_eq!(problem(ok), None, "{ok}");
        }
        for c in REFUSED {
            assert!(problem(&format!("a{c}b")).is_some(), "{c}");
        }
        for bad in ["", "  ", "a\nb", "a\tb", &"ş".repeat(256)] {
            assert!(problem(bad).is_some(), "{bad:?}");
        }
    }

    #[test]
    fn names_are_one_whatever_the_case() {
        assert_eq!(key("Duvar"), key(" DUVAR "));
        assert_eq!(key("ölçü"), key("ÖLÇÜ"));
        assert_ne!(key("Duvar"), key("Duvar 2"));
        assert!(is_defpoints("DEFPOINTS") && is_zero("0") && !is_zero("00"));
    }
}
