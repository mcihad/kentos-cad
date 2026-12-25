//! Folded text, what names are compared as: Turkish letters and the circumflexed vowels become their plain ASCII
//! letters (`I`, `ı` and `İ` all `i`), combining marks go, any other character takes its lower case when that is one
//! character.

/// `text` folded.
pub fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'Ç' | 'ç' => out.push('c'),
            'Ğ' | 'ğ' => out.push('g'),
            'I' | 'ı' | 'İ' => out.push('i'),
            'Ö' | 'ö' => out.push('o'),
            'Ş' | 'ş' => out.push('s'),
            'Ü' | 'ü' => out.push('u'),
            'Â' | 'â' => out.push('a'),
            'Î' | 'î' => out.push('i'),
            'Û' | 'û' => out.push('u'),
            '\u{300}'..='\u{36f}' => {}
            _ => {
                let mut low = c.to_lowercase();
                match (low.next(), low.next()) {
                    (Some(l), None) => out.push(l),
                    _ => out.push(c),
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_letters_fold_to_ascii() {
        assert_eq!(fold("KIZILAY Mahallesi"), "kizilay mahallesi");
        assert_eq!(fold("İĞNECİ ŞÜKRÜ Çağ"), "igneci sukru cag");
        assert_eq!(fold("i\u{307}"), "i");
        assert_eq!(fold("Âşık Î Û"), "asik i u");
    }
}
