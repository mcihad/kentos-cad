//! The drawing's layers through the style engine, for the drawing area
//! (docs/STYLE.md §6, docs/adr/0090): the web's `syncLayers`. Every shown
//! layer is built by the style core next to the geometry store
//! (`kentos-native-style`): each object with its own symbol, else its
//! layer's renderer, else the layer's simple look; text stays with the
//! labels (labels.rs), dimensions keep their hairlines.
//!
//! A layer is built again only when something it draws with changed: its
//! objects (the document's journal says which), its style, the palette, the
//! symbol scale, the library, or, for a layer with construction lines, the
//! box they are clipped to. A pan or a zoom within the symbol scale's step
//! rebuilds nothing; the GPU keeps the batches (crates/render/wgpu styled).
//!
//! A large layer is built in parts (docs/adr/0121): its objects by run of
//! places in the document, which an edit keeps. A change builds its parts
//! again and leaves the others; the GPU skips the parts out of view; the
//! scene draws the parts' batches in the order of the layer built whole
//! (`batches::merged_order`), so the same numbers draw in the same order.
//! A smaller layer whose objects lie close in the document is built in
//! shorter runs, and a table whose words alone changed leaves its part as it
//! was: the style engine draws its lines, the labels its words (docs/adr/8051 §4).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use kentos_commands::{BlockDefinition, BlockId, Entity, LayerNode, LayerStyle};
use kentos_domain::{ChangeMark, Changes, Slot, SlotMap};
use kentos_geometry_core::store::Store;
use kentos_native_style::batches::{DecodeOptions, StyledLayer, decode, merged_order};
use kentos_native_style::library::StyleLibrary;
use kentos_native_style::program::{BuildOptions, build_layer};
use kentos_render_wgpu::Bounds;
use kentos_render_wgpu::styled::{StyledLayerPart, StyledScene};

// How a layer is built for the drawing and for a sheet's map is the plotter's: the headless host's
// PDF builds the same (docs/adr/0252).
pub use kentos_plot::layers::Look;
pub(crate) use kentos_plot::layers::{build_whole, shown_layers};

static NEXT_LAYER: AtomicU64 = AtomicU64::new(1);

/// Places per part of a large layer: a part holds the layer's objects whose
/// places in the document fall in one run of `PART_PLACES` (docs/adr/0121).
pub(crate) const PART_PLACES: u64 = 4096;
/// A layer is built in parts from this many objects, and whole again below half of it.
pub(crate) const PARTS_FROM: usize = 8192;
/// Places per part of a smaller layer whose objects lie close (docs/adr/8051 §4): from `SMALL_PARTS_FROM` objects
/// within `SMALL_SPAN` places, in parts again until below half of them or past twice the span. A design change in a
/// storey of 4 400 objects built them all again (37 ms at 100 flats); a run of 512 builds about a ninth.
pub(crate) const SMALL_PART_PLACES: u64 = 512;
pub(crate) const SMALL_PARTS_FROM: usize = 1024;
/// At most 32 parts: a layer scattered among others' objects stays whole.
pub(crate) const SMALL_SPAN: u64 = 32 * SMALL_PART_PLACES;

/// A part of a layer as built.
struct Part {
    part: Arc<StyledLayerPart>,
    /// It has infinite lines or rays: built again when their clip box moves.
    construction: bool,
}

struct Layer {
    style: LayerStyle,
    name: String,
    /// Its parts by run of places (`place / run`), in document
    /// order; a layer built whole has one, at 0.
    parts: BTreeMap<u64, Part>,
    /// Built in parts: a large one.
    split: bool,
    /// Its places per part, which its parts' keys count in: [`PART_PLACES`] or, for a smaller layer whose objects lie
    /// close, [`SMALL_PART_PLACES`] (docs/adr/8051 §4).
    run: u64,
    /// Its objects changed while it was hidden.
    stale: bool,
    /// The parts (by run of places) holding an object with a drawing order or a mask of its own: such a layer is
    /// drawn whole, in that order (docs/adr/0260 §5). Kept by part so an edit asks only its parts (docs/adr/0742).
    ordered: std::collections::BTreeSet<u64>,
}

/// What of a shown layer is built again: all of it, or some of its parts.
#[derive(Default)]
struct Dirty {
    parts: HashSet<u64>,
}

/// A styled build this long passed through enough memory that what it freed is given back to the system (a city plan's
/// NCZ: about 440 MB above what it keeps).
const GIVE_BACK_AFTER: Duration = Duration::from_millis(250);

/// What a layer's build left out over a limit, said once a layer and kind (docs/adr/0213 §2.4, plan/render.md RM-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LeftOut {
    /// Markers over a path's `MAX_MARKERS_PER_PATH`.
    Markers,
    /// Waves over a path's `MAX_WAVES_PER_PATH`.
    Waves,
}

