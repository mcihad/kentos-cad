//! Seç: what the pointer does while no command runs (docs/adr/0029, 9506),
//! by the rules of [`crate::picking`]:
//!
//! - a click selects the most specific object under it within the pick
//!   aperture (`drafting.pickAperture`) in place of what was selected; Shift
//!   adds it, or takes it out when it is selected; a click on nothing lets
//!   the selection go (Shift keeps it);
//! - a press on nothing dragged past 4 px draws a box: left to right a window
//!   (objects wholly inside), right to left a crossing (objects it touches);
//!   what it holds becomes the selection, with Shift it joins it. Esc drops
//!   the box, then clears the selection;
//! - the settings can make every pick add and draw regions by two clicks or a
//!   lasso (`drafting.pickAdd`, `drafting.pickDrag`);
//! - with no button down, the object under the pointer is hovered;
//! - a press on a grip of a selected object moves that grip (docs/adr/0068):
//!   dragged, it goes where the button comes up; clicked, it is hot and the
//!   next click places it; a typed point places it too, Enter and Space take
//!   the next mode ([`crate::grip_edit`]), Esc leaves it. Snaps, ortho and polar tracking apply from
//!   where the grip was. It writes through `cad.entities.edit`, operation
//!   `grip`, one undo step “Tutamaçla düzenle”: a layer locked while the grip
//!   waited is refused in the command's words, and an object gone meanwhile
//!   is said.
//!
//! Hidden layers' objects are never picked; locked layers' are, as on the
//! web (the erase tool leaves them in place), but their grips are not
//! taken. Ctrl and a click pick the sub-object under it (docs/adr/0276).
//!
//! The selection filter (docs/adr/0187 §5) passes what it holds: the hover,
//! the click and the regions. A click among several objects opens Sıradakini
//! seç's chip (§1): Shift+Boşluk or its list takes the next.

use kentos_commands::{EditOperation, EntitiesEdit, EntityEdit};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::entity::Shape;
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::ops::grips::mid_grip_segment;
use kentos_geometry_core::tools::point_input::Tracking;
use kentos_native_application::geometry::{edit_geometry, shape};
use kentos_native_application::{ExecutionContext, edit};
use kentos_num::hypot;

use crate::Vec2;
use crate::edge::Outline;
use crate::elevation;
use crate::format::Format;
use crate::grip_edit::{GripMode, GripModes, HotGrip, Stage, Typed, stretched};
use crate::picking::{self, DRAG_THRESHOLD, Picked, Picker, Said};
#[path = "select_opening.rs"]
mod opening;
#[path = "select_tag.rs"]
mod tag;
use crate::log::Level;
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Context, PickDrag, Pointer, Preview, Stroke, Tag, Tone};

/// How near a grip the pointer must be to take it, logical pixels.
const GRIP_REACH: f64 = 6.0;
/// Past this many selected objects no grips are shown or taken.
pub const GRIP_LIMIT: usize = 150;

/// The selection box being drawn, for the host to show: logical pixels on
/// the drawing area. A crossing box goes right to left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelectBox {
    pub from: [f64; 2],
    pub to: [f64; 2],
    /// The corners' world points, first and last (docs/adr/0277): the host draws them where the camera now shows them,
    /// so a pan or a zoom while the button is down keeps the box on the drawing.
    pub worlds: Option<(Vec2, Vec2)>,
    /// What a typed letter chose (docs/adr/9506): touching or wholly inside whichever way it goes.
    pub crossing: Option<bool>,
}

impl SelectBox {
    /// Right to left, unless a letter chose: every object it touches.
    pub fn crossing(&self) -> bool {
        self.crossing.unwrap_or(self.to[0] < self.from[0])
    }

    /// The box between two corners drawn as a crossing whichever way it
    /// went: Esnet's window takes the vertices it touches (the web draws it
    /// dashed in the snap colour, lightly filled).
    pub fn touching(a: [f64; 2], b: [f64; 2]) -> Self {
        Self {
            from: [a[0].max(b[0]), a[1]],
            to: [a[0].min(b[0]), b[1]],
            worlds: None,
            crossing: None,
        }
    }
}

/// A grip being moved.
#[derive(Clone, Debug, PartialEq)]
struct GripEdit {
    slot: Slot,
    /// The object's persistent id: the command names it by that.
    uid: Option<Uuid>,
    index: usize,
    /// Where the grip was.
    origin: Vec2,
    /// Where the button went down on it.
    down: [f64; 2],
    /// Clicked without dragging: the next click places it.
    hot: bool,
    /// The elevation of the vertex the grip stands on, when it has one: its
    /// tag says it (docs/adr/0142). The vertex keeps it as it moves.
    z: Option<f64>,
    /// The other hot grips (Shift), moved with it in Esnet (docs/adr/0280).
    others: Vec<HotGrip>,
    /// The grip's mode, base point, reference and Kopya (docs/adr/0280).
    modes: GripModes,
    /// What Geri takes back, the newest last.
    steps: Vec<GripStep>,
}

/// A step of a hot grip that Geri takes back.
#[derive(Clone, Copy, Debug, PartialEq)]
enum GripStep {
    /// Taban noktası: where the base was.
    Base(Vec2),
    /// A copy was written: the drawing's revision after it.
    Placed(u64),
}

