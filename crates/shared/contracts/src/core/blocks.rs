//! The rules a drawing's blocks keep (docs/adr/0144), in one place: the file
//! codec, both documents and the commands check them here, so a drawing one
//! refuses no other takes.
//!
//! - each definition's id once, and its name once, compared with Turkish case
//!   folding (`name_key`); a name is not empty nor only white space;
//! - an attribute definition's tag is not empty and is once per definition;
//! - every insert names a definition of the drawing, its scale positive and
//!   finite;
//! - no definition holds itself, directly or through others, and nesting is
//!   at most `MAX_BLOCK_DEPTH` levels (a definition without inserts is one
//!   level). A cycle longer than that is reported as too deep;
//! - no definition opens into more than `MAX_BLOCK_PIECES` pieces, its
//!   nested inserts' counted through (docs/adr/0316 §4): a block of a
//!   thousand inserts of a block of a thousand objects is refused before an
//!   insert of it is drawn.
//!
//! Faults are found in a fixed order (definitions in list order, then their
//! nesting, then the drawing's own objects), so every implementation names
//! the same one first. The web's document keeps the same rules and says them
//! in the same words; the shared document
//! fixtures (fixtures/document-ops/v1/blocks.json) hold the two together.

use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};

use crate::entity::{BlockDefinition, Entity, MAX_BLOCK_DEPTH};
use crate::identity::BlockId;

/// Where an insert is: in a definition's objects, or in the drawing's own
/// (`definition: None`); `entity` is its place in that list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub definition: Option<usize>,
    pub entity: usize,
}

/// The first broken rule; indices are places in `blocks` and in a
/// definition's `attributes`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockFault {
    EmptyName {
        definition: usize,
    },
    DuplicateId {
        definition: usize,
        first: usize,
    },
    DuplicateName {
        definition: usize,
        first: usize,
    },
    EmptyTag {
        definition: usize,
        attribute: usize,
    },
    DuplicateTag {
        definition: usize,
        attribute: usize,
        first: usize,
    },
    BadScale {
        at: Place,
    },
    UnknownBlock {
        at: Place,
    },
    /// The definition found again while following its own inserts.
    Cycle {
        definition: usize,
    },
    /// The definition whose nesting is deeper than `MAX_BLOCK_DEPTH`.
    TooDeep {
        definition: usize,
    },
    /// The definition that opens into more than `MAX_BLOCK_PIECES` pieces (docs/adr/0316 §4).
    TooLarge {
        definition: usize,
    },
    /// An attribute definition whose options do not go together (docs/adr/0317 §1); `problem` says why.
    BadAttribute {
        definition: usize,
        attribute: usize,
        problem: String,
    },
    /// A definition's card that breaks its rules (docs/adr/0317 §4).
    BadCard {
        definition: usize,
        problem: String,
    },
    /// An insert's place for an attribute its block does not let move (docs/adr/0317 §1).
    BadPlace {
        at: Place,
        tag: String,
    },
    /// An insert's own look of an attribute (docs/adr/9510) of a tag its block has not, or one that breaks its rules.
    BadLook {
        at: Place,
        tag: String,
        problem: String,
    },
    /// A definition's dynamic part that breaks its rules (docs/adr/0318 §1): its path under the part and why.
    BadDynamic {
        definition: usize,
        path: String,
        problem: String,
    },
    /// An insert's kept parameter values that are not its block's (docs/adr/0318 §3).
    BadValues {
        at: Place,
        problem: String,
    },
}

/// The most pieces one definition opens into, its nested inserts' counted through and its attributes with them
/// (docs/adr/0316 §4): a million.
pub const MAX_BLOCK_PIECES: u64 = 1_000_000;

