//! The KentOS drawing inside a DXF (docs/adr/9501): what KentOS holds and DXF has no place for (walls, rooms, types,
//! relations, the sheet book, the project's settings) goes into the file as KentOS's own `.kcad` bytes, in the named
//! object dictionary under `KENTOS`. Other programs keep a dictionary they do not know and draw the file's own
//! objects. A DWG carries the same dictionary: it is made from this DXF and read through one (`kentos-dwg`).
//!
//! ```text
//! DICTIONARY (the file's root)   3 KENTOS      350 → DICTIONARY
//!                                              3 BELGE      350 → XRECORD  1 KENTOS.BELGE/1  90 <bytes> 91 <parts> 1 <digest>
//!                                              3 BELGE_0001 350 → XRECORD  310 <hex, 127 bytes a group> …
//!                                              3 BAG        350 → XRECORD  1 KENTOS.BAG/1    90 <bytes> 91 <parts>
//!                                              3 BAG_0001   350 → XRECORD  310 …
//! ```
//!
//! BAG names the file's records behind each object of the document (`keep::Links`, docs/adr/9510): a file opened again
//! is saved into, not written whole. A file without it, or with one that is not whole, still opens.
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
/// The same of the records behind the document's objects.
const LINKS: &str = "BAG";
const LINKS_FORMAT: &str = "KENTOS.BAG/1";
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
    /// The file's records behind its objects (`keep::Links::pack`).
    pub links: Option<Vec<u8>>,
}

/// What the root dictionary gets, and the objects: written after the template's.
pub(crate) fn write(own: &Own, handles: &mut Handles) -> (u64, String) {
    write_under(own, 0xA, handles)
}

/// [`write`] into a file whose root dictionary is `root`.
pub(super) fn write_under(own: &Own, root: u64, handles: &mut Handles) -> (u64, String) {
    let dictionary = handles.take();
    let mut out = Out::default();
    let mut streams = vec![(RECORD, FORMAT, own.document.as_slice(), Some(&own.digest))];
    if let Some(links) = &own.links {
        streams.push((LINKS, LINKS_FORMAT, links.as_slice(), None));
    }
    let taken: Vec<(u64, Vec<u64>)> = streams
        .iter()
        .map(|(_, _, bytes, _)| {
            let head = handles.take();
            (head, bytes.chunks(PART).map(|_| handles.take()).collect())
        })
        .collect();
    out.str(0, "DICTIONARY");
    out.handle(5, dictionary);
    out.handle(330, root);
    out.str(100, "AcDbDictionary");
    out.int(281, 1);
    for ((name, ..), (head, parts)) in streams.iter().zip(&taken) {
        out.str(3, name);
        out.handle(350, *head);
        for (i, h) in parts.iter().enumerate() {
            out.str(3, &part_name(name, i));
            out.handle(350, *h);
        }
    }
    let begin = |out: &mut Out, h: u64| {
        out.str(0, "XRECORD");
        out.handle(5, h);
        out.handle(330, dictionary);
        out.str(100, "AcDbXrecord");
        out.int(280, 1);
    };
    for ((_, format, bytes, digest), (head, parts)) in streams.iter().zip(&taken) {
        begin(&mut out, *head);
        out.str(1, format);
        out.int(90, i64::try_from(bytes.len()).unwrap_or(i64::MAX));
        out.int(91, i64::try_from(parts.len()).unwrap_or(i64::MAX));
        if let Some(digest) = digest {
            out.str(1, digest);
        }
        for (part, h) in bytes.chunks(PART).zip(parts) {
            begin(&mut out, *h);
            for group in part.chunks(GROUP) {
                out.str(310, &hex(group));
            }
        }
    }
    (dictionary, out.s)
}

fn part_name(stream: &str, i: usize) -> String {
    format!("{stream}_{:04}", i + 1)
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
                let format = texts.next().map(|g| g.text());
                if format == Some(FORMAT) || format == Some(LINKS_FORMAT) {
                    let number = |code| {
                        data.iter()
                            .find(|g| g.code == code)
                            .and_then(|g| g.text().parse::<u64>().ok())
                    };
                    let digest = match format {
                        Some(FORMAT) => texts.next().map(|g| g.text().to_owned()),
                        _ => Some(String::new()),
                    };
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
    let stream = |name: &str, length: u64, count: u64| {
        let mut bytes = Vec::new();
        for i in 0..usize::try_from(count).unwrap_or(usize::MAX) {
            bytes.extend_from_slice(parts.get(entries.get(&part_name(name, i))?)?);
        }
        (u64::try_from(bytes.len()).ok() == Some(length)).then_some(bytes)
    };
    let links = entries
        .get(LINKS)
        .and_then(|h| heads.get(h))
        .and_then(|(length, count, _)| stream(LINKS, *length, *count));
    Ok(Own {
        digest: digest.clone(),
        document: stream(RECORD, *length, *count).ok_or_else(cut)?,
        links,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(bytes: usize) -> Own {
        Own {
            digest: "ab12".repeat(16),
            document: (0..bytes).map(|i| (i * 31 % 251) as u8).collect(),
            links: None,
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

    /// The links come back with the document, and one without them, or with a part of them lost, still has it.
    #[test]
    fn the_links_come_back_beside_the_document() {
        let own = Own {
            links: Some((0..PART + 9).map(|i| (i * 7 % 241) as u8).collect()),
            ..sample(700)
        };
        let dxf = file(&own);
        assert_eq!(read(&dxf), Some(Ok(own.clone())));
        let text = String::from_utf8(dxf).expect("text");
        let lost = text.replacen("BAG_0002", "BASKA_0002", 1);
        assert_eq!(read(lost.as_bytes()), Some(Ok(Own { links: None, ..own })));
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