/// The select tool's state between pointer events.
#[derive(Clone, Debug, Default)]
pub struct Select {
    /// The click or the region in progress.
    picker: Picker,
    grip: Option<GripEdit>,
    /// Baseline entity identity, source generation and reusable cancelled preview copy (CAD-ADV-05).
    grip_plan: Option<(usize, u64, Document)>,
    /// Where the grip would go: the pointer, snapped, ortho and polar tracking applied.
    grip_point: Option<Vec2>,
    tracking: Option<Tracking>,
    /// The object as the grip would leave it, for the preview.
    moved: Option<Shape>,
    /// The other objects as their grips would leave them, for the preview.
    follow: Vec<Shape>,
    /// What follows the grip's objects (a dimension set's members added, changed and removed; an opening, a space):
    /// drawn with the preview, nothing written (docs/adr/0695, 0729).
    followers: Preview,
    /// The pointer rests on the grip of a vertex with something to say: its
    /// tag beside the pointer (docs/adr/0142, 0160).
    hover_grip: Option<GripTag>,
    /// Grips made hot with Shift, waiting for a click on one of them (docs/adr/0280).
    hot: Vec<HotGrip>,
    /// A dynamic block's parameter grip being moved (docs/adr/0319 §1).
    param: Option<crate::param_grip::ParamDrag>,
    /// A room's edge grip being moved (Odayı büyüt, docs/adr/8023).
    room: Option<crate::room_grip::RoomDrag>,
    /// The pointer rests on a room's edge grip: where, and what it is told (docs/adr/8023).
    hover_room: Option<(Vec2, Vec<String>)>,
    /// A transform mode's ghosts of the selection, and their point marks.
    ghosts: Vec<Stroke>,
    marks: Vec<Vec2>,
    /// A transform mode's tag: the angle, the factor, the distance.
    mode_tag: Option<String>,
    /// The bonds' refusal of the drag where the grip is now, marked in place (docs/adr/0790 §1).
    refused: Option<crate::bond_refusal::Refused>,
    /// The one selected opening's temporary dimensions (docs/adr/0701), and where the pointer last rested.
    temporary: crate::opening_distance::Overlay,
    /// The one selected wall's temporary distances (docs/adr/0710).
    wall_temporary: crate::wall_distance::Overlay,
    /// The one selected column's temporary distances (docs/adr/0712).
    column_temporary: crate::column_distance::Overlay,
    /// Each side's reference and each edge's fixed end, as chosen in the session (docs/adr/0728 §2).
    choices: crate::temporary_refs::Choices,
    pointer: Option<Vec2>,
}

/// What the tag of the grip the pointer rests on says: the vertex's
/// elevation (docs/adr/0142).
#[derive(Clone, Copy, Debug, PartialEq)]
struct GripTag {
    /// Where the pointer is.
    at: Vec2,
    z: Option<f64>,
}

impl Select {
    pub fn new() -> Self {
        Self::default()
    }

    /// Grip `index` of `slot`, standing at `origin`, turns hot as if clicked: the next
    /// click places it (the grip menu's Esnet, docs/adr/0279).
    pub fn heat(&mut self, slot: Slot, index: usize, origin: Vec2, cx: &mut Context<'_>) {
        self.picker.reset();
        self.grip = Some(GripEdit {
            slot,
            uid: cx.doc.uid(slot),
            index,
            origin,
            down: cx.view.to_screen(origin),
            hot: true,
            z: grip_z(slot, index, cx),
            others: Vec::new(),
            modes: GripModes::with_texts(origin, cx.memory.mirror_text_mirrored),
            steps: Vec::new(),
        });
        self.grip_point = Some(origin);
        self.moved = None;
        cx.selection.set_hover(None);
    }

