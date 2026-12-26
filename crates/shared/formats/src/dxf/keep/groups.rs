//! The object groups of a kept file (docs/adr/9510): a group made, changed, renamed or taken apart reaches the file's
//! ACAD_GROUP dictionary. A group that did not change stays as it was, and so do the members KentOS does not read.
use std::collections::{BTreeSet, HashMap, HashSet};

use super::Links;
use super::merge::Merge;
use super::parts::{Groups, Rec, entries};
use super::side::{Side, Stands, upper};

const DICTIONARY: &str = "ACAD_GROUP";
/// The groups that say what a GROUP is, apart from its members: its description, whether it has no name, whether
/// picking one of its objects picks it.
const SAID: [i32; 3] = [300, 70, 71];

/// A group as KentOS wrote it: its members are the model's objects, by their keys.
struct Ours<'a> {
    name: String,
    rec: Rec<'a>,
    members: Vec<String>,
}

impl<'a> Ours<'a> {
    fn holds(&self) -> HashSet<&str> {
        self.members.iter().map(String::as_str).collect()
    }

    fn says(&self, code: i32) -> Option<&'a [u8]> {
        self.rec.first(code).map(|g| g.value)
    }
}

/// The handle of the root dictionary's list of groups.
fn list(side: &Side<'_>) -> Option<u64> {
    let root = side.file.root()?;
    let named = |(name, _): &(&[u8], u64)| upper(name) == DICTIONARY;
    entries(root).into_iter().find(named).map(|(_, h)| h)
}

fn groups<'a>(side: &Side<'a>) -> Vec<Ours<'a>> {
    let mut keys: HashMap<u64, &str> = HashMap::new();
    for held in &side.model {
        for item in &side.model_items[held.items.clone()] {
            keys.insert(item.head.handle, &held.key);
        }
    }
    let Some(Stands::Object(dictionary)) = list(side).and_then(|h| side.stands(h)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (name, h) in entries(dictionary) {
        let Some(Stands::Object(rec)) = side.stands(h).filter(|_| h != 0) else {
            continue;
        };
        let mut members: Vec<String> = Vec::new();
        let mut seen = HashSet::new();
        for g in rec.groups().filter(|g| g.code == 340) {
            if let Some(key) = keys.get(&g.handle())
                && seen.insert(*key)
            {
                members.push((*key).to_owned());
            }
        }
        out.push(Ours {
            name: String::from_utf8_lossy(name).into_owned(),
            rec: *rec,
            members,
        });
    }
    out
}

/// Each of `now`'s groups' place among `base`'s: the one of its name, else the one with its objects (renamed).
fn paired(base: &[Ours<'_>], now: &[Ours<'_>]) -> Vec<Option<usize>> {
    let mut free: BTreeSet<usize> = (0..base.len()).collect();
    let mut out: Vec<Option<usize>> = now
        .iter()
        .map(|n| {
            let found = free
                .iter()
                .copied()
                .find(|i| base[*i].name.to_uppercase() == n.name.to_uppercase())?;
            free.remove(&found);
            Some(found)
        })
        .collect();
    for (n, to) in now.iter().zip(&mut out).filter(|(_, to)| to.is_none()) {
        let holds = n.holds();
        *to = free.iter().copied().find(|i| base[*i].holds() == holds);
        if let Some(i) = to {
            free.remove(i);
        }
    }
    out
}

/// `text` without the reactors that point at `gone`.
fn without_reactors(text: &[u8], gone: &BTreeSet<u64>) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let (mut inside, mut from) = (false, 0);
    let mut groups = Groups::new(text);
    while let Some(g) = groups.next() {
        let piece = &text[from..groups.at];
        from = groups.at;
        if g.code == 102 {
            inside = g.is(102, "{ACAD_REACTORS");
        }
        if !(inside && g.code == 330 && gone.contains(&g.handle())) {
            out.extend_from_slice(piece);
        }
    }
    out
}

