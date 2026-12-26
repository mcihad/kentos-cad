//! A DXF file as its records, each the bytes it has in the file: what a save writes back as it was (`keep`). Nothing is
//! interpreted here but where a record starts, its kind, its handle and its owner.
use std::collections::HashMap;

/// A group of a record: its code, its value without the line ending, and where the pair ends.
#[derive(Clone, Copy, Debug)]
pub struct Group<'a> {
    pub code: i32,
    pub value: &'a [u8],
}

impl<'a> Group<'a> {
    pub fn text(&self) -> &'a str {
        std::str::from_utf8(self.value).map(str::trim).unwrap_or("")
    }

    pub fn handle(&self) -> u64 {
        u64::from_str_radix(self.text(), 16).unwrap_or(0)
    }

    pub fn is(&self, code: i32, value: &str) -> bool {
        self.code == code && self.text().eq_ignore_ascii_case(value)
    }
}

/// The groups of a record's bytes.
pub struct Groups<'a> {
    bytes: &'a [u8],
    pub at: usize,
}

impl<'a> Groups<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Groups { bytes, at: 0 }
    }

    fn line(&mut self) -> Option<&'a [u8]> {
        let rest = self.bytes.get(self.at..).filter(|r| !r.is_empty())?;
        let (line, next) = match rest.iter().position(|b| *b == b'\n') {
            Some(i) => (&rest[..i], i + 1),
            None => (rest, rest.len()),
        };
        self.at += next;
        Some(line.strip_suffix(b"\r").unwrap_or(line))
    }
}

impl<'a> Iterator for Groups<'a> {
    type Item = Group<'a>;

    fn next(&mut self) -> Option<Group<'a>> {
        let code = std::str::from_utf8(self.line()?)
            .ok()?
            .trim()
            .parse()
            .ok()?;
        Some(Group {
            code,
            value: self.line()?,
        })
    }
}

/// A record: a table's, an entity (without the ones that follow it), an object.
#[derive(Clone, Copy, Debug)]
pub struct Rec<'a> {
    pub kind: &'a str,
    /// 0: the record says none.
    pub handle: u64,
    pub owner: u64,
    pub text: &'a [u8],
}

impl<'a> Rec<'a> {
    pub fn groups(&self) -> Groups<'a> {
        Groups::new(self.text)
    }

    /// The first group `code` of the record.
    pub fn first(&self, code: i32) -> Option<Group<'a>> {
        self.groups().find(|g| g.code == code)
    }

    /// A symbol table record's name.
    pub fn name(&self) -> &'a [u8] {
        self.first(2).map_or(&[], |g| g.value)
    }

    fn of(kind: &'a str, text: &'a [u8]) -> Self {
        let own = if kind == "DIMSTYLE" { 105 } else { 5 };
        let (mut handle, mut owner, mut braces) = (0, 0, false);
        for g in Groups::new(text) {
            match g.code {
                100 | 1001 => break,
                102 => braces = g.value.trim_ascii().starts_with(b"{"),
                c if c == own && handle == 0 => handle = g.handle(),
                330 if !braces && owner == 0 => owner = g.handle(),
                _ => {}
            }
        }
        Rec {
            kind,
            handle,
            owner,
            text,
        }
    }
}

/// An entity with the records that follow it as its own (an INSERT's ATTRIBs, a POLYLINE's VERTEXes, their SEQEND).
#[derive(Clone, Debug)]
pub struct Item<'a> {
    pub head: Rec<'a>,
    pub parts: Vec<Rec<'a>>,
}

impl<'a> Item<'a> {
    pub fn records(&self) -> impl Iterator<Item = &Rec<'a>> {
        std::iter::once(&self.head).chain(&self.parts)
    }

    /// Whether the entity is in a paper space (67).
    pub fn paper(&self) -> bool {
        self.head
            .groups()
            .take_while(|g| g.code != 1001)
            .any(|g| g.is(67, "1"))
    }
}

#[derive(Clone, Debug)]
pub struct Table<'a> {
    pub name: &'a str,
    pub head: Rec<'a>,
    pub records: Vec<Rec<'a>>,
    pub end: &'a [u8],
}