    /// The left button went down: a region being drawn takes a corner, a hot
    /// grip is placed, a grip is taken, or a click or a region starts here.
    pub fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.picker.drawing() {
            let picked = self.picker.down(p, cx);
            return self.picked(picked, p.shift, p.ctrl, cx);
        }
        self.hover_grip = None;
        self.hover_room = None;
        // A room's edge grip (docs/adr/8023): a hot one is placed.
        if self.room.as_ref().is_some_and(|g| g.hot) {
            if let Some(mut g) = self.room.take() {
                g.follow(p.world, cx);
                g.commit(None, cx);
            }
            return;
        }
        // A parameter's grip (docs/adr/0319 §1): a hot one is placed; one under the pointer is taken, a flip's turns.
        if self.param.as_ref().is_some_and(|g| g.hot) {
            if let Some(mut g) = self.param.take() {
                g.follow(p.world, cx);
                g.commit(cx);
            }
            return;
        }
        if self.grip.is_none()
            && !p.shift
            && let Some((slot, g)) = crate::param_grip::grip_at(p.screen, cx)
        {
            self.hot.clear();
            if g.kind == kentos_geometry_core::block_dynamic::GripKind::Flip {
                crate::param_grip::flip(slot, &g.name, cx);
            } else {
                self.param = Some(crate::param_grip::ParamDrag::start(slot, g, p.screen, cx));
                cx.selection.set_hover(None);
            }
            return;
        }
        // A room's edge grip under the pointer is taken (docs/adr/8023).
        if self.grip.is_none()
            && !p.shift
            && let Some(g) = crate::room_grip::grip_at(p.screen, cx)
        {
            self.hot.clear();
            self.room = Some(crate::room_grip::RoomDrag::start(g, p.screen, cx));
            cx.selection.set_hover(None);
            return;
        }
        if self.grip.as_ref().is_some_and(|g| g.hot) {
            let at = self.grip_point.unwrap_or(p.world);
            return self.commit(at, cx);
        }
        if let Some((slot, index, origin)) = grip_at(p.screen, cx) {
            // Shift: the grip joins the hot ones, or leaves them (docs/adr/0280).
            if p.shift {
                return self.toggle_hot(
                    HotGrip {
                        slot,
                        index,
                        origin,
                    },
                    cx,
                );
            }
            // A click on one of the hot grips starts the edit with the others; elsewhere they cool.
            let others: Vec<HotGrip> =
                if self.hot.iter().any(|h| h.slot == slot && h.index == index) {
                    self.hot
                        .iter()
                        .copied()
                        .filter(|h| !(h.slot == slot && h.index == index))
                        .collect()
                } else {
                    Vec::new()
                };
            self.hot.clear();
            self.grip = Some(GripEdit {
                slot,
                uid: cx.doc.uid(slot),
                index,
                origin,
                down: p.screen,
                hot: false,
                z: grip_z(slot, index, cx),
                others,
                modes: GripModes::with_texts(origin, cx.memory.mirror_text_mirrored),
                steps: Vec::new(),
            });
            self.grip_point = Some(origin);
            self.moved = None;
            cx.selection.set_hover(None);
            return;
        }
        self.hot.clear();
        let picked = self.picker.down(p, cx);
        self.picked(picked, p.shift, p.ctrl, cx);
    }

    /// What a gesture or a typed point ended: a click selects the object under it, on nothing it lets the selection go
    /// or starts a box, and a region selects its objects ([`picking::join`]).
    fn picked(&mut self, picked: Picked, shift: bool, ctrl: bool, cx: &mut Context<'_>) {
        match picked {
            Picked::Nothing => {}
            Picked::Empty => {
                picking::join(Vec::new(), shift, cx);
            }
            Picked::Group(found) => {
                picking::join(found, shift, cx);
            }
            Picked::Region(region) => {
                let found = crate::selectable::query(cx, region);
                picking::join(found, shift, cx);
            }
            Picked::Click(at) => {
                // Every object the click could mean, the most specific first (docs/adr/0187 §1):
                // the first is selected; among several, Sıradakini seç's chip opens.
                let candidates = crate::selectable::candidates(cx, at);
                let Some(&first) = candidates.first() else {
                    // An object that may not be selected lies there: the reason is said, the selection stays.
                    if crate::selectable::on_any(cx, at) {
                        return;
                    }
                    if cx.draft.pick_drag != PickDrag::Window && self.picker.open(at, cx) {
                        cx.selection.set_hover(None);
                    } else {
                        picking::join(Vec::new(), shift, cx);
                    }
                    return;
                };
                // Ctrl: the sub-object the click falls on, each candidate's (docs/adr/0276).
                if ctrl && !shift {
                    pick_sub(at, candidates, cx);
                    return;
                }
                let hit = picking::clicked(&candidates, shift, cx).unwrap_or(first);
                if picking::join(vec![hit], shift, cx) && cx.selection.contains(hit) {
                    cx.selection.start_cycle(at, candidates);
                }
            }
        }
    }

    /// The pointer moved: a grip follows it, the region grows, or the object
    /// under it is hovered.
    pub fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if let Some(g) = self.param.as_mut() {
            g.follow(p.world, cx);
            return;
        }
        if let Some(g) = self.room.as_mut() {
            g.follow(p.world, cx);
            return;
        }
        if let Some(g) = &self.grip {
            let (point, tracking) = points::constrain(Some(g.modes.anchor()), p, cx);
            self.grip_point = Some(point);
            self.tracking = tracking;
            self.see_grip(point, cx);
            return;
        }
        self.picker.moved(p, cx);
        if !self.picker.busy() {
            // The selected opening's temporary dimensions on the face the pointer is by (docs/adr/0701).
            self.pointer = Some(p.raw);
            self.temporary.see(self.pointer, &self.choices, cx);
            self.wall_temporary.see(self.pointer, &self.choices, cx);
            self.column_temporary.see(&self.choices, cx);
            // What a click would select: the selection filter's kinds (docs/adr/0187 §5).
            let hit = crate::selectable::hover(cx, p.raw);
            self.hover_grip = grip_tag_at(p, cx);
            // On a room's edge grip: what dragging it does (docs/adr/8023).
            self.hover_room = crate::room_grip::grip_at(p.screen, cx)
                .map(|g| (p.raw, crate::room_grip::hover_lines(&g, cx)));
            // On a tagged grip the pointer is on the vertex, not on the object: it is not
            // hovered, and no rollover card opens over the tag (docs/adr/0142, 0160).
            cx.selection
                .set_hover(hit.filter(|_| self.hover_grip.is_none() && self.hover_room.is_none()));
            return;
        }
        self.hover_grip = None;
        self.hover_room = None;
        cx.selection.set_hover(None);
    }

    /// The left button came up: a dragged grip is placed (a clicked one
    /// turns hot), the box selects, or the click picks.
    pub fn pointer_up(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if let Some(g) = self.param.as_mut().filter(|g| !g.hot) {
            if hypot(p.screen[0] - g.down[0], p.screen[1] - g.down[1]) > DRAG_THRESHOLD {
                if let Some(mut g) = self.param.take() {
                    g.follow(p.world, cx);
                    g.commit(cx);
                }
            } else {
                g.hot = true;
            }
            return;
        }
        if let Some(g) = self.room.as_mut().filter(|g| !g.hot) {
            if hypot(p.screen[0] - g.down[0], p.screen[1] - g.down[1]) > DRAG_THRESHOLD {
                if let Some(mut g) = self.room.take() {
                    g.follow(p.world, cx);
                    g.commit(None, cx);
                }
            } else {
                g.hot = true;
            }
            return;
        }
        if let Some(g) = self.grip.as_mut().filter(|g| !g.hot) {
            if hypot(p.screen[0] - g.down[0], p.screen[1] - g.down[1]) > DRAG_THRESHOLD {
                let at = self.grip_point.unwrap_or(p.world);
                self.commit(at, cx);
            } else {
                g.hot = true;
            }
            return;
        }
        let picked = self.picker.up(p, cx);
        self.picked(picked, p.shift, p.ctrl, cx);
    }

    /// The box being drawn, from its first corner to the pointer.
    pub fn select_box(&self) -> Option<SelectBox> {
        self.picker.select_box()
    }

    /// Whether a box, a lasso or a path is being drawn: typed points and letters, Enter, Space and Esc are its.
    pub fn drawing(&self) -> bool {
        self.picker.drawing()
    }

    /// The pointer's capture was lost: a press and a grip go; a region's corners given by clicks stay.
    pub fn pointer_cancel(&mut self) {
        let mut picker = std::mem::take(&mut self.picker);
        picker.release();
        self.reset();
        self.picker = picker;
    }

    /// Ctrl+Z: a region's last corner or a hot grip's last step goes; false when there is none.
    pub fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.picker.drawing() {
            return self.picker.undo();
        }
        self.grip.as_ref().is_some_and(|g| !g.steps.is_empty()) && self.undo_grip(cx)
    }

    /// Forgets a press in progress (a command started, a drawing opened); the references and fixed ends chosen on the
    /// temporary dimensions stay for the session (docs/adr/0728 §2), across a number's own text field too.
    pub fn reset(&mut self) {
        let choices = std::mem::take(&mut self.choices);
        *self = Self {
            choices,
            ..Self::default()
        };
    }

    /// The temporary dimensions brought up to date for the selection (docs/adr/0701).
    pub fn see_temporary(&mut self, cx: &Context<'_>) {
        if self.grip.is_none() && self.param.is_none() && self.room.is_none() {
            self.temporary.see(self.pointer, &self.choices, cx);
            self.wall_temporary.see(self.pointer, &self.choices, cx);
            self.column_temporary.see(&self.choices, cx);
        }
    }

    /// Where the temporary dimensions' side numbers stand (docs/adr/0701, 0710).
    pub fn temporary_numbers(&self) -> Vec<Vec2> {
        self.temporary
            .sides
            .iter()
            .map(|s| s.text_at)
            .chain(self.wall_temporary.sides.iter().map(|s| s.text_at))
            .chain(self.column_temporary.sides.iter().map(|s| s.text_at))
            .collect()
    }

    /// Where the selected wall's length number stands (docs/adr/0728 §3).
    pub fn temporary_length(&self) -> Option<Vec2> {
        self.wall_temporary.length.as_ref().map(|l| l.text_at)
    }

    /// Where the temporary dimensions' squares stand: those that switch a side's reference or an edge's fixed end
    /// (docs/adr/0728 §2).
    pub fn temporary_squares(&self) -> Vec<Vec2> {
        self.temporary
            .squares
            .iter()
            .chain(&self.wall_temporary.squares)
            .chain(&self.column_temporary.squares)
            .map(|(at, _)| *at)
            .collect()
    }

    /// Where the temporary dimensions' + stand, those that write a permanent dimension
    /// (docs/adr/8019).
    pub fn temporary_permanents(&self) -> Vec<Vec2> {
        self.wall_temporary
            .squares
            .iter()
            .filter(|(_, s)| matches!(s, crate::temporary_refs::Switch::Permanent { .. }))
            .map(|(at, _)| *at)
            .collect()
    }

    /// Where the temporary dimensions' padlocks stand, those that write or remove a bond (docs/adr/0770 §3).
    pub fn temporary_locks(&self) -> Vec<Vec2> {
        self.temporary
            .squares
            .iter()
            .chain(&self.wall_temporary.squares)
            .chain(&self.column_temporary.squares)
            .filter(|(_, s)| {
                matches!(
                    s,
                    crate::temporary_refs::Switch::Bond { .. }
                        | crate::temporary_refs::Switch::ColumnBond { .. }
                )
            })
            .map(|(at, _)| *at)
            .collect()
    }

    /// A click on a temporary dimension's square: its reference or fixed end switched for the session, drawn again;
    /// whether one was there (docs/adr/0728 §2).
    pub fn switch_at(&mut self, screen: [f64; 2], cx: &mut Context<'_>) -> bool {
        if self.grip.is_some() || self.param.is_some() || self.room.is_some() || self.picker.busy()
        {
            return false;
        }
        let squares: Vec<_> = self
            .temporary
            .squares
            .iter()
            .chain(&self.wall_temporary.squares)
            .chain(&self.column_temporary.squares)
            .copied()
            .collect();
        let Some(switch) = crate::temporary_refs::square_at(&squares, screen, cx) else {
            return false;
        };
        // A padlock writes the bond (docs/adr/0770 §3), the + a permanent dimension
        // (docs/adr/8019); the others are the session's.
        match switch {
            crate::temporary_refs::Switch::Bond { .. } => {
                crate::wall_distance::toggle_bond(switch, cx)
            }
            crate::temporary_refs::Switch::ColumnBond { .. } => {
                crate::column_distance::toggle_bond(switch, cx)
            }
            crate::temporary_refs::Switch::Permanent { .. } => {
                crate::wall_distance::make_permanent(switch, cx)
            }
            _ => switch.apply(&mut self.choices),
        }
        self.temporary.redraw();
        self.wall_temporary.redraw();
        self.column_temporary.redraw();
        self.see_temporary(cx);
        true
    }

    /// The text field of the temporary dimension whose number is under the pointer, to run (docs/adr/0701, 0710).
    pub fn temporary_at(
        &self,
        screen: [f64; 2],
        cx: &Context<'_>,
    ) -> Option<Box<dyn crate::tool::Tool>> {
        if self.grip.is_some() || self.param.is_some() || self.room.is_some() || self.picker.busy()
        {
            return None;
        }
        if let Some(field) = self.temporary.at(screen, cx) {
            return Some(Box::new(field));
        }
        if let Some(field) = self.wall_temporary.at(screen, cx) {
            return Some(field);
        }
        self.column_temporary
            .at(screen, cx)
            .map(|f| Box::new(f) as Box<dyn crate::tool::Tool>)
    }

    /// Whether a grip is being moved: the select tool then takes points,
    /// Enter and Esc, and snaps.
    pub fn grip_active(&self) -> bool {
        self.grip.is_some() || self.param.is_some() || self.room.is_some()
    }

    /// The grip being moved, drawn larger.
    pub fn active_grip(&self) -> Option<(Slot, usize)> {
        self.grip.as_ref().map(|g| (g.slot, g.index))
    }

    /// Where perpendicular and tangent snaps are taken from: where the grip was.
    pub fn snap_from(&self) -> Option<Vec2> {
        self.grip
            .as_ref()
            .map(|g| g.origin)
            .or_else(|| self.room.as_ref().map(|r| r.grip.at))
    }

    pub fn prompt(&self) -> Prompt {
        if let Some(g) = &self.param {
            return g.prompt();
        }
        if let Some(g) = &self.room {
            return g.prompt();
        }
        match &self.grip {
            Some(g) => g.modes.prompt(),
            None => self.picker.prompt(None).unwrap_or_else(Prompt::idle),
        }
    }

    /// A grip mode's letter or value (docs/adr/0280), else a typed point:
    /// the grip goes there, relative to the base point (`@dX,dY`).
    pub fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        // A parameter's grip takes its value, or a point (docs/adr/0319 §1).
        if let Some(mut g) = self.param.take() {
            if g.typed(text, cx) {
                g.commit(cx);
                return true;
            }
            self.param = Some(g);
            return false;
        }
        // A room's edge grip: the room's new inner size, or by how much (docs/adr/8023).
        if let Some(g) = self.room.take() {
            if let Some(out) = g.typed_out(text, cx) {
                g.commit(Some(out), cx);
                return true;
            }
            self.room = Some(g);
            return false;
        }
        if self.picker.drawing() {
            return match self.picker.typed_corner(text, cx) {
                Said::Ended(picked) => {
                    self.picked(picked, cx.shift, false, cx);
                    true
                }
                Said::Taken => true,
                Said::Unknown | Said::Word(_) => false,
            };
        }
        let Some(g) = self.grip.as_mut() else {
            return false;
        };
        let typed = g.modes.typed(text, &cx.format());
        cx.memory.mirror_text_mirrored = g.modes.text_mirrored;
        match typed {
            Some(Typed::Said(line)) => {
                g.hot = true;
                cx.say(Level::Info, line);
                self.see_again(cx);
                return true;
            }
            Some(Typed::Undo) => {
                if !self.undo_grip(cx) {
                    cx.say(Level::Info, "Tutamaçta geri alınacak adım yok.");
                }
                return true;
            }
            Some(Typed::Exit) => {
                self.end_grip();
                return true;
            }
            Some(Typed::Write(t)) => {
                self.write_transform(t, cx);
                return true;
            }
            None => {}
        }
        let Some(p) = cx.typed_point(text, Some(g.modes.anchor()), self.grip_point) else {
            return false;
        };
        self.commit(p, cx);
        true
    }

    /// A point computed by the point calculator: the grip goes there.
    /// False when no grip moves.
    pub fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        if let Some(mut g) = self.param.take() {
            g.follow(p, cx);
            g.commit(cx);
            return true;
        }
        if let Some(mut g) = self.room.take() {
            g.follow(p, cx);
            g.commit(None, cx);
            return true;
        }
        if self.grip.is_none() {
            return false;
        }
        self.commit(p, cx);
        true
    }

    /// Enter, Space or a quick right click: a hot grip takes its next mode, a lasso its next kind, a path ends, a
    /// box goes; a parameter's and a room's grip go where the pointer is. False when none of them is there (the last
    /// command repeats then).
    pub fn confirm(&mut self, cx: &mut Context<'_>) -> bool {
        if let Some(picked) = self.picker.confirm(cx) {
            self.picked(picked, cx.shift, false, cx);
            return true;
        }
        if let Some(g) = self.param.take() {
            g.commit(cx);
            return true;
        }
        if let Some(g) = self.room.take() {
            g.commit(None, cx);
            return true;
        }
        let Some(g) = self.grip.as_mut() else {
            return false;
        };
        g.hot = true;
        let line = g.modes.next();
        cx.say(Level::Info, line);
        self.see_again(cx);
        true
    }

    /// The preview where the pointer already is, after the grip's mode changed.
    fn see_again(&mut self, cx: &Context<'_>) {
        if let Some(at) = self.grip_point {
            self.see_grip(at, cx);
        }
    }

    /// Geri: the hot grip's last copy leaves the drawing, or its base point goes back to where it was. False with
    /// nothing to take back, or once the drawing changed after the copy.
    fn undo_grip(&mut self, cx: &mut Context<'_>) -> bool {
        let Some(g) = self.grip.as_mut() else {
            return false;
        };
        match g.steps.pop() {
            None => return false,
            Some(GripStep::Base(base)) => {
                g.modes.base = base;
                cx.say(Level::Info, "Taban noktası eski yerine döndü.");
            }
            Some(GripStep::Placed(revision)) => {
                if cx.doc.revision() != revision || cx.doc.undo().is_none() {
                    g.steps.clear();
                    return false;
                }
                g.modes.placed = g.modes.placed.saturating_sub(1);
                // The copy before it is the last write again.
                let revision = cx.doc.revision();
                if let Some(GripStep::Placed(last)) = g
                    .steps
                    .iter_mut()
                    .rev()
                    .find(|s| matches!(s, GripStep::Placed(_)))
                {
                    *last = revision;
                }
                let doc = &*cx.doc;
                cx.selection.retain(|s| doc.get(s).is_some());
                cx.say(Level::Info, "Son kopya geri alındı.");
            }
        }
        self.see_again(cx);
        true
    }

    /// Esc: a region being drawn goes, the grip stays where it was. False when there is neither.
    pub fn cancel(&mut self) -> bool {
        if self.picker.cancel() {
            return true;
        }
        let moving = self.grip.is_some()
            || self.param.is_some()
            || self.room.is_some()
            || !self.hot.is_empty();
        self.param = None;
        self.room = None;
        self.end_grip();
        self.hot.clear();
        moving
    }

    fn end_grip(&mut self) {
        self.grip = None;
        self.grip_plan = None;
        self.grip_point = None;
        self.tracking = None;
        self.moved = None;
        self.follow.clear();
        self.followers = Preview::default();
        self.ghosts.clear();
        self.marks.clear();
        self.mode_tag = None;
    }

    /// The grip's point at `at`: a base point or a reference's point, or the
    /// mode's placement. Esnet writes the objects with their hot grips moved
    /// by the same distance through `cad.entities.edit`, operation `grip` (the
    /// step “Tutamaçla düzenle”): each object by its persistent id, its whole
    /// new geometry explicit, with Kopya as a new object.
    /// The other modes write the selection's transform. An object gone
    /// meanwhile, a shape it cannot take and the command's refusal are said;
    /// nothing changes then. With Kopya the grip
    /// stays hot for the next placement.
    fn commit(&mut self, at: Vec2, cx: &mut Context<'_>) {
        let Some(g) = self.grip.as_mut() else {
            return;
        };
        let (stage, base) = (g.modes.stage, g.modes.base);
        if g.modes.take_point(at) {
            g.hot = true;
            if stage == Stage::Base {
                g.steps.push(GripStep::Base(base));
            }
            return;
        }
        if g.modes.mode != GripMode::Stretch {
            let unit = cx.typed_length("1").unwrap_or(1.0);
            match g.modes.transform(at, g.origin, unit) {
                Some(t) => self.write_transform(t, cx),
                None => g.hot = true,
            }
            return;
        }
        let Some(g) = self.grip.take() else {
            return;
        };
        let (dx, dy) = (at.x - g.modes.base.x, at.y - g.modes.base.y);
        let copy = g.modes.copy;
        let keep = copy.then(|| g.clone());
        let before = cx.doc.revision();
        self.end_grip();
        if g.uid.and_then(|uid| cx.doc.slot_of(uid)).is_none() {
            cx.say(
                Level::Warn,
                "Tutamacın nesnesi artık çizimde yok (silinmiş ya da geri alınmış); tutamaç bırakıldı.",
            );
            return;
        }
        if hypot(dx, dy) <= 1e-9 {
            self.grip = keep.map(|g| GripEdit { hot: true, ..g });
            return;
        }
        let grips: Vec<HotGrip> = std::iter::once(HotGrip {
            slot: g.slot,
            index: g.index,
            origin: g.origin,
        })
        .chain(g.others.iter().copied())
        .collect();
        if self.commit_tag_grip(&grips, dx, dy, copy, cx)
            || self.commit_opening_grip(&grips, dx, dy, copy, cx)
        {
            if let Some(g) = keep {
                self.keep_grip(g, before, cx);
            }
            return;
        }
        let moved = stretched(cx.doc, &grips, dx, dy);
        if moved.is_empty() {
            cx.say(
                Level::Warn,
                "Bu konum geçersiz bir şekil oluşturuyor; tutamaç yerinde bırakıldı.",
            );
            return;
        }
        if let Some(input) = grip_input(&moved, copy, &grips, dx, dy, cx) {
            let result = edit::execute(&mut ExecutionContext::new(cx.doc), input);
            if points::written(result, cx).is_some() && copy {
                cx.say(
                    Level::Success,
                    format!("{} nesne kopyalandı (Esnet).", moved.len()),
                );
            }
        }
        if let Some(g) = keep {
            self.keep_grip(g, before, cx);
        }
    }

    /// With Kopya the grip stays hot for the next copy; one written since `before` is what Geri takes back.
    fn keep_grip(&mut self, mut g: GripEdit, before: u64, cx: &Context<'_>) {
        g.hot = true;
        let revision = cx.doc.revision();
        if revision != before {
            g.modes.placed += 1;
            g.steps.push(GripStep::Placed(revision));
        }
        self.grip_point = Some(g.modes.anchor());
        self.grip = Some(g);
    }

    /// A transform mode's placement: the selection through `cad.entities.transform`, in place or as copies; with
    /// Kopya the grip stays hot, else the edit ends.
    fn write_transform(&mut self, t: kentos_commands::Transform, cx: &mut Context<'_>) {
        let Some(g) = self.grip.as_mut() else {
            return;
        };
        let copy = g.modes.copy;
        let before = cx.doc.revision();
        if let Some(n) = crate::modify::transform_selection(t.clone(), copy, cx) {
            let line = g.modes.said(&t, n);
            cx.say(Level::Success, line);
        }
        if copy {
            if let Some(g) = self.grip.take() {
                self.keep_grip(g, before, cx);
            }
        } else {
            self.end_grip();
        }
    }

    /// What the grip would do at `point`: Esnet's objects, a transform's ghosts and tag.
    fn see_grip(&mut self, point: Vec2, cx: &Context<'_>) {
        let Some(g) = &self.grip else {
            return;
        };
        self.moved = None;
        self.refused = None;
        self.follow.clear();
        // A move replaces the previous frame; followers must never accumulate
        // old hatch outlines, patterns or dimension labels while the pointer moves.
        self.followers = Preview::default();
        self.ghosts.clear();
        self.marks.clear();
        self.mode_tag = None;
        if g.modes.stage != Stage::Point {
            return;
        }
        if g.modes.mode == GripMode::Stretch {
            let (dx, dy) = (point.x - g.modes.base.x, point.y - g.modes.base.y);
            let grips: Vec<HotGrip> = std::iter::once(HotGrip {
                slot: g.slot,
                index: g.index,
                origin: g.origin,
            })
            .chain(g.others.iter().copied())
            .collect();
            // A mixed edit cannot be represented as one tag placement;
            // do not preview a partial move which commit will refuse.
            if tag::mixed(&grips, cx) {
                return;
            }
            if let Some((planned, followers, refused)) =
                opening::preview(&grips, dx, dy, g.modes.copy, cx)
            {
                self.moved = planned.into_iter().next();
                self.refused = refused;
                crate::wall_dimensions::append_followers(&mut self.followers, &followers, cx);
                return;
            }
            let mut moved = stretched(cx.doc, &grips, dx, dy);
            let mut settled = false;
            // The bonds refuse a drag as they refuse its write: they are marked as the grip moves (docs/adr/0790 §1).
            if !g.modes.copy
                && let Some(input) = grip_input(&moved, false, &grips, dx, dy, cx)
            {
                settled = kentos_native_application::edit::updates_need_settlement(cx.doc, &input);
                let (planned, followers) = if settled {
                    // The baseline Arc stays alive in the scratch drawing, so this identity cannot be reused
                    // by a newly opened document. Source edits/Undo refresh by generation; ending the grip drops it.
                    let identity = cx
                        .doc
                        .get_shared(g.slot)
                        .map_or(0, |e| std::sync::Arc::as_ptr(e) as usize);
                    let generation = cx.doc.generation();
                    if !self
                        .grip_plan
                        .as_ref()
                        .is_some_and(|(id, at, _)| *id == identity && *at == generation)
                    {
                        self.grip_plan = Some((identity, generation, cx.doc.reading_copy()));
                    }
                    if let Some((_, _, copy)) = self.grip_plan.as_mut() {
                        kentos_native_application::edit::preview_update_in(copy, &input)
                    } else {
                        (
                            kentos_native_application::edit::plan_in(cx.doc, &input),
                            Default::default(),
                        )
                    }
                } else {
                    self.grip_plan = None;
                    (
                        kentos_native_application::edit::plan_in(cx.doc, &input),
                        Default::default(),
                    )
                };
                self.refused = crate::bond_refusal::Refused::of_result(&planned, cx);
                match planned {
                    kentos_commands::CommandResult::Completed { output, .. } if settled => {
                        for (slot, _, after) in &mut moved {
                            if let Some(actual) =
                                output.changed.iter().find(|e| e.base().id == slot.0)
                            {
                                *after = actual.clone();
                            }
                        }
                        crate::wall_dimensions::append_followers(
                            &mut self.followers,
                            &followers,
                            cx,
                        );
                    }
                    kentos_commands::CommandResult::Failed { error }
                        if self.refused.is_none()
                            && matches!(
                                error.code.as_str(),
                                "constraint_conflict"
                                    | "constraint_singular"
                                    | "not_converged"
                                    | "shape_flipped"
                            ) =>
                    {
                        let mut lines = vec![error.message];
                        lines.extend(
                            cx.doc
                                .constraints()
                                .constraints
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| {
                                    error.uids.iter().any(|id| *id == c.id.to_string())
                                })
                                .map(|(i, c)| {
                                    format!("{}. {}", i + 1, kentos_commands::rule_label(&c.rule))
                                }),
                        );
                        self.refused = Some(crate::bond_refusal::Refused {
                            lines,
                            ..Default::default()
                        });
                    }
                    _ => {}
                }
            }
            let edits: Vec<(Slot, Shape, Shape)> = moved
                .iter()
                .map(|(slot, before, after)| (*slot, shape(before), shape(after)))
                .collect();
            if !g.modes.copy {
                // A wall's dimension rows, openings and spaces follow it in the same step: shown before it is written.
                let updates: Vec<(Slot, kentos_commands::Entity)> = moved
                    .iter()
                    .map(|(slot, _, after)| (*slot, after.clone()))
                    .collect();
                let delta = if settled {
                    Default::default()
                } else {
                    cx.doc.preview_followers(&updates, &[], &[])
                };
                let followers = kentos_commands::DerivedEntitiesPlan {
                    added: delta.added.into_iter().map(|(_, e)| e).collect(),
                    updated: delta.updated.into_iter().map(|(_, e)| e).collect(),
                    removed: delta
                        .removed
                        .into_iter()
                        .filter_map(|s| cx.doc.uid(s).map(|u| u.to_string()))
                        .collect(),
                };
                crate::wall_dimensions::append_followers(&mut self.followers, &followers, cx);
            }
            // The first object as `moved`, the others beside it: all alike, dashed.
            let mut shapes = edits.into_iter().map(|(_, _, after)| after);
            self.moved = shapes.next();
            self.follow.extend(shapes);
            return;
        }
        let unit = cx.typed_length("1").unwrap_or(1.0);
        let Some(affine) = g.modes.affine(point, g.origin, unit) else {
            return;
        };
        let ids: Vec<f64> = cx.selection.ids().iter().map(|s| f64::from(s.0)).collect();
        let paths =
            cx.spatial
                .store()
                .transform_outlines(&ids, &[affine], crate::modify::MAX_GHOSTS);
        (self.ghosts, self.marks) = crate::modify::ghosts(&paths);
        self.mode_tag = g.modes.tag(point, g.origin, unit, &cx.format());
    }

    /// Shift and a click on a grip: it joins the hot grips, or leaves them; the log says how many there are.
    fn toggle_hot(&mut self, grip: HotGrip, cx: &mut Context<'_>) {
        match self
            .hot
            .iter()
            .position(|h| h.slot == grip.slot && h.index == grip.index)
        {
            Some(i) => {
                self.hot.remove(i);
            }
            None => self.hot.push(grip),
        }
        let line = match self.hot.len() {
            0 => "Sıcak tutamaç kalmadı.".to_owned(),
            n => format!(
                "{n} tutamaç sıcak; düzenlemek için birine tıklayın (Shift ile ekleyip çıkarın)."
            ),
        };
        cx.say(Level::Info, line);
    }

    /// The hot grips: the one being moved, the others moved with it, those made hot with Shift.
    pub fn hot_grips(&self) -> Vec<(Slot, usize)> {
        let mut out: Vec<(Slot, usize)> = self.hot.iter().map(|h| (h.slot, h.index)).collect();
        if let Some(g) = &self.grip {
            out.push((g.slot, g.index));
            out.extend(g.others.iter().map(|h| (h.slot, h.index)));
        }
        out
    }

    /// While a grip moves: the object as it would be, dashed; a dashed line
    /// from where the grip was; its distance beside the pointer.
    pub fn preview(&self, format: &Format) -> Option<Preview> {
        if let Some(g) = &self.param {
            return Some(g.preview(format));
        }
        if let Some(g) = &self.room {
            return Some(g.preview(format));
        }
        let (Some(g), Some(at)) = (self.grip.as_ref(), self.grip_point) else {
            if self.picker.drawing() {
                return Some(self.picker.preview());
            }
            // Resting on a room's edge grip: what dragging it does (docs/adr/8023).
            if let Some((at, lines)) = &self.hover_room {
                return Some(Preview {
                    tag: Some(Tag {
                        at: *at,
                        lines: lines.clone(),
                    }),
                    ..Preview::default()
                });
            }
            // Resting on the grip of a vertex: its elevation (docs/adr/0142).
            let Some(tag) = self.hover_grip else {
                // The selected opening's or wall's temporary dimensions (docs/adr/0701, 0710).
                if self.picker.busy() {
                    return None;
                }
                if !self.temporary.sides.is_empty() {
                    return Some(self.temporary.preview.clone());
                }
                if self.wall_temporary.shows() {
                    return Some(self.wall_temporary.preview.clone());
                }
                return (!self.column_temporary.sides.is_empty())
                    .then(|| self.column_temporary.preview.clone());
            };
            let lines: Vec<String> = tag
                .z
                .map(|z| elevation_line(z, format))
                .into_iter()
                .collect();
            return Some(Preview {
                tag: Some(Tag { at: tag.at, lines }),
                ..Preview::default()
            });
        };
        let mut strokes = Vec::new();
        // The objects, alike.
        for shape in self.moved.iter().chain(&self.follow) {
            strokes.extend(Outline::of(shape, Some([4.0, 3.0]), 1.5, Tone::Accent).strokes);
        }
        // What follows them: dimensions, openings, spaces (docs/adr/0695, 0729).
        strokes.extend(self.followers.strokes.iter().cloned());
        // A transform mode's ghosts of the selection (docs/adr/0280).
        strokes.extend(self.ghosts.iter().cloned());
        let from = g.modes.anchor();
        strokes.push(Stroke::dashed(vec![from, at], false, [2.0, 3.0]));
        let lines = if g.modes.mode == GripMode::Stretch && g.modes.stage == Stage::Point {
            let mut lines = vec![format.length(dist(from, at))];
            lines.extend(g.z.map(|z| elevation_line(z, format)));
            lines
        } else {
            self.mode_tag.iter().cloned().collect()
        };
        let preview = Preview {
            strokes,
            hatch: self.followers.hatch.clone(),
            texts: self.followers.texts.clone(),
            marks: self.marks.clone(),
            tag: (!lines.is_empty()).then_some(Tag { at, lines }),
            tracking: self.tracking,
            ..Preview::default()
        };
        // The bonds the drag runs into, where they stand, and the refusal's card (docs/adr/0790 §1).
        Some(match &self.refused {
            Some(refused) => refused.over(preview, at),
            None => preview,
        })
    }
}

