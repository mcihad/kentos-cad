//! The KentOS drawing inside a DXF (docs/adr/9501): what KentOS holds and DXF has no place for (walls, rooms, types,
//! relations, the sheet book, the project's settings) goes into the file as KentOS's own `.kcad` bytes, in the named
//! object dictionary under `KENTOS`. Other programs keep a dictionary they do not know and draw the file's own
//! objects. A DWG carries the same dictionary: it is made from this DXF and read through one (`kentos-dwg`).
//!
//! ```text
//! DICTIONARY (the file's root)   3 KENTOS      350 → DICTIONARY
//!                                              3 BELGE      350 → XRECORD  1 KENTOS.BELGE/1  90 <bytes> 91 <parts> 1 <digest>
//!                                              3 BELGE_0001 350 → XRECORD  310 <hex, 127 bytes a group> …
//! ```
//!
//! The digest says what drawing the file held when KentOS wrote it: the caller compares it with the drawing it reads,
//! so an edit made in another program is seen and the document kept here never overrides it in silence.

use std::collections::HashMap;

use super::lexer::Lexer;
use super::writer::{Handles, Out};

/// The dictionary's name in the file's root dictionary.
pub const DICTIONARY: &str = "KENTOS";
/// The record that says what the parts are, and its first text.
const RECORD: &str = "BELGE";
const FORMAT: &str = "KENTOS.BELGE/1";
/// Bytes in one 310 group (a group's text is at most 254 characters) and in one record.
const GROUP: usize = 127;
const PART: usize = 256 * 1024;

/// A document kept in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    /// What the file's own drawing was when this was written, as the writer's caller says it.
    pub digest: String,
    /// The `.kcad` bytes.
    pub document: Vec<u8>,
}

/// What the root dictionary gets, and the objects: written after the template's.
pub(crate) fn write(own: &Own, handles: &mut Handles) -> (u64, String) {
    let dictionary = handles.take();
    let mut out = Out::default();
    let parts: Vec<&[u8]> = own.document.chunks(PART).collect();
    let record = handles.take();
    let part_handles: Vec<u64> = parts.iter().map(|_| handles.take()).collect();
    out.str(0, "DICTIONARY");
    out.handle(5, dictionary);
    out.str(330, "A");
    out.str(100, "AcDbDictionary");
    out.int(281, 1);
    out.str(3, RECORD);
    out.handle(350, record);
    for (i, h) in part_handles.iter().enumerate() {
        out.str(3, &part_name(i));
        out.handle(350, *h);
    }
    let begin = |out: &mut Out, h: u64| {
        out.str(0, "XRECORD");
        out.handle(5, h);
        out.handle(330, dictionary);
        out.str(100, "AcDbXrecord");
        out.int(280, 1);
    };
    begin(&mut out, record);
    out.str(1, FORMAT);
    out.int(90, i64::try_from(own.document.len()).unwrap_or(i64::MAX));
    out.int(91, i64::try_from(parts.len()).unwrap_or(i64::MAX));
    out.str(1, &own.digest);
    for (part, h) in parts.iter().zip(&part_handles) {
        begin(&mut out, *h);
        for group in part.chunks(GROUP) {
            out.str(310, &hex(group));
        }
    }
    (dictionary, out.s)
}

fn part_name(i: usize) -> String {
    format!("{RECORD}_{:04}", i + 1)
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(char::from(DIGITS[usize::from(b >> 4)]));
        s.push(char::from(DIGITS[usize::from(b & 15)]));
    }
    s
}

fn unhex(text: &str, out: &mut Vec<u8>) -> bool {
    let t = text.as_bytes();
    if !t.len().is_multiple_of(2) {
        return false;
    }
    let digit = |b: u8| {
        char::from(b)
            .to_digit(16)
            .and_then(|d| u8::try_from(d).ok())
    };
    for &[a, b] in t.as_chunks::<2>().0 {
        let (Some(a), Some(b)) = (digit(a), digit(b)) else {
            return false;
        };
        out.push(a << 4 | b);
    }
    true
}

