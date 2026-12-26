//! What the modify tools share: the web's `SelectionFirstTool`
//! without its DOM side, step for step
//! (docs/adr/0037):
//!
//! - started with a selection, the tool asks for its points at once;
//!   started without one, it picks first by the rules of [`crate::picking`]
//!   (clicks, boxes by two clicks, lassos, the typed letters), until a
//!   confirm (Enter, Space, a quick right click) with something selected;
//! - then each tool's stages ([`Stages`]): its points, clicked (object snaps,
//!   ortho and polar tracking from its anchor) or typed, and its options;
//! - what it does is written through the product command
//!   `cad.entities.transform` (the arrays: `cad.entities.array`, docs/adr/0047):
//!   the selection's persistent ids explicit in the input,
//!   in place or as copies, one undo step named after the tool. The
//!   command's refusal or warning is the tool's message;
//! - when it ends, written or left, nothing stays selected and what was is
//!   the previous selection (docs/adr/9506), so the next command asks for its
//!   own objects; a tool that makes new objects of the selection (Birleştir,
//!   Alan birleştir) leaves those selected.
//!
//! The preview is the web's: the selection's outlines where the transforms
//! would put them, dashed (at most 400 objects, the geometry store draws
//! them: `transform_outlines`), the line from the anchor to the cursor, the
//! tag beside the cursor. None of the geometry is computed here.

use kentos_commands::{
    ArrayLayout, EntitiesArray, EntitiesArrayed, EntitiesTransform, EntitiesTransformed, Transform,
};
use kentos_domain::Slot;
use kentos_geometry_core::geom::affine::Affine;
use kentos_geometry_core::ops::transform::{TextPolicy, transform_shape_in};
use kentos_geometry_core::tools::point_input::Tracking;
use kentos_native_application::geometry::{shape, with_shape};
use kentos_native_application::{ExecutionContext, array, transform};

use crate::Vec2;
use crate::format::Format;
use crate::outlines;
use crate::picking::{Picked, Picker, Said, Set};
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::select::SelectBox;
use crate::tool::{Context, Cursor, Flow, Memory, Pointer, Preview, Stroke, Tag, Tool};
use crate::trim_white;

/// Ghosts drawn at most: one more is drawn, then the rest are left out.
pub(crate) const MAX_GHOSTS: usize = 400;
/// A ghost's dash and gap, logical pixels.
pub(crate) const GHOST_DASH: [f32; 2] = [4.0, 3.0];