/// The grip under the pointer of a selected object not on a locked layer,
/// the nearest within reach: the object, the grip's
/// index and where it is.
pub(crate) fn grip_at(screen: [f64; 2], cx: &Context<'_>) -> Option<(Slot, usize, Vec2)> {
    let ids = cx.selection.ids();
    if ids.len() > GRIP_LIMIT {
        return None;
    }
    let doc = &*cx.doc;
    let editable: Vec<Slot> = ids
        .iter()
        .copied()
        .filter(|&s| {
            doc.get(s)
                .is_some_and(|e| !doc.layers().is_locked(&e.base().layer_id))
        })
        .collect();
    let mut found = None;
    let mut best = GRIP_REACH;
    for set in cx.spatial.grips(&editable) {
        for (index, &p) in set.points.iter().enumerate() {
            if !set.shown(index, cx.view) {
                continue;
            }
            let s = cx.view.to_screen(p);
            let d = hypot(s[0] - screen[0], s[1] - screen[1]);
            if d <= best {
                best = d;
                found = Some((set.slot, index, p));
            }
        }
    }
    found
}

/// The tag of the grip of a vertex the pointer rests on: the vertex's
/// elevation (docs/adr/0142); none without one. An edge's middle has none.
/// Grips are looked for only while a selected object has an elevation
/// anywhere: a drawing without pays nothing for the tag on every pointer move.
fn grip_tag_at(p: &Pointer, cx: &Context<'_>) -> Option<GripTag> {
    let doc = &*cx.doc;
    let ids = cx.selection.ids();
    // A selection past the grips' limit has none to rest on, and is not looked through.
    if ids.len() > GRIP_LIMIT
        || !ids
            .iter()
            .any(|slot| doc.get(*slot).is_some_and(elevation::has_any))
    {
        return None;
    }
    let (slot, index, _) = grip_at(p.screen, cx)?;
    let e = doc.get(slot)?;
    if mid_grip_segment(&shape(e), index).is_some() {
        return None;
    }
    let z = grip_z(slot, index, cx);
    z.is_some().then_some(GripTag { at: p.world, z })
}