impl LeftOut {
    fn of(self, part: &StyledLayerPart) -> u64 {
        match self {
            LeftOut::Markers => part.markers_left(),
            LeftOut::Waves => part.waves_left(),
        }
    }
}

/// The styled layers as last built, and what they were built from.
#[derive(Default)]
pub struct StyledCache {
    /// Which opened drawing (the viewport's generation), its journal mark, and
    /// its generation (every change to it, the layer tree's included).
    drawing: Option<u64>,
    mark: Option<ChangeMark>,
    /// The geometry store's mark of the objects it drew anew on its own (`Store::redraw_mark`): a wall an opening
    /// put on it cuts changes no source of its own, so the journal does not name it.
    redraw: Option<u64>,
    generation: Option<u64>,
    look: Option<Look>,
    library: u64,
    clip: Option<Bounds>,
    layers: HashMap<String, Layer>,
    /// Each object's layer and part when last built, for objects since
    /// removed or moved; the layer's id shared, not copied per object.
    slot_part: SlotMap<(Arc<str>, u64)>,
    /// The block definitions when last built: the document keeps an unchanged
    /// definition's `Arc`, so a changed one is found by pointer.
    blocks: Vec<Arc<BlockDefinition>>,
    scene: StyledScene,
    /// What the last rebuild cost, and how many layer parts it built.
    pub last_build: Option<(Duration, usize)>,
    /// A deep view's box (plan/render.md RM-24): only the objects it meets are built, their paths split at its edge
    /// by the look's `View::deep`. None: every object.
    only: Option<Bounds>,
    /// The faces text markers are drawn as vectors with on the model screen (docs/adr/9245); none keeps them bitmaps.
    text: Option<Arc<dyn kentos_native_style::picture::ImageSource + Send + Sync>>,
    /// Layers already said to have left something out, by what, and those to say (docs/adr/0213 §2.4, plan/render.md
    /// RM-11).
    dropped_said: HashSet<(String, LeftOut)>,
    dropped: Vec<(String, LeftOut, u64)>,
    /// The view the walls were drawn at (docs/adr/0339 §4): when the view's changes (the store's, or the drawing
    /// area's own, docs/adr/0696's 29 October addendum), their parts again.
    wall_view: Option<kentos_geometry_core::geom::wall::View>,
    /// The view's theme the layers were shown with (docs/adr/0523 §1).
    theme: Option<kentos_commands::LayerState>,
    /// Each table's [`drawn_print`] when its part was last built (docs/adr/8051 §4).
    table_prints: SlotMap<u64>,
}

impl StyledCache {
    /// The styled layers' numbers held now, bytes: their vertex data, its float32 residuals, their batches (a
    /// measurement's, `perf::memory`).
    #[cfg(test)]
    pub fn held_bytes(&self) -> [usize; 3] {
        let mut held = [0; 3];
        for part in &self.scene.layers {
            if let Some(numbers) = part.numbers().as_ref() {
                held[0] += numbers.data.capacity() * 4;
                held[1] += numbers.low.capacity() * 4;
            }
            held[2] += std::mem::size_of_val(part.batches());
        }
        held
    }

    /// The layer parts built now, every layer's (docs/adr/1062's edit scope).
    #[cfg(test)]
    pub fn part_count(&self) -> usize {
        self.layers.values().map(|l| l.parts.len()).sum()
    }
}

/// The definitions made, changed or removed between two lists of the
/// document's (an unchanged definition keeps its `Arc`).
fn changed_blocks(
    before: &[Arc<BlockDefinition>],
    after: &[Arc<BlockDefinition>],
) -> HashSet<BlockId> {
    let was: HashMap<BlockId, &Arc<BlockDefinition>> = before.iter().map(|b| (b.id, b)).collect();
    let now: HashSet<BlockId> = after.iter().map(|b| b.id).collect();
    after
        .iter()
        .filter(|b| !was.get(&b.id).is_some_and(|w| Arc::ptr_eq(w, b)))
        .map(|b| b.id)
        .chain(before.iter().map(|b| b.id).filter(|id| !now.contains(id)))
        .collect()
}

/// Is `e` an infinite line or a ray (clipped to a box around the view)?
fn construction(e: &Entity) -> bool {
    matches!(e, Entity::Xline(_) | Entity::Ray(_))
}

/// The box construction lines are clipped to: the view and three times its size around it.
pub fn construction_clip(view: &Bounds) -> Bounds {
    let (w, h) = (view.max_x - view.min_x, view.max_y - view.min_y);
    Bounds {
        min_x: view.min_x - 3.0 * w,
        min_y: view.min_y - 3.0 * h,
        max_x: view.max_x + 3.0 * w,
        max_y: view.max_y + 3.0 * h,
    }
}

/// Whether boxes `a` and `b` meet (touching counts).
fn meets(a: &Bounds, b: &Bounds) -> bool {
    a.min_x <= b.max_x && a.max_x >= b.min_x && a.min_y <= b.max_y && a.max_y >= b.min_y
}

