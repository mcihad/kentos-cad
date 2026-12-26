//! The records of the file behind a drawing's objects (`Links`): taken from a file KentOS wrote whole, and kept in the
//! file itself beside its document (`own`), so a drawing opened again is saved into its file.
use std::collections::HashMap;

use super::parts::{File, Item};
use super::side::{Side, Written, upper};
use super::{BlockLinks, Links, NeedsWhole};

/// What the packed bytes start with; another number is another layout and is not read.
const LAYOUT: u8 = 1;

#[derive(Default)]
struct Pack(Vec<u8>);

impl Pack {
    fn number(&mut self, mut n: u64) {
        while n > 0x7f {
            self.0.push((n & 0x7f) as u8 | 0x80);
            n >>= 7;
        }
        self.0.push(n as u8);
    }

    fn count(&mut self, n: usize) {
        self.number(n as u64);
    }

    fn text(&mut self, t: &str) {
        self.count(t.len());
        self.0.extend_from_slice(t.as_bytes());
    }

    /// Handles as their steps from the one before: a drawing's run on.
    fn handles(&mut self, last: &mut u64, list: &[u64]) {
        self.count(list.len());
        for h in list {
            let step = h.wrapping_sub(*last) as i64;
            self.number(((step << 1) ^ (step >> 63)) as u64);
            *last = *h;
        }
    }
}

struct Unpack<'a>(&'a [u8]);

impl Unpack<'_> {
    fn number(&mut self) -> Option<u64> {
        let mut n = 0u64;
        for shift in (0..64).step_by(7) {
            let (b, rest) = self.0.split_first()?;
            self.0 = rest;
            n |= u64::from(b & 0x7f).checked_shl(shift)?;
            if b & 0x80 == 0 {
                return Some(n);
            }
        }
        None
    }

    /// A count of things that take a byte each at least.
    fn count(&mut self) -> Option<usize> {
        usize::try_from(self.number()?)
            .ok()
            .filter(|n| *n <= self.0.len())
    }

    fn text(&mut self) -> Option<String> {
        let n = self.count()?;
        let (t, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        String::from_utf8(t.to_vec()).ok()
    }

    fn handles(&mut self, last: &mut u64) -> Option<Vec<u64>> {
        (0..self.count()?)
            .map(|_| {
                let z = self.number()?;
                let step = (z >> 1) as i64 ^ -((z & 1) as i64);
                *last = last.wrapping_add(step as u64);
                Some(*last)
            })
            .collect()
    }
}

impl Links {
    /// The links in bytes, the drawing's objects by their places in `order` (its document's).
    pub fn pack(&self, order: &[String]) -> Vec<u8> {
        let mut out = Pack(vec![LAYOUT]);
        let mut last = 0;
        let model: HashMap<&str, &[u64]> = self
            .model
            .iter()
            .map(|(k, h)| (k.as_str(), h.as_slice()))
            .collect();
        out.count(order.len());
        for key in order {
            out.handles(
                &mut last,
                model.get(key.as_str()).copied().unwrap_or_default(),
            );
        }
        out.count(self.blocks.len());
        for b in &self.blocks {
            out.text(&b.name);
            out.count(b.objects.len());
            for o in &b.objects {
                out.handles(&mut last, o);
            }
            out.handles(&mut last, &b.attributes);
        }
        out.count(self.sheets.len());
        for (id, objects) in &self.sheets {
            out.text(id);
            out.count(objects.len());
            for (key, o) in objects {
                out.text(key);
                out.handles(&mut last, o);
            }
        }
        out.count(self.joined.len());
        for (a, b) in &self.joined {
            out.handles(&mut last, &[*a, *b]);
        }
        out.0
    }

    /// [`Links::pack`]'s bytes back; none when they are not of a drawing with these objects.
    pub fn unpack(bytes: &[u8], order: &[String]) -> Option<Links> {
        let (layout, rest) = bytes.split_first()?;
        if *layout != LAYOUT {
            return None;
        }
        let mut from = Unpack(rest);
        let mut last = 0;
        if from.count()? != order.len() {
            return None;
        }
        let mut links = Links::default();
        for key in order {
            links.model.push((key.clone(), from.handles(&mut last)?));
        }
        for _ in 0..from.count()? {
            let name = from.text()?;
            let mut objects = Vec::new();
            for _ in 0..from.count()? {
                objects.push(from.handles(&mut last)?);
            }
            links.blocks.push(BlockLinks {
                name,
                objects,
                attributes: from.handles(&mut last)?,
            });
        }
        for _ in 0..from.count()? {
            let id = from.text()?;
            let mut objects = Vec::new();
            for _ in 0..from.count()? {
                objects.push((from.text()?, from.handles(&mut last)?));
            }
            links.sheets.push((id, objects));
        }
        for _ in 0..from.count()? {
            let [a, b] = from.handles(&mut last)?.try_into().ok()?;
            links.joined.push((a, b));
        }
        from.0.is_empty().then_some(links)
    }
}

/// The records of a drawing in the file KentOS wrote for it.
pub fn of_written(written: &Written<'_>) -> Result<Links, NeedsWhole> {
    let file = File::read(written.dxf).map_err(NeedsWhole)?;
    let side = Side::new(&file, written);
    let of = |items: &[&Item<'_>]| -> Vec<u64> { items.iter().map(|i| i.head.handle).collect() };
    let mut blocks: Vec<BlockLinks> = Vec::new();
    for b in file.blocks() {
        let name = upper(b.name());
        let Some(there) = side.blocks.get(&name).filter(|_| !name.starts_with('*')) else {
            continue;
        };
        let items: Vec<&Item> = b.items.iter().collect();
        let end = there.parts.last().map_or(0, |r| r.end);
        blocks.push(BlockLinks {
            objects: there.parts.iter().map(|r| of(&items[r.clone()])).collect(),
            attributes: of(&items[end..]),
            name,
        });
    }
    Ok(Links {
        model: side
            .model
            .iter()
            .map(|h| (h.key.clone(), of(&side.model_items[h.items.clone()])))
            .collect(),
        blocks,
        sheets: side
            .sheets
            .iter()
            .map(|s| {
                let held = &s.held;
                let of = held
                    .iter()
                    .map(|h| (h.key.clone(), of(&s.items[h.items.clone()])))
                    .collect();
                (s.id.clone(), of)
            })
            .collect(),
        joined: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_come_back_from_their_bytes() {
        let keys: Vec<String> = ["a", "b", "c"].map(str::to_owned).to_vec();
        let links = Links {
            model: vec![
                ("a".into(), vec![0x2f, 0x30]),
                ("b".into(), Vec::new()),
                ("c".into(), vec![u64::MAX, 1]),
            ],
            blocks: vec![BlockLinks {
                name: "KAPI Ç".into(),
                objects: vec![vec![9], vec![]],
                attributes: vec![12, 11],
            }],
            sheets: vec![("p1".into(), vec![("i1".into(), vec![70])])],
            joined: vec![(5, 6), (900, 2)],
        };
        let bytes = links.pack(&keys);
        assert_eq!(Links::unpack(&bytes, &keys), Some(links));
        // Another drawing's, cut or longer: no links rather than wrong ones.
        assert_eq!(Links::unpack(&bytes, &keys[..2]), None);
        for n in 0..bytes.len() {
            assert_eq!(Links::unpack(&bytes[..n], &keys), None, "{n}");
        }
        assert_eq!(Links::unpack(&[&bytes[..], &[0]].concat(), &keys), None);
    }
}