/// The elevation of the vertex the grip `index` of the object at `slot`
/// stands on, when it has one (docs/adr/0142).
fn grip_z(slot: Slot, index: usize, cx: &Context<'_>) -> Option<f64> {
    cx.doc
        .get(slot)
        .and_then(|e| elevation::grip_elevation(e, index))
}

/// What the grip's tag says of a vertex's elevation: its Z, `Z 104.000 m` (the third axis is Z in every module,
/// docs/adr/9407 decision 36).
fn elevation_line(z: f64, format: &Format) -> String {
    format!("Z {}", format.length(z))
}

/// A Ctrl click (docs/adr/0276): the objects it could mean, each with the sub-object it falls on
/// (`cad.entities.pick`'s rule); the first is selected and said with its id and place.
fn pick_sub(at: Vec2, candidates: Vec<Slot>, cx: &mut Context<'_>) {
    let tol = cx.pick_tolerance();
    let picks: Vec<(Slot, Option<crate::SubObject>)> = candidates
        .iter()
        .map(|s| {
            let sub = cx.doc.get(*s).and_then(|e| {
                kentos_native_application::entities_pick::sub_object(cx.doc, e, at, tol)
            });
            let sub = sub.map(|(path, p)| crate::SubObject {
                path,
                place: kentos_domain::dimension_ties::contract_place(p),
            });
            (*s, sub)
        })
        .collect();
    cx.selection.pick_sub(at, picks);
    if let Some(line) = sub_line(cx.doc, cx.selection) {
        cx.say(crate::log::Level::Info, line);
    }
}

