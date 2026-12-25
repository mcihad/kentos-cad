//! A copy of the drawing's objects for the hot paths (docs/adr/0008, S1):
//! picking, object snap and window selection ask it on every pointer move
//! instead of walking every object. It follows the document by object: puts (new objects
//! go last, known ones keep their place) and removals, and whole reloads.
//! It keeps the document's order because results that tie (two parcels
//! sharing an edge) are decided by it, as the TypeScript's `Map` order did.
//!
//! Candidates come from a packed R-tree over the objects' boxes; objects
//! changed since the last build, and those whose box the tree cannot hold
//! (infinite lines, empty or non-finite boxes), are scanned directly. Each
//! query then applies the exact test the TypeScript applied, in the
//! document's order, so the tree only makes it faster.
//!
//! A block's insert (docs/adr/0144) is one object whose geometry is its
//! definition's pieces placed by its similarity (`crate::block`), expanded
//! when it is put and again when the definitions change (`set_blocks`): it
//! is drawn, picked, snapped and selected by its pieces, and its insertion
//! point is its grip and a snap point.

pub mod draw;
pub mod grid;
#[cfg(test)]
mod inserts;
pub mod label_memo;
pub mod labels;
pub mod legible;
pub mod overview;
mod pack;
mod param_grips;
pub mod pick;
pub mod polygon;
pub mod quick;
pub mod rtree;
mod select;
pub mod snap;
pub mod tools;
mod wall_joins;
#[cfg(test)]
mod walls;

pub use pack::{Packer, array_packed_objects, transform_packed_objects};

use std::collections::HashMap;
use std::sync::Arc;

use crate::api::json::{FromJson, Json};
use crate::block::Blocks;
use crate::entity::{Entity, Shape, entity_bounds_in};
use crate::geometry::{Bounds, empty_bounds, is_empty_bounds};
use crate::text::Font;
use kentos_num::{maximum, minimum};
use quick::{QuickMap, QuickSet};
use rtree::{PackedTree, overlaps};

/// What queries need from an object's layer (`LayerStore.isVisible`,
/// `isLocked`, `style.pickInterior`), ancestors included.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerFlags {
    pub visible: bool,
    pub locked: bool,
    pub pick_interior: bool,
    /// The snap kinds its objects are snapped to (`SnapKind::bit`s; all of
    /// them unless the layer has its own, docs/adr/0163 §4).
    pub snap: u32,
}

/// A layer the table does not list behaves as in TypeScript: visible, unlocked, interior picking on.
const UNLISTED: LayerFlags = LayerFlags {
    visible: true,
    locked: false,
    pick_interior: true,
    snap: u32::MAX,
};

/// An insert's pieces in the drawing's coordinates, and the colour and line
/// weight each draws with when it has its own (docs/adr/0144).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Expanded {
    /// Sparse references only for text or pieces carrying live fields. Empty for the
    /// common case; indices follow the actual dynamic/clipped piece list.
    pub annotation_origins: Vec<(usize, Arc<crate::block::AnnotationOrigin>)>,
    pub shapes: Vec<Shape>,
    pub colors: Vec<Option<String>>,
    pub weights: Vec<Option<f64>>,
    /// Each piece's layers and the parts that follow them (docs/adr/0260 §1, 0315 §2; `""`: the insert's layer).
    pub by_layer: Vec<Vec<(String, u8)>>,
    /// Each piece's layers it shows only while they show (docs/adr/0315 §2).
    pub gates: Vec<Vec<String>>,
    /// Each piece's own line type, scale and transparency (docs/adr/0312 §4).
    pub strokes: Vec<crate::block::PieceStroke>,
    /// Each piece's box (docs/adr/9398): a query at a point tests the pieces whose boxes come near it, not every piece of
    /// a large block. Under the pointer the hit and the snap scored all of an insert's pieces at every move.
    pub bounds: Vec<Bounds>,
}

/// One object: its id, geometry, layer and cached box.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: f64,
    pub shape: Shape,
    pub layer: u32,
    pub bounds: Bounds,
    /// Whether it carries a label (`e.label`, non-empty).
    pub label: bool,
    /// A block's insert: its definition's pieces placed (none for an
    /// unknown or empty block, which is its insertion point alone).
    pub expanded: Option<Arc<Expanded>>,
    /// Per piece, whether a layer it shows only with is hidden (docs/adr/0315 §2); none when none is.
    pub veiled: Option<Arc<[bool]>>,
    /// Its place in the document's order.
    order: u64,
    /// Which putting of it this is (docs/adr/0786 §1): every put gets a number no other has had, in any store.
    stamp: u64,
}

/// The stamps put objects take (`Item::stamp`).
static STAMPS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A stamp no object has had.
fn stamp() -> u64 {
    STAMPS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Item {
    /// Ephemeral identity of this exact put, never reused in any store.
    pub fn stamp(&self) -> u64 {
        self.stamp
    }

    /// The shapes the queries test: an insert's pieces but an attribute's
    /// text that shows nothing (docs/adr/0144 §7), or the object's own shape.
    pub fn shapes(&self) -> impl Iterator<Item = &Shape> + Clone {
        self.indexed(false).map(|(_, s)| s)
    }

    /// [`Item::shapes`] snapping looks at: a symbol drawn over the object left out (docs/adr/8014), as a hatch is.
    pub fn snap_shapes(&self) -> impl Iterator<Item = &Shape> + Clone {
        self.indexed(true).map(|(_, s)| s)
    }

    /// [`Item::shapes`] whose boxes meet `reach` (docs/adr/9398): an insert's pieces by the boxes kept with them, the
    /// object's own shape whatever its box (the store found the object by it). What a query at a point can find on
    /// a piece lies in the piece's box: its edge's nearest point, a snap point, the area round the point.
    pub fn shapes_in<'a>(
        &'a self,
        reach: &'a Bounds,
    ) -> impl Iterator<Item = &'a Shape> + Clone + 'a {
        self.indexed_in(false, reach)
    }

    /// [`Item::snap_shapes`] whose boxes meet `reach`, as [`Item::shapes_in`].
    pub fn snap_shapes_in<'a>(
        &'a self,
        reach: &'a Bounds,
    ) -> impl Iterator<Item = &'a Shape> + Clone + 'a {
        self.indexed_in(true, reach)
    }

    /// The pieces the queries test with their places among the pieces: an attribute's text that shows nothing and a
    /// piece of a hidden layer it shows with left out, and for `snapping` a symbol drawn over the object too.
    fn indexed(&self, snapping: bool) -> impl Iterator<Item = (usize, &Shape)> + Clone {
        let (list, keep): (&[Shape], fn(&&Shape) -> bool) = match &self.expanded {
            Some(x) => (&x.shapes, |s| !crate::block::shows_nothing(s)),
            None => (std::slice::from_ref(&self.shape), |_| true),
        };
        let veiled = self.veiled.as_deref();
        let symbols = self
            .expanded
            .as_deref()
            .filter(|_| snapping)
            .map(|x| x.strokes.as_slice());
        list.iter().enumerate().filter(move |(i, s)| {
            keep(s)
                && veiled.is_none_or(|v| v.get(*i) != Some(&true))
                && symbols.is_none_or(|k| !k.get(*i).is_some_and(|st| st.symbol))
        })
    }

    /// [`Item::indexed`]'s shapes whose boxes meet `reach`; a piece without a box kept (it is tested as before).
    fn indexed_in<'a>(
        &'a self,
        snapping: bool,
        reach: &'a Bounds,
    ) -> impl Iterator<Item = &'a Shape> + Clone + 'a {
        let boxes = self.expanded.as_deref().map(|x| x.bounds.as_slice());
        self.indexed(snapping)
            .filter(move |(i, _)| {
                boxes.is_none_or(|b| {
                    b.get(*i)
                        .is_none_or(|piece| is_empty_bounds(piece) || overlaps(piece, reach))
                })
            })
            .map(|(_, s)| s)
    }

    /// Whether piece `i` of an insert shows: no layer it shows only with is hidden (docs/adr/0315 §2).
    pub fn piece_shown(&self, i: usize) -> bool {
        self.veiled
            .as_deref()
            .is_none_or(|v| v.get(i) != Some(&true))
    }

    /// Infinite lines and boxes the tree cannot hold: always candidates, decided by the exact test.
    fn special(&self) -> bool {
        let b = &self.bounds;
        matches!(self.shape, Shape::Xline { .. } | Shape::Ray { .. })
            || !(b.min_x.is_finite()
                && b.min_y.is_finite()
                && b.max_x.is_finite()
                && b.max_y.is_finite())
            || b.min_x > b.max_x
            || b.min_y > b.max_y
    }
}