/// Where the line `word` stands in the file with the group code `code` on the line before it.
fn line_of(bytes: &[u8], word: &[u8], code: &[u8]) -> Option<usize> {
    let first = *word.first()?;
    let mut from = 0;
    while let Some(k) = bytes.get(from..)?.iter().position(|b| *b == first) {
        let at = from + k;
        from = at + 1;
        if !bytes[at..].starts_with(word)
            || !matches!(bytes.get(at + word.len()), None | Some(b'\r' | b'\n'))
            || at == 0
            || bytes[at - 1] != b'\n'
        {
            continue;
        }
        let before = &bytes[..at - 1];
        let start = before
            .iter()
            .rposition(|b| *b == b'\n')
            .map_or(0, |p| p + 1);
        if before[start..].trim_ascii() == code {
            return Some(at);
        }
    }
    None
}

/// The KentOS document a DXF keeps; `None` when it keeps none. A document that is there but not whole (a part lost or
/// cut by another program) is an error, never a shorter document.
pub fn read(bytes: &[u8]) -> Option<Result<Own, String>> {
    let at = line_of(bytes, FORMAT.as_bytes(), b"1")?;
    // The objects from the section's start: a large drawing's entities are not walked again.
    let section = line_of(bytes, b"OBJECTS", b"2").filter(|s| *s < at)?;
    let after = section + bytes[section..].iter().position(|b| *b == b'\n')? + 1;
    Some(gather(&bytes[after..]))
}