/// The selected sub-object as the log says it: “Alt nesne: Kapalı alan 0192f5a0 · 3. köşe”.
pub fn sub_line(doc: &kentos_domain::Document, selection: &crate::Selection) -> Option<String> {
    let [slot] = selection.ids() else {
        return None;
    };
    let e = doc.get(*slot)?;
    let uid = doc.uid(*slot)?.to_string();
    let place = match selection.sub() {
        Some((_, sub)) => {
            let words = crate::dimension_reassociate::place_words(&sub.place);
            if sub.path.is_empty() {
                words
            } else {
                format!("{words} (blokta)")
            }
        }
        None => "bütün nesne".to_owned(),
    };
    Some(format!(
        "Alt nesne: {} {} · {place}",
        crate::data_search::kind_name(e),
        uid.get(..8).unwrap_or(&uid)
    ))
}

/// Esnet's write of the objects a grip moved (`stretched`): each one's new geometry (a copy with Kopya). What the
/// commit writes and the
/// drag plans (docs/adr/0790 §1).
fn grip_input(
    moved: &[(Slot, kentos_commands::Entity, kentos_commands::Entity)],
    copy: bool,
    grips: &[HotGrip],
    dx: f64,
    dy: f64,
    cx: &Context<'_>,
) -> Option<EntitiesEdit> {
    let mut changes = Vec::with_capacity(moved.len());
    for (slot, before, after) in moved {
        let (Some(uid), Some(geometry)) = (cx.doc.uid(*slot), edit_geometry(shape(after))) else {
            continue;
        };
        let own: Vec<_> = grips.iter().filter(|g| g.slot == *slot).collect();
        let axis = match own.as_slice() {
            [g] if !copy && (1..=4).contains(&g.index) => {
                let at = Vec2::new(g.origin.x + dx, g.origin.y + dy);
                kentos_geometry_core::ops::grips::ellipse_axis_after_grip(
                    &shape(before),
                    g.index as u8 - 1,
                    at,
                )
                .map(|_| EntityEdit::EllipseAxis {
                    uid: uid.to_string(),
                    index: g.index as u8 - 1,
                    at: points::wire(at),
                })
            }
            _ => None,
        };
        changes.push(if let Some(axis) = axis {
            axis
        } else if copy {
            EntityEdit::add(uid.to_string(), geometry, Some(true))
        } else {
            EntityEdit::Update {
                uid: uid.to_string(),
                geometry,
            }
        });
    }
    if changes.is_empty() {
        return None;
    }
    Some(EntitiesEdit {
        operation: EditOperation::Grip,
        changes,
        mixed_dimensions: None,
        expected_revision: None,
    })
}