/// The store's ids and places (an id's `f64` bits, an order) by the quick hash: every object put looks them up,
/// hundreds of thousands at once.
type IdMap<V> = QuickMap<u64, V>;
type IdSet = QuickSet<u64>;

/// Rebuild the tree when this many objects changed since the last build (or a sixteenth of all, if more).
const REBUILD_AFTER: usize = 256;

/// The Tadilat projesi view's marks (docs/adr/8039 §5; `Store::set_renovation`): every wall drawn without its solid
/// fill (mevcut a plain outline), `added`'s walls with their bodies hatched (ilave), `infill`'s openings drawn as their
/// wall's infill (a closed opening, hatched; the store leaves them out of the cuts too, `set_option_out`), `cut_in`'s
/// openings with the wall they remove dashed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Renovation {
    added: IdSet,
    infill: IdSet,
    cut_in: IdSet,
}

impl Renovation {
    pub fn new(
        added: impl IntoIterator<Item = f64>,
        infill: impl IntoIterator<Item = f64>,
        cut_in: impl IntoIterator<Item = f64>,
    ) -> Renovation {
        Renovation {
            added: added.into_iter().map(f64::to_bits).collect(),
            infill: infill.into_iter().map(f64::to_bits).collect(),
            cut_in: cut_in.into_iter().map(f64::to_bits).collect(),
        }
    }

    /// Whether wall `id` is ilave.
    pub(super) fn added(&self, id: f64) -> bool {
        self.added.contains(&id.to_bits())
    }
}

/// Mimarlar Odası's ilave hatch (docs/adr/8039 §5): ANSI31's 45° lines, at the view's scale.
pub(crate) const RENOVATION_HATCH: &str = "ANSI31";

/// A piece the Tadilat projesi view adds: an infill's hatch, a removed wall's dashed face.
pub(crate) fn renovation_piece(shape: Shape, line_type: Option<&str>) -> crate::block::Piece {
    crate::block::Piece {
        shape,
        color: None,
        line_weight: None,
        by_layer: Vec::new(),
        gates: Vec::new(),
        stroke: crate::block::PieceStroke {
            line_type: line_type.map(str::to_owned),
            ..Default::default()
        },
        attribute: None,
        annotation_origin: None,
    }
}

#[derive(Default)]
pub struct Store {
    slots: Vec<Option<Item>>,
    free: Vec<u32>,
    by_id: IdMap<u32>,
    next_order: u64,
    live: usize,
    layer_ids: HashMap<String, u32>,
    /// The layer the last object put was on: objects come in runs of one
    /// layer, and ids only ever join `layer_ids`, so it stays right.
    last_layer: Option<(String, u32)>,
    flags: Vec<LayerFlags>,
    tree: Option<PackedTree>,
    /// Per slot: the tree holds its current object.
    in_tree: Vec<bool>,
    /// Slots outside the tree (changed since the build, or special), scanned by every query.
    loose: Vec<u32>,
    in_loose: Vec<bool>,
    /// `(order, slot)` in the document's order; entries whose slot has since
    /// been freed or reused are stale and skipped (compacted at rebuilds).
    ordered: Vec<(u64, u32)>,
    /// The places of removed ids. Ids are never given twice, so an id that
    /// comes back (undo, redo, a rolled-back edit) is the same object, and it
    /// takes its place again, as in the document (docs/adr/0020).
    vacated: IdMap<u64>,
    /// The orders in `vacated`: their `ordered` entries survive compaction,
    /// so a returning id finds its place without a sort.
    vacated_orders: IdSet,
    /// The drawing typeface text boxes are measured in (`ProjectSettings.drawingFont`).
    font: Font,
    /// What walls are drawn for: the detail and the drawing's scale (`set_wall_view`, docs/adr/0339 §3).
    wall_view: crate::geom::wall::View,
    /// The walls' ids, the boxes where walls changed since they were last joined, each wall's drawing as its joins
    /// left it and what is not joined (`wall_joins.rs`, docs/adr/0340 §3).
    wall_ids: IdSet,
    wall_dirty: Vec<Bounds>,
    wall_drawn: IdMap<Arc<crate::geom::wall::Drawn>>,
    wall_issues: Vec<wall_joins::WallIssue>,
    /// Each wall's drawing as its joins left it, before the columns standing in it cut it (`wall_drawn` is after,
    /// docs/adr/8041 §2): what a column's look is taken from.
    wall_whole: IdMap<Arc<crate::geom::wall::Drawn>>,
    /// Each column's footprint as the walls on its level meet it (docs/adr/8041 §2): they are cut where it stands.
    column_feet: IdMap<Arc<crate::geom::column_join::Foot>>,
    /// Each column's look taken from a wall's layer of its material it meets (docs/adr/8041 §2).
    column_looks: IdMap<Arc<crate::geom::column_join::Joined>>,
    /// Each opening's wall, by the opening's id (`set_hosts`, docs/adr/0341 §2): its wall's lines are cut where it is.
    opening_hosts: IdMap<f64>,
    /// The objects the store drew anew on its own, oldest first, whose source did not change: a wall its openings cut
    /// again or another wall joined again, a column taking its look from the walls again (`redrawn_since`).
    /// `redrawn_gone` counts the first ones let go.
    redrawn: Vec<f64>,
    redrawn_gone: u64,
    /// The openings in no wall (broken, or their wall gone): each shows a warning (docs/adr/0341 §1).
    opening_loose: IdSet,
    /// The drawing's block definitions, flattened (`set_blocks`).
    blocks: Blocks,
    /// The spaces that have a tag (`set_tagged_spaces`, docs/adr/0344's 27 October addendum): drawn without their label.
    tagged_spaces: IdSet,
    /// The spaces' fills by the colour plan (`set_space_fills`, docs/adr/8176): each its colour, drawn under its rings.
    space_fills: IdMap<String>,
    /// Optional explicit viewport membership; a set of original model ids, never copied objects.
    scope_visible: Option<IdSet>,
    /// The areas that are masks (`set_masks`, docs/adr/0310 §4): picked by their boundary only.
    masks: IdSet,
    /// The objects the project's phase view hides (`set_phase_hidden`, docs/adr/0346 §2).
    phase_hidden: IdSet,
    /// The objects of the design options the store does not show (`set_option_out`, docs/adr/0788 §4): their walls
    /// join no wall and their openings cut no wall.
    option_out: IdSet,
    /// The Tadilat projesi view's marks (docs/adr/8039 §5); none: another view.
    renovation: Option<Renovation>,
    /// The objects drawn faint under the active level (`set_unpicked`, docs/adr/0715 §2): snapped to, never picked.
    unpicked: IdSet,
}

/// An object read from the document's JSON: its id, layer, label and geometry.
fn read_item(v: &Json) -> Result<(f64, String, bool, Shape), String> {
    let e = Entity::from_json(v)?;
    let mut id = None;
    let mut layer = String::new();
    let mut label = false;
    for (k, val) in &e.rest {
        match (k.as_str(), val) {
            ("id", Json::Num(n)) => id = Some(*n),
            ("layerId", Json::Str(s)) => layer = s.clone(),
            ("label", Json::Str(s)) => label = !s.is_empty(),
            _ => {}
        }
    }
    let id = id.ok_or("nesnenin kimliği yok")?;
    Ok((id, layer, label, e.shape))
}