/// Whether construction lines must be clipped again: the view left the box, or zoomed far in.
fn clip_stale(view: &Bounds, clip: &Bounds) -> bool {
    let inside = view.min_x >= clip.min_x
        && view.min_y >= clip.min_y
        && view.max_x <= clip.max_x
        && view.max_y <= clip.max_y;
    !inside || (clip.max_x - clip.min_x) > 20.0 * (view.max_x - view.min_x)
}

/// CSS pixels per paper millimetre at 96 dpi: a mask's growth (docs/adr/0226 §3).
const PX_PER_MM: f32 = 96.0 / 25.4;

/// The scene's compositions (docs/adr/0226 §3, §4): each shown layer with its own
/// opacity or mode, or that a shown layer's mask cuts into, with its scene layers. Saydamlık off
/// (`opaque`, docs/adr/0195) draws every layer opaque.
#[allow(clippy::type_complexity)]
fn compositions(
    shown: &[&LayerNode],
    ranges: &HashMap<&str, std::ops::Range<u32>>,
    opaque: bool,
) -> Vec<(
    std::ops::Range<u32>,
    Arc<kentos_render_wgpu::compose::LayerComposeDraw>,
)> {
    use kentos_render_wgpu::compose::{LayerComposeDraw, MaskSource};
    let mut out = Vec::new();
    for node in shown {
        let Some(range) = ranges.get(node.id.as_str()) else {
            continue;
        };
        let own = node.compose.as_ref();
        let opacity = if opaque {
            1.0
        } else {
            own.and_then(|c| c.opacity).unwrap_or(1.0).clamp(0.0, 1.0) as f32
        };
        let blend = own.and_then(|c| c.blend).map_or(0, |b| b.index());
        let mut masks = Vec::new();
        for source in shown {
            let Some(mask) = source.compose.as_ref().and_then(|c| c.mask.as_ref()) else {
                continue;
            };
            if source.id == node.id || !mask.targets.contains(&node.id) {
                continue;
            }
            masks.push(MaskSource {
                markers: mask
                    .markers
                    .then(|| ranges.get(source.id.as_str()).cloned())
                    .flatten(),
                labels: Arc::new(Vec::new()),
                grow: mask.size as f32 * PX_PER_MM,
            });
        }
        if opacity >= 1.0 && blend == 0 && masks.is_empty() {
            continue;
        }
        out.push((
            range.clone(),
            Arc::new(LayerComposeDraw {
                opacity,
                blend,
                masks,
            }),
        ));
    }
    out
}

impl StyledCache {
    /// Builds only the objects `b` meets from the next scene on (a deep view's, plan/render.md RM-24); none: every
    /// object. The look's `View::deep` is the same box, so a new box builds every layer again.
    pub fn set_only(&mut self, b: Option<Bounds>) {
        self.only = b;
    }

    /// The faces text markers are drawn as vectors with (docs/adr/9245): the style's images, which read them.
    pub fn text_from(
        &mut self,
        source: Arc<dyn kentos_native_style::picture::ImageSource + Send + Sync>,
    ) {
        self.text = Some(source);
    }

    /// The symbol scale the layers were last built at, and whether on the screen.
    pub fn built_scale(&self) -> Option<(f64, bool)> {
        self.look.as_ref().map(|l| (l.symbol_scale, l.screen))
    }

    /// The layers that left something out over a limit since last asked, each once a kind (docs/adr/0213 §2.4,
    /// plan/render.md RM-11): name, what and how many.
    pub fn take_dropped(&mut self) -> Vec<(String, LeftOut, u64)> {
        std::mem::take(&mut self.dropped)
    }

    /// The styled scene of `doc`, from the cache where nothing it depends on changed.
    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub fn scene(
        &mut self,
        drawing: u64,
        doc: &kentos_domain::Document,
        store: &Store,
        library: &StyleLibrary,
        look: &Look,
        view: &Bounds,
        under: usize,
    ) -> StyledScene {
        self.scene_themed(
            drawing,
            doc,
            doc.layers().nodes(),
            None,
            store,
            None,
            library,
            look,
            view,
            under,
        )
    }