/// One modify tool's own part: its stages after the selection is confirmed.
pub trait Stages {
    fn id(&self) -> &'static str;
    fn label(&self) -> &'static str;
    /// The selection is confirmed: the stages start over.
    /// A tool that acts at once on the selection (Birleştir, Patlat) does so
    /// here and answers [`Flow::Exit`].
    fn begin(&mut self, cx: &mut Context<'_>) -> Flow;
    /// Sees what the session remembers and the project's units at every
    /// event, for a prompt that shows them while picking.
    fn see(&mut self, _cx: &Context<'_>) {}
    /// The layer kind of what the stages write (docs/adr/8008; `Tool::layer_kind`).
    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        None
    }
    /// Whether a click inside a closed outline picks it while picking, not its lines alone: the tools that work on
    /// areas (Alan birleştir), where the area is what is pointed at.
    fn picks_inside(&self) -> bool {
        false
    }
    /// The picking prompt, with what the tool adds to it.
    fn picking_hint(&self, prompt: Prompt) -> Prompt {
        prompt
    }
    /// Typed text while picking (Birleştir's tolerance): whether it was taken.
    fn picking_input(&mut self, _text: &str, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// A click on an object while picking, before it is selected: the
    /// stage's flow when it takes the click (Birleştir's Zincir), else
    /// `None` and the object is selected as usual.
    fn picked(&mut self, _hit: Slot, _cx: &mut Context<'_>) -> Option<Flow> {
        None
    }
    /// Where ortho, polar tracking, perpendicular snaps and typed `@` points
    /// are measured from.
    fn anchor(&self) -> Option<Vec2>;
    /// Whether object snaps apply: not for Hızlı ölçü,
    /// whose cursor's distance to the nearest edge places its dimensions.
    fn snaps(&self) -> bool {
        true
    }
    /// The stage's prompt; `n` is the selection's size.
    fn prompt(&self, n: usize) -> Prompt;
    /// A point, clicked or typed. [`Flow::Exit`] once the tool is done.
    fn point(&mut self, p: Vec2, cx: &mut Context<'_>) -> Flow;
    /// Typed text the stage reads before a point (an option, a number):
    /// what became of it, or `None` to read it as a point.
    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow>;
    /// Whether text the stage did not read is read as a point:
    /// not by Dizi, which reads counts and spacings only.
    fn typed_points(&self) -> bool {
        true
    }
    /// A confirm (Enter, Space, a quick right click) in the stages: the web's
    /// modify tools leave; the arrays go on to their next stage or write.
    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }
    /// The transform to preview with the cursor at `hover`.
    fn preview(&self, hover: Vec2) -> Option<Affine>;
    /// Only edits of the existing sources carry their followers. Copies
    /// keep the original sources and their linked objects where they are.
    fn edits_sources(&self) -> bool {
        matches!(self.id(), "move" | "align")
    }
    /// Every transform to preview, one ghost of the selection each:
    /// the arrays' copies show without a cursor too.
    fn previews(&self, hover: Option<Vec2>) -> Vec<Affine> {
        hover
            .and_then(|hover| self.preview(hover))
            .into_iter()
            .collect()
    }
    /// What the tag beside the cursor says.
    fn tag(&self, _hover: Vec2, _format: &Format) -> Vec<String> {
        Vec::new()
    }
    /// After [`Stages::begin`] kept the tool: pick again (Alan çıkar's
    /// second selection; Alan böl with no area to cut).
    fn repick(&self) -> bool {
        false
    }
    /// The picking prompt in place of the base's (Alan çıkar's two rounds);
    /// `n` is the selection's size.
    fn picking_prompt(&self, _n: usize) -> Option<Prompt> {
        None
    }
    /// What is drawn while picking (Alan çıkar: the areas to cut from).
    fn picking_preview(&self) -> Preview {
        Preview::default()
    }
    /// The stages' own drawing in place of the ghosts and the anchor's line
    /// (Alan böl: the cut line and the pieces it would leave).
    fn stage_preview(&self, _hover: Option<Vec2>, _format: &Format) -> Option<Preview> {
        None
    }
    /// The pointer in the stages, before it becomes a point (Alan böl picks
    /// its cutting line): whether the stage took it. A press that took it
    /// may end the tool.
    fn pointer(&mut self, _p: &Pointer, _down: bool, _cx: &mut Context<'_>) -> Option<Flow> {
        None
    }
    /// Esc in the stages: the stage steps back (Yol boyunca dizi lets go of
    /// its path) and answers true; false when it has nothing to give back
    /// and the tool leaves.
    fn back(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// The values an option offers in its menu in the stages (Hızlı ölçü's
    /// Stil, docs/adr/0183 §4); none by default.
    fn option_choices(&self, _key: &str) -> Vec<crate::tool::OptionChoice> {
        Vec::new()
    }
    /// One of `option_choices` chosen, as its key and value typed.
    fn choose_option(&mut self, _key: &str, _typed: &str, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// Visible settings for an opt-in stage; existing modify tools have none.
    fn settings(&self, _format: &Format) -> Vec<crate::tool_settings::Setting> {
        Vec::new()
    }
    fn configure(&mut self, _key: &str, _value: &str, _cx: &mut Context<'_>) -> bool {
        false
    }
    /// Whether the stage asks for words (Hızlı ölçü's style name, docs/adr/0183 §4).
    fn takes_words(&self) -> bool {
        false
    }
    /// Lines and marks drawn with the ghosts, not in place of them (Yol
    /// boyunca dizi: the path and where the copies start).
    fn overlay(&self) -> Preview {
        Preview::default()
    }
    /// Whether the stages take a point computed elsewhere (the point
    /// calculator's) as a click. Kot ver takes numbers only.
    fn takes_points(&self) -> bool {
        true
    }
    /// The answer of a text field the stage asked for (Köşelere nokta's Ad
    /// and Kod): the typed text, or none (Esc).
    fn text_typed(&mut self, _text: Option<&str>, _cx: &mut Context<'_>) {}
    /// Whether what is selected once the tool has done its work stays so: the objects it made (Birleştir), or
    /// those a window it opened works on (Blok oluştur).
    fn keeps_selection(&self) -> bool {
        false
    }
    /// After a call in the stages: whether the tool goes back to picking its
    /// objects (Kot ver after a write, and on Esc). Asked once per call; the
    /// selection is the stage's to keep or to clear.
    fn take_repick(&mut self) -> bool {
        false
    }
}

/// A modify tool: picking, then its stages.
pub struct Modify<S: Stages> {
    stages: S,
    picking: bool,
    /// The picking gesture in progress, and what the picks did to the set.
    picker: Picker,
    set: Set,
    /// The effective cursor in the stages.
    hover: Option<Vec2>,
    tracking: Option<Tracking>,
    /// The selection's size when it was last looked at, for the prompt.
    selected: usize,
    /// Where the transform would put the selection: outlines and point marks.
    ghosts: Vec<Stroke>,
    marks: Vec<Vec2>,
    /// Source-driven dimension membership, computed in a reversible document preview.
    followers: Preview,
    follower_scratch: Option<kentos_domain::Document>,
    /// The selection's version when this command last looked at it: a set made since is not its own to clear.
    seen: u64,
    /// The version of the selection it was started with, none when it asked for its objects.
    given: Option<u64>,
    /// Written and left.
    done: bool,
    /// The stages ended the tool, not Esc or another command.
    worked: bool,
}

impl<S: Stages> Modify<S> {
    pub(crate) fn with(stages: S) -> Self {
        Self {
            stages,
            picking: true,
            picker: Picker::default(),
            set: Set::default(),
            hover: None,
            tracking: None,
            selected: 0,
            ghosts: Vec::new(),
            marks: Vec::new(),
            followers: Preview::default(),
            follower_scratch: None,
            seen: 0,
            given: None,
            done: false,
            worked: false,
        }
    }

    /// The effective cursor from the anchor (ortho, polar tracking; a snapped point exact).
    fn constrain(&mut self, p: &Pointer, cx: &Context<'_>) -> Vec2 {
        let (point, tracking) = points::constrain(self.stages.anchor(), p, cx);
        self.tracking = tracking;
        point
    }

    /// The ghosts where the transforms would put the selection, from the
    /// geometry store.
    fn refresh(&mut self, cx: &Context<'_>) {
        self.stages.see(cx);
        self.ghosts.clear();
        self.marks.clear();
        self.followers = Preview::default();
        self.selected = cx.selection.len();
        self.seen = cx.selection.version();
        if self.picking || self.done {
            return;
        }
        let affines = self.stages.previews(self.hover);
        if affines.is_empty() {
            return;
        }
        let mut derived = std::collections::HashSet::new();
        // The domain owns linked text, hatch and dimension membership. Preview
        // the same source edits the command will write, without touching it.
        if cx.doc.can_follow()
            && self.stages.edits_sources()
            && let [matrix] = affines.as_slice()
        {
            let changes: Vec<_> = cx
                .selection
                .ids()
                .iter()
                .take(MAX_GHOSTS)
                .filter_map(|&slot| {
                    let entity = cx.doc.get(slot)?;
                    if cx.doc.layers().is_locked(&entity.base().layer_id) {
                        return None;
                    }
                    with_shape(
                        entity,
                        transform_shape_in(
                            &shape(entity),
                            matrix,
                            TextPolicy::Readable,
                            kentos_native_application::geometry::drawing_font(
                                cx.doc.settings().drawing_font,
                            ),
                        ),
                    )
                    .map(|after| (slot, after))
                })
                .collect();
            let delta =
                cx.doc
                    .preview_followers_with(&mut self.follower_scratch, &changes, &[], &[]);
            derived.extend(delta.updated.iter().map(|(slot, _)| *slot));
            derived.extend(delta.removed.iter().copied());
            let followers = kentos_commands::DerivedEntitiesPlan {
                updated: delta.updated.into_iter().map(|(_, e)| e).collect(),
                added: delta.added.into_iter().map(|(_, e)| e).collect(),
                removed: delta
                    .removed
                    .into_iter()
                    .filter_map(|s| cx.doc.uid(s).map(|u| u.to_string()))
                    .collect(),
            };
            crate::wall_dimensions::append_followers(&mut self.followers, &followers, cx);
        }
        let ids: Vec<f64> = cx
            .selection
            .ids()
            .iter()
            .filter(|slot| !derived.contains(slot))
            .filter(|slot| {
                cx.doc
                    .get(**slot)
                    .is_some_and(|e| !cx.doc.layers().is_locked(&e.base().layer_id))
            })
            .map(|slot| f64::from(slot.0))
            .collect();
        let paths = cx
            .spatial
            .store()
            .transform_outlines(&ids, &affines, MAX_GHOSTS);
        (self.ghosts, self.marks) = ghosts(&paths);
    }

    fn after(&mut self, flow: Flow, cx: &Context<'_>) {
        if flow == Flow::Exit {
            self.done = true;
            self.worked = true;
        }
        self.pick_again();
        self.refresh(cx);
    }

    /// Goes back to picking objects when a stage asked to.
    fn pick_again(&mut self) {
        if self.stages.take_repick() {
            self.start_picking();
            self.hover = None;
            self.tracking = None;
        }
    }

    fn start_picking(&mut self) {
        self.picking = true;
        self.picker.reset();
        self.set = Set::default();
    }

    /// The selection goes to the stages; [`Flow::Exit`] when they are done with it.
    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        self.picking = false;
        self.picker.reset();
        cx.selection.set_hover(None);
        if self.stages.begin(cx) == Flow::Exit {
            self.worked = true;
            self.seen = cx.selection.version();
            return Flow::Exit;
        }
        if self.stages.repick() {
            self.start_picking();
        }
        self.refresh(cx);
        Flow::Stay
    }

    /// What a gesture or a typed point ended while picking.
    fn picked(&mut self, picked: Picked, shift: bool, cx: &mut Context<'_>) {
        match picked {
            Picked::Nothing => {}
            Picked::Empty => self.set.take(Vec::new(), shift, cx),
            Picked::Group(found) => self.set.take(found, shift, cx),
            Picked::Region(region) => {
                let found = crate::selectable::query(cx, region);
                self.set.take(found, shift, cx);
            }
            Picked::Click(at) => match self.set.hit(at, shift, self.stages.picks_inside(), cx) {
                Some(hit) => {
                    if let Some(flow) = self.stages.picked(hit, cx) {
                        self.after(flow, cx);
                        return;
                    }
                    self.set.take(vec![hit], shift, cx);
                }
                None => {
                    if self.picker.open(at, cx) {
                        cx.selection.set_hover(None);
                    }
                }
            },
        }
        self.refresh(cx);
    }
}

impl<S: Stages> Tool for Modify<S> {
    fn layer_kind(&self, cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        self.stages.layer_kind(cx)
    }

    /// Etkin kat changed (docs/adr/0720 §4): the stages see it (Çizgiden duvar's Kat follows it).
    fn level_changed(&mut self, cx: &mut Context<'_>) {
        self.stages.see(cx);
    }

    /// Objects are picked, not points: no object snaps while picking.
    fn snaps(&self) -> bool {
        !self.picking && self.stages.snaps()
    }

    fn cursor(&self) -> Cursor {
        if self.picking {
            self.picker.cursor()
        } else {
            Cursor::Cross
        }
    }

    fn picks_objects(&self) -> bool {
        self.picking
    }

    /// A computed point in the stages, not while picking.
    fn accepts_points(&self) -> bool {
        self.stages.takes_points()
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        if self.picking {
            return false;
        }
        let flow = self.stages.point(p, cx);
        self.after(flow, cx);
        true
    }

    fn id(&self) -> &'static str {
        self.stages.id()
    }

    fn label(&self) -> &'static str {
        self.stages.label()
    }

    fn prompt(&self) -> Prompt {
        if self.picking
            && let Some(prompt) = self.picker.prompt(Some(self.stages.label()))
        {
            return prompt;
        }
        if self.picking && self.set.removing {
            return Prompt::new(
                self.stages.label(),
                format!(
                    "seçimden çıkarılacak nesnelere tıklayın ya da pencereyle seçin ({} seçili)",
                    self.selected
                ),
            )
            .option("Ekle", "A")
            .option("Seçimi tamamla", "Enter");
        }
        if self.picking
            && let Some(prompt) = self.stages.picking_prompt(self.selected)
        {
            return prompt;
        }
        if self.picking {
            self.stages.picking_hint(
                Prompt::new(
                    self.stages.label(),
                    format!(
                        "nesnelere tıklayın ya da pencereyle seçin ({} seçili)",
                        self.selected
                    ),
                )
                .option(
                    if self.selected == 0 {
                        "Bitir"
                    } else {
                        "Seçimi tamamla"
                    },
                    "Enter",
                ),
            )
        } else {
            self.stages.prompt(self.selected)
        }
    }

    fn point_count(&self) -> usize {
        0
    }

    /// With a selection the stages start at once; without one, picking first.
    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if !cx.draft.pick_first {
            cx.selection.clear();
        }
        if cx.selection.is_empty() {
            self.start_picking();
            self.refresh(cx);
            return Flow::Stay;
        }
        self.given = Some(cx.selection.version());
        self.begin(cx)
    }

    /// Nothing stays selected after a command, unless it left its own objects so or the selection was made anew for
    /// the command that replaces it.
    fn ended(&mut self, cx: &mut Context<'_>) {
        let own = cx.selection.version() == self.seen;
        if own && !(self.worked && self.stages.keeps_selection()) {
            cx.selection.clear();
        }
    }

    fn replaced(&mut self, cx: &mut Context<'_>) {
        if self.worked || self.given != Some(cx.selection.version()) {
            self.ended(cx);
        }
    }

    fn snap_from(&self) -> Option<Vec2> {
        if self.picking {
            None
        } else {
            self.stages.anchor()
        }
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.picking {
            self.picker.moved(p, cx);
            // The selection filter's kinds (docs/adr/0187 §5).
            let hit = (!self.picker.busy())
                .then(|| crate::selectable::hover_at(cx, p.raw, self.stages.picks_inside()))
                .flatten();
            cx.selection.set_hover(hit);
            return;
        }
        let point = self.constrain(p, cx);
        self.hover = Some(point);
        let _ = self.stages.pointer(p, false, cx);
        self.refresh(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.picking {
            let picked = self.picker.down(p, cx);
            self.picked(picked, p.shift, cx);
            return;
        }
        if let Some(flow) = self.stages.pointer(p, true, cx) {
            self.after(flow, cx);
            return;
        }
        let point = self.constrain(p, cx);
        let flow = self.stages.point(point, cx);
        self.after(flow, cx);
    }

    fn pointer_cancel(&mut self, _cx: &mut Context<'_>) {
        self.picker.release();
    }

    fn pointer_up(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if !self.picking {
            return;
        }
        let picked = self.picker.up(p, cx);
        self.picked(picked, p.shift, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if self.picking {
            // The tool's own letters first, those its prompt shows; a region being drawn has every one.
            let taken = (!self.picker.drawing() && self.stages.picking_input(text, cx))
                || match self.picker.typed(text, cx) {
                    Said::Unknown => false,
                    Said::Taken => {
                        cx.selection.set_hover(None);
                        true
                    }
                    Said::Ended(picked) => {
                        self.picked(picked, cx.shift, cx);
                        true
                    }
                    Said::Word(word) => {
                        self.set
                            .word(word, cx, crate::selectable::query, |_, _| true);
                        true
                    }
                };
            self.refresh(cx);
            return taken;
        }
        if let Some(flow) = self.stages.typed(text, cx) {
            self.after(flow, cx);
            return true;
        }
        if !self.stages.typed_points() {
            return false;
        }
        let Some(p) = cx.typed_point(text, self.stages.anchor(), self.hover) else {
            return false;
        };
        let flow = self.stages.point(p, cx);
        self.after(flow, cx);
        true
    }

    /// The stages' menus, while picking too: only a chip the prompt shows
    /// asks for one (Çoklu tara's Desen shows while picking, docs/adr/0186 §4).
    fn option_choices(&self, key: &str) -> Vec<crate::tool::OptionChoice> {
        self.stages.option_choices(key)
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        let taken = self.stages.choose_option(key, typed, cx);
        self.refresh(cx);
        taken
    }

    fn settings(&self, format: &Format) -> Vec<crate::tool_settings::Setting> {
        self.stages.settings(format)
    }
    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let taken = self.stages.configure(key, value, cx);
        self.refresh(cx);
        taken
    }

    fn takes_words(&self) -> bool {
        !self.picking && self.stages.takes_words()
    }

    /// Picking with something selected: on to the stages; picking with
    /// nothing, the tool leaves. In the stages, the stage decides (the web's
    /// modify tools leave, the arrays go on).
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if !self.picking {
            let flow = self.stages.confirm(cx);
            self.after(flow, cx);
            return flow;
        }
        if let Some(picked) = self.picker.confirm(cx) {
            self.picked(picked, cx.shift, cx);
            return Flow::Stay;
        }
        if cx.selection.is_empty() {
            return Flow::Exit;
        }
        self.begin(cx)
    }

    fn text_typed(&mut self, text: Option<&str>, cx: &mut Context<'_>) {
        if self.picking {
            return;
        }
        self.stages.text_typed(text, cx);
        self.refresh(cx);
    }

    /// Ctrl+Z gives the last pick back while picking; in the stages it undoes the drawing.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        let taken = self.picking && (self.picker.undo() || self.set.undo(cx));
        self.refresh(cx);
        taken
    }