/// The fewest objects drawn anew on their own the store remembers (`Store::redrawn_since`); more, four for each object.
const REDRAWN_KEPT: usize = 1 << 16;

impl Store {
    pub fn new() -> Store {
        Store::default()
    }

    /// Where the list of the objects the store drew anew on its own ends now: a mark for [`Store::redrawn_since`].
    pub fn redraw_mark(&self) -> u64 {
        self.redrawn_gone + self.redrawn.len() as u64
    }

    /// The ids of the objects the store drew anew on its own since `mark`, though their source stayed the same (a wall
    /// an opening put on it cuts, a wall a new wall joins, a column taking its look from the walls again; docs/adr/0340
    /// §3, 0341 §2, 8041 §2): a host keeping what it drew of them draws it again. None when the list no longer reaches
    /// back to `mark`, or the mark is another store's: everything is to be drawn again.
    pub fn redrawn_since(&self, mark: u64) -> Option<&[f64]> {
        let from = usize::try_from(mark.checked_sub(self.redrawn_gone)?).ok()?;
        self.redrawn.get(from..)
    }

    /// `id` drawn anew on its own (`redrawn_since`); the list is let go once it outgrows the drawing.
    fn redrew(&mut self, id: f64) {
        if self.redrawn.len() >= REDRAWN_KEPT.max(4 * self.live) {
            self.redrawn_gone += self.redrawn.len() as u64;
            self.redrawn.clear();
        }
        self.redrawn.push(id);
    }

    /// Number of objects.
    pub fn len(&self) -> usize {
        self.live
    }

    pub fn is_empty(&self) -> bool {
        self.live == 0
    }

    /// Adds or replaces objects given as a JSON array of entities, in order:
    /// a new id goes last, a known one keeps its place (a JavaScript `Map`).
    pub fn put_json(&mut self, text: &str) -> Result<usize, String> {
        let Json::Arr(list) = Json::parse(text)? else {
            return Err("nesne dizisi bekleniyordu".into());
        };
        for (i, v) in list.iter().enumerate() {
            let (id, layer, label, shape) = read_item(v).map_err(|e| format!("[{i}]: {e}"))?;
            self.put(id, &layer, label, shape);
        }
        self.maybe_rebuild();
        Ok(list.len())
    }

    /// Adds or replaces objects in order, as `put` does one by one, then
    /// builds the tree again when enough changed (as `put_json` and
    /// `put_packed` do): how a host that holds typed objects follows its
    /// document (the desktop, docs/adr/0029); the page sends packed numbers.
    pub fn put_many<'a>(
        &mut self,
        items: impl IntoIterator<Item = (f64, &'a str, bool, Shape)>,
    ) -> usize {
        let items = items.into_iter();
        self.reserve(items.size_hint().0);
        let mut n = 0;
        for (id, layer, label, shape) in items {
            self.put(id, layer, label, shape);
            n += 1;
        }
        self.maybe_rebuild();
        n
    }

    /// Adds or replaces one object. The tree is not built again here: a host
    /// putting many objects calls `put_many` (or a packed form), which does.
    pub fn put(&mut self, id: f64, layer_id: &str, label: bool, shape: Shape) {
        let expansion = self.expansion_of(id, &shape);
        self.put_expanded(id, layer_id, label, shape, expansion);
    }

