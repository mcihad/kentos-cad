//! Changing only what changed in a record of the file: the groups KentOS wrote otherwise than it did when the drawing
//! was opened, put where the file has them. The rest of the record, what KentOS does not read among it, stays as it
//! is. When the file says the thing another way than KentOS does, there is nothing to put a value into and the caller
//! writes the record anew.
use super::parts::{Group, Rec, points};
use super::side::content;
use crate::num::parse_real;

/// A record's groups in their parts: a subclass (100), an embedded object (101), an extended data application (1001).
struct Parted<'a> {
    list: Vec<(String, Group<'a>)>,
}

fn parted<'a>(groups: impl Iterator<Item = Group<'a>>) -> Parted<'a> {
    let mut scope = String::new();
    let mut list = Vec::new();
    for g in groups {
        match g.code {
            100 => scope = g.text().to_owned(),
            // An object inside the record (an attribute's lines).
            101 => scope = format!("e:{}", g.text()),
            1001 => scope = format!("x:{}", g.text().to_uppercase()),
            _ => {}
        }
        list.push((scope.clone(), g));
    }
    Parted { list }
}

impl<'a> Parted<'a> {
    fn of(&self, scope: &str, code: i32) -> Vec<Group<'a>> {
        self.list
            .iter()
            .filter(|(s, g)| s == scope && g.code == code)
            .map(|(_, g)| *g)
            .collect()
    }

    fn within(&self, scope: &str) -> Vec<Group<'a>> {
        let mine = self.list.iter().filter(|(s, _)| s == scope);
        mine.map(|(_, g)| *g).collect()
    }

    fn scopes(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        for (s, _) in &self.list {
            if !out.contains(&s.as_str()) {
                out.push(s);
            }
        }
        out
    }
}