impl<'a> Merge<'a, '_> {
    /// What the drawing's groups changed since it was opened; after its objects, whose records they list. `links` the
    /// records the objects came from.
    pub fn groups_changed(&mut self, links: &Links) {
        let (base, now) = (groups(self.base), groups(self.now));
        if base.is_empty() && now.is_empty() {
            return;
        }
        let old: HashMap<&str, &[u64]> = links
            .model
            .iter()
            .map(|(k, h)| (k.as_str(), h.as_slice()))
            .collect();
        let new: HashMap<String, Vec<u64>> = self.links.model.iter().cloned().collect();
        let theirs = self.their_groups(&base, &old);
        let dictionary = self.inside(self.root).get(DICTIONARY).copied();
        let pairs = paired(&base, &now);
        // An entry a renamed or removed group leaves is free for the ones that come.
        let mut coming: Vec<(String, u64)> = Vec::new();
        for (n, to) in now.iter().zip(&pairs) {
            let b = to.map(|i| &base[i]);
            let there = to.and_then(|i| theirs[i]);
            let Some((b, f)) = b.zip(there) else {
                // One the file does not have is written when it is new, or when it changed.
                if b.is_none_or(|b| b.name != n.name || !self.alike_group(b, n)) {
                    coming.extend(self.made(n, &new).map(|h| (n.name.clone(), h)));
                }
                continue;
            };
            self.regroup(&f, b, n, &old, &new);
            if b.name != n.name {
                self.leave(dictionary, f.handle);
                coming.push((n.name.clone(), f.handle));
            }
        }
        let kept: HashSet<usize> = pairs.iter().flatten().copied().collect();
        let here: HashSet<&str> = self.now.model.iter().map(|h| h.key.as_str()).collect();
        let mut removed = BTreeSet::new();
        for (i, b) in base.iter().enumerate().filter(|(i, _)| !kept.contains(i)) {
            let Some(f) = theirs[i] else {
                continue;
            };
            // Its objects were erased, not the group: the members KentOS does not read keep it.
            let erased = b.members.iter().all(|k| !here.contains(k.as_str()));
            let ours: HashSet<u64> = b
                .members
                .iter()
                .filter_map(|k| old.get(k.as_str()))
                .flat_map(|h| h.iter().copied())
                .collect();
            let others = f.groups().any(|g| {
                let h = g.handle();
                g.code == 340 && h != 0 && !ours.contains(&h) && !self.gone.contains(&h)
            });
            if erased && others {
                continue;
            }
            self.leave(dictionary, f.handle);
            self.gone.insert(f.handle);
            self.counts.removed += 1;
            removed.insert(f.handle);
        }
        if !removed.is_empty() {
            for text in self.changed.values_mut() {
                *text = without_reactors(text, &removed);
            }
        }
        if coming.is_empty() {
            return;
        }
        let Some(dictionary) = dictionary.or_else(|| self.new_list()) else {
            return;
        };
        for (name, h) in coming {
            let name = self.free_entry(dictionary, &name);
            self.more.entry(dictionary).or_default().push((name, h));
        }
    }

    /// The file's GROUP behind each of the groups KentOS read: the one of its name with its objects, else the one with
    /// its objects (KentOS gave it another name), else the one of its name.
    fn their_groups(&self, base: &[Ours<'_>], old: &HashMap<&str, &[u64]>) -> Vec<Option<Rec<'a>>> {
        let mut keys: HashMap<u64, &str> = HashMap::new();
        for (key, handles) in old {
            for h in *handles {
                keys.insert(*h, key);
            }
        }
        let names: HashMap<u64, String> = self
            .inside(self.root)
            .get(DICTIONARY)
            .map(|d| self.inside(*d))
            .unwrap_or_default()
            .into_iter()
            .map(|(name, h)| (h, name))
            .collect();
        let mut free: Vec<(Rec<'a>, HashSet<&str>)> = self
            .file
            .objects()
            .iter()
            .filter(|o| o.kind == "GROUP")
            .map(|o| {
                let members = o.groups().filter(|g| g.code == 340);
                let holds = members.filter_map(|g| keys.get(&g.handle()).copied());
                (*o, holds.collect())
            })
            .collect();
        let mut out: Vec<Option<Rec<'a>>> = vec![None; base.len()];
        for (by_name, by_objects) in [(true, true), (false, true), (true, false)] {
            for (b, to) in base.iter().zip(&mut out).filter(|(_, to)| to.is_none()) {
                let (name, holds) = (b.name.to_uppercase(), b.holds());
                let found = free.iter().position(|(f, members)| {
                    (!by_name || names.get(&f.handle) == Some(&name))
                        && (!by_objects || *members == holds)
                });
                *to = found.map(|i| free.remove(i).0);
            }
        }
        out
    }

    /// Whether two groups say the same of themselves and have the same objects.
    fn alike_group(&self, b: &Ours<'_>, n: &Ours<'_>) -> bool {
        SAID.iter().all(|c| b.says(*c) == n.says(*c)) && b.holds() == n.holds()
    }

    /// What changed in the group put into the file's record `f`.
    fn regroup(
        &mut self,
        f: &Rec<'a>,
        b: &Ours<'a>,
        n: &Ours<'a>,
        old: &HashMap<&str, &[u64]>,
        new: &HashMap<String, Vec<u64>>,
    ) {
        let (was, is) = (b.holds(), n.holds());
        let had = |key: &str| old.get(key).copied().unwrap_or_default();
        let left: HashSet<u64> = b
            .members
            .iter()
            .filter(|k| !is.contains(k.as_str()))
            .flat_map(|k| had(k).iter().copied())
            .collect();
        // The objects that came, and the records an object that stays got since.
        let come: Vec<u64> = n
            .members
            .iter()
            .flat_map(|k| {
                let before: &[u64] = if was.contains(k.as_str()) {
                    had(k)
                } else {
                    &[]
                };
                let after = new.get(k).map_or(&[][..], Vec::as_slice);
                after.iter().copied().filter(|h| !before.contains(h))
            })
            .collect();
        let said: Vec<i32> = SAID
            .into_iter()
            .filter(|c| b.says(*c) != n.says(*c))
            .collect();
        if left.is_empty() && come.is_empty() && said.is_empty() {
            return;
        }
        let (mut head, mut members, mut tail) = (Vec::new(), Vec::new(), Vec::new());
        let mut listed = HashSet::new();
        let mut missing = said.clone();
        let mut groups = f.groups();
        let mut from = 0;
        while let Some(g) = groups.next() {
            let piece = &f.text[from..groups.at];
            from = groups.at;
            if g.code == 340 && tail.is_empty() {
                let h = g.handle();
                if !left.contains(&h) && !self.gone.contains(&h) && listed.insert(h) {
                    members.extend_from_slice(piece);
                }
                continue;
            }
            // Extended data and whatever else follows the members.
            if g.code == 1001 || !listed.is_empty() || !tail.is_empty() {
                tail.extend_from_slice(piece);
                continue;
            }
            match n.rec.first(g.code).filter(|_| said.contains(&g.code)) {
                Some(ours) => {
                    missing.retain(|c| *c != g.code);
                    self.style.group(&mut head, &ours);
                }
                None => head.extend_from_slice(piece),
            }
        }
        for ours in missing.iter().filter_map(|c| n.rec.first(*c)) {
            self.style.group(&mut head, &ours);
        }
        for h in come {
            if !self.gone.contains(&h) && listed.insert(h) {
                self.style.handle(&mut members, 340, h);
            }
        }
        head.extend_from_slice(&members);
        head.extend_from_slice(&tail);
        self.changed.insert(f.handle, head);
        self.counts.changed += 1;
    }

    /// A group the file does not have, written; its handle.
    fn made(&mut self, n: &Ours<'a>, new: &HashMap<String, Vec<u64>>) -> Option<u64> {
        let members: Vec<u64> = n
            .members
            .iter()
            .filter_map(|k| new.get(k))
            .flatten()
            .copied()
            .collect();
        if members.is_empty() {
            return None;
        }
        let mut end = 0;
        let mut groups = n.rec.groups();
        while groups.next().is_some_and(|g| g.code != 340) {
            end = groups.at;
        }
        let owner = match self.inside(self.root).get(DICTIONARY) {
            Some(there) => *there,
            None => self.new_list()?,
        };
        let handle = self.take();
        let head = Rec {
            text: &n.rec.text[..end],
            ..n.rec
        };
        let mut text = self.write(&head, handle, owner);
        for h in members {
            self.style.handle(&mut text, 340, h);
        }
        self.new_objects.extend_from_slice(&text);
        self.counts.added += 1;
        Some(handle)
    }

    /// The list of groups in a file that has none.
    fn new_list(&mut self) -> Option<u64> {
        let ours = list(self.now)?;
        if let Some(there) = self.map.get(&ours) {
            return Some(*there);
        }
        let Some(Stands::Object(dictionary)) = self.now.stands(ours).cloned() else {
            return None;
        };
        Some(self.object(&dictionary))
    }

    /// The entry of the object `h` leaves the list of groups.
    fn leave(&mut self, dictionary: Option<u64>, h: u64) {
        let Some(d) = dictionary else {
            return;
        };
        let names: Vec<String> = self
            .inside(d)
            .into_iter()
            .filter(|(_, there)| *there == h)
            .map(|(name, _)| name)
            .collect();
        self.less.entry(d).or_default().extend(names);
    }
}