    /// Esc: a region being drawn is dropped; a stage that can step back does; picking and the rest leave.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.picking && self.picker.cancel() {
            return true;
        }
        if self.picking || self.done || !self.stages.back(cx) {
            return false;
        }
        self.pick_again();
        self.refresh(cx);
        true
    }

    fn finished(&self) -> bool {
        self.done
    }

    fn select_box(&self) -> Option<SelectBox> {
        self.picking.then(|| self.picker.select_box()).flatten()
    }

    fn preview(&self, format: &Format) -> Preview {
        if self.picking {
            let mut preview = self.stages.picking_preview();
            let drawn = self.picker.preview();
            preview.areas.extend(drawn.areas);
            preview.strokes.extend(drawn.strokes);
            preview.markers.extend(drawn.markers);
            return preview;
        }
        if let Some(preview) = self.stages.stage_preview(self.hover, format) {
            return Preview {
                tracking: self.hover.and(self.tracking),
                ..preview
            };
        }
        let mut strokes = self.ghosts.clone();
        strokes.extend(self.followers.strokes.iter().cloned());
        let overlay = self.stages.overlay();
        strokes.extend(overlay.strokes);
        if let (Some(a), Some(hover)) = (self.stages.anchor(), self.hover) {
            strokes.push(Stroke::solid(vec![a, hover], false));
        }
        let tag = self.hover.and_then(|hover| {
            let lines = self.stages.tag(hover, format);
            (!lines.is_empty()).then_some(Tag { at: hover, lines })
        });
        Preview {
            strokes,
            marks: self.marks.clone(),
            markers: overlay.markers,
            texts: self.followers.texts.clone(),
            hatch: self.followers.hatch.clone(),
            tag,
            tracking: self.hover.and(self.tracking),
            ..Preview::default()
        }
    }
}