impl BlockFault {
    /// What an edit that breaks the rule is told (the documents' refusals;
    /// a file's errors say it their own way): `name` gives a definition's name.
    pub fn message<'a>(&self, name: impl Fn(usize) -> &'a str) -> String {
        match self {
            BlockFault::EmptyName { .. } => "Blok adı boş olamaz; bir ad yazın.".to_owned(),
            BlockFault::DuplicateId { .. } => {
                "Bu kimlikte bir blok zaten var; blok eklenmedi.".to_owned()
            }
            BlockFault::DuplicateName { first, .. } => format!(
                "Çizimde “{}” adında bir blok var; başka bir ad verin.",
                name(*first)
            ),
            BlockFault::EmptyTag { definition, .. } => format!(
                "“{}” bloğunda boş bir öznitelik etiketi var; her özniteliğe bir etiket verin.",
                name(*definition)
            ),
            BlockFault::DuplicateTag { definition, .. } => format!(
                "“{}” bloğunda bir öznitelik etiketi iki kez var; her etiket bir kez olmalı.",
                name(*definition)
            ),
            BlockFault::BadScale { .. } => "Blok ölçeği pozitif bir sayı olmalı.".to_owned(),
            BlockFault::UnknownBlock { .. } => {
                "Yerleştirilen blok çizimde tanımlı değil.".to_owned()
            }
            BlockFault::Cycle { definition } => format!(
                "“{}” bloğu kendini içeremez (doğrudan ya da başka bloklar yoluyla).",
                name(*definition)
            ),
            BlockFault::TooDeep { definition } => format!(
                "Bloklar en çok {MAX_BLOCK_DEPTH} düzey iç içe olabilir; “{}” bloğu daha derin.",
                name(*definition)
            ),
            BlockFault::TooLarge { definition } => format!(
                "“{}” bloğu iç içe yerleştirmeleriyle bir milyondan çok parçaya açılır; böyle bir blok çizilemez. İç içe yerleştirmelerini azaltın ya da bölün.",
                name(*definition)
            ),
            BlockFault::BadAttribute {
                definition,
                problem,
                ..
            } => format!("“{}” bloğunun özniteliği: {problem}", name(*definition)),
            BlockFault::BadCard {
                definition,
                problem,
            } => format!("“{}” bloğunun kartı: {problem}", name(*definition)),
            BlockFault::BadPlace { tag, .. } => format!(
                "“{tag}” özniteliği bu blokta taşınabilir değil; yeri değiştirilemez. Blok tanımında özniteliği taşınabilir yapın."
            ),
            BlockFault::BadLook { tag, problem, .. } => {
                format!("“{tag}” özniteliğinin görünümü: {problem}")
            }
            BlockFault::BadDynamic {
                definition,
                problem,
                ..
            } => format!(
                "“{}” bloğunun dinamik parametreleri: {problem}.",
                name(*definition)
            ),
            BlockFault::BadValues { problem, .. } => {
                format!("Yerleştirmenin parametre değeri bloğa uymuyor: {problem}.")
            }
        }
    }
}

/// What is wrong with an attribute definition's options (docs/adr/0317 §1), or none: a constant value is the
/// definition's, so it is neither asked (verify, preset), moved nor a field; a box width only for a multiline one,
/// positive and finite; a field not blank.
pub fn options_problem(o: &crate::entity::AttributeOptions) -> Option<String> {
    if o.constant && (o.verify || o.preset) {
        return Some("sabit öznitelik sorulmaz; doğrula ve ön ayarlı seçilemez.".into());
    }
    if o.constant && o.movable {
        return Some(
            "sabit özniteliğin yeri yerleştirmede değişmez; taşınabilir seçilemez.".into(),
        );
    }
    if o.constant && o.field.is_some() {
        return Some("sabit öznitelik alan olamaz: değeri tanımındakidir.".into());
    }
    if let Some(w) = o.box_width {
        if !o.multiline {
            return Some("kutu genişliği yalnız çok satırlı öznitelikte olur.".into());
        }
        if !(w.is_finite() && w > 0.0) {
            return Some(format!("kutu genişliği {w}; pozitif bir sayı olmalı."));
        }
    }
    if o.field.as_deref().is_some_and(|f| f.trim().is_empty()) {
        return Some("alan boş olamaz; bir şablon yazın ya da alanı kaldırın.".into());
    }
    None
}

/// What is wrong with a block's card (docs/adr/0317 §4), or none: its version at least 1, its category not blank and
/// trimmed, each tag not blank, trimmed and once (Turkish case folded).
pub fn card_problem(card: &crate::entity::BlockCard) -> Option<String> {
    if let Some(p) = &card.publication {
        if p.family_id.0 == [0; 16] || p.type_id.0 == [0; 16] {
            return Some("bileşen ailesinin ve tipinin kimliği sıfır olamaz.".into());
        }
        if p.type_name.trim().is_empty()
            || p.type_name.trim() != p.type_name
            || p.type_name.chars().count() > 128
            || p.type_name.chars().any(char::is_control)
        {
            return Some(
                "bileşen tipi 1–128 karakter olmalı; başında/sonunda boşluk bulunmamalı.".into(),
            );
        }
        if p.release == 0 {
            return Some("yayın numarası en az 1 olmalı.".into());
        }
    }
    if card.version == 0 {
        return Some("sürüm en az 1 olmalı.".into());
    }
    if let Some(problem) = card
        .element
        .as_ref()
        .and_then(crate::entity::BlockElement::problem)
    {
        return Some(format!("yapı elemanı: {problem}"));
    }
    if let Some(c) = &card.category
        && (c.trim().is_empty() || c.trim() != c)
    {
        return Some(format!(
            "“{c}” kategorisi boş ya da başında, sonunda boşluk var."
        ));
    }
    let mut seen = std::collections::HashSet::with_capacity(card.tags.len());
    for t in &card.tags {
        if t.trim().is_empty() || t.trim() != t {
            return Some(format!(
                "“{t}” etiketi boş ya da başında, sonunda boşluk var."
            ));
        }
        if !seen.insert(name_key(t)) {
            return Some(format!("“{t}” etiketi iki kez var."));
        }
    }
    None
}