#[derive(Clone, Debug)]
pub struct Block<'a> {
    pub begin: Rec<'a>,
    pub items: Vec<Item<'a>>,
    pub end: Rec<'a>,
}

impl<'a> Block<'a> {
    pub fn name(&self) -> &'a [u8] {
        self.begin.name()
    }
}

/// A header variable with its groups.
#[derive(Clone, Copy, Debug)]
pub struct Variable<'a> {
    pub name: &'a str,
    pub text: &'a [u8],
}

#[derive(Clone, Debug)]
pub enum Body<'a> {
    Header(Vec<Variable<'a>>),
    Classes(Vec<Rec<'a>>),
    Tables(Vec<Table<'a>>),
    Blocks(Vec<Block<'a>>),
    Entities(Vec<Item<'a>>),
    Objects(Vec<Rec<'a>>),
    /// A section kept as it is (a thumbnail, solids' data).
    Other,
}

#[derive(Clone, Debug)]
pub struct Section<'a> {
    pub name: &'a str,
    /// Everything before its first record: `0 SECTION`, its name.
    pub head: &'a [u8],
    pub body: Body<'a>,
    /// All its bytes, ENDSEC with it.
    pub text: &'a [u8],
}

/// A DXF file's records.
#[derive(Clone, Debug)]
pub struct File<'a> {
    pub sections: Vec<Section<'a>>,
}

struct Scan<'a> {
    bytes: &'a [u8],
    groups: Groups<'a>,
}

impl<'a> Scan<'a> {
    /// The bytes from `start` to the next 0 group, the scan left before it.
    fn record(&mut self, start: usize) -> &'a [u8] {
        loop {
            let at = self.groups.at;
            match self.groups.next() {
                Some(g) if g.code != 0 => {}
                _ => {
                    self.groups.at = at;
                    return &self.bytes[start..at];
                }
            }
        }
    }

    /// The next record's kind and where it starts; none at the end.
    fn next(&mut self) -> Option<(&'a str, usize)> {
        let at = self.groups.at;
        self.groups.next().map(|g| (g.text(), at))
    }

    fn rec(&mut self, kind: &'a str, start: usize) -> Rec<'a> {
        let text = self.record(start);
        Rec::of(kind, text)
    }

    /// An entity's record just met, and the ones that follow it as its own.
    fn item(&mut self, kind: &'a str, start: usize) -> Item<'a> {
        let head = self.rec(kind, start);
        let mut parts = Vec::new();
        let follows =
            kind == "POLYLINE" || (kind == "INSERT" && head.groups().any(|g| g.is(66, "1")));
        if !follows {
            return Item { head, parts };
        }
        loop {
            let at = self.groups.at;
            match self.next() {
                Some((k @ ("VERTEX" | "ATTRIB"), at)) => parts.push(self.rec(k, at)),
                Some((k @ "SEQEND", at)) => {
                    parts.push(self.rec(k, at));
                    break;
                }
                _ => {
                    self.groups.at = at;
                    break;
                }
            }
        }
        Item { head, parts }
    }
}

impl<'a> File<'a> {
    /// The file's records; an error when it is no whole ASCII DXF.
    pub fn read(bytes: &'a [u8]) -> Result<Self, String> {
        let start = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            3
        } else {
            0
        };
        let mut s = Scan {
            bytes,
            groups: Groups { bytes, at: start },
        };
        let cut = || "DXF bölümlerine ayrılamadı.".to_owned();
        let mut sections = Vec::new();
        loop {
            let at = s.groups.at;
            let g = s.groups.next().ok_or_else(cut)?;
            if g.is(0, "EOF") {
                return Ok(File { sections });
            }
            if !g.is(0, "SECTION") {
                continue;
            }
            let name = s.groups.next().filter(|g| g.code == 2).ok_or_else(cut)?;
            let name = name.text();
            let upper = name.to_ascii_uppercase();
            let mut body = match upper.as_str() {
                "HEADER" => Body::Header(Vec::new()),
                "CLASSES" => Body::Classes(Vec::new()),
                "TABLES" => Body::Tables(Vec::new()),
                "BLOCKS" => Body::Blocks(Vec::new()),
                "ENTITIES" => Body::Entities(Vec::new()),
                "OBJECTS" => Body::Objects(Vec::new()),
                _ => Body::Other,
            };
            let head = if let Body::Header(vars) = &mut body {
                let head = &bytes[at..s.groups.at];
                variables(&mut s, vars);
                head
            } else {
                s.record(at)
            };
            loop {
                let (kind, from) = s.next().ok_or_else(cut)?;
                if kind.eq_ignore_ascii_case("ENDSEC") {
                    break;
                }
                match &mut body {
                    Body::Classes(list) | Body::Objects(list) => {
                        let r = s.rec(kind, from);
                        list.push(r);
                    }
                    Body::Entities(list) => {
                        let i = s.item(kind, from);
                        list.push(i);
                    }
                    Body::Tables(list) => {
                        if !kind.eq_ignore_ascii_case("TABLE") {
                            s.record(from);
                            continue;
                        }
                        let head = s.rec(kind, from);
                        let mut table = Table {
                            name: std::str::from_utf8(head.name()).map_or("", str::trim),
                            head,
                            records: Vec::new(),
                            end: &[],
                        };
                        loop {
                            let (kind, from) = s.next().ok_or_else(cut)?;
                            if kind.eq_ignore_ascii_case("ENDTAB") {
                                table.end = s.record(from);
                                break;
                            }
                            let r = s.rec(kind, from);
                            table.records.push(r);
                        }
                        list.push(table);
                    }
                    Body::Blocks(list) => {
                        if !kind.eq_ignore_ascii_case("BLOCK") {
                            s.record(from);
                            continue;
                        }
                        let begin = s.rec(kind, from);
                        let mut items = Vec::new();
                        let end = loop {
                            let (kind, from) = s.next().ok_or_else(cut)?;
                            if kind.eq_ignore_ascii_case("ENDBLK") {
                                break s.rec(kind, from);
                            }
                            if kind.eq_ignore_ascii_case("ENDSEC") {
                                return Err(cut());
                            }
                            let i = s.item(kind, from);
                            items.push(i);
                        };
                        list.push(Block { begin, items, end });
                    }
                    Body::Header(_) | Body::Other => {
                        s.record(from);
                    }
                }
            }
            sections.push(Section {
                name,
                head,
                body,
                text: &bytes[at..s.groups.at],
            });
        }
    }

    pub fn header(&self) -> &[Variable<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Header(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    pub fn classes(&self) -> &[Rec<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Classes(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    pub fn tables(&self) -> &[Table<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Tables(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    pub fn table(&self, name: &str) -> Option<&Table<'a>> {
        self.tables()
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(name))
    }

    pub fn blocks(&self) -> &[Block<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Blocks(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    pub fn entities(&self) -> &[Item<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Entities(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    pub fn objects(&self) -> &[Rec<'a>] {
        self.sections
            .iter()
            .find_map(|s| match &s.body {
                Body::Objects(v) => Some(v.as_slice()),
                _ => None,
            })
            .unwrap_or(&[])
    }

    /// A header variable's first value.
    pub fn variable(&self, name: &str) -> Option<&'a str> {
        self.header()
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
            .and_then(|v| Groups::new(v.text).nth(1))
            .map(|g| g.text())
    }

    /// Every record of the file with a handle of its own.
    pub fn records(&self) -> impl Iterator<Item = &Rec<'a>> {
        self.tables()
            .iter()
            .flat_map(|t| std::iter::once(&t.head).chain(&t.records))
            .chain(self.blocks().iter().flat_map(|b| {
                std::iter::once(&b.begin)
                    .chain(b.items.iter().flat_map(Item::records))
                    .chain(std::iter::once(&b.end))
            }))
            .chain(self.entities().iter().flat_map(Item::records))
            .chain(self.objects())
    }

    /// The root dictionary: the object no other owns.
    pub fn root(&self) -> Option<&Rec<'a>> {
        self.objects()
            .iter()
            .find(|o| o.kind == "DICTIONARY" && o.owner == 0)
    }

    /// The objects by their handles.
    pub fn objects_by_handle(&self) -> HashMap<u64, &Rec<'a>> {
        self.objects().iter().map(|o| (o.handle, o)).collect()
    }
}

/// The header's variables, the scan left at the section's ENDSEC.
fn variables<'a>(s: &mut Scan<'a>, out: &mut Vec<Variable<'a>>) {
    let mut open: Option<(&'a str, usize)> = None;
    loop {
        let at = s.groups.at;
        let g = s.groups.next();
        let ends = g.is_none_or(|g| g.code == 0 || g.code == 9);
        if ends && let Some((name, from)) = open.take() {
            out.push(Variable {
                name,
                text: &s.bytes[from..at],
            });
        }
        match g {
            Some(g) if g.code == 9 => open = Some((g.text(), at)),
            Some(g) if g.code != 0 => {}
            _ => {
                s.groups.at = at;
                return;
            }
        }
    }
}

/// Whether a group code holds a handle of another record.
pub fn points(code: i32) -> bool {
    matches!(code, 320..=369 | 390..=399 | 480 | 481 | 1005)
}

/// A dictionary's entries: name and handle.
pub fn entries<'a>(dictionary: &Rec<'a>) -> Vec<(&'a [u8], u64)> {
    let mut out = Vec::new();
    let mut name = None;
    for g in dictionary.groups() {
        match g.code {
            3 => name = Some(g.value),
            350 | 360 => {
                if let Some(n) = name.take() {
                    out.push((n, g.handle()));
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "  0\nSECTION\n  2\nHEADER\n  9\n$ACADVER\n  1\nAC1021\n  9\n$EXTMIN\n 10\n1.0\n 20\n2.0\n  0\nENDSEC\n\
  0\nSECTION\n  2\nTABLES\n  0\nTABLE\n  2\nLAYER\n  5\n2\n 70\n1\n  0\nLAYER\n  5\n10\n330\n2\n100\nAcDbSymbolTableRecord\n  2\n0\n  0\nENDTAB\n  0\nENDSEC\n\
  0\nSECTION\n  2\nBLOCKS\n  0\nBLOCK\n  5\n20\n  2\nKAPI\n  0\nLINE\n  5\n21\n  0\nENDBLK\n  5\n22\n  0\nENDSEC\n\
  0\nSECTION\n  2\nENTITIES\n  0\nINSERT\n  5\n30\n102\n{ACAD_REACTORS\n330\n99\n102\n}\n330\n1F\n100\nAcDbEntity\n 66\n1\n  0\nATTRIB\n  5\n31\n  0\nSEQEND\n  5\n32\n  0\nLINE\n  5\n33\n  0\nENDSEC\n\
  0\nSECTION\n  2\nOBJECTS\n  0\nDICTIONARY\n  5\nC\n330\n0\n100\nAcDbDictionary\n  3\nA\n350\nD\n  0\nENDSEC\n\
  0\nSECTION\n  2\nTHUMBNAILIMAGE\n 90\n4\n310\nAABB\n  0\nENDSEC\n  0\nEOF\n";

    #[test]
    fn a_file_is_its_records_and_their_bytes_are_the_file() {
        let f = File::read(FILE.as_bytes()).expect("reads");
        assert_eq!(f.variable("$ACADVER"), Some("AC1021"));
        assert_eq!(f.header().len(), 2);
        assert_eq!(f.table("LAYER").expect("the table").records[0].handle, 0x10);
        assert_eq!(f.blocks()[0].items[0].head.handle, 0x21);
        assert_eq!(f.blocks()[0].end.handle, 0x22);
        let e = f.entities();
        assert_eq!((e.len(), e[0].parts.len()), (2, 2));
        assert_eq!((e[0].head.handle, e[0].head.owner), (0x30, 0x1F));
        assert_eq!(entries(f.root().expect("the root")), [(&b"A"[..], 0xD)]);
        let whole: usize = f.sections.iter().map(|s| s.text.len()).sum();
        assert_eq!(whole + "  0\nEOF\n".len(), FILE.len());
        assert_eq!(f.sections[5].name, "THUMBNAILIMAGE");
    }

    #[test]
    fn a_cut_file_is_refused() {
        assert!(File::read(&FILE.as_bytes()[..FILE.len() - 40]).is_err());
        assert!(File::read(b"").is_err());
    }
}