/// Ghost outlines as the geometry store gives them (`transform_outlines`,
/// `stretch_outlines`): dashed lines and point marks, as the web's
/// `strokePaths` draws the ghosts. Mimari denetim's fix preview draws its objects so too (docs/adr/0732 §5).
pub fn ghosts(paths: &[f64]) -> (Vec<Stroke>, Vec<Vec2>) {
    outlines::read(paths, |pts, closed| Stroke::dashed(pts, closed, GHOST_DASH))
}

/// The selected objects' persistent ids, as the commands name them.
fn selected_uids(cx: &Context<'_>) -> Vec<String> {
    cx.selection
        .ids()
        .iter()
        .filter_map(|slot| cx.doc.uid(*slot))
        .map(|uid| uid.to_string())
        .collect()
}

/// Writes a transform of the selection through the product command
/// `cad.entities.transform` (docs/adr/0037): the selected objects'
/// persistent ids, in place or as copies. The command's refusal or warning
/// is said as the tool's; how many objects were written, or `None`.
pub(crate) fn transform_selection(
    transform: Transform,
    copy: bool,
    cx: &mut Context<'_>,
) -> Option<usize> {
    let input = EntitiesTransform {
        uids: selected_uids(cx),
        transform,
        copy: copy.then_some(true),
        layer_id: None,
        expected_revision: None,
    };
    let result = transform::execute(&mut ExecutionContext::new(cx.doc), input);
    points::written(result, cx).map(|out: EntitiesTransformed| {
        if copy {
            out.created.len()
        } else {
            out.changed.len()
        }
    })
}