/// What a patch asks of the merge: whether two references are one, and a value as the file writes it.
pub trait Ground {
    /// Whether the file's group says what KentOS wrote for the drawing as opened.
    fn stands(&self, kind: &str, file: &Group<'_>, base: &Group<'_>) -> bool;
    fn same(&self, kind: &str, base: &Group<'_>, now: &Group<'_>) -> bool;
    /// `group` of the drawing as it is now, written into the file's text; none when the file has no place for it.
    fn put(&mut self, kind: &str, group: &Group<'_>, out: &mut Vec<u8>);
}

/// Whether two numbers are one, written with other digits or scaled there and back.
pub fn near(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    match (parse_real(a), parse_real(b)) {
        (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0),
        _ => false,
    }
}

/// The records whose groups repeat in an order that means something: only their common part takes or loses a group.
fn ordered(kind: &str) -> bool {
    matches!(
        kind,
        "LWPOLYLINE"
            | "HATCH"
            | "SPLINE"
            | "MLINE"
            | "LEADER"
            | "MULTILEADER"
            | "MTEXT"
            | "LTYPE"
            | "WIPEOUT"
            | "IMAGE"
    )
}

enum Edit {
    Set(usize),
    Drop,
}

/// `file`'s record with what changed from `base` to `now`; none when it cannot be said group by group.
pub fn patch(
    ground: &mut impl Ground,
    file: &Rec<'_>,
    base: &Rec<'_>,
    now: &Rec<'_>,
) -> Option<Vec<u8>> {
    if file.kind != base.kind || file.kind != now.kind {
        return None;
    }
    let kind = file.kind;
    let (b, n) = (
        parted(content(base).into_iter()),
        parted(content(now).into_iter()),
    );
    let all: Vec<Group> = file.groups().collect();
    let f = parted(all.iter().copied());
    // A record of the 2000 format on has its parts; one without them is matched as it is.
    let mut edits: Vec<Option<Edit>> = all.iter().map(|_| None).collect();
    // Before which of the file's groups a new one goes.
    let mut added: Vec<(usize, Group)> = Vec::new();
    let mut data: Vec<String> = Vec::new();
    let mut scopes = b.scopes();
    for s in n.scopes() {
        if !scopes.contains(&s) {
            scopes.push(s);
        }
    }
    for scope in scopes {
        if scope.starts_with("x:") {
            let (x, y) = (b.within(scope), n.within(scope));
            if x.len() != y.len() || x.iter().zip(&y).any(|(x, y)| !ground.same(kind, x, y)) {
                data.push(scope.to_owned());
            }
            continue;
        }
        let places: Vec<usize> = (0..all.len()).filter(|i| f.list[*i].0 == scope).collect();
        let mut codes: Vec<i32> = Vec::new();
        for (s, g) in n.list.iter().chain(&b.list) {
            if s == scope && !matches!(g.code, 100 | 101) && !codes.contains(&g.code) {
                codes.push(g.code);
            }
        }
        let common = scope.is_empty() || scope == "AcDbEntity";
        for code in codes {
            let (was, is) = (b.of(scope, code), n.of(scope, code));
            if was.len() == is.len() && was.iter().zip(&is).all(|(w, i)| ground.same(kind, w, i)) {
                continue;
            }
            let there: Vec<usize> = places
                .iter()
                .copied()
                .filter(|i| all[*i].code == code)
                .collect();
            if was.len() == is.len() {
                if there.len() != was.len() {
                    return None;
                }
                for ((at, w), (k, i)) in there.iter().zip(&was).zip(is.iter().enumerate()) {
                    if ground.same(kind, w, i) {
                        continue;
                    }
                    if !ground.stands(kind, &all[*at], w) {
                        return None;
                    }
                    edits[*at] = Some(Edit::Set(find(&n, scope, code, k)?));
                }
            } else if ordered(kind) && !common {
                return None;
            } else if was.is_empty() && is.len() == 1 {
                match there.as_slice() {
                    [] => {
                        let at = if common {
                            places.last().map(|i| i + 1)
                        } else {
                            after(&n, scope, code, &all, &places)
                        }?;
                        added.push((at, is[0]));
                    }
                    // The file says a value KentOS leaves unsaid.
                    [at] => edits[*at] = Some(Edit::Set(find(&n, scope, code, 0)?)),
                    _ => return None,
                }
            } else if is.is_empty() {
                if there.len() > was.len() {
                    return None;
                }
                for at in there {
                    edits[at] = Some(Edit::Drop);
                }
            } else {
                return None;
            }
        }
        // A colour of its own replaces the colour book's name with it.
        let recoloured = |c: i32| {
            places
                .iter()
                .any(|i| all[*i].code == c && edits[*i].is_some())
                || added.iter().any(|(_, g)| g.code == c)
        };
        if common && (recoloured(62) || recoloured(420)) {
            for i in &places {
                if all[*i].code == 430 {
                    edits[*i] = Some(Edit::Drop);
                }
            }
        }
    }
    for (i, (s, _)) in f.list.iter().enumerate() {
        if data.contains(s) {
            edits[i] = Some(Edit::Drop);
        }
    }
    let mut out = Vec::with_capacity(file.text.len() + 64);
    let mut groups = file.groups();
    let mut from = groups.at;
    for (i, edit) in edits.iter().enumerate() {
        for (_, g) in added.iter().filter(|(at, _)| *at == i) {
            ground.put(kind, g, &mut out);
        }
        groups.next();
        match edit {
            None => out.extend_from_slice(&file.text[from..groups.at]),
            Some(Edit::Set(k)) => ground.put(kind, &n.list[*k].1, &mut out),
            Some(Edit::Drop) => {}
        }
        from = groups.at;
    }
    for (_, g) in added.iter().filter(|(at, _)| *at == all.len()) {
        ground.put(kind, g, &mut out);
    }
    for (s, g) in &n.list {
        if data.contains(s) {
            ground.put(kind, g, &mut out);
        }
    }
    Some(out)
}

fn find(list: &Parted<'_>, scope: &str, code: i32, k: usize) -> Option<usize> {
    list.list
        .iter()
        .enumerate()
        .filter(|(_, (s, g))| s == scope && g.code == code)
        .nth(k)
        .map(|(i, _)| i)
}

/// Where in the file's part a group KentOS writes goes: after the last group before it that the file has too.
fn after(
    now: &Parted<'_>,
    scope: &str,
    code: i32,
    all: &[Group<'_>],
    places: &[usize],
) -> Option<usize> {
    let mut before = None;
    for (s, g) in &now.list {
        if s != scope {
            continue;
        }
        if g.code == code {
            break;
        }
        if let Some(at) = places.iter().rev().find(|i| all[**i].code == g.code) {
            before = Some(*at + 1);
        }
    }
    before.or_else(|| places.first().map(|i| i + 1))
}

/// Whether what changed from `base` to `now` is more than the common properties: its shape or its words.
pub fn reshaped(ground: &impl Ground, base: &Rec<'_>, now: &Rec<'_>) -> bool {
    let shape = |r: &Rec<'_>| -> Vec<(String, i32, String)> {
        parted(content(r).into_iter())
            .list
            .iter()
            .filter(|(s, g)| {
                !s.is_empty() && s != "AcDbEntity" && !s.starts_with("x:") && !points(g.code)
            })
            .map(|(s, g)| (s.clone(), g.code, g.text().to_owned()))
            .collect()
    };
    let (b, n) = (shape(base), shape(now));
    b.len() != n.len()
        || b.iter().zip(&n).any(|(b, n)| {
            b != n
                && !ground.same(
                    base.kind,
                    &Group {
                        code: b.1,
                        value: b.2.as_bytes(),
                    },
                    &Group {
                        code: n.1,
                        value: n.2.as_bytes(),
                    },
                )
        })
}