    /// [`StyledCache::scene`] of a view with a theme (docs/adr/0523 §1): the layers shown, frozen and styled as
    /// `nodes` (the themed tree's) say; the walls at `walls`, a view's own detail (docs/adr/0696's 29 October
    /// addendum), none: the store's.
    #[allow(clippy::too_many_arguments)]
    pub fn scene_themed(
        &mut self,
        drawing: u64,
        doc: &kentos_domain::Document,
        nodes: &[LayerNode],
        theme: Option<&kentos_commands::LayerState>,
        store: &Store,
        walls: Option<kentos_geometry_core::geom::wall::View>,
        library: &StyleLibrary,
        look: &Look,
        view: &Bounds,
        under: usize,
    ) -> StyledScene {
        // Nothing it depends on changed: the frame costs a comparison (a pan, a zoom within a step).
        let generation = doc.generation();
        let walls = walls.unwrap_or_else(|| store.wall_view());
        // The construction lines' box left behind with none built: only the box follows (a zoom past 20 views'
        // width rebuilt a 10⁶ drawing's scene for nothing, docs/adr/1068 §5).
        let clipped = match self.clip {
            Some(c) if !clip_stale(view, &c) => true,
            Some(_)
                if !self
                    .layers
                    .values()
                    .any(|l| l.parts.values().any(|p| p.construction)) =>
            {
                self.clip = Some(construction_clip(view));
                true
            }
            _ => false,
        };
        if self.drawing == Some(drawing)
            && self.generation == Some(generation)
            && self.redraw == Some(store.redraw_mark())
            && self.look.as_ref() == Some(look)
            && self.library == library.version()
            && self.scene.under == under
            && clipped
            && self.wall_view == Some(walls)
            && self.theme.as_ref() == theme
        {
            return self.scene.clone();
        }
        let started = Instant::now();
        let mut all = false;
        if self.theme.as_ref() != theme {
            // Another theme: the layers it styles otherwise are seen to by their style below.
            self.theme = theme.cloned();
        }
        if self.drawing != Some(drawing) {
            self.layers.clear();
            self.slot_part.clear();
            self.table_prints.clear();
            self.mark = None;
            self.redraw = None;
            self.drawing = Some(drawing);
            all = true;
        }
        if self.look.as_ref() != Some(look) || self.library != library.version() {
            all = true;
        }
        // The parts the changes touched: where each changed object is now, and where it was.
        let mut dirty: HashMap<String, Dirty> = HashMap::new();
        match self.mark.map(|m| doc.changes_since(m)) {
            None | Some(Changes::All) => all = true,
            Some(Changes::Slots(slots)) => {
                // Each slot once: a run changes hundreds of thousands at once.
                let mut slots = slots.to_vec();
                slots.sort_unstable();
                slots.dedup();
                for slot in slots {
                    // A table whose words alone changed (a schedule's rows written again) draws the same lines: its
                    // part stays (docs/adr/8051 §4). 100 schedules of 500 rows rebuilt every part of a storey.
                    if self.drawn_same(doc, slot) {
                        continue;
                    }
                    // A layer not built yet is built whole: its objects' parts
                    // need no finding.
                    if let Some(e) = doc.get(slot)
                        && let Some(l) = self.layers.get(e.base().layer_id.as_str())
                        && let Some(place) = doc.place(slot)
                    {
                        dirty_part(&mut dirty, &e.base().layer_id, place / l.run);
                    }
                    if let Some((layer, part)) = self.slot_part.get(&slot) {
                        dirty_part(&mut dirty, layer, *part);
                    }
                }
            }
        }
        // What the store drew anew on its own, its source the same (docs/adr/0340 §3, 0341 §2, 8041 §2): a wall a
        // door or a window put on it cuts, or taken off it closes, a wall a new one joins, a column taking its look
        // from the walls. Its part is built again as a changed object's; a list that no longer reaches back, all.
        match self.redraw.map(|m| store.redrawn_since(m)) {
            Some(None) => all = true,
            Some(Some(ids)) if !all => {
                for &id in ids {
                    let slot = Slot(id as u32);
                    if let Some(e) = doc.get(slot)
                        && let Some(l) = self.layers.get(e.base().layer_id.as_str())
                        && let Some(place) = doc.place(slot)
                    {
                        dirty_part(&mut dirty, &e.base().layer_id, place / l.run);
                    }
                    if let Some((layer, part)) = self.slot_part.get(&slot) {
                        dirty_part(&mut dirty, layer, *part);
                    }
                }
            }
            _ => {}
        }
        // A definition changed (an edit, an undo, another editor's; docs/adr/0144): the
        // parts holding an insert of it, or of one placing it, are built again.
        let changed = changed_blocks(&self.blocks, doc.blocks());
        if !all && !changed.is_empty() {
            let reached = kentos_commands::blocks::reaching(doc.blocks(), &changed);
            for e in doc.entities() {
                if let Entity::Insert(i) = e
                    && reached.contains(&i.block)
                    && let Some(l) = self.layers.get(e.base().layer_id.as_str())
                    && let Some(place) = doc.place(Slot(e.base().id))
                {
                    dirty_part(&mut dirty, &e.base().layer_id, place / l.run);
                }
            }
        }
        if !changed.is_empty() {
            self.blocks = doc.blocks().to_vec();
        }
        // The walls' detail or scale changed (docs/adr/0339 §4): the parts holding an object drawn for it again, not
        // only the walls: a door or a window on a layer of its own, a space's label, a column (docs/adr/9224; a door
        // kept its jambs at the old detail while its wall took the new one). The store names them when its own view
        // changes (above); a view with a detail of its own (a split view's) asks here.
        if self.wall_view != Some(walls) {
            if !all && self.wall_view.is_some() {
                for id in store.following_view() {
                    let slot = Slot(id as u32);
                    if let Some(e) = doc.get(slot)
                        && let Some(l) = self.layers.get(e.base().layer_id.as_str())
                        && let Some(place) = doc.place(slot)
                    {
                        dirty_part(&mut dirty, &e.base().layer_id, place / l.run);
                    }
                    if let Some((layer, part)) = self.slot_part.get(&slot) {
                        dirty_part(&mut dirty, layer, *part);
                    }
                }
            }
            self.wall_view = Some(walls);
        }
        let clip = match self.clip {
            Some(c) if !clip_stale(view, &c) => c,
            _ => {
                let c = construction_clip(view);
                self.clip = Some(c);
                for (id, layer) in &self.layers {
                    for (key, part) in &layer.parts {
                        if part.construction {
                            dirty.entry(id.clone()).or_default().parts.insert(*key);
                        }
                    }
                }
                c
            }
        };
        if all {
            for l in self.layers.values_mut() {
                l.stale = true;
            }
        }
        let shown = shown_layers(nodes);
        let mut layer_styles = HashMap::new();
        kentos_plot::layers::styles(nodes, &mut layer_styles);
        let shown_ids: HashSet<&str> = shown.iter().map(|n| n.id.as_str()).collect();
        // Changed layers that are hidden wait until they show.
        for id in dirty.keys() {
            if !shown_ids.contains(id.as_str())
                && let Some(l) = self.layers.get_mut(id)
            {
                l.stale = true;
            }
        }
        // What to build: a layer whole (all of its parts, or its one run), or
        // the parts of it that changed. `reset`: the layer's parts are replaced.
        struct Plan<'d> {
            node: &'d LayerNode,
            reset: bool,
            split: bool,
            run: u64,
            parts: Vec<(u64, Vec<&'d Entity>)>,
            ordered: std::collections::BTreeSet<u64>,
        }
        let mut plans: Vec<Plan> = Vec::new();
        for node in &shown {
            let cached = self.layers.get(&node.id);
            let count = doc.count(&node.id);
            // Whether it is large enough to build in parts, and how long its runs are (docs/adr/0121, 8051 §4).
            let (sized, run) = part_run(doc, &node.id, count, cached.map(|l| (l.split, l.run)));
            // Which parts hold an object drawn in an order of its own: a layer built and still fresh asks only the
            // parts that changed; one new, stale, of another look or of other runs asks every object (it is built
            // whole anyway).
            let ordered = match cached {
                Some(l) if !l.stale && l.run == run => {
                    let mut set = l.ordered.clone();
                    for &key in dirty.get(&node.id).map(|d| &d.parts).into_iter().flatten() {
                        let places = key * run..(key + 1) * run;
                        if doc
                            .by_layer_placed(&node.id, places)
                            .any(|(_, e)| own_order(e))
                        {
                            set.insert(key);
                        } else {
                            set.remove(&key);
                        }
                    }
                    set
                }
                _ => doc
                    .by_layer_placed(&node.id, 0..u64::MAX)
                    .filter(|(_, e)| own_order(e))
                    .map(|(place, _)| place / run)
                    .collect(),
            };
            // A layer with a drawing order of its own is drawn in that order, whole (docs/adr/0260 §5).
            let split = sized && ordered.is_empty();
            let reset = all
                || cached.is_none_or(|l| {
                    l.stale
                        || l.style != node.style
                        || l.name != node.name
                        || l.split != split
                        || l.run != run
                });
            let changed = dirty.get(&node.id);
            if !reset && changed.is_none() {
                continue;
            }
            let only = self.only;
            // A deep view's scene: the objects its box meets (an object the store has no box for is kept).
            let keep = |e: &&Entity| {
                only.is_none_or(|b| {
                    store
                        .get(f64::from(e.base().id))
                        .is_none_or(|item| meets(&item.bounds, &b))
                })
            };
            let parts = if !split {
                vec![(0, in_order(doc.by_layer(&node.id).filter(keep).collect()))]
            } else if reset {
                // Every part: the layer's objects by run of places.
                let mut parts: Vec<(u64, Vec<&Entity>)> = Vec::new();
                for (place, e) in doc.by_layer_placed(&node.id, 0..u64::MAX) {
                    let key = place / run;
                    // A part none of whose objects the box meets is still a part (an empty one).
                    let shown = keep(&e);
                    match parts.last_mut() {
                        Some((k, list)) if *k == key => {
                            if shown {
                                list.push(e);
                            }
                        }
                        _ => parts.push((key, if shown { vec![e] } else { Vec::new() })),
                    }
                }
                parts
            } else {
                let mut keys: Vec<u64> =
                    changed.map_or_else(Vec::new, |d| d.parts.iter().copied().collect());
                keys.sort_unstable();
                keys.into_iter()
                    .map(|key| {
                        let places = key * run..(key + 1) * run;
                        (
                            key,
                            doc.by_layer_placed(&node.id, places)
                                .map(|(_, e)| e)
                                .filter(keep)
                                .collect(),
                        )
                    })
                    .collect()
            };
            plans.push(Plan {
                node,
                reset,
                split,
                run,
                parts,
                ordered,
            });
        }
        // Text markers drawn as vectors (docs/adr/9245): the faces, for every part built side by side.
        let text = self.text.clone();
        let build = |node: &LayerNode, entities: &[&Entity]| -> StyledLayer {
            let opts = BuildOptions {
                line_types: Some(&look.line_types),
                layer_styles: Some(&layer_styles),
                origin: look.origin,
                plot_scale: look.symbol_scale,
                screen: look.screen,
                hairlines: look.hairlines,
                // A data layer's rows taken into the drawing (its edit session) draw as its read rows do: their lines
                // keep their paper width on the model screen at every scale (docs/adr/9115).
                screen_widths: look.hold_weights && node.data.is_some(),
                clip: Some(clip),
                library,
                // A view's own walls when the store draws them otherwise (docs/adr/0696's 29 October addendum).
                view: kentos_native_style::View {
                    walls: (walls != store.wall_view()).then_some(walls),
                    ..look.view_build
                },
            };
            // The phase view's looks (docs/adr/0346 §2).
            let phased = kentos_native_style::phases::phased(entities, &look.phasing);
            let entities: Vec<&Entity> = phased.iter().map(|e| e.as_ref()).collect();
            build_layer(store, &node.style, &entities, &opts)
                .and_then(|(_, batches)| {
                    decode(
                        batches,
                        &DecodeOptions {
                            palette: &look.palette,
                            plot_scale: look.symbol_scale,
                            library,
                            view: look.view_colors,
                            hold_weights: look.hold_weights,
                            fixed_weights: look.fixed_weights,
                            weight_scale: look.weight_scale,
                            text_outlines: text
                                .as_deref()
                                .map(|t| t as &dyn kentos_native_style::picture::ImageSource),
                        },
                    )
                })
                .unwrap_or_default()
        };
        // Every part to build, the biggest first: built side by side on the
        // machine's cores (the store, the library and the look are only read).
        let mut jobs: Vec<(usize, usize)> = plans
            .iter()
            .enumerate()
            .flat_map(|(p, plan)| (0..plan.parts.len()).map(move |k| (p, k)))
            .collect();
        jobs.sort_by_key(|&(p, k)| std::cmp::Reverse(plans[p].parts[k].1.len()));
        let run = |&(p, k): &(usize, usize)| build(plans[p].node, &plans[p].parts[k].1);
        let threads = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .clamp(1, 8)
            .min(jobs.len());
        let mut built: HashMap<(usize, usize), StyledLayer> = HashMap::new();
        if threads <= 1 {
            built.extend(jobs.iter().map(|j| (*j, run(j))));
        } else {
            // Each thread takes every `threads`-th job, so the big ones spread out.
            std::thread::scope(|s| {
                let handles: Vec<_> = (0..threads)
                    .map(|t| {
                        let jobs = &jobs;
                        let run = &run;
                        s.spawn(move || {
                            (t..jobs.len())
                                .step_by(threads)
                                .map(|i| (jobs[i], run(&jobs[i])))
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                for h in handles {
                    built.extend(h.join().unwrap_or_default());
                }
            });
        }
        let count = jobs.len();
        for (p, plan) in plans.iter().enumerate() {
            let id = &plan.node.id;
            let results: Vec<(u64, &[&Entity], StyledLayer)> = plan
                .parts
                .iter()
                .enumerate()
                .map(|(k, (key, entities))| {
                    let layer = built.remove(&(p, k)).unwrap_or_default();
                    (*key, entities.as_slice(), layer)
                })
                .collect();
            let split = plan.split;
            let entry = self.layers.entry(id.clone()).or_insert_with(|| Layer {
                style: plan.node.style.clone(),
                name: plan.node.name.clone(),
                parts: BTreeMap::new(),
                split,
                run: plan.run,
                stale: false,
                ordered: plan.ordered.clone(),
            });
            entry.ordered = plan.ordered.clone();
            if plan.reset {
                entry.style = plan.node.style.clone();
                entry.name = plan.node.name.clone();
                entry.split = split;
                entry.run = plan.run;
                entry.stale = false;
                if !results.is_empty() {
                    entry.parts.clear();
                }
            }
            let shared: Arc<str> = Arc::from(id.as_str());
            self.slot_part
                .reserve(results.iter().map(|r| r.1.len()).sum());
            for (key, entities, layer) in results {
                for e in entities {
                    // Most objects of a part built again were there before: their entry stays.
                    match self.slot_part.get_mut(&Slot(e.base().id)) {
                        Some((layer, at)) if *at == key && **layer == *shared => {}
                        Some(entry) => *entry = (Arc::clone(&shared), key),
                        None => {
                            self.slot_part
                                .insert(Slot(e.base().id), (Arc::clone(&shared), key));
                        }
                    }
                    note_print(&mut self.table_prints, e);
                }
                // A part left with no objects goes; a layer built whole keeps its one.
                if entities.is_empty() && split {
                    entry.parts.remove(&key);
                } else {
                    entry
                        .parts
                        .insert(key, new_part(layer, entities, masks_by_markers(plan.node)));
                }
            }
        }
        // What a layer left out over a limit is said once a kind: a path's markers and
        // waves (plan/render.md RM-11).
        for plan in &plans {
            let id = &plan.node.id;
            let Some(layer) = self.layers.get(id) else {
                continue;
            };
            for kind in [LeftOut::Markers, LeftOut::Waves] {
                let left = layer
                    .parts
                    .values()
                    .map(|p| kind.of(&p.part))
                    .fold(0u64, u64::saturating_add);
                if left > 0 && self.dropped_said.insert((id.clone(), kind)) {
                    self.dropped.push((plan.node.name.clone(), kind, left));
                }
            }
        }
        // Layers gone from the tree go with their buffers.
        self.layers.retain(|id, _| layer_styles.contains_key(id));
        // The scene: the shown layers' parts, bottom first, and when a layer
        // comes in parts, the order of the layer built whole.
        let mut parts: Vec<Arc<StyledLayerPart>> = Vec::new();
        let mut order: Vec<(u32, u32)> = Vec::new();
        let mut split_any = false;
        // Each shown layer's scene layers (docs/adr/0226: a composed layer draws them into a picture of its own).
        let mut ranges: HashMap<&str, std::ops::Range<u32>> = HashMap::new();
        for node in &shown {
            let Some(layer) = self.layers.get(&node.id) else {
                continue;
            };
            let base = parts.len();
            let list: Vec<&Arc<StyledLayerPart>> = layer.parts.values().map(|p| &p.part).collect();
            if list.len() > 1 {
                split_any = true;
                let layers: Vec<&[_]> = list.iter().map(|p| p.batches()).collect();
                order.extend(
                    merged_order(&layers)
                        .into_iter()
                        .map(|(p, b)| ((base + p) as u32, b as u32)),
                );
            } else {
                for part in &list {
                    order.extend((0..part.batches().len()).map(|b| (base as u32, b as u32)));
                }
            }
            parts.extend(list.into_iter().cloned());
            ranges.insert(node.id.as_str(), base as u32..parts.len() as u32);
        }
        let compose = compositions(&shown, &ranges, look.view_colors.opaque);
        let same = self.scene.under == under
            && self.scene.layers.len() == parts.len()
            && self
                .scene
                .layers
                .iter()
                .zip(&parts)
                .all(|(a, b)| Arc::ptr_eq(a, b));
        if !same {
            self.scene = StyledScene {
                layers: parts,
                under,
                order: split_any.then(|| Arc::new(order)),
                compose: Vec::new(),
            };
        }
        // A composition changes with the layer tree alone: the same parts, a new opacity.
        self.scene.compose = compose;
        self.mark = Some(doc.change_mark());
        self.redraw = Some(store.redraw_mark());
        self.generation = Some(generation);
        self.look = Some(look.clone());
        self.library = library.version();
        if count > 0 {
            let took = started.elapsed();
            self.last_build = Some((took, count));
            // A large build's passing numbers given back to the system (plan/render.md RM-19).
            if took >= GIVE_BACK_AFTER {
                crate::give_back::soon();
            }
        }
        self.scene.clone()
    }
}

impl StyledCache {
    /// Whether a changed object draws as its part was built (docs/adr/8051 §4): a table whose print stays, in the same
    /// part of the same layer, on a layer drawn with its simple look (a renderer could read more of it).
    fn drawn_same(&self, doc: &kentos_domain::Document, slot: Slot) -> bool {
        let Some(e) = doc.get(slot) else {
            return false;
        };
        let Some(print) = drawn_print(e) else {
            return false;
        };
        let layer_id = e.base().layer_id.as_str();
        self.table_prints.get(&slot) == Some(&print)
            && doc
                .layers()
                .get(layer_id)
                .is_some_and(|n| n.style.renderer.is_none())
            && self.layers.get(layer_id).is_some_and(|l| {
                let now = if l.split {
                    doc.place(slot).map(|place| place / l.run)
                } else {
                    Some(0)
                };
                self.slot_part
                    .get(&slot)
                    .is_some_and(|(layer, part)| **layer == *layer_id && Some(*part) == now)
            })
    }
}

/// A part of `layer` to build again; the layer's id is copied only when it
/// is not listed yet.
/// An object drawn in an order of its own, or a mask (docs/adr/0260 §5, 0310).
fn own_order(e: &Entity) -> bool {
    e.base().look.order.is_some() || e.base().look.wipeout.is_some()
}

/// Whether a layer of `count` objects is built in parts, and its places per part (docs/adr/0121, 8051 §4): a large one
/// in runs of [`PART_PLACES`] from [`PARTS_FROM`] objects (until below half of them); a smaller one whose objects lie
/// within [`SMALL_SPAN`] places in runs of [`SMALL_PART_PLACES`] from [`SMALL_PARTS_FROM`] objects (until below half of
/// them or past twice the span). `built`: whether it is built in parts now, and its run.
fn part_run(
    doc: &kentos_domain::Document,
    layer: &str,
    count: usize,
    built: Option<(bool, u64)>,
) -> (bool, u64) {
    let was = built.filter(|(split, _)| *split).map(|(_, run)| run);
    let large = if was == Some(PART_PLACES) {
        PARTS_FROM / 2
    } else {
        PARTS_FROM
    };
    if count >= large {
        return (true, PART_PLACES);
    }
    let (from, span) = if was == Some(SMALL_PART_PLACES) {
        (SMALL_PARTS_FROM / 2, 2 * SMALL_SPAN)
    } else {
        (SMALL_PARTS_FROM, SMALL_SPAN)
    };
    if count >= from {
        let mut places = doc.layer_slots(layer).map(|(place, _)| place);
        if let Some(first) = places.next()
            && places.last().unwrap_or(first) - first < span
        {
            return (true, SMALL_PART_PLACES);
        }
    }
    (false, PART_PLACES)
}

/// What a table's lines are drawn from (docs/adr/8051 §4): all of it but its words and where they come from (its
/// cells, its schedule, its formulas and fields). The style engine draws a table's lines and its cell styles' borders;
/// its words are the labels' (labels.rs). None for another object, and for a table of a table style: the project's
/// settings draw that one too.
fn drawn_print(e: &Entity) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let Entity::Table(t) = e else { return None };
    let kentos_commands::TableEntity {
        base,
        p,
        rotation,
        height,
        rows,
        columns,
        cells: _,
        merges,
        aligns,
        header,
        grid,
        frame,
        face,
        source: _,
        styles,
        formulas: _,
        fields: _,
        breaks,
        table_style,
        // Its plane's Z draws nothing in plan (docs/adr/9407 decision 18).
        z: _,
    } = &**t;
    if table_style.is_some() {
        return None;
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_vec(base).ok()?.hash(&mut h);
    (rows.len(), columns.len()).hash(&mut h);
    for v in [p.x, p.y, *rotation, *height]
        .into_iter()
        .chain(rows.iter().copied())
        .chain(columns.iter().copied())
    {
        v.to_bits().hash(&mut h);
    }
    serde_json::to_vec(&(merges, aligns, header, grid, frame, face, styles, breaks))
        .ok()?
        .hash(&mut h);
    Some(h.finish())
}

/// A table's [`drawn_print`] as its part is built.
fn note_print(prints: &mut SlotMap<u64>, e: &Entity) {
    if let Some(print) = drawn_print(e) {
        prints.insert(Slot(e.base().id), print);
    }
}

fn dirty_part(dirty: &mut HashMap<String, Dirty>, layer: &str, part: u64) {
    match dirty.get_mut(layer) {
        Some(d) => {
            d.parts.insert(part);
        }
        None => {
            dirty
                .entry(layer.to_owned())
                .or_default()
                .parts
                .insert(part);
        }
    }
}

/// A built part of a layer, under a new id (the GPU uploads what it has not seen).
fn new_part(layer: StyledLayer, entities: &[&Entity], mask: bool) -> Part {
    let id = NEXT_LAYER.fetch_add(1, Ordering::Relaxed);
    Part {
        // A mask's source keeps its numbers: the mask reads its markers' boxes on the CPU (docs/adr/0226 §3); every
        // other part lets them go once the GPU has them (plan/render.md RM-19).
        part: Arc::new(if mask {
            StyledLayerPart::new(id, layer)
        } else {
            StyledLayerPart::on_gpu(id, layer)
        }),
        construction: entities.iter().any(|e| construction(e)),
    }
}

/// Whether the layer's markers cut other layers (a mask by its markers' boxes, docs/adr/0226 §3).
fn masks_by_markers(node: &LayerNode) -> bool {
    node.compose
        .as_ref()
        .and_then(|c| c.mask.as_ref())
        .is_some_and(|m| m.markers)
}

/// A layer's objects in its drawing order (docs/adr/0260 §5): by their order,
/// absent 0, equals in the document's order (a stable sort).
fn in_order(mut list: Vec<&Entity>) -> Vec<&Entity> {
    if list.iter().any(|e| e.base().look.order.is_some()) {
        list.sort_by_key(|e| e.base().look.order.unwrap_or(0));
    }
    list
}