/// A definition's name as names are compared: each character lowercased,
/// with Turkish I (I → ı, İ → i). Character by character, so no letter's
/// case depends on its neighbours.
pub fn name_key(name: &str) -> String {
    let mut key = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            'I' => key.push('ı'),
            'İ' => key.push('i'),
            c => key.extend(c.to_lowercase()),
        }
    }
    key
}

/// Whether `name` may name a definition: something besides white space.
pub fn name_ok(name: &str) -> bool {
    !name.chars().all(char::is_whitespace)
}

/// The first “Blok n” (n = 1, 2, …) that no name of `taken` is, names
/// compared by [`name_key`]: what Blok oluştur offers.
pub fn free_name<'a>(taken: impl IntoIterator<Item = &'a str>) -> String {
    let keys: std::collections::HashSet<String> = taken.into_iter().map(name_key).collect();
    let mut n = 1_u64;
    while keys.contains(&name_key(&format!("Blok {n}"))) {
        n += 1;
    }
    format!("Blok {n}")
}

/// The names the blocks an import brings go in as (docs/adr/0144 §5): each
/// its own, or “Ad (2)”, “Ad (3)” … when the drawing or a block before it in
/// the import has that name (names compared by [`name_key`]). The web's
/// `importNames` is the same.
pub fn import_names<'a>(
    taken: impl IntoIterator<Item = &'a str>,
    incoming: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let mut keys: std::collections::HashSet<String> = taken.into_iter().map(name_key).collect();
    incoming
        .into_iter()
        .map(|name| {
            let mut out = name.to_owned();
            let mut k = 2_u64;
            while keys.contains(&name_key(&out)) {
                out = format!("{name} ({k})");
                k += 1;
            }
            keys.insert(name_key(&out));
            out
        })
        .collect()
}

/// An insert's turn in radians from degrees as typed (Blok ekle's Dönüş,
/// Öznitelikler): taken into 0–360°, then (d · π) / 180, so a quarter turn
/// is the core's exact one. The web's `turnOf` is the same.
pub fn turn_of(degrees: f64) -> f64 {
    (((degrees % 360.0) + 360.0) % 360.0) * std::f64::consts::PI / 180.0
}

/// Whether an insert's scale is allowed: positive and finite.
pub fn scale_ok(scale: f64) -> bool {
    scale.is_finite() && scale > 0.0
}

/// The inserts of `block` among `entities`, directly (not through other
/// definitions): how many times it is placed there.
pub fn uses(entities: &[Entity], block: BlockId) -> usize {
    entities
        .iter()
        .filter(|e| matches!(e, Entity::Insert(i) if i.block == block))
        .count()
}

/// How often a definition is placed: its inserts among the drawing's own
/// objects, and inside definitions (the Bloklar panel's count; a block placed
/// anywhere is not deleted).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Placements {
    pub drawing: usize,
    pub nested: usize,
}

impl Placements {
    /// Whether an insert places it anywhere.
    pub fn used(self) -> bool {
        self.drawing + self.nested > 0
    }
}

/// Every definition's placements, in the definitions' order: one pass over
/// the drawing's objects and one over the definitions'.
pub fn placements<'a, B: Borrow<BlockDefinition>>(
    blocks: &[B],
    drawing: impl IntoIterator<Item = &'a Entity>,
) -> Vec<Placements> {
    let at: HashMap<BlockId, usize> = blocks
        .iter()
        .enumerate()
        .map(|(i, b)| (b.borrow().id, i))
        .collect();
    let mut out = vec![Placements::default(); blocks.len()];
    for e in drawing {
        if let Entity::Insert(i) = e
            && let Some(&k) = at.get(&i.block)
        {
            out[k].drawing += 1;
        }
    }
    for b in blocks {
        for e in &b.borrow().entities {
            if let Entity::Insert(i) = e
                && let Some(&k) = at.get(&i.block)
            {
                out[k].nested += 1;
            }
        }
    }
    out
}