fn gather(objects: &[u8]) -> Result<Own, String> {
    const CUT: &str = "Dosyadaki KentOS verisi eksik: dosya başka bir programda kısaltılmış. Çizim dosyadaki nesnelerle açılabilir; duvar, mahal ve pafta gibi KentOS verileri için son KentOS kaydını ya da .bak kopyasını açın.";
    let cut = || CUT.to_owned();
    let mut lex = Lexer::new(objects);
    // By handle: a dictionary's entries, a record's groups that matter here.
    let mut dictionaries: HashMap<u64, HashMap<String, u64>> = HashMap::new();
    let mut heads: HashMap<u64, (u64, u64, String)> = HashMap::new();
    let mut parts: HashMap<u64, Vec<u8>> = HashMap::new();
    let handle = |t: &str| u64::from_str_radix(t, 16).ok();
    while let Some(p) = lex.next()? {
        if p.code != 0 {
            continue;
        }
        match p.text() {
            "DICTIONARY" => {
                let groups = lex.until_zero()?;
                let Some(own) = groups.iter().find(|g| g.code == 5) else {
                    continue;
                };
                let mut entries = HashMap::new();
                let mut name = None;
                for g in &groups {
                    match g.code {
                        3 => name = Some(g.text().to_owned()),
                        350 | 360 => {
                            if let (Some(n), Some(h)) = (name.take(), handle(g.text())) {
                                entries.insert(n, h);
                            }
                        }
                        _ => {}
                    }
                }
                if let Some(h) = handle(own.text()) {
                    dictionaries.insert(h, entries);
                }
            }
            "XRECORD" => {
                let groups = lex.until_zero()?;
                let Some(h) = groups
                    .iter()
                    .find(|g| g.code == 5)
                    .and_then(|g| handle(g.text()))
                else {
                    continue;
                };
                let data = groups
                    .iter()
                    .position(|g| g.is(100, "AcDbXrecord"))
                    .map_or(&groups[..0], |i| &groups[i + 1..]);
                let mut texts = data.iter().filter(|g| g.code == 1);
                if texts.next().is_some_and(|g| g.text() == FORMAT) {
                    let number = |code| {
                        data.iter()
                            .find(|g| g.code == code)
                            .and_then(|g| g.text().parse::<u64>().ok())
                    };
                    let digest = texts.next().map(|g| g.text().to_owned());
                    let (Some(length), Some(count), Some(digest)) =
                        (number(90), number(91), digest)
                    else {
                        return Err(cut());
                    };
                    heads.insert(h, (length, count, digest));
                } else if data.iter().any(|g| g.code == 310) {
                    let mut bytes = Vec::new();
                    if data
                        .iter()
                        .filter(|g| g.code == 310)
                        .all(|g| unhex(g.text(), &mut bytes))
                    {
                        parts.insert(h, bytes);
                    }
                }
            }
            _ => {}
        }
    }
    // The dictionary whose BELGE is a record of this format: two of them (a drawing inserted into another) are no
    // one's document.
    let mut found = dictionaries
        .values()
        .filter_map(|d| Some((d, heads.get(d.get(RECORD)?)?)));
    let (Some((entries, (length, count, digest))), None) = (found.next(), found.next()) else {
        return Err(cut());
    };
    let mut document = Vec::new();
    for i in 0..usize::try_from(*count).unwrap_or(usize::MAX) {
        let part = entries
            .get(&part_name(i))
            .and_then(|h| parts.get(h))
            .ok_or_else(cut)?;
        document.extend_from_slice(part);
    }
    if u64::try_from(document.len()).ok() != Some(*length) {
        return Err(cut());
    }
    Ok(Own {
        digest: digest.clone(),
        document,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(bytes: usize) -> Own {
        Own {
            digest: "ab12".repeat(16),
            document: (0..bytes).map(|i| (i * 31 % 251) as u8).collect(),
        }
    }

    fn file(own: &Own) -> Vec<u8> {
        let input = serde_json::from_value(serde_json::json!({
            "entities": [{"id": 1, "layerId": "a", "kind": "line", "attrs": {}, "a": {"x": 0.0, "y": 0.0}, "b": {"x": 5.0, "y": 0.0}}],
            "layers": [], "scale": 100.0, "lengthDecimals": 2, "grads": false
        }))
        .expect("an input");
        super::super::writer::write_with(&input, Some(own)).0
    }

    #[test]
    fn a_document_comes_back_byte_for_byte_at_every_part_and_group_border() {
        for n in [
            0,
            1,
            GROUP,
            GROUP + 1,
            PART - 1,
            PART,
            PART + 1,
            2 * PART + 5,
        ] {
            let own = sample(n);
            let dxf = file(&own);
            assert_eq!(read(&dxf), Some(Ok(own)), "{n} bytes");
            // The drawing reads as it does without it.
            let got = crate::dxf::read(&dxf, &Default::default()).expect("reads");
            assert_eq!(got.entities.len(), 1);
        }
    }

    #[test]
    fn a_file_without_one_has_none() {
        let own = sample(10);
        let dxf = String::from_utf8(file(&own)).expect("text");
        assert_eq!(read(dxf.replace(FORMAT, "BASKA/1").as_bytes()), None);
        assert_eq!(read(b""), None);
        // The words as a drawing's text are no document.
        assert_eq!(read(b"  0\nTEXT\n  1\nKENTOS.BELGE/1\n  0\nEOF\n"), None);
    }

    #[test]
    fn a_cut_document_is_refused_not_shortened() {
        let own = sample(PART + 500);
        let dxf = String::from_utf8(file(&own)).expect("text");
        let refused = |t: String, what: &str| {
            assert!(matches!(read(t.as_bytes()), Some(Err(_))), "{what}");
        };
        refused(dxf.replacen("BELGE_0002", "BASKA_0002", 1), "a part lost");
        let last = dxf.rfind("310").expect("a group");
        let line = dxf[last..].find('\n').expect("its value") + last + 1;
        let end = dxf[line..].find('\n').expect("its end") + line + 1;
        let start = dxf[..last].rfind('\n').expect("its line") + 1;
        refused(format!("{}{}", &dxf[..start], &dxf[end..]), "a group lost");
        let mut bad = dxf.clone();
        bad.replace_range(line..line + 1, "Z");
        refused(bad, "a group that is not hex");
    }
}