    /// [`Store::put_many`] with the objects' pieces worked out on `threads` cores first (docs/adr/1066 §4: a
    /// million objects' blocks, walls and spaces expanded on the opening's frame): the same store as `put_many`, the
    /// objects put in their order.
    pub fn put_many_parallel(
        &mut self,
        items: Vec<(f64, &str, bool, Shape)>,
        threads: usize,
    ) -> usize {
        let threads = threads.clamp(1, 16);
        if threads == 1 || items.len() < 4096 {
            return self.put_many(items);
        }
        self.reserve(items.len());
        let chunk = items.len().div_ceil(threads);
        let store = &*self;
        let expansions: Vec<(Option<Arc<Expanded>>, Bounds)> = std::thread::scope(|scope| {
            let handles: Vec<_> = items
                .chunks(chunk)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|(id, _, _, shape)| store.expansion_of(*id, shape))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().unwrap_or_else(|p| std::panic::resume_unwind(p)))
                .collect()
        });
        let n = items.len();
        for ((id, layer, label, shape), expansion) in items.into_iter().zip(expansions) {
            self.put_expanded(id, layer, label, shape, expansion);
        }
        self.maybe_rebuild();
        n
    }

    /// [`Store::put`] with its pieces and box already worked out (`expansion_of` of the same store).
    fn put_expanded(
        &mut self,
        id: f64,
        layer_id: &str,
        label: bool,
        shape: Shape,
        (expanded, bounds): (Option<Arc<Expanded>>, Bounds),
    ) {
        let layer = self.layer_index(layer_id);
        self.note_wall(id, matches!(shape, Shape::Wall { .. }).then_some(bounds));
        self.note_column(id, Some(&shape));
        let veiled = expanded.as_deref().and_then(|x| self.veil(x));
        let key = id.to_bits();
        let slot = match self.by_id.get(&key) {
            Some(&s) => {
                let order = self.slots[s as usize].as_ref().map_or(0, |it| it.order);
                self.slots[s as usize] = Some(Item {
                    id,
                    shape,
                    layer,
                    bounds,
                    label,
                    expanded,
                    veiled,
                    order,
                    stamp: stamp(),
                });
                s
            }
            None => {
                let returning = self.vacated.remove(&key);
                let order = returning.unwrap_or(self.next_order);
                let item = Item {
                    id,
                    shape,
                    layer,
                    bounds,
                    label,
                    expanded,
                    veiled,
                    order,
                    stamp: stamp(),
                };
                if returning.is_none() {
                    self.next_order += 1;
                }
                self.live += 1;
                let s = match self.free.pop() {
                    Some(s) => {
                        self.slots[s as usize] = Some(item);
                        s
                    }
                    None => {
                        self.slots.push(Some(item));
                        self.in_tree.push(false);
                        self.in_loose.push(false);
                        (self.slots.len() - 1) as u32
                    }
                };
                self.by_id.insert(key, s);
                if returning.is_some() {
                    self.vacated_orders.remove(&order);
                    // Its old entry is still in place: point it at the new slot.
                    match self.ordered.binary_search_by_key(&order, |e| e.0) {
                        Ok(i) => self.ordered[i].1 = s,
                        Err(i) => self.ordered.insert(i, (order, s)),
                    }
                } else {
                    self.ordered.push((order, s));
                }
                s
            }
        };
        self.loosen(slot);
    }

    /// Removes objects; unknown ids are ignored.
    pub fn remove(&mut self, ids: &[f64]) {
        for id in ids {
            self.note_wall(*id, None);
            self.note_column(*id, None);
            self.forget_opening(*id);
            self.masks.remove(&id.to_bits());
            self.phase_hidden.remove(&id.to_bits());
            self.option_out.remove(&id.to_bits());
            self.unpicked.remove(&id.to_bits());
            if let Some(s) = self.by_id.remove(&id.to_bits()) {
                if let Some(it) = &self.slots[s as usize] {
                    self.vacated.insert(id.to_bits(), it.order);
                    self.vacated_orders.insert(it.order);
                }
                self.slots[s as usize] = None;
                self.in_tree[s as usize] = false;
                self.free.push(s);
                self.live -= 1;
            }
        }
        // Removed ids keep their entries (`vacated_orders`); only stale ones are worth compacting.
        if self.ordered.len() > 2 * (self.live + self.vacated_orders.len()) + REBUILD_AFTER {
            self.compact_order();
        }
        self.maybe_rebuild();
    }

    /// The drawing typeface: text boxes (picking, window selection, extents) follow its letters. A
    /// change measures every text again, and every insert (its pieces may be texts).
    pub fn set_font(&mut self, font: Font) {
        if font == self.font {
            return;
        }
        self.font = font;
        self.blocks = std::mem::take(&mut self.blocks).with_font(font);
        let texts: Vec<u32> = (0..self.slots.len() as u32)
            .filter(|&s| matches!(&self.slots[s as usize], Some(it) if matches!(it.shape, Shape::Text { .. } | Shape::Insert { .. })))
            .collect();
        for s in &texts {
            let fresh = self.slots[*s as usize].as_ref().map(|it| {
                let (x, b) = self.expansion(&it.shape);
                let veiled = x.as_deref().and_then(|x| self.veil(x));
                (x, b, veiled)
            });
            if let (Some(it), Some((expanded, bounds, veiled))) =
                (self.slots[*s as usize].as_mut(), fresh)
            {
                it.bounds = bounds;
                it.expanded = expanded;
                it.veiled = veiled;
                let id = it.id;
                self.redrew(id);
            }
            self.loosen(*s);
        }
        self.maybe_rebuild();
    }

    /// The drawing's block definitions (docs/adr/0144): every insert is
    /// expanded again, whether its definition changed or not (a definition
    /// is flattened once, however many inserts use it).
    pub fn set_blocks(&mut self, blocks: Blocks) {
        self.blocks = blocks.with_font(self.font);
        let inserts: Vec<u32> = (0..self.slots.len() as u32)
            .filter(|&s| matches!(&self.slots[s as usize], Some(it) if matches!(it.shape, Shape::Insert { .. })))
            .collect();
        for s in &inserts {
            let fresh = self.slots[*s as usize].as_ref().map(|it| {
                let (x, b) = self.expansion(&it.shape);
                let veiled = x.as_deref().and_then(|x| self.veil(x));
                (x, b, veiled)
            });
            if let (Some(it), Some((expanded, bounds, veiled))) =
                (self.slots[*s as usize].as_mut(), fresh)
            {
                it.bounds = bounds;
                it.expanded = expanded;
                it.veiled = veiled;
            }
            self.loosen(*s);
        }
        self.maybe_rebuild();
    }

    /// What walls are drawn for (docs/adr/0339 §3): the detail the drawing's scale asks and the scale, which sizes their
    /// patterns on paper. A change expands every object that follows the view again (walls, doors and windows, spaces,
    /// columns …, [`Store::follows_view`]) and names them as drawn anew ([`Store::redrawn_since`], docs/adr/9224): a
    /// door on a layer of its own changes with its wall. The same view changes nothing.
    pub fn set_wall_view(&mut self, view: crate::geom::wall::View) {
        if view == self.wall_view {
            return;
        }
        // Another cut height cuts other openings: every wall is joined again with its holes (docs/adr/8012).
        if view.cut != self.wall_view.cut {
            self.wall_dirty.push(Bounds {
                min_x: f64::NEG_INFINITY,
                min_y: f64::NEG_INFINITY,
                max_x: f64::INFINITY,
                max_y: f64::INFINITY,
            });
        }
        self.wall_view = view;
        let walls: Vec<u32> = (0..self.slots.len() as u32)
            .filter(
                |&s| matches!(&self.slots[s as usize], Some(it) if self.follows_view(&it.shape)),
            )
            .collect();
        for s in &walls {
            let fresh = self.slots[*s as usize]
                .as_ref()
                .map(|it| self.wall_expansion(it.id, &it.shape));
            let mut id = None;
            if let (Some(it), Some((expanded, bounds))) = (self.slots[*s as usize].as_mut(), fresh)
            {
                it.bounds = bounds;
                it.expanded = expanded;
                it.veiled = None;
                id = Some(it.id);
            }
            if let Some(id) = id {
                self.redrew(id);
            }
            self.loosen(*s);
        }
        self.maybe_rebuild();
    }

    pub fn wall_view(&self) -> crate::geom::wall::View {
        self.wall_view
    }

    /// The objects whose pieces follow the walls' view ([`Store::follows_view`]): what another detail draws otherwise.
    /// A view that draws the walls at a detail of its own (a split view's, docs/adr/0696) builds them again when its
    /// detail changes, not only the walls (docs/adr/9224).
    pub fn following_view(&self) -> impl Iterator<Item = f64> + '_ {
        self.slots
            .iter()
            .flatten()
            .filter(|it| self.follows_view(&it.shape))
            .map(|it| it.id)
    }

    /// Whether an object's pieces follow the walls' view: the walls, the architectural objects and a space's label
    /// sized on paper (docs/adr/0339 §3, 0342 §2), a door's parts (docs/adr/8010), furniture's outline (docs/adr/8011).
    fn follows_view(&self, shape: &Shape) -> bool {
        match shape {
            Shape::Wall { .. }
            | Shape::Opening { .. }
            | Shape::Space { .. }
            | Shape::Grid { .. }
            | Shape::Column { .. }
            | Shape::Beam { .. }
            | Shape::Roof { .. }
            | Shape::Railing { .. }
            | Shape::Stair { .. }
            | Shape::Ramp { .. }
            | Shape::Tag { .. }
            | Shape::ViewMark { .. } => true,
            Shape::Insert { block, .. } => self.blocks.is_furniture(block),
            _ => false,
        }
    }

    /// `set_blocks` from the contract's JSON of the definitions (`[{ id, base, entities, … }]`).
    pub fn set_blocks_json(&mut self, text: &str) -> Result<(), String> {
        let blocks = Blocks::from_json(&Json::parse(text)?)?;
        self.set_blocks(blocks);
        Ok(())
    }

    /// The drawing's definitions, flattened.
    pub fn blocks(&self) -> &Blocks {
        &self.blocks
    }

    /// An object's pieces and box: an insert's placed definition, its box
    /// around the pieces and the insertion point (a snap point and its grip);
    /// any other object its own box.
    fn expansion(&self, shape: &Shape) -> (Option<Arc<Expanded>>, Bounds) {
        self.expansion_in(shape, self.wall_view)
    }

    /// `expansion` with the walls and the architectural objects drawn at `view` (docs/adr/0339 §4).
    fn expansion_in(
        &self,
        shape: &Shape,
        view: crate::geom::wall::View,
    ) -> (Option<Arc<Expanded>>, Bounds) {
        let b = entity_bounds_in(shape, self.font);
        let pieces = match shape {
            // Furniture its outline in the simplest view (docs/adr/8011).
            Shape::Insert { block, .. } if view.simple() && self.blocks.is_furniture(block) => {
                crate::block::outline_pieces(self.blocks.expand(shape), self.font)
            }
            Shape::Insert { .. } => self.blocks.expand(shape),
            // A wall's faces, ends, lines and hatches at the view's detail; one that cannot be drawn its path
            // (docs/adr/0339 §1).
            Shape::Wall { pts, bulges, wall } => {
                crate::geom::wall::pieces(pts, bulges.as_deref(), wall, view).unwrap_or_else(|_| {
                    vec![crate::block::Piece {
                        shape: crate::geom::wall::path_shape(pts, bulges.as_deref(), wall.closed),
                        color: None,
                        line_weight: None,
                        by_layer: Vec::new(),
                        gates: Vec::new(),
                        stroke: Default::default(),
                        attribute: None,
                        annotation_origin: None,
                    }]
                })
            }
            // Its line, outline, flights and words at the view's scale (docs/adr/0343 §2) and level (docs/adr/8011); a
            // beam's dashed band and, from 1:50, its number and size (docs/adr/8041 §1).
            Shape::Grid { .. }
            | Shape::Column { .. }
            | Shape::Beam { .. }
            | Shape::Roof { .. }
            | Shape::Railing { .. }
            | Shape::Stair { .. }
            | Shape::Ramp { .. }
            | Shape::Tag { .. }
            | Shape::ViewMark { .. } => crate::geom::arch::pieces_in(shape, view),
            // Its rings and its label at the view's scale (docs/adr/0342 §2); a slab's edge at its level.
            Shape::Space { parts, space } => self.space_pieces(parts, space, true, view, None),
            // Its frame, leaves, swing and a window's lines (docs/adr/0341 §2) the view's detail and scale show
            // (docs/adr/8010); a flue's cross, and the outline of one plan does not cut dashed (docs/adr/0719 §2).
            Shape::Opening { place, opening, .. } => {
                crate::geom::opening::pieces_at(place, opening, view)
                    .into_iter()
                    .map(|m| crate::block::Piece {
                        shape: m.shape,
                        color: None,
                        line_weight: None,
                        by_layer: Vec::new(),
                        gates: Vec::new(),
                        // Its share of the opening's pen (docs/adr/8009): a swing, glass or sill the narrow line.
                        stroke: crate::block::PieceStroke {
                            line_type: m.dashed.then(|| "dashed".to_owned()),
                            weight_scale: Some(m.part.pen()).filter(|s| *s != 1.0),
                            ..Default::default()
                        },
                        attribute: None,
                        annotation_origin: None,
                    })
                    .collect()
            }
            _ => return (None, b),
        };
        self.expanded_of(self.with_line_group(shape, pieces, view), b)
    }

    /// `pieces` at the view's line group (docs/adr/8013): the model's lines (a wall, an opening, a column, a beam, a
    /// stair, a ramp, a slab, furniture) take the group's share of their pen, as model line weights go by the view's
    /// scale; annotation (a grid, a tag, a view mark, a room's outline and label) keeps its own. Nothing changes at a
    /// share of 1: on a 1:21–1:50 plan, or while every object keeps its own pen.
    fn with_line_group(
        &self,
        shape: &Shape,
        mut pieces: Vec<crate::block::Piece>,
        view: crate::geom::wall::View,
    ) -> Vec<crate::block::Piece> {
        if view.pens == 1.0 || !self.takes_line_group(shape) {
            return pieces;
        }
        for p in &mut pieces {
            p.stroke.weight_scale = Some(p.stroke.weight_scale.unwrap_or(1.0) * view.pens);
        }
        pieces
    }

    /// Whether `shape` is one of the model's lines a line group weighs (docs/adr/8013).
    fn takes_line_group(&self, shape: &Shape) -> bool {
        match shape {
            Shape::Wall { .. }
            | Shape::Opening { .. }
            | Shape::Column { .. }
            | Shape::Beam { .. }
            | Shape::Roof { .. }
            | Shape::Railing { .. }
            | Shape::Stair { .. }
            | Shape::Ramp { .. } => true,
            Shape::Space { space, .. } => space.slab.is_some(),
            Shape::Insert { block, .. } => self.blocks.is_furniture(block),
            _ => false,
        }
    }

    /// Pieces as an object's expansion, its box grown around them.
    /// A space's rings and, when `label`, its label at the view's scale (docs/adr/0342 §2); a slab's edge at the view's
    /// level (docs/adr/8011). With `fill` (the colour plan's, docs/adr/8176) a room is filled under its rings first, solid
    /// and in that colour, its curved edges exact; a slab never.
    fn space_pieces(
        &self,
        parts: &[crate::geom::arrangement::Area],
        space: &crate::geom::space::Spec,
        label: bool,
        view: crate::geom::wall::View,
        fill: Option<&str>,
    ) -> Vec<crate::block::Piece> {
        // A slab of the level above (docs/adr/8012, step 3): its rings dashed and narrow.
        let stroke = if space.slab.as_ref().is_some_and(|l| l.overhead) {
            crate::block::PieceStroke {
                line_type: Some("dashed".to_owned()),
                weight_scale: Some(crate::geom::slab::OVERHEAD_PEN),
                ..Default::default()
            }
        } else {
            Default::default()
        };
        let piece =
            |shape, color: Option<String>, stroke: crate::block::PieceStroke| crate::block::Piece {
                shape,
                color,
                line_weight: None,
                by_layer: Vec::new(),
                gates: Vec::new(),
                stroke,
                attribute: None,
                annotation_origin: None,
            };
        // As every solid hatch is drawn (docs/adr/8176 §3.4): where its room's layer is among the layers, the rooms' layer
        // kept under the others.
        let fills = fill
            .filter(|_| space.slab.is_none())
            .map_or_else(Vec::new, |color| {
                parts
                    .iter()
                    .map(|a| piece(space_fill(a), Some(color.to_owned()), Default::default()))
                    .collect()
            });
        fills
            .into_iter()
            .chain(
                crate::geom::space::pieces_with_view(parts, space, view, label)
                    .into_iter()
                    .map(|shape| piece(shape, None, stroke.clone())),
            )
            .collect()
    }

    /// `expansion` of the object `id`: a space that has a tag draws no label of its own (docs/adr/0344's 27 October
    /// addendum).
    pub(super) fn expansion_of(&self, id: f64, shape: &Shape) -> (Option<Arc<Expanded>>, Bounds) {
        self.expansion_of_in(id, shape, self.wall_view)
    }

    /// `expansion_of` at `view`.
    pub(super) fn expansion_of_in(
        &self,
        id: f64,
        shape: &Shape,
        view: crate::geom::wall::View,
    ) -> (Option<Arc<Expanded>>, Bounds) {
        match shape {
            // Tadilat projesi (docs/adr/8039 §5): a closed opening its wall's infill, a new one the wall it removes.
            Shape::Opening { place, .. }
                if place.len() == 4
                    && self.renovation.as_ref().is_some_and(|r| {
                        r.infill.contains(&id.to_bits()) || r.cut_in.contains(&id.to_bits())
                    }) =>
            {
                let b = entity_bounds_in(shape, self.font);
                let infill = self
                    .renovation
                    .as_ref()
                    .is_some_and(|r| r.infill.contains(&id.to_bits()));
                let mut pieces = Vec::new();
                if infill {
                    // The jambs' points: the start's on the left and right face, then the end's.
                    let ring = vec![place[0], place[2], place[3], place[1]];
                    if let Some(pattern) =
                        crate::geom::wall::component_hatch(RENOVATION_HATCH, 1.0, 0.0, view.scale)
                    {
                        pieces.push(renovation_piece(
                            Shape::Hatch {
                                ring,
                                holes: None,
                                pattern: Box::new(pattern),
                                assoc: None,
                                boundary: None,
                                z: None,
                            },
                            None,
                        ));
                    }
                } else {
                    if let (Some(e), _) = self.expansion_in(shape, view) {
                        pieces.extend(e.shapes.iter().zip(&e.strokes).map(|(s, stroke)| {
                            crate::block::Piece {
                                shape: s.clone(),
                                color: None,
                                line_weight: None,
                                by_layer: Vec::new(),
                                gates: Vec::new(),
                                stroke: stroke.clone(),
                                attribute: None,
                                annotation_origin: None,
                            }
                        }));
                    }
                    // The wall it removes: its two faces across, dashed (iptal).
                    for (a, z) in [(place[0], place[2]), (place[1], place[3])] {
                        pieces.push(renovation_piece(
                            Shape::Line {
                                a,
                                b: z,
                                za: None,
                                zb: None,
                            },
                            Some("dashed"),
                        ));
                    }
                }
                self.expanded_of(pieces, b)
            }
            Shape::Space { parts, space }
                if self.tagged_spaces.contains(&id.to_bits())
                    || self.space_fills.contains_key(&id.to_bits()) =>
            {
                let b = entity_bounds_in(shape, self.font);
                let label = !self.tagged_spaces.contains(&id.to_bits());
                let fill = self.space_fills.get(&id.to_bits()).map(String::as_str);
                let pieces = self.space_pieces(parts, space, label, view, fill);
                self.expanded_of(self.with_line_group(shape, pieces, view), b)
            }
            // One section with a wall's layer of its material (docs/adr/8041 §2): that layer's look, its outline where
            // it is not inside the layer.
            Shape::Column { at, column } => match self.column_looks.get(&id.to_bits()) {
                Some(look) => {
                    let b = entity_bounds_in(shape, self.font);
                    let pieces = crate::geom::arch::column_pieces_joined(*at, column, view, look);
                    self.expanded_of(self.with_line_group(shape, pieces, view), b)
                }
                None => self.expansion_in(shape, view),
            },
            _ => self.expansion_in(shape, view),
        }
    }

    /// Object `id`'s pieces as a view drawing the walls at `view` shows them (docs/adr/0696's 29 October addendum):
    /// another view of a split drawing area with a detail of its own. The store's own when `view` is its view or the
    /// object does not depend on it; a wall pieced from its joined drawing, nothing joined again. None for an object
    /// without pieces.
    pub fn expanded_at(&self, id: f64, view: crate::geom::wall::View) -> Option<Arc<Expanded>> {
        let it = self.get(id)?;
        if view == self.wall_view || !self.follows_view(&it.shape) {
            return it.expanded.clone();
        }
        self.wall_expansion_in(id, &it.shape, view).0
    }

    fn expanded_of(
        &self,
        pieces: Vec<crate::block::Piece>,
        b: Bounds,
    ) -> (Option<Arc<Expanded>>, Bounds) {
        if pieces.is_empty() {
            return (None, b);
        }
        // An attribute's text that shows nothing stays in its place among the pieces, without a box.
        let b = crate::block::pieces_bounds(b, &pieces, self.font);
        let mut x = Expanded::default();
        for piece in pieces {
            if let Some(origin) = piece.annotation_origin {
                x.annotation_origins.push((x.shapes.len(), origin));
            }
            x.bounds.push(query_box(&piece.shape, self.font));
            x.shapes.push(piece.shape);
            x.colors.push(piece.color);
            x.weights.push(piece.line_weight);
            x.by_layer.push(piece.by_layer);
            x.gates.push(piece.gates);
            x.strokes.push(piece.stroke);
        }
        (Some(Arc::new(x)), b)
    }

    pub fn font(&self) -> Font {
        self.font
    }

    /// Empties the store (the layer table and the block definitions stay).
    pub fn clear(&mut self) {
        let layers = (
            std::mem::take(&mut self.layer_ids),
            std::mem::take(&mut self.flags),
        );
        let font = self.font;
        let wall_view = self.wall_view;
        let blocks = std::mem::take(&mut self.blocks);
        *self = Store::default();
        (self.layer_ids, self.flags) = layers;
        self.font = font;
        self.wall_view = wall_view;
        self.blocks = blocks;
    }

    /// The spaces that have a tag (docs/adr/0344's 27 October addendum): their tag is their label, they are drawn
    /// without their own. Replaces the list sent before; the spaces it adds or drops are drawn again. `clear` empties it
    /// with the objects.
    pub fn set_tagged_spaces(&mut self, ids: &[f64]) {
        let now: IdSet = ids.iter().map(|id| id.to_bits()).collect();
        let changed: Vec<u64> = now
            .symmetric_difference(&self.tagged_spaces)
            .copied()
            .collect();
        self.tagged_spaces = now;
        for key in changed {
            let Some(&s) = self.by_id.get(&key) else {
                continue;
            };
            let fresh = self.slots[s as usize]
                .as_ref()
                .filter(|it| matches!(it.shape, Shape::Space { .. }))
                .map(|it| {
                    let (x, b) = self.expansion_of(it.id, &it.shape);
                    let veiled = x.as_deref().and_then(|x| self.veil(x));
                    (x, b, veiled)
                });
            if let (Some(it), Some((expanded, bounds, veiled))) =
                (self.slots[s as usize].as_mut(), fresh)
            {
                it.bounds = bounds;
                it.expanded = expanded;
                it.veiled = veiled;
                let id = it.id;
                self.loosen(s);
                // A space a tag came to or left draws its own label or not (docs/adr/0344): its source the same.
                self.redrew(id);
            }
        }
        self.maybe_rebuild();
    }

    /// The spaces' fills by the colour plan (docs/adr/8176), each id with its colour; none: no colour plan. Replaces
    /// the fills sent before; the spaces whose fill came, went or changed are drawn again. `clear` empties it with the
    /// objects.
    pub fn set_space_fills(&mut self, fills: &[(f64, String)]) {
        let now: IdMap<String> = fills
            .iter()
            .map(|(id, c)| (id.to_bits(), c.clone()))
            .collect();
        let mut changed: Vec<u64> = now
            .iter()
            .filter(|(k, c)| self.space_fills.get(*k) != Some(*c))
            .map(|(k, _)| *k)
            .collect();
        changed.extend(self.space_fills.keys().filter(|k| !now.contains_key(*k)));
        // Drawn anew in the ids' order, not the tables' walk.
        changed.sort_unstable();
        self.space_fills = now;
        for key in changed {
            let Some(&s) = self.by_id.get(&key) else {
                continue;
            };
            let fresh = self.slots[s as usize]
                .as_ref()
                .filter(|it| matches!(it.shape, Shape::Space { .. }))
                .map(|it| {
                    let (x, b) = self.expansion_of(it.id, &it.shape);
                    let veiled = x.as_deref().and_then(|x| self.veil(x));
                    (x, b, veiled)
                });
            if let (Some(it), Some((expanded, bounds, veiled))) =
                (self.slots[s as usize].as_mut(), fresh)
            {
                it.bounds = bounds;
                it.expanded = expanded;
                it.veiled = veiled;
                let id = it.id;
                self.loosen(s);
                self.redrew(id);
            }
        }
        self.maybe_rebuild();
    }

    /// Marks areas as masks or not (docs/adr/0310 §4): a mask is picked by its boundary, not its inside, as an
    /// image (docs/adr/0192), so what it covers stays reachable. `clear` and `remove` forget the marks.
    pub fn set_masks(&mut self, entries: impl IntoIterator<Item = (f64, bool)>) {
        for (id, mask) in entries {
            if mask {
                self.masks.insert(id.to_bits());
            } else {
                self.masks.remove(&id.to_bits());
            }
        }
    }

    /// Whether the object is a mask.
    pub fn is_mask(&self, id: f64) -> bool {
        !self.masks.is_empty() && self.masks.contains(&id.to_bits())
    }

    /// The objects the project's phase view hides (docs/adr/0346 §2), all of them: they are not picked nor snapped to.
    pub fn set_phase_hidden(&mut self, ids: impl IntoIterator<Item = f64>) {
        self.phase_hidden.clear();
        for id in ids {
            self.phase_hidden.insert(id.to_bits());
        }
    }

    /// Whether the phase view hides none.
    pub fn no_phase_hidden(&self) -> bool {
        self.phase_hidden.is_empty()
    }

    /// The objects shown only to snap to (docs/adr/0715 §2): the level under the active one, drawn faint. A click,
    /// a window, a fence or a polygon does not pick them, nor do they bound a hatch or a trim; snaps find them (as
    /// an underlay whose elements are not selected).
    pub fn set_unpicked(&mut self, ids: impl IntoIterator<Item = f64>) {
        self.unpicked.clear();
        for id in ids {
            self.unpicked.insert(id.to_bits());
        }
    }

    /// Whether none is shown only to snap to.
    pub fn no_unpicked(&self) -> bool {
        self.unpicked.is_empty()
    }

    /// Whether a pick may take the object: shown, and not shown only to snap to.
    pub fn pickable(&self, it: &Item) -> bool {
        self.shown(it) && (self.unpicked.is_empty() || !self.unpicked.contains(&it.id.to_bits()))
    }

    /// Restrict queries to original ids from an explicit viewport, or restore ordinary visibility.
    pub fn set_scope_visible(&mut self, ids: Option<Vec<f64>>) {
        self.scope_visible = ids.map(|ids| ids.into_iter().map(f64::to_bits).collect());
    }

    /// Whether the view shows the object: viewport and phase together.
    pub fn view_shown(&self, id: f64) -> bool {
        self.scope_visible
            .as_ref()
            .is_none_or(|ids| ids.contains(&id.to_bits()))
            && (self.phase_hidden.is_empty() || !self.phase_hidden.contains(&id.to_bits()))
    }

    /// Whether queries see the object: its layer is shown and the view shows it. A record
    /// without a geometry is in no place (docs/adr/0410 §1): no query by place sees it.
    pub fn shown(&self, it: &Item) -> bool {
        !matches!(it.shape, Shape::Record {}) && self.flags(it).visible && self.view_shown(it.id)
    }

    /// Replaces the layer table: every node of the layer tree with its flags
    /// already resolved through its ancestors. A layer left out behaves as
    /// an unlisted one (visible, unlocked, interior picking on). The page
    /// sends the same rows as JSON (`set_layers_json`).
    pub fn set_layers<'a>(&mut self, rows: impl IntoIterator<Item = (&'a str, LayerFlags)>) {
        for f in self.flags.iter_mut() {
            *f = UNLISTED;
        }
        for (id, flags) in rows {
            let l = self.layer_index(id);
            self.flags[l as usize] = flags;
        }
        // The pieces that show only with a layer follow it (docs/adr/0315 §2).
        for s in 0..self.slots.len() {
            let fresh = match &self.slots[s] {
                Some(Item {
                    expanded: Some(x), ..
                }) if x.gates.iter().any(|g| !g.is_empty()) => self.veil(x),
                _ => continue,
            };
            if let Some(it) = self.slots[s].as_mut() {
                it.veiled = fresh;
            }
        }
    }

    /// Per piece, whether a layer it shows only with is hidden; none when none is (docs/adr/0315 §2).
    fn veil(&self, x: &Expanded) -> Option<Arc<[bool]>> {
        let hidden = |id: &String| {
            self.layer_ids
                .get(id)
                .is_some_and(|&l| !self.flags[l as usize].visible)
        };
        let v: Vec<bool> = x.gates.iter().map(|g| g.iter().any(hidden)).collect();
        v.contains(&true).then(|| v.into())
    }

    /// Replaces the layer table: `[{ id, visible, locked, pickInterior, snapKinds? }]`,
    /// the flags already resolved with the ancestors (every node of the
    /// tree); `snapKinds` the snap kinds its objects take (`SnapKind::bit`s), all
    /// when absent (docs/adr/0163 §4). A table that does not read changes nothing.
    pub fn set_layers_json(&mut self, text: &str) -> Result<(), String> {
        let Json::Arr(list) = Json::parse(text)? else {
            return Err("katman dizisi bekleniyordu".into());
        };
        let mut rows = Vec::with_capacity(list.len());
        for (i, v) in list.iter().enumerate() {
            let field = |k: &str| -> Result<bool, String> {
                bool::from_json(v.get(k)).map_err(|e| format!("[{i}].{k}: {e}"))
            };
            let Json::Str(id) = v.get("id") else {
                return Err(format!("[{i}].id: metin bekleniyordu"));
            };
            let snap = match v.get("snapKinds") {
                Json::Null => u32::MAX,
                k => f64::from_json(k)
                    .ok()
                    .filter(|n| n.fract() == 0.0 && *n >= 0.0 && *n <= f64::from(u32::MAX))
                    .map(|n| n as u32)
                    .ok_or_else(|| {
                        format!("[{i}].snapKinds: tür bitlerinin sayısı bekleniyordu")
                    })?,
            };
            let flags = LayerFlags {
                visible: field("visible")?,
                locked: field("locked")?,
                pick_interior: field("pickInterior")?,
                snap,
            };
            rows.push((id.as_str(), flags));
        }
        self.set_layers(rows);
        Ok(())
    }

    /// Ids in the document's order.
    pub fn ids(&self) -> Vec<f64> {
        self.all_items().iter().map(|it| it.id).collect()
    }

    /// The box around these objects, or around all of them (S3b): the
    /// union of their boxes as `CadDocument.bounds` takes it, None when
    /// there is nothing. Zoom to extents and the clipboard's base point ask
    /// here instead of sending every object through JSON.
    pub fn extent(&self, ids: Option<&[f64]>) -> Option<Bounds> {
        let mut b = empty_bounds();
        let mut add = |it: &Item| {
            b.min_x = minimum(b.min_x, it.bounds.min_x);
            b.min_y = minimum(b.min_y, it.bounds.min_y);
            b.max_x = maximum(b.max_x, it.bounds.max_x);
            b.max_y = maximum(b.max_y, it.bounds.max_y);
        };
        match ids {
            Some(ids) => ids.iter().filter_map(|&id| self.get(id)).for_each(&mut add),
            None => self.slots.iter().flatten().for_each(&mut add),
        }
        if is_empty_bounds(&b) { None } else { Some(b) }
    }

    /// An object by id.
    pub fn get(&self, id: f64) -> Option<&Item> {
        let s = *self.by_id.get(&id.to_bits())?;
        self.slots[s as usize].as_ref()
    }

    /// An object as the store holds it (tests and debugging): its id, layer,
    /// label flag and geometry, as JSON.
    pub fn item_json(&self, id: f64) -> Option<String> {
        let it = self.get(id)?;
        let layer = self
            .layer_ids
            .iter()
            .find(|(_, l)| **l == it.layer)
            .map_or("", |(k, _)| k.as_str());
        let mut out = String::from("{");
        let mut first = true;
        crate::api::json::field(&mut out, &mut first, "id", &it.id);
        crate::api::json::field(&mut out, &mut first, "layerId", layer);
        crate::api::json::field(&mut out, &mut first, "label", &it.label);
        it.shape.write_fields(&mut out, &mut first);
        out.push('}');
        Some(out)
    }

    /// Layer ids by the store's layer number.
    fn layer_names(&self) -> Vec<&str> {
        let mut names = vec![""; self.flags.len()];
        for (name, &l) in &self.layer_ids {
            if let Some(n) = names.get_mut(l as usize) {
                *n = name;
            }
        }
        names
    }

    /// The flags of an object's layer.
    pub fn flags(&self, item: &Item) -> LayerFlags {
        self.flags
            .get(item.layer as usize)
            .copied()
            .unwrap_or(UNLISTED)
    }

    fn layer_index(&mut self, id: &str) -> u32 {
        if let Some((last, l)) = &self.last_layer
            && last == id
        {
            return *l;
        }
        let l = match self.layer_ids.get(id) {
            Some(&l) => l,
            None => {
                let l = self.flags.len() as u32;
                self.layer_ids.insert(id.to_string(), l);
                self.flags.push(UNLISTED);
                l
            }
        };
        self.last_layer = Some((id.to_string(), l));
        l
    }

    /// Room for `n` more objects: a large addition grows the tables once.
    fn reserve(&mut self, n: usize) {
        self.slots.reserve(n);
        self.in_tree.reserve(n);
        self.in_loose.reserve(n);
        self.loose.reserve(n);
        self.ordered.reserve(n);
        self.by_id.reserve(n);
    }

    /// Marks a slot as outside the tree until the next build.
    fn loosen(&mut self, s: u32) {
        self.in_tree[s as usize] = false;
        if !self.in_loose[s as usize] {
            self.in_loose[s as usize] = true;
            self.loose.push(s);
        }
    }

    fn maybe_rebuild(&mut self) {
        self.settle_walls();
        if self.loose.len() > REBUILD_AFTER.max(self.live / 16) {
            self.rebuild();
        }
    }

    /// Puts every ordinary object into a new tree; special ones stay loose.
    fn rebuild(&mut self) {
        let mut entries = Vec::with_capacity(self.live);
        let mut loose = Vec::new();
        for (s, slot) in self.slots.iter().enumerate() {
            self.in_tree[s] = false;
            self.in_loose[s] = false;
            let Some(it) = slot else { continue };
            if it.special() {
                loose.push(s as u32);
                self.in_loose[s] = true;
            } else {
                entries.push((s as u32, it.bounds));
                self.in_tree[s] = true;
            }
        }
        self.tree = Some(PackedTree::build(&entries));
        self.loose = loose;
        self.compact_order();
    }

    /// Drops stale `ordered` entries.
    fn compact_order(&mut self) {
        let (slots, vacated) = (&self.slots, &self.vacated_orders);
        self.ordered.retain(|&(o, s)| {
            slots[s as usize].as_ref().is_some_and(|it| it.order == o) || vacated.contains(&o)
        });
    }

    /// The object an `ordered` entry stands for, unless it is stale.
    fn ordered_item(&self, (order, s): (u64, u32)) -> Option<&Item> {
        self.slots[s as usize]
            .as_ref()
            .filter(|it| it.order == order)
    }

    /// Every object, in the document's order.
    fn all_items(&self) -> Vec<&Item> {
        self.ordered
            .iter()
            .filter_map(|&e| self.ordered_item(e))
            .collect()
    }

    /// Ids of objects whose box overlaps `r` and of the infinite lines (whose box cannot say), in the document's
    /// order: what a map of the box may draw, found through the tree instead of every layer's objects
    /// (docs/adr/0638 §4).
    pub fn reaching(&self, r: &Bounds) -> Vec<f64> {
        self.candidates(&padded(*r, 0.0))
            .into_iter()
            .filter(|it| {
                let b = &it.bounds;
                matches!(it.shape, Shape::Xline { .. } | Shape::Ray { .. })
                    || (b.min_x <= r.max_x
                        && b.max_x >= r.min_x
                        && b.min_y <= r.max_y
                        && b.max_y >= r.min_y)
            })
            .map(|it| it.id)
            .collect()
    }

    /// Objects whose box may overlap `q`, and every special one, in the
    /// document's order: a superset the caller filters with its exact test.
    /// A box with NaN gives every object (the TypeScript's tests all fail open then).
    fn candidates(&self, q: &Bounds) -> Vec<&Item> {
        if q.min_x.is_nan() || q.min_y.is_nan() || q.max_x.is_nan() || q.max_y.is_nan() {
            return self.all_items();
        }
        // A box around the whole tree (an overview) takes every tree item:
        // walk the document's order once, without searching or sorting.
        if let Some(root) = self.tree.as_ref().and_then(|t| t.bounds())
            && q.min_x <= root.min_x
            && q.min_y <= root.min_y
            && q.max_x >= root.max_x
            && q.max_y >= root.max_y
        {
            return self
                .ordered
                .iter()
                .filter_map(|&(o, s)| {
                    let it = self.ordered_item((o, s))?;
                    (self.in_tree[s as usize] || it.special() || overlaps(&it.bounds, q))
                        .then_some(it)
                })
                .collect();
        }
        let mut slots = Vec::new();
        if let Some(t) = &self.tree {
            t.search(q, &mut slots);
            slots.retain(|&s| self.in_tree[s as usize]);
        }
        for &s in &self.loose {
            if let Some(it) = &self.slots[s as usize]
                && !self.in_tree[s as usize]
                && (it.special() || overlaps(&it.bounds, q))
            {
                slots.push(s);
            }
        }
        // Few candidates are sorted; many (an overview) are picked out while
        // walking the document's order, which needs no sort.
        if slots.len() * 8 < self.live {
            let mut out: Vec<&Item> = slots
                .iter()
                .filter_map(|&s| self.slots[s as usize].as_ref())
                .collect();
            out.sort_unstable_by_key(|it| it.order);
            return out;
        }
        let mut chosen = vec![false; self.slots.len()];
        for &s in &slots {
            chosen[s as usize] = true;
        }
        self.ordered
            .iter()
            .filter(|&&(_, s)| chosen[s as usize])
            .filter_map(|&e| self.ordered_item(e))
            .collect()
    }
}