/// How many definitions these objects place, with those nested in them: the
/// blocks a DXF export writes (docs/adr/0144 §5). An insert of a block the
/// list does not have places none.
pub fn placed_blocks<'a, B: Borrow<BlockDefinition>>(
    blocks: &[B],
    objects: impl IntoIterator<Item = &'a Entity>,
) -> usize {
    let by_id: HashMap<BlockId, &BlockDefinition> =
        blocks.iter().map(|b| (b.borrow().id, b.borrow())).collect();
    let inserts = |e: &Entity| match e {
        Entity::Insert(i) => Some(i.block),
        _ => None,
    };
    let mut seen: HashSet<BlockId> = HashSet::new();
    let mut open: Vec<BlockId> = objects.into_iter().filter_map(inserts).collect();
    while let Some(id) = open.pop() {
        if let Some(b) = by_id.get(&id)
            && seen.insert(id)
        {
            open.extend(b.entities.iter().filter_map(inserts));
        }
    }
    seen.len()
}

/// The definitions `changed` and every definition placing one of them,
/// however deep: what an insert of any of them shows changes with them (a
/// drawing redrawn after an edit, a server placing inserts anew,
/// docs/adr/0144 §5).
pub fn reaching<B: Borrow<BlockDefinition>>(
    blocks: &[B],
    changed: &HashSet<BlockId>,
) -> HashSet<BlockId> {
    let mut out = changed.clone();
    loop {
        let before = out.len();
        for b in blocks {
            let b = b.borrow();
            if !out.contains(&b.id)
                && b.entities
                    .iter()
                    .any(|e| matches!(e, Entity::Insert(i) if out.contains(&i.block)))
            {
                out.insert(b.id);
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// A drawing's blocks and its own objects checked whole.
pub fn check<B: Borrow<BlockDefinition>>(
    blocks: &[B],
    entities: &[Entity],
) -> Result<(), BlockFault> {
    check_of(blocks, entities)
}

/// `check` of objects held any way, as the open document shares them (docs/adr/0654).
pub fn check_of<B: Borrow<BlockDefinition>, E: Borrow<Entity>>(
    blocks: &[B],
    entities: &[E],
) -> Result<(), BlockFault> {
    let index = definitions(blocks)?;
    for (i, block) in blocks.iter().enumerate() {
        inserts(&block.borrow().entities, Some(i), &index)?;
        places(blocks, &block.borrow().entities, Some(i), &index)?;
    }
    nesting(blocks, &index)?;
    inserts(entities, None, &index)?;
    places(blocks, entities, None, &index)
}

/// The definitions checked on their own (names, ids, tags); each id's place.
pub fn definitions<B: Borrow<BlockDefinition>>(
    blocks: &[B],
) -> Result<HashMap<BlockId, usize>, BlockFault> {
    let mut ids = HashMap::with_capacity(blocks.len());
    let mut names = HashMap::with_capacity(blocks.len());
    for (i, block) in blocks.iter().enumerate() {
        let block = block.borrow();
        if !name_ok(&block.name) {
            return Err(BlockFault::EmptyName { definition: i });
        }
        if let Some(&first) = ids.get(&block.id) {
            return Err(BlockFault::DuplicateId {
                definition: i,
                first,
            });
        }
        ids.insert(block.id, i);
        if let Some(&first) = names.get(&name_key(&block.name)) {
            return Err(BlockFault::DuplicateName {
                definition: i,
                first,
            });
        }
        names.insert(name_key(&block.name), i);
        let mut tags: HashMap<&str, usize> = HashMap::with_capacity(block.attributes.len());
        for (a, attribute) in block.attributes.iter().enumerate() {
            if attribute.tag.is_empty() {
                return Err(BlockFault::EmptyTag {
                    definition: i,
                    attribute: a,
                });
            }
            if let Some(&first) = tags.get(attribute.tag.as_str()) {
                return Err(BlockFault::DuplicateTag {
                    definition: i,
                    attribute: a,
                    first,
                });
            }
            tags.insert(&attribute.tag, a);
            if let Some(problem) = options_problem(&attribute.options) {
                return Err(BlockFault::BadAttribute {
                    definition: i,
                    attribute: a,
                    problem,
                });
            }
        }
        if let Some(problem) = block.card.as_ref().and_then(card_problem) {
            return Err(BlockFault::BadCard {
                definition: i,
                problem,
            });
        }
        if let Some(d) = &block.dynamic
            && let Some((path, problem)) =
                crate::block_dynamic::dynamic_problem(d, &crate::block_dynamic::local_ids(block))
        {
            return Err(BlockFault::BadDynamic {
                definition: i,
                path,
                problem,
            });
        }
    }
    Ok(ids)
}

/// The inserts among `entities` (a definition's, or the drawing's own) checked against their blocks' attributes
/// (docs/adr/0317 §1): a place only for a movable attribute's tag. Every block known (`inserts` first).
pub fn places<B: Borrow<BlockDefinition>, E: Borrow<Entity>>(
    blocks: &[B],
    entities: &[E],
    definition: Option<usize>,
    index: &HashMap<BlockId, usize>,
) -> Result<(), BlockFault> {
    for (entity, e) in entities.iter().enumerate() {
        let e: &Entity = e.borrow();
        // Its parameter values: only a dynamic block's, each one of its parameter's (docs/adr/0318 §3).
        if let Entity::Insert(insert) = e
            && !insert.parameters.is_empty()
            && let Some(&k) = index.get(&insert.block)
        {
            let problem = match &blocks[k].borrow().dynamic {
                None => Some("blok dinamik değil".to_owned()),
                Some(d) => {
                    crate::block_dynamic::values_problem(d, &insert.parameters).map(|(_, m)| m)
                }
            };
            if let Some(problem) = problem {
                return Err(BlockFault::BadValues {
                    at: Place { definition, entity },
                    problem,
                });
            }
        }
        if let Entity::Insert(insert) = e
            && !insert.attribute_places.is_empty()
            && let Some(&k) = index.get(&insert.block)
        {
            let block = blocks[k].borrow();
            for (tag, p) in &insert.attribute_places {
                let movable = block
                    .attributes
                    .iter()
                    .any(|a| &a.tag == tag && a.options.movable);
                if !(movable && p.x.is_finite() && p.y.is_finite()) {
                    return Err(BlockFault::BadPlace {
                        at: Place { definition, entity },
                        tag: tag.clone(),
                    });
                }
            }
        }
        if let Entity::Insert(insert) = e
            && !insert.attribute_looks.is_empty()
            && let Some(&k) = index.get(&insert.block)
        {
            let block = blocks[k].borrow();
            for (tag, look) in &insert.attribute_looks {
                let has = block
                    .attributes
                    .iter()
                    .any(|a| &a.tag == tag && !a.options.constant);
                let problem = if !has {
                    Some("blokta sabit olmayan böyle bir öznitelik yok".to_owned())
                } else if look.is_empty() {
                    Some("boş görünüm yazılmaz".to_owned())
                } else {
                    look.problem().map(|(_, words)| words)
                };
                if let Some(problem) = problem {
                    return Err(BlockFault::BadLook {
                        at: Place { definition, entity },
                        tag: tag.clone(),
                        problem,
                    });
                }
            }
        }
    }
    Ok(())
}

/// The inserts among `entities` (a definition's, or the drawing's own when
/// `definition` is `None`): each scale allowed, each block known.
pub fn inserts<E: Borrow<Entity>>(
    entities: &[E],
    definition: Option<usize>,
    index: &HashMap<BlockId, usize>,
) -> Result<(), BlockFault> {
    for (entity, e) in entities.iter().enumerate() {
        let e: &Entity = e.borrow();
        if let Entity::Insert(insert) = e {
            let at = Place { definition, entity };
            if !scale_ok(insert.scale) || !insert.y_scale.is_none_or(scale_ok) {
                return Err(BlockFault::BadScale { at });
            }
            if !index.contains_key(&insert.block) {
                return Err(BlockFault::UnknownBlock { at });
            }
        }
    }
    Ok(())
}

/// Each definition's nesting depth (1 without inserts), or the cycle or the
/// too deep nesting; every insert in the definitions must name a known one
/// (`inserts` first).
pub fn nesting<B: Borrow<BlockDefinition>>(
    blocks: &[B],
    index: &HashMap<BlockId, usize>,
) -> Result<Vec<usize>, BlockFault> {
    let mut depth = vec![0usize; blocks.len()];
    let mut stack = Vec::with_capacity(MAX_BLOCK_DEPTH);
    for i in 0..blocks.len() {
        if depth[i] == 0 {
            visit(i, blocks, index, &mut depth, &mut stack)?;
        }
    }
    sizes(blocks, index, &depth)?;
    Ok(depth)
}

/// Each definition's pieces, its nested inserts' counted through (docs/adr/0316 §4), definitions taken shallowest
/// first so a nested one is counted before its holders; the first in the list's order over `MAX_BLOCK_PIECES`
/// refused. Counts saturate: a cycle cannot reach here (`visit` first).
pub fn sizes<B: Borrow<BlockDefinition>>(
    blocks: &[B],
    index: &HashMap<BlockId, usize>,
    depth: &[usize],
) -> Result<Vec<u64>, BlockFault> {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    order.sort_by_key(|&i| (depth[i], i));
    let mut size = vec![0u64; blocks.len()];
    for &i in &order {
        let b = blocks[i].borrow();
        let mut n = b.attributes.len() as u64;
        for e in &b.entities {
            n = n.saturating_add(match e {
                Entity::Insert(insert) => index.get(&insert.block).map_or(0, |&k| size[k]),
                _ => 1,
            });
        }
        size[i] = n;
    }
    if let Some(definition) = (0..blocks.len()).find(|&i| size[i] > MAX_BLOCK_PIECES) {
        return Err(BlockFault::TooLarge { definition });
    }
    Ok(size)
}

/// Depth-first, the stack never deeper than the limit: a definition found on
/// the stack is a cycle; one that would make the stack's first definition
/// deeper than the limit is too deep.
fn visit<B: Borrow<BlockDefinition>>(
    i: usize,
    blocks: &[B],
    index: &HashMap<BlockId, usize>,
    depth: &mut [usize],
    stack: &mut Vec<usize>,
) -> Result<usize, BlockFault> {
    stack.push(i);
    let mut deepest = 0;
    for e in &blocks[i].borrow().entities {
        let Entity::Insert(insert) = e else { continue };
        let Some(&k) = index.get(&insert.block) else {
            continue;
        };
        if depth[k] == 0 {
            if stack.contains(&k) {
                return Err(BlockFault::Cycle { definition: k });
            }
            if stack.len() == MAX_BLOCK_DEPTH {
                return Err(BlockFault::TooDeep {
                    definition: stack[0],
                });
            }
            visit(k, blocks, index, depth, stack)?;
        }
        if stack.len() + depth[k] > MAX_BLOCK_DEPTH {
            return Err(BlockFault::TooDeep {
                definition: stack[0],
            });
        }
        deepest = deepest.max(depth[k]);
    }
    stack.pop();
    depth[i] = deepest + 1;
    Ok(depth[i])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entity::{AttributeDefinition, EntityBase, InsertEntity, Vec2};

    fn id(n: u8) -> BlockId {
        BlockId([n; 16])
    }

    fn insert(block: u8, scale: f64) -> Entity {
        Entity::Insert(InsertEntity {
            arch: Default::default(),
            clipping: None,
            parameters: Default::default(),
            attribute_places: Default::default(),
            attribute_looks: Default::default(),
            base: EntityBase {
                look: Default::default(),
                id: 1,
                layer_id: "0".into(),
                color: None,
                attrs: Default::default(),
                label: None,
                symbol: None,
                line_weight: None,
                attachments: Vec::new(),
            },
            block: id(block),
            p: Vec2 { x: 0.0, y: 0.0 },
            scale,
            y_scale: None,
            rotation: 0.0,
            mirror: false,
            annotative: None,
            z: None,
        })
    }

    fn block(n: u8, name: &str, inside: &[u8]) -> BlockDefinition {
        BlockDefinition {
            dynamic: None,
            xref: None,
            card: None,
            id: id(n),
            name: name.into(),
            base: Vec2 { x: 0.0, y: 0.0 },
            entities: inside.iter().map(|&b| insert(b, 1.0)).collect(),
            units: None,
            attributes: Vec::new(),
            description: None,
        }
    }

    /// A thousand inserts of a block of a thousand objects is a million pieces: allowed; one more insert is too
    /// many (docs/adr/0316 §4). A definition's attributes count as pieces.
    #[test]
    fn a_definition_opening_into_more_than_a_million_pieces_is_refused() {
        let point = |n: u32| {
            Entity::Point(crate::entity::PointEntity {
                base: EntityBase {
                    id: n,
                    layer_id: String::new(),
                    ..match insert(1, 1.0) {
                        Entity::Insert(i) => i.base,
                        _ => unreachable!(),
                    }
                },
                p: Vec2 { x: 0.0, y: 0.0 },
                z: None,
                parts: None,
            })
        };
        let thousand = BlockDefinition {
            entities: (1..=1000).map(point).collect(),
            ..block(1, "Bin", &[])
        };
        let million = block(2, "Milyon", &[1; 1000]);
        let index: HashMap<BlockId, usize> = [(id(1), 0), (id(2), 1)].into();
        let ok = [thousand.clone(), million.clone()];
        let depth = nesting(&ok, &index).expect("a million is allowed");
        assert_eq!(sizes(&ok, &index, &depth).unwrap(), [1000, 1_000_000]);
        let mut more = million.clone();
        more.entities.push(insert(1, 1.0));
        assert_eq!(
            nesting(&[thousand.clone(), more], &index),
            Err(BlockFault::TooLarge { definition: 1 })
        );
        let mut tagged = million;
        tagged.attributes.push(AttributeDefinition {
            options: Default::default(),
            tag: "NO".into(),
            prompt: None,
            value: None,
            p: Vec2 { x: 0.0, y: 0.0 },
            height: 1.0,
            rotation: 0.0,
            align: None,
            width_factor: None,
        });
        assert_eq!(
            check(&[thousand, tagged], &[]),
            Err(BlockFault::TooLarge { definition: 1 })
        );
    }

    /// C holds B, B holds A, D holds nothing: a change of A reaches B and C, not D.
    #[test]
    fn a_change_reaches_every_definition_placing_it() {
        let blocks = [
            block(1, "A", &[]),
            block(2, "B", &[1]),
            block(3, "C", &[2]),
            block(4, "D", &[]),
        ];
        let reached = reaching(&blocks, &HashSet::from([id(1)]));
        assert_eq!(reached, HashSet::from([id(1), id(2), id(3)]));
        assert_eq!(reaching(&blocks, &HashSet::new()), HashSet::new());
    }

    #[test]
    fn names_fold_turkish_case() {
        assert_eq!(name_key("IŞIK"), "ışık");
        assert_eq!(name_key("İzmir"), "izmir");
        assert_eq!(name_key("Direk"), name_key("DİREK"));
        assert_ne!(name_key("DIREK"), name_key("direk"));
        let blocks = [block(1, "Rögar", &[]), block(2, "RÖGAR", &[])];
        assert_eq!(
            check(&blocks, &[]),
            Err(BlockFault::DuplicateName {
                definition: 1,
                first: 0
            })
        );
        assert_eq!(
            check(&[block(1, " \t", &[])], &[]),
            Err(BlockFault::EmptyName { definition: 0 })
        );
        // Unicode's White_Space: U+0085 is, U+FEFF is not.
        assert!(!name_ok("\u{85}\u{3000}") && name_ok("\u{feff}") && !name_ok(""));
    }

    #[test]
    fn typed_degrees_turn_into_radians_within_a_turn() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let turns = [0.0, 90.0, 180.0, 270.0, -90.0, 450.0, -360.0].map(turn_of);
        assert_eq!(
            turns,
            [
                0.0,
                FRAC_PI_2,
                PI,
                3.0 * FRAC_PI_2,
                3.0 * FRAC_PI_2,
                FRAC_PI_2,
                0.0
            ]
        );
        assert_eq!(turn_of(30.0), 30.0 * PI / 180.0);
    }

    #[test]
    fn imported_names_step_aside_from_the_drawings_and_each_other() {
        let names = import_names(
            ["Rögar", "KAPI (2)"],
            ["RÖGAR", "Kapı", "KAPI", "kapı", "Ağaç"],
        );
        // “Kapı” and “KAPI” are one name (I folds to ı) and the drawing has “KAPI (2)”: the second takes (3), the third (4).
        assert_eq!(names, ["RÖGAR (2)", "Kapı", "KAPI (3)", "kapı (4)", "Ağaç"]);
        assert_eq!(import_names([], ["A", "a", "A"]), ["A", "a (2)", "A (3)"]);
    }

    #[test]
    fn the_first_free_name_is_offered() {
        assert_eq!(free_name([]), "Blok 1");
        assert_eq!(free_name(["Blok 1", "BLOK 2"]), "Blok 3");
        assert_eq!(free_name(["blok 1", "Blok 3"]), "Blok 2");
        assert_eq!(free_name(["Rögar"]), "Blok 1");
        // A window trims a name with `str::trim`.
        let trimmed = ["  Rögar \t", "\u{85}Direk\u{3000}", "\u{feff}A", " "].map(str::trim);
        assert_eq!(trimmed, ["Rögar", "Direk", "\u{feff}A", ""]);
    }

    /// A is placed twice in the drawing and twice in B; B once in C; C once
    /// in the drawing; an insert of a block the drawing does not define is
    /// no one's.
    #[test]
    fn placements_count_the_drawing_and_the_definitions() {
        let blocks = [
            block(1, "A", &[]),
            block(2, "B", &[1, 1]),
            block(3, "C", &[2]),
            block(4, "D", &[]),
        ];
        let drawing = [
            insert(1, 1.0),
            insert(3, 1.0),
            insert(1, 2.0),
            insert(9, 1.0),
        ];
        let found = placements(&blocks, &drawing);
        let placed = |drawing, nested| Placements { drawing, nested };
        assert_eq!(
            found,
            [placed(2, 2), placed(0, 1), placed(1, 0), placed(0, 0)]
        );
        let used: Vec<bool> = found.iter().map(|p| p.used()).collect();
        assert_eq!(used, [true, true, true, false]);
        // What a DXF export of these objects writes: C, the B in it and the A in that; A alone; nothing for 9.
        assert_eq!(placed_blocks(&blocks, &drawing), 3);
        assert_eq!(placed_blocks(&blocks, &drawing[..1]), 1);
        assert_eq!(placed_blocks(&blocks, &drawing[3..]), 0);
    }

    #[test]
    fn ids_and_tags_are_once() {
        let blocks = [block(1, "A", &[]), block(1, "B", &[])];
        assert_eq!(
            check(&blocks, &[]),
            Err(BlockFault::DuplicateId {
                definition: 1,
                first: 0
            })
        );
        let tag = |t: &str| AttributeDefinition {
            options: Default::default(),
            tag: t.into(),
            prompt: None,
            value: None,
            p: Vec2 { x: 0.0, y: 0.0 },
            height: 1.0,
            rotation: 0.0,
            align: None,
            width_factor: None,
        };
        let mut a = block(1, "A", &[]);
        a.attributes = vec![tag("NO"), tag("NO")];
        assert_eq!(
            check(&[a.clone()], &[]),
            Err(BlockFault::DuplicateTag {
                definition: 0,
                attribute: 1,
                first: 0
            })
        );
        a.attributes = vec![tag("")];
        assert_eq!(
            check(&[a], &[]),
            Err(BlockFault::EmptyTag {
                definition: 0,
                attribute: 0
            })
        );
    }

    #[test]
    fn inserts_name_known_blocks_with_a_positive_scale() {
        let blocks = [block(1, "A", &[2])];
        assert_eq!(
            check(&blocks, &[]),
            Err(BlockFault::UnknownBlock {
                at: Place {
                    definition: Some(0),
                    entity: 0
                }
            })
        );
        let blocks = [block(1, "A", &[])];
        assert_eq!(check(&blocks, &[insert(1, 2.5)]), Ok(()));
        for scale in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert_eq!(
                check(&blocks, &[insert(1, scale)]),
                Err(BlockFault::BadScale {
                    at: Place {
                        definition: None,
                        entity: 0
                    }
                })
            );
        }
    }

    #[test]
    fn cycles_are_refused() {
        assert_eq!(
            check(&[block(1, "A", &[1])], &[]),
            Err(BlockFault::Cycle { definition: 0 })
        );
        let blocks = [
            block(1, "A", &[2]),
            block(2, "B", &[3]),
            block(3, "C", &[1]),
        ];
        assert_eq!(
            check(&blocks, &[]),
            Err(BlockFault::Cycle { definition: 0 })
        );
    }

    #[test]
    fn nesting_is_at_most_sixteen_levels() {
        // Definition n holds an insert of n + 1; the last holds none.
        let chain = |levels: u8| -> Vec<BlockDefinition> {
            (1..=levels)
                .map(|n| {
                    let inside: &[u8] = if n < levels { &[n + 1] } else { &[] };
                    block(n, &format!("B{n}"), inside)
                })
                .collect()
        };
        let ok = chain(16);
        let index = definitions(&ok).unwrap();
        let depths = nesting(&ok, &index).unwrap();
        assert_eq!(depths[0], 16);
        assert_eq!(depths[15], 1);
        assert_eq!(
            check(&chain(17), &[]),
            Err(BlockFault::TooDeep { definition: 0 })
        );
        // Reached through a definition already measured: the last one listed first.
        let mut late: Vec<_> = chain(17);
        late.rotate_left(1);
        assert_eq!(
            check(&late, &[]),
            Err(BlockFault::TooDeep { definition: 16 })
        );
        // A cycle longer than the limit is too deep.
        let mut ring = chain(20);
        ring[19].entities.push(insert(1, 1.0));
        assert_eq!(
            check(&ring, &[]),
            Err(BlockFault::TooDeep { definition: 0 })
        );
    }
}
