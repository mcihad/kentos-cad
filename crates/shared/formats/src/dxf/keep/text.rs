//! KentOS's groups as the file writes its own: its line endings, its version's codes and letters.
use std::collections::HashMap;

use super::super::strings::Decoder;
use super::parts::Group;
use crate::text::{Encoding, windows1254_byte};

/// How the file's text is written.
#[derive(Clone, Debug)]
pub struct Style {
    pub version: String,
    /// The file's strings are UTF-8 (2007 on, or an older file whose letters are).
    pub utf8: bool,
    pub turkish: bool,
    pub crlf: bool,
    /// The file's anonymous blocks the drawing has under names of its own, both in upper case (docs/adr/9518).
    pub lent: HashMap<String, String>,
}

impl Style {
    pub fn of(bytes: &[u8], version: &str, codepage: &str) -> Self {
        let line = bytes.iter().position(|b| *b == b'\n').unwrap_or(0);
        Style {
            version: version.to_owned(),
            utf8: version >= "AC1021" || (!bytes.is_ascii() && std::str::from_utf8(bytes).is_ok()),
            turkish: codepage.is_empty() || codepage.eq_ignore_ascii_case("ANSI_1254"),
            crlf: line > 0 && bytes[line - 1] == b'\r',
            lent: HashMap::new(),
        }
    }

    pub fn end(&self) -> &'static [u8] {
        if self.crlf { b"\r\n" } else { b"\n" }
    }

    /// Whether the file's version has the group: a colour and transparency of its own from 2004 on, a material and a
    /// shadow from 2007 on.
    pub fn has(&self, kind: &str, code: i32) -> bool {
        let v = self.version.as_str();
        match code {
            420..=449 => v >= "AC1018",
            284 | 347 | 348 if kind != "DIMSTYLE" => v >= "AC1021",
            345..=347 if kind == "DIMSTYLE" => v >= "AC1021",
            45 | 63 | 90 if kind == "MTEXT" => v >= "AC1018",
            _ => true,
        }
    }

    pub fn put(&self, out: &mut Vec<u8>, code: i32, value: &str) {
        let pad: &[u8] = match code {
            0..=9 => b"  ",
            10..=99 => b" ",
            _ => b"",
        };
        out.extend_from_slice(pad);
        out.extend_from_slice(code.to_string().as_bytes());
        out.extend_from_slice(self.end());
        if self.utf8 || value.is_ascii() {
            out.extend_from_slice(value.as_bytes());
        } else {
            for c in value.chars() {
                match c {
                    c if c.is_ascii() => out.push(c as u8),
                    c => match windows1254_byte(c).filter(|_| self.turkish) {
                        Some(b) => out.push(b),
                        None => {
                            let mut units = [0; 2];
                            for u in c.encode_utf16(&mut units) {
                                out.extend_from_slice(format!("\\U+{u:04X}").as_bytes());
                            }
                        }
                    },
                }
            }
        }
        out.extend_from_slice(self.end());
    }

    pub fn group(&self, out: &mut Vec<u8>, g: &Group<'_>) {
        self.put(out, g.code, &String::from_utf8_lossy(g.value));
    }

    pub fn handle(&self, out: &mut Vec<u8>, code: i32, handle: u64) {
        self.put(out, code, &format!("{handle:X}"));
    }

    /// The file's own value as text.
    pub fn read(&self, value: &[u8]) -> String {
        let enc = match (self.utf8, self.turkish) {
            (true, _) => Encoding::Utf8,
            (false, true) => Encoding::Windows1254,
            (false, false) => Encoding::Windows1252,
        };
        Decoder { enc }.string(value)
    }

    /// The file's own name, for comparing: upper case; an anonymous block's the drawing's name for it.
    pub fn name(&self, value: &[u8]) -> String {
        let name = self.read(value).trim().to_uppercase();
        match self.lent.get(&name) {
            Some(own) => own.clone(),
            None => name,
        }
    }
}