/// A box widened by `extra` plus a margin for rounding: the exact tests
/// subtract and add tolerances themselves, so the candidate box must not
/// miss what they would accept.
pub(crate) fn padded(b: Bounds, extra: f64) -> Bounds {
    let scale = 1.0 + b.min_x.abs() + b.min_y.abs() + b.max_x.abs() + b.max_y.abs() + extra.abs();
    let m = extra + 1e-9 * scale;
    Bounds {
        min_x: b.min_x - m,
        min_y: b.min_y - m,
        max_x: b.max_x + m,
        max_y: b.max_y + m,
    }
}

#[cfg(test)]
mod tests;

/// A room's fill (docs/adr/8176): a solid hatch over its outer ring less its holes, its exact loops kept when an edge
/// is curved.
fn space_fill(a: &crate::geom::arrangement::Area) -> Shape {
    let curved = std::iter::once(&a.outer).chain(&a.holes).any(|r| {
        r.bulges
            .as_ref()
            .is_some_and(|b| b.iter().any(|x| *x != 0.0))
    });
    Shape::Hatch {
        ring: a.outer.pts.to_vec(),
        holes: (!a.holes.is_empty()).then(|| a.holes.iter().map(|h| h.pts.to_vec()).collect()),
        pattern: Box::new(crate::entity::HatchPattern::user("solid", 0.0, 1.0)),
        assoc: None,
        boundary: curved.then(|| {
            std::iter::once(&a.outer)
                .chain(&a.holes)
                .map(|r| crate::entity::HatchLoop {
                    pts: r.pts.to_vec(),
                    bulges: r.bulges.clone(),
                    curves: None,
                })
                .collect()
        }),
        z: None,
    }
}

