//! SORTENTSTABLE: source handles are sort keys, not KentOS entity identities.
use super::clips::Filter;
use super::entity::Parsed;
use super::lexer::{Lexer, Pair};
use super::strings::Decoder;
use crate::num::parse_real;
use kentos_contracts::Vec2;
use std::collections::HashMap;

/// What the drawing's objects say, read in one pass over the file.
#[derive(Debug, Default)]
pub struct Objects {
    /// SORTENTSTABLE: source handle → sort key.
    pub order: HashMap<u64, u64>,
    /// Whether its wipeouts show their frames (WIPEOUTVARIABLES' 70; none: no such object).
    pub wipeout_frames: Option<bool>,
    /// Each IMAGEDEF's file (its 1) by its handle (docs/adr/9227).
    pub images: HashMap<u64, String>,
    /// The clipped inserts' filters by the insert's extension dictionary (docs/adr/9502).
    pub filters: HashMap<u64, Filter>,
}

/// The drawing's objects (see [`Objects`]).
pub fn mapping(bytes: &[u8], dec: Decoder) -> Result<Objects, String> {
    let mut lex = Lexer::new(bytes);
    let mut in_wipeouts = false;
    let mut frames = None;
    let mut in_image = false;
    let mut image: Option<u64> = None;
    let mut images = HashMap::new();
    let mut in_table = false;
    let mut links = Links::default();
    let mut subclass = false;
    let mut entity = None;
    let mut out = HashMap::new();
    let mut sort_var = false;
    let mut enabled = true;
    while let Some(p) = lex.next()? {
        if p.code == 9 {
            sort_var = p.text().trim() == "$SORTENTS";
        }
        if sort_var && p.code == 70 {
            enabled = p.text().trim().parse::<u32>().unwrap_or(16) & 16 != 0;
            sort_var = false;
        }
        links.take(&p);
        if in_wipeouts && p.code == 70 {
            frames = Some(p.text().trim().parse::<i64>().unwrap_or(1) != 0);
        }
        if in_image && p.code == 5 {
            image = u64::from_str_radix(p.text().trim(), 16).ok();
        }
        if in_image
            && p.code == 1
            && let Some(h) = image.take()
        {
            // The file's name is the drawing's string: in its code page (docs/adr/9401 §3).
            images.insert(h, dec.string(p.value).trim().to_string());
        }
        if p.code == 0 {
            in_wipeouts = p.text().eq_ignore_ascii_case("WIPEOUTVARIABLES");
            in_image = p.text().eq_ignore_ascii_case("IMAGEDEF");
            image = None;
            in_table = p.text().eq_ignore_ascii_case("SORTENTSTABLE");
            subclass = false;
            entity = None;
        } else if in_table && p.code == 100 {
            subclass = p.text() == "AcDbSortentsTable";
        } else if in_table && subclass && p.code == 331 {
            entity = u64::from_str_radix(p.text().trim(), 16).ok();
        } else if in_table
            && subclass
            && p.code == 5
            && let (Some(entity), Ok(sort)) =
                (entity.take(), u64::from_str_radix(p.text().trim(), 16))
        {
            out.insert(entity, sort);
        }
    }
    if !enabled {
        out.clear();
    }
    Ok(Objects {
        order: out,
        wipeout_frames: frames,
        images,
        filters: links.done(),
    })
}

/// The object a [`Links`] walk stands in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum At {
    #[default]
    Other,
    Dictionary,
    Filter,
}

/// The way from an insert's extension dictionary to its clipping (docs/adr/9502): the dictionaries' ACAD_FILTER and
/// SPATIAL entries, and the SPATIAL_FILTERs.
#[derive(Default)]
struct Links {
    at: At,
    /// The object's handle, and whether a `{…}` group of it is being read.
    own: Option<u64>,
    group: bool,
    /// The dictionary entry's name just read, when it is one of the two.
    entry: Option<&'static str>,
    acad: HashMap<u64, u64>,
    spatial: HashMap<u64, u64>,
    filters: HashMap<u64, Filter>,
    /// The filter being read: its corners, its flags and its 40s.
    ring: Vec<Vec2>,
    on: bool,
    depth: bool,
    reals: Vec<f64>,
}

impl Links {
    fn take(&mut self, p: &Pair<'_>) {
        if p.code == 0 {
            self.close();
            self.at = match p.text() {
                "DICTIONARY" => At::Dictionary,
                "SPATIAL_FILTER" => At::Filter,
                _ => At::Other,
            };
            return;
        }
        if self.at == At::Other {
            return;
        }
        if p.code == 102 {
            self.group = p.text().starts_with('{');
            return;
        }
        if self.group {
            return;
        }
        let handle = || u64::from_str_radix(p.text().trim(), 16).ok();
        let real = || parse_real(p.text()).unwrap_or(f64::NAN);
        match (self.at, p.code) {
            (_, 5) => self.own = handle(),
            (At::Dictionary, 3) => {
                self.entry = match p.text().trim() {
                    "ACAD_FILTER" => Some("ACAD_FILTER"),
                    "SPATIAL" => Some("SPATIAL"),
                    _ => None,
                }
            }
            (At::Dictionary, 350 | 360) => {
                if let (Some(name), Some(own), Some(h)) = (self.entry.take(), self.own, handle()) {
                    let list = if name == "SPATIAL" {
                        &mut self.spatial
                    } else {
                        &mut self.acad
                    };
                    list.insert(own, h);
                }
            }
            (At::Filter, 10) => self.ring.push(Vec2 { x: real(), y: 0.0 }),
            (At::Filter, 20) => {
                if let Some(last) = self.ring.last_mut() {
                    last.y = real();
                }
            }
            (At::Filter, 71) => self.on = p.text().trim() != "0",
            (At::Filter, 72 | 73) => self.depth |= p.text().trim() != "0",
            (At::Filter, 40) => self.reals.push(real()),
            _ => {}
        }
    }

    /// The object read ends.
    fn close(&mut self) {
        if self.at == At::Filter
            && let Some(own) = self.own
        {
            // A front distance (40) comes before the matrices: they are the last 24.
            let from = self.reals.len().saturating_sub(24);
            let matrix = |k: usize| -> [f64; 12] {
                std::array::from_fn(|i| {
                    self.reals
                        .get(from + k * 12 + i)
                        .copied()
                        .unwrap_or(super::clips::IDENTITY[i])
                })
            };
            let filter = Filter {
                on: self.on,
                depth: self.depth,
                to_block: matrix(0),
                to_plane: matrix(1),
                ring: std::mem::take(&mut self.ring),
            };
            self.filters.insert(own, filter);
        }
        self.ring.clear();
        self.reals.clear();
        self.on = true;
        self.depth = false;
        self.own = None;
        self.group = false;
        self.entry = None;
    }

    fn done(mut self) -> HashMap<u64, Filter> {
        self.close();
        let mut out = HashMap::new();
        for (dictionary, list) in &self.acad {
            if let Some(f) = self.spatial.get(list).and_then(|h| self.filters.get(h)) {
                out.insert(*dictionary, f.clone());
            }
        }
        out
    }
}

pub fn reorder(entities: &mut [Parsed], map: &HashMap<u64, u64>) {
    if entities
        .iter()
        .any(|e| e.handle.is_some_and(|h| map.contains_key(&h)))
    {
        // Stable sort: equal keys keep their source order; sort handle 0 is last.
        entities.sort_by_key(|e| {
            let handle = e.handle.unwrap_or(u64::MAX);
            let key = map.get(&handle).copied().unwrap_or(handle);
            if key == 0 { u64::MAX } else { key }
        });
    }
}