/// Writes copies of the selection laid out by `layout` through the product
/// command `cad.entities.array` (docs/adr/0047): the selected objects'
/// persistent ids, one undo step named after the tool. The command's refusal
/// or warning is said as the tool's; how many copies were made, or `None`.
/// With `associative` the objects become one associative array of a block's
/// inserts (docs/adr/0300, 0302).
/// The array tools' İlişkili option (docs/adr/0302), its value.
pub(crate) fn associative_option(prompt: Prompt, m: &Memory) -> Prompt {
    prompt.option_with(
        "İlişkili",
        "İ",
        if m.array_associative {
            "evet"
        } else {
            "hayır"
        },
    )
}

/// İ turns the array tools' İlişkili on or off; whether `text` was it.
pub(crate) fn associative_typed(text: &str, cx: &mut Context<'_>) -> bool {
    if upper_tr(trim_white(text)) != "İ" {
        return false;
    }
    cx.memory.array_associative = !cx.memory.array_associative;
    true
}

pub(crate) fn array_selection(
    layout: ArrayLayout,
    associative: bool,
    cx: &mut Context<'_>,
) -> Option<usize> {
    let input = EntitiesArray {
        uids: selected_uids(cx),
        layout,
        associative,
        expected_revision: None,
    };
    let result = array::execute(&mut ExecutionContext::new(cx.doc), input);
    points::written(result, cx).map(|out: EntitiesArrayed| out.created.len())
}