/// A piece's box for the queries (docs/adr/9398): its drawn box with the centres its curves snap to, which a curve's
/// box need not hold (a door's swing has its hinge at its arc's centre): an arc's, an ellipse's and every bulged edge's
/// of a path, as the snap walks them (`snap::shape_snaps`).
fn query_box(shape: &Shape, font: Font) -> Bounds {
    let mut b = entity_bounds_in(shape, font);
    let mut add = |q: crate::vec2::Vec2| {
        b.min_x = minimum(b.min_x, q.x);
        b.min_y = minimum(b.min_y, q.y);
        b.max_x = maximum(b.max_x, q.x);
        b.max_y = maximum(b.max_y, q.y);
    };
    match shape {
        Shape::Arc { c, .. } | Shape::Ellipse { c, .. } | Shape::Circle { c, .. } => add(*c),
        Shape::Polyline { .. } | Shape::Polygon { .. } => {
            for s in crate::entity::area_parts(shape).iter() {
                let pts = crate::entity::entity_vertices(s);
                let bulges = match s {
                    Shape::Polyline { bulges, .. } | Shape::Polygon { bulges, .. } => {
                        bulges.as_deref()
                    }
                    _ => None,
                };
                if bulges.is_none() || pts.is_empty() {
                    continue;
                }
                let n = if crate::entity::is_closed_path(s) {
                    pts.len()
                } else {
                    pts.len().saturating_sub(1)
                };
                for i in 0..n {
                    let bulge = crate::geom::bulge::bulge_at(bulges, i);
                    if let Some(arc) =
                        crate::geom::bulge::bulge_arc(pts[i], pts[(i + 1) % pts.len()], bulge)
                    {
                        add(arc.c);
                    }
                }
            }
        }
        _ => {}
    }
    b
}
