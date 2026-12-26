//! The tool session (ADR 0018): the web's `ToolManager`
//! without the DOM.
//!
//! | State | Here |
//! |---|---|
//! | Boşta (idle) | no tool: the pointer selects ([`Select`], docs/adr/0029); the traces read the tool as `select` |
//! | Çalışıyor (running) | a tool waits for a point, a number or an option ([`Session::prompt`]) |
//! | Önizleme (preview) | pointer moves change only [`Session::preview`], never the drawing |
//! | Onay (confirm) | [`Session::confirm`]: the tool commits one undo step and stays for the next object |
//! | İptal (cancel) | [`Session::exit`]: the draft is dropped, nothing reaches the drawing or its history |
//! | Askıda (suspended) | [`Session::nest`]: the point calculator runs over a command waiting for a point (or a grip being moved); its point goes to the command as if clicked, Esc brings the command back as it was (docs/adr/0083) |
//! | Şeffaf (transparent) | [`Session::start_over`]: Kaydır, Pencere yakınlaştır, Görünümü döndür (docs/adr/0285), Mesafe ölç, Açı ölç and Koordinat oku run over a command (or a grip being moved) and give it back as it was, its locks and references with it (docs/adr/0283) |
//!
//! “Repeat the last command” and what a key means are the host's: it asks
//! [`Session::last`] and routes keys by ADR 0018's order. So is the object
//! snap: the host asks [`Session::snap`] with the pointer and gives the tool
//! the snapped pointer, as the web's viewport does before its tools. Kaydır
//! is not remembered for repeat, nor is a tool that is not in the catalog
//! ([`Session::run`]: Yapıştır), as on the web (docs/adr/0056).

use kentos_geometry_core::store::snap::{SnapExtras, SnapHit, SnapKind};
use kentos_geometry_core::tools::locks::{LockText, parse_lock_text};
use kentos_geometry_core::tools::point_text::point_name;

use crate::Vec2;
use crate::format::Format;
use crate::locks::{LockPick, NO_LOCK_EDGE, Toward, picked_edge};
use crate::log::Level;
pub(crate) use crate::named_points::named_point_at;
use crate::navigate::{self};
use crate::object_tracking::{Aids, ObjectTracking, TRACK_PX};
use crate::path::{self};
use crate::prompt::{Prompt, fold_tr};
use crate::select::{Select, SelectBox};
use crate::spatial::Spatial;
use crate::tool::{Context, Cursor, Draft, Flow, Pointer, Preview, Tool, View, screen_scale};
use crate::{angle, coordinate};

pub use crate::tool_table::TOOLS;

/// The drawing tools that go on to the next object here where the standard command ends after one
/// ([`Session::between_objects`]).
const ONE_OBJECT: [&str; 17] = [
    "circle",
    "arc",
    "rectangle",
    "rectangle3",
    "regularPolygon",
    "ellipse",
    "spline",
    "polyline",
    "polygon",
    "donut",
    "revcloud",
    "text",
    "mtext",
    "leader",
    "dimension",
    "fillet",
    "chamfer",
];

/// The tools that run over a command without ending it (Kaydır,
/// Yakınlaştır, Mesafe ölç; docs/adr/0283): they change the view or
/// only read the drawing. A tool that writes is never one of them.
pub const TRANSPARENT: &[&str] = &[
    navigate::PAN_ID,
    navigate::ZOOM_WINDOW_ID,
    path::MEASURE_ID,
    angle::ID,
    coordinate::ID,
    crate::view_twist::ID,
];

/// What a tool running over another one suspended (docs/adr/0083).
enum Suspended {
    /// A command waiting for a point.
    Tool(Box<dyn Tool>),
    /// No command: the select tool with a grip being moved.
    Grip,
}

/// What runs over a suspended command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Over {
    /// The point calculator: its point goes to the command (docs/adr/0083).
    Calc,
    /// A transparent tool: it gives the command nothing (docs/adr/0283).
    Transparent,
}

/// What the session holds for a command besides the tool itself: its locks,
/// an edge awaited for one, its reference and Yapım kipi. A transparent tool
/// starts with none and gives them back when it ends (docs/adr/0283).
struct Kept {
    locks: crate::locks::LockState,
    lock_pick: Option<LockPick>,
    reference: Option<Vec2>,
    reference_from: Option<Vec2>,
    reference_wait: bool,
    construction: bool,
    track_wait: bool,
}

/// A command suspended under the tool run over it.
struct Nest {
    below: Suspended,
    over: Over,
    /// The command's own state, a transparent tool's only.
    kept: Option<Kept>,
}

/// The running tool, if any, the last one started, and the select tool that
/// has the pointer while none runs.
#[derive(Default)]
pub struct Session {
    /// Read by the running tool's hooks the host calls (session_hooks.rs).
    pub(crate) tool: Option<Box<dyn Tool>>,
    /// The commands suspended under the running tool, the first the oldest:
    /// the point calculator's, a transparent tool's (docs/adr/0083, 0283).
    parents: Vec<Nest>,
    /// A suspended command came back: the host gives it the pointer again,
    /// so its preview follows the view ([`Session::take_resumed`]).
    resumed: bool,
    last: Option<&'static str>,
    select: Select,
    /// Nesneye paralel or dik waiting for its edge (docs/adr/0166 §3).
    lock_pick: Option<LockPick>,
    /// The press that picked the edge, or set the reference: its release
    /// does not reach the tool.
    pick_pressed: bool,
    /// Referans noktası's or Yapım kipi's point (docs/adr/0166 §5).
    reference: Option<Vec2>,
    /// The tool's own last point when the reference was set: once it
    /// moves (a corner was placed), a one-shot reference is done.
    reference_from: Option<Vec2>,
    /// Referans noktası asked: the next press or typed point is the reference.
    reference_wait: bool,
    /// Yapım kipi: every press and typed point renews the reference.
    construction: bool,
    /// Geçici izleme noktası asked (docs/adr/0270 §3): the next press or typed point is a tracking point.
    track_wait: bool,
    /// The tracking point given, for the host to acquire ([`Session::take_track_point`]).
    track_taken: Option<Vec2>,
    /// The pointer's last place, for a distance typed as a reference.
    cursor: Option<Vec2>,
    /// The last point given to any command of this drawing (docs/adr/9505 §1).
    last_point: Option<Vec2>,
    /// The drawing's revision when the running tool started ([`Self::between_objects`]).
    started_at: u64,
    /// How many tools have started ([`Session::runs`]).
    runs: u64,
    /// The commands the running one took the place of, until it is activated ([`Tool::ended`]).
    replaced: Vec<Box<dyn Tool>>,
    /// The layer the running tool writes on, by name, as last settled (docs/adr/8008): the panel's Katman.
    layer: Option<String>,
}

/// What the web says when the command takes no point at its step.
pub const NO_POINT_NOW: &str =
    "Çalışan araç şu adımda nokta beklemiyor; hesaplanan nokta kullanılmadı.";

/// A lock asked for with no point to measure it from (docs/adr/0166 §1).
pub const NO_LOCK_REFERENCE: &str =
    "Kilit için önce bir nokta verin: uzunluk ve doğrultu son noktadan ölçülür.";

/// Sapma asked for with no edge to turn from.
pub const NO_TRAVEL: &str =
    "Sapma için önce bir kenar çizin: sapma önceki kenarın doğrultusundan ölçülür.";

/// What Esc and Kilitleri kaldır say.
pub const LOCKS_GONE: &str = "Kilitler kaldırıldı.";

/// Referans noktası or Yapım kipi asked where no command takes points.
pub const NO_REFERENCE_TOOL: &str =
    "Referans noktası, nokta bekleyen bir komut çalışırken verilir.";

/// Geçici izleme noktası asked with no command taking points (docs/adr/0270 §3).
pub const NO_TRACK_TOOL: &str =
    "Geçici izleme noktası, nokta bekleyen bir komut çalışırken verilir.";

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    /// The ids of the tools this session can run.
    pub fn tools() -> &'static [&'static str] {
        TOOLS
    }

    /// Starts a tool by id (`polygon`), dropping whatever ran. False for an
    /// id the session does not know; nothing changes then. The host calls
    /// [`Session::activate`] right after.
    pub fn start(&mut self, id: &str) -> bool {
        let Some(tool) = crate::tool_table::make(id) else {
            return false;
        };
        // Kaydır is not repeated: Enter while panning repeats the command
        // before it.
        if tool.id() != navigate::PAN_ID {
            self.last = Some(tool.id());
        }
        self.run(tool);
        true
    }

    /// Runs a tool that is not in the catalog (Yapıştır with the clipboard's
    /// objects), dropping whatever ran; it is not remembered for repeat.
    /// The host calls [`Session::activate`] right after.
    pub fn run(&mut self, tool: Box<dyn Tool>) {
        self.runs += 1;
        // The commands this one takes the place of end when it is activated.
        self.replaced.extend(self.tool.replace(tool));
        for parent in std::mem::take(&mut self.parents) {
            if let Suspended::Tool(tool) = parent.below {
                self.replaced.push(tool);
            }
        }
        self.select.reset();
    }

    /// Whether the tool with this id runs over a command without ending it
    /// (docs/adr/0283): Kaydır, Pencere yakınlaştır, Mesafe ölç, Açı ölç, Koordinat oku.
    pub fn is_transparent(id: &str) -> bool {
        TRANSPARENT.contains(&id)
    }

    /// Whether [`Session::start_over`] would run the tool `id` over what
    /// runs now: a transparent tool over a command (or a grip being moved),
    /// or in the place of the transparent tool run over it. Over no command,
    /// or over itself when it runs on its own, it starts as any tool.
    pub fn can_start_over(&self, id: &str) -> bool {
        if !Self::is_transparent(id) {
            return false;
        }
        if self.over_transparent() {
            return true;
        }
        match &self.tool {
            Some(tool) => !Self::is_transparent(tool.id()) || !self.parents.is_empty(),
            None => self.select.grip_active(),
        }
    }

    /// Runs the transparent tool `id` over the running command (or a grip
    /// being moved) without ending it, as Kaydır and Mesafe ölç do
    /// (docs/adr/0283): the command keeps its points, options and memory,
    /// and its locks, reference and Yapım kipi wait with it. When the tool
    /// ends (Esc, Enter with nothing, Pencere yakınlaştır's box), the
    /// command comes back as it was. A transparent tool run over it already
    /// gives its place to this one. It is not remembered for repeat, nor
    /// counted as a run. False (nothing changes) when [`Session::can_start_over`] is not.
    pub fn start_over(&mut self, id: &str, cx: &mut Context<'_>) -> bool {
        if !self.can_start_over(id) {
            return false;
        }
        let Some(child) = crate::tool_table::make(id) else {
            return false;
        };
        if self.over_transparent() {
            self.unnest(None, cx);
        }
        let below = match self.tool.take() {
            Some(tool) => Suspended::Tool(tool),
            None => Suspended::Grip,
        };
        let kept = Kept {
            locks: std::mem::take(cx.locks),
            lock_pick: self.lock_pick.take(),
            reference: self.reference,
            reference_from: self.reference_from,
            reference_wait: self.reference_wait,
            construction: self.construction,
            track_wait: self.track_wait,
        };
        self.reference = None;
        self.reference_from = None;
        self.reference_wait = false;
        self.construction = false;
        self.track_wait = false;
        self.parents.push(Nest {
            below,
            over: Over::Transparent,
            kept: Some(kept),
        });
        self.tool = Some(child);
        if self
            .tool
            .as_mut()
            .is_some_and(|t| t.activate(cx) == Flow::Exit)
        {
            self.unnest(None, cx);
        }
        true
    }

    /// The tool that has the pointer now: a transparent tool or the point
    /// calculator over a command, else the command; none while none runs.
    pub fn top_id(&self) -> Option<&'static str> {
        self.tool.as_ref().map(|t| t.id())
    }

    /// Whether a suspended command came back since the host last asked: it
    /// gives it the pointer again, so its preview is where the pointer is
    /// in the view it came back to (docs/adr/0283).
    pub fn take_resumed(&mut self) -> bool {
        std::mem::take(&mut self.resumed)
    }

    /// Runs `child` over the running command without ending it (the point
    /// calculator; the web's `ToolManager.nest`, ADR 0018 “Askıda”). The
    /// command keeps its state. When the child finishes, its point goes to
    /// the command as if clicked; Esc brings the command back as it was.
    /// With no command, it runs over a grip being moved. `label` is what the
    /// command line says (“Nokta hesabı: Kenar kesişimi”).
    pub fn nest(&mut self, child: Box<dyn Tool>, label: String, cx: &mut Context<'_>) {
        if self.calculating() {
            return;
        }
        let below = match self.tool.take() {
            Some(tool) => Suspended::Tool(tool),
            None if self.select.grip_active() => Suspended::Grip,
            None => return,
        };
        self.parents.push(Nest {
            below,
            over: Over::Calc,
            kept: None,
        });
        cx.say(Level::Command, label);
        self.tool = Some(child);
        if self
            .tool
            .as_mut()
            .is_some_and(|t| t.activate(cx) == Flow::Exit)
        {
            self.unnest(None, cx);
        }
    }

    /// Whether a tool runs over a suspended command.
    pub fn nested(&self) -> bool {
        !self.parents.is_empty()
    }

    /// Whether the point calculator runs, over a command or under a transparent tool.
    fn calculating(&self) -> bool {
        self.parents.iter().any(|n| n.over == Over::Calc)
    }

    /// Whether the point calculator may run now:
    /// a command that takes points and snaps, or a grip being moved; not
    /// over another calculator. Over a transparent Mesafe ölç it may: its
    /// point goes to the measure (docs/adr/0283).
    pub fn can_calc_point(&self) -> bool {
        if self.calculating() {
            return false;
        }
        match &self.tool {
            Some(tool) => tool.accepts_points() && tool.snaps(),
            None => self.select.grip_active(),
        }
    }

    /// Ends the tool run over the suspended command, which goes on; `point`
    /// reaches it as if clicked.
    fn unnest(&mut self, point: Option<Vec2>, cx: &mut Context<'_>) {
        let Some(nest) = self.parents.pop() else {
            self.tool = None;
            return;
        };
        self.tool = match nest.below {
            Suspended::Tool(tool) => Some(tool),
            Suspended::Grip => None,
        };
        self.resumed = true;
        // A transparent tool gives the command its own state back, and nothing else.
        if let Some(kept) = nest.kept {
            *cx.locks = kept.locks;
            self.lock_pick = kept.lock_pick;
            self.reference = kept.reference;
            self.reference_from = kept.reference_from;
            self.reference_wait = kept.reference_wait;
            self.construction = kept.construction;
            self.track_wait = kept.track_wait;
            return;
        }
        let Some(p) = point else {
            return;
        };
        let taken = match &mut self.tool {
            Some(tool) => tool.accept_point(p, cx),
            None => self.select.accept_point(p, cx),
        };
        if !taken {
            cx.say(Level::Warn, NO_POINT_NOW);
        }
    }

    /// Right after a start: the select tool lets go of the hovered object,
    /// and the new tool may act at once (the erase tool deletes a selection
    /// and leaves).
    pub fn activate(&mut self, cx: &mut Context<'_>) {
        // A new command starts with nothing locked (docs/adr/0166 §1).
        cx.locks.reset();
        cx.locks.last_point = self.last_point;
        self.lock_pick = None;
        self.drop_reference();
        cx.selection.set_hover(None);
        for mut tool in std::mem::take(&mut self.replaced) {
            tool.replaced(cx);
        }
        self.started_at = cx.doc.revision();
        if let Some(tool) = &mut self.tool
            && tool.activate(cx) == Flow::Exit
        {
            self.end_tool(cx);
        }
        self.see_layer(cx);
    }

    /// Whether the running tool is one that the standard ends after one object, has written since it started and waits for
    /// the next one's first point: a command's name typed now starts that command (docs/adr/9505 §2). `revision` is
    /// the drawing's now.
    pub fn between_objects(&self, revision: u64) -> bool {
        self.parents.is_empty()
            && revision != self.started_at
            && self
                .tool
                .as_ref()
                .is_some_and(|t| t.point_count() == 0 && ONE_OBJECT.contains(&t.id()))
    }

    /// The running tool's layer, by name (docs/adr/8008): its kind's with the layer key on, else the active one;
    /// none for a tool of no Mimari object.
    pub fn layer_shown(&self) -> Option<&str> {
        self.layer.as_deref()
    }

    /// Takes the running tool's layer again: after each event, the key turned or the drawing changed.
    pub fn see_layer(&mut self, cx: &Context<'_>) {
        self.layer = self
            .tool
            .as_ref()
            .and_then(|t| t.layer_kind(cx))
            .map(|k| crate::arch_layer::shown(&k, cx));
    }

    /// Etkin kat changed (docs/adr/0720 §4): the running tool sees it at once.
    pub fn level_changed(&mut self, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.level_changed(cx);
        }
    }

    /// The running tool is done or left: it drops what it picked ([`Tool::ended`]).
    fn end_tool(&mut self, cx: &mut Context<'_>) {
        if let Some(mut tool) = self.tool.take() {
            tool.ended(cx);
        }
    }

    /// Back to selecting: the running command and those suspended under it end.
    pub fn leave(&mut self, cx: &mut Context<'_>) {
        self.end_tool(cx);
        for parent in std::mem::take(&mut self.parents) {
            if let Suspended::Tool(mut tool) = parent.below {
                tool.ended(cx);
            }
        }
        self.exit();
    }

    /// Leaves the running tool; its draft is dropped (ADR 0018, “İptal”),
    /// and so is a command suspended under it. The selection is the host's.
    pub fn exit(&mut self) {
        self.tool = None;
        self.replaced.clear();
        self.parents.clear();
        self.lock_pick = None;
        self.drop_reference();
    }

    /// A drawing is replaced, parked or closed: no draft, suspended command,
    /// grip or pending button press may reach the next drawing. Unlike Esc,
    /// this is not a step back. The last command and remembered options stay
    /// available for a fresh run; the host clears its locks and tracking too.
    pub fn leave_document(&mut self) {
        self.exit();
        self.select.reset();
        self.cursor = None;
        self.last_point = None;
        self.pick_pressed = false;
        self.resumed = false;
    }

    /// Capture/focus lost: a late button release cannot apply an edit. A
    /// multi-click command keeps the points explicitly picked before it.
    pub fn pointer_cancel(&mut self, cx: &mut Context<'_>) {
        if let Some(tool) = &mut self.tool {
            tool.pointer_cancel(cx);
        }
        for parent in &mut self.parents {
            if let Suspended::Tool(tool) = &mut parent.below {
                tool.pointer_cancel(cx);
            }
        }
        self.select.pointer_cancel();
        self.pick_pressed = false;
        self.cursor = None;
    }

    /// No reference, none asked, Yapım kipi off: a new command's start.
    fn drop_reference(&mut self) {
        self.reference = None;
        self.reference_from = None;
        self.reference_wait = false;
        self.construction = false;
        self.track_wait = false;
        self.track_taken = None;
    }

    /// Esc: the running tool steps back when it can (the web's `cancel`: an
    /// edge tool drops the object it picked); otherwise it is left. Whether it stays.
    pub fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        // Esc leaves an edge being picked for a lock, then lets the locks go
        // (docs/adr/0166 §1, §3): one step back each.
        if self.lock_pick.take().is_some() {
            return true;
        }
        // A temporary tracking point asked for (docs/adr/0270 §3).
        if std::mem::take(&mut self.track_wait) {
            return true;
        }
        // Then a reference asked for, Yapım kipi, and the reference with the locks (§5).
        if std::mem::take(&mut self.reference_wait) {
            return true;
        }
        if self.construction {
            self.set_construction(false, cx);
            return true;
        }
        if (cx.locks.any() || self.reference.is_some()) && self.lock_reference().is_some() {
            cx.locks.clear();
            self.reference = None;
            cx.locks.reference = None;
            cx.say(Level::Info, LOCKS_GONE.to_owned());
            return true;
        }
        // No command: Esc leaves a grip being moved where it was.
        if self.tool.is_none() {
            return self.select.cancel();
        }
        let stays = self.tool.as_mut().is_some_and(|t| t.cancel(cx));
        if stays {
            return true;
        }
        // Over a suspended command: it comes back as it was.
        if !self.parents.is_empty() {
            self.unnest(None, cx);
            return true;
        }
        self.end_tool(cx);
        false
    }

    pub fn is_running(&self) -> bool {
        self.tool.is_some()
    }

    /// The running command's id; `select` when none runs, as the traces
    /// read it. Under the point calculator it is the suspended command's.
    pub fn tool_id(&self) -> &'static str {
        match self.parents.first().map(|n| &n.below) {
            Some(Suspended::Tool(tool)) => tool.id(),
            Some(Suspended::Grip) => "select",
            None => self.tool.as_ref().map_or("select", |t| t.id()),
        }
    }

    /// Whether the running tool shows the labels hidden by hand.
    pub fn shows_hidden_labels(&self) -> bool {
        self.tool.as_ref().is_some_and(|t| t.shows_hidden_labels())
    }

    /// The running tool's name (`Kapalı alan`).
    pub fn label(&self) -> Option<&'static str> {
        self.tool.as_ref().map(|t| t.label())
    }

    /// The last tool started, for Enter or Space with no command (repeat).
    pub fn last(&self) -> Option<&'static str> {
        self.last
    }

    /// How many tools have started in this session (a nested one not): what a
    /// host keeps for one run (an object template's, docs/adr/0176 §3) ends
    /// when this moves on or no tool runs.
    pub fn runs(&self) -> u64 {
        self.runs
    }

    /// Points the running command has taken; 0 when none runs.
    pub fn point_count(&self) -> usize {
        self.tool.as_ref().map_or(0, |t| t.point_count())
    }

    /// Whether a running tool takes Enter, Space and a quick right click as
    /// its confirm. Kaydır and Pencere yakınlaştır do not: Enter repeats the
    /// last command instead (docs/adr/0056). With no
    /// command, a grip being moved and a region being drawn take them (docs/adr/0068, 9506). Run over a
    /// command, Kaydır and Pencere yakınlaştır take them too: they end and
    /// the command comes back (docs/adr/0283).
    pub fn confirms(&self) -> bool {
        self.over_transparent()
            || self
                .tool
                .as_ref()
                .map_or(self.select.grip_active() || self.select.drawing(), |t| {
                    t.confirms()
                })
    }

    /// Whether a transparent tool runs over a command.
    fn over_transparent(&self) -> bool {
        self.parents
            .last()
            .is_some_and(|n| n.over == Over::Transparent)
    }

    /// Whether the running command's step asks for words: Space is a letter
    /// in the command line, not a second Enter (docs/adr/0183 §4).
    pub fn takes_words(&self) -> bool {
        self.tool.as_ref().is_some_and(|t| t.takes_words())
    }

    /// Whether no command runs and a grip of the selection is being moved
    /// (docs/adr/0068): typed points, Enter and Esc are the grip's then.
    pub fn grip_active(&self) -> bool {
        self.tool.is_none() && self.select.grip_active()
    }

    /// Whether no command runs and a box, a lasso or a path to select with is being drawn (docs/adr/9506): typed
    /// points and its letters, Enter, Space and Esc are its then.
    pub fn picking_region(&self) -> bool {
        self.tool.is_none() && self.select.drawing()
    }

    /// Whether what is typed goes to the drawing rather than names a command: a command runs, a grip is being
    /// moved or a region is being drawn.
    pub fn takes_text(&self) -> bool {
        self.tool.is_some() || self.grip_active() || self.picking_region()
    }

    /// The hot grips, drawn larger: the one being moved, those moved with it, those made hot with Shift
    /// (docs/adr/0280).
    pub fn hot_grips(&self) -> Vec<(kentos_domain::Slot, usize)> {
        if self.tool.is_some() {
            return Vec::new();
        }
        self.select.hot_grips()
    }

    pub fn active_grip(&self) -> Option<(kentos_domain::Slot, usize)> {
        if self.tool.is_some() {
            return None;
        }
        self.select.active_grip()
    }

    /// The pointer's look over the drawing: the running tool's, else the
    /// select tool's pick.
    pub fn cursor(&self) -> Cursor {
        // An edge awaited for a lock is picked, whatever the tool's look (docs/adr/0166 §3).
        if self.lock_pick.is_some() {
            return Cursor::Pick;
        }
        self.tool.as_ref().map_or(Cursor::Pick, |t| t.cursor())
    }

    pub fn prompt(&self) -> Prompt {
        let prompt = self
            .tool
            .as_ref()
            .map_or_else(|| self.select.prompt(), |t| t.prompt());
        // An edge awaited for a lock, a reference asked for and Yapım kipi
        // speak for the step (docs/adr/0166 §3, §5).
        let step = match self.lock_pick {
            Some(pick) => pick.step(),
            None if self.reference_wait => "referans noktasını belirtin",
            None if self.track_wait => "geçici izleme noktasını belirtin",
            None if self.construction && self.tool.is_some() => {
                "yapım noktasını belirtin; köşe olmaz"
            }
            None => return prompt,
        };
        match prompt.tool {
            Some(tool) => Prompt::new(tool, step),
            None => Prompt::untitled(step),
        }
        .option("Vazgeç", "Esc")
    }

    /// Referans noktası's or Yapım kipi's point, if one is set (docs/adr/0166 §5).
    pub fn reference(&self) -> Option<Vec2> {
        self.reference
    }

    /// Whether Yapım kipi is on.
    pub fn construction(&self) -> bool {
        self.construction
    }

    /// Whether a command runs that takes points: Referans noktası and
    /// Yapım kipi work then, before its first corner too.
    pub fn takes_points(&self) -> bool {
        self.tool
            .as_ref()
            .is_some_and(|t| t.accepts_points() && t.snaps())
    }

    /// Geçici izleme noktası (docs/adr/0270 §3): the next press or typed point is acquired as an object tracking
    /// point, not placed; false (and why) when no command takes points.
    pub fn ask_track_point(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.takes_points() {
            cx.say(Level::Warn, NO_TRACK_TOOL.to_owned());
            return false;
        }
        self.track_wait = true;
        true
    }

    /// The tracking point given since the host last asked: the host acquires it ([`ObjectTracking::acquire_point`]).
    pub fn take_track_point(&mut self) -> Option<Vec2> {
        self.track_taken.take()
    }

    /// `p` is the temporary tracking point, said in the log.
    fn set_track_point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.track_wait = false;
        self.track_taken = Some(p);
        let line = format!("Geçici izleme noktası: {}", cx.format().point(p));
        cx.say(Level::Info, line);
    }

    /// Referans noktası (docs/adr/0166 §5): the next press or typed point
    /// is the reference the locks and relative input are measured from,
    /// not a corner; false (and why) when no command takes points.
    pub fn ask_reference(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.takes_points() {
            cx.say(Level::Warn, NO_REFERENCE_TOOL.to_owned());
            return false;
        }
        self.reference_wait = true;
        true
    }

    /// Yapım kipi on or off: while on, every press and typed point renews
    /// the reference; off, the next point is a corner, measured from it.
    pub fn set_construction(&mut self, on: bool, cx: &mut Context<'_>) -> bool {
        if on && !self.takes_points() {
            cx.say(Level::Warn, NO_REFERENCE_TOOL.to_owned());
            return false;
        }
        self.construction = on;
        self.reference_wait = false;
        // The reference stays for the next corner, then goes.
        self.reference_from = self.snap_from();
        cx.say(
            Level::Info,
            if on {
                "Yapım kipi açık: tıklanan ve yazılan noktalar köşe olmaz, referansı yeniler."
            } else {
                "Yapım kipi kapalı: sonraki nokta köşedir."
            }
            .to_owned(),
        );
        true
    }

    /// Whether the next press or typed point is a reference rather than a corner.
    fn takes_reference(&self) -> bool {
        self.reference_wait || (self.construction && self.tool.is_some())
    }

    /// The reference is now `p`: the locks follow it, said in the log.
    fn set_reference(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.reference = Some(p);
        self.reference_from = self.snap_from();
        self.reference_wait = false;
        cx.locks.reference = Some(p);
        let line = format!("Referans noktası: {}", cx.format().point(p));
        cx.say(Level::Info, line);
        self.follow_locks(cx);
    }

    /// What the cursor rule reads of the session before an event: the
    /// tool's direction (Sapma, Dik açı) and the reference point.
    fn prime(&self, cx: &mut Context<'_>) {
        cx.locks.travel = self.travel();
        cx.locks.reference = self.reference;
        cx.locks.last_point = self.last_point;
        cx.locks.frame = cx.frame();
    }

    /// Whether the running command's step takes a point now: not while a modify tool picks its objects. A typed snap,
    /// FROM and the like are read then (docs/adr/9505 §2).
    pub fn asks_point(&self) -> bool {
        self.takes_points() && !self.tool.as_ref().is_some_and(|t| t.picks_objects())
    }

    /// The last point given to any command of this drawing: what `@` alone is.
    pub fn last_point(&self) -> Option<Vec2> {
        self.last_point
    }

    /// After a point was given: the tool's own last point when it moved, else `given`, is the last point.
    fn note_point(&mut self, before: Option<Vec2>, given: Option<Vec2>) {
        let after = self.snap_from();
        if let Some(p) = after.filter(|_| after != before).or(given) {
            self.last_point = Some(p);
        }
    }

    /// What rules the next point's place with the pointer at `p` (docs/adr/0268 §1): the tools' own rule, from
    /// the point the running command measures from; [`Aid::Free`] when no command takes points.
    pub fn ruling_aid(&self, p: &Pointer, cx: &mut Context<'_>) -> crate::points::Aid {
        if !self.takes_points() {
            return crate::points::Aid::Free;
        }
        self.prime(cx);
        crate::points::constrain_ruled(self.snap_from(), p, cx).2
    }

    /// Nesneye paralel or dik waiting for its edge, if one is.
    pub fn lock_pick(&self) -> Option<LockPick> {
        self.lock_pick
    }

    /// Nesneye paralel or dik (docs/adr/0166 §3): the next press on the
    /// drawing picks the edge the direction is taken from; false (and why)
    /// with no point to measure the lock from.
    pub fn pick_lock_edge(&mut self, pick: LockPick, cx: &mut Context<'_>) -> bool {
        if self.lock_reference().is_none() {
            cx.say(Level::Warn, NO_LOCK_REFERENCE.to_owned());
            return false;
        }
        self.lock_pick = Some(pick);
        true
    }

    /// The press while an edge is awaited: the edge under it gives the
    /// direction lock, or the wait goes on and says why.
    fn pick_edge_now(&mut self, pick: LockPick, p: &Pointer, cx: &mut Context<'_>) {
        let Some((edge, u)) = picked_edge(p.raw, cx) else {
            cx.say(Level::Warn, NO_LOCK_EDGE.to_owned());
            return;
        };
        self.lock_pick = None;
        if self.lock_toward(pick.toward(u), cx) {
            cx.locks.edge = Some(edge);
        }
    }

    /// The object snap for the pointer at `at`:
    /// while a tool that snaps runs and snapping is on, the store's snap
    /// point among the drafting kinds within the aperture, perpendicular and
    /// tangent from the tool's last point. None otherwise: the erase tool
    /// does not snap, the select tool only while a grip moves (from where it was).
    /// Whether object tracking follows the cursor: a command runs and snaps.
    pub fn tracks(&self) -> bool {
        self.tool.as_ref().is_some_and(|t| t.snaps())
    }

    /// The running command's last point, for object tracking's crossings.
    pub fn snap_from(&self) -> Option<Vec2> {
        self.tool
            .as_ref()
            .filter(|t| t.snaps())
            .and_then(|t| t.snap_from())
    }

    pub fn snap(
        &self,
        spatial: &Spatial,
        at: Vec2,
        view: &dyn View,
        draft: &Draft,
        tracking: &ObjectTracking,
    ) -> Option<SnapHit> {
        let (from, tol, extras) = self.snap_question(view, draft, tracking)?;
        spatial.snap_ex(at, tol, draft.snap_kinds, from, &extras)
    }

    /// Every snap point the cursor at `at` has, best first, as [`Session::snap`] asks (docs/adr/0271): Tab
    /// steps through them; the first is the snap.
    pub fn snap_candidates(
        &self,
        spatial: &Spatial,
        at: Vec2,
        view: &dyn View,
        draft: &Draft,
        tracking: &ObjectTracking,
    ) -> Vec<SnapHit> {
        match self.snap_question(view, draft, tracking) {
            Some((from, tol, extras)) => {
                spatial.snap_candidates(at, tol, draft.snap_kinds, from, &extras)
            }
            None => Vec::new(),
        }
    }

    /// What the snap is asked with: the command's last point, the aperture in world length, the extras; none
    /// when nothing snaps now.
    fn snap_question(
        &self,
        view: &dyn View,
        draft: &Draft,
        tracking: &ObjectTracking,
    ) -> Option<(Option<Vec2>, f64, SnapExtras)> {
        let (from, path, layers) = match &self.tool {
            Some(tool) if tool.snaps() => (tool.snap_from(), tool.draft_path(), tool.snap_layers()),
            None if self.select.grip_active() => (self.select.snap_from(), None, None),
            _ => return None,
        };
        // Out of the snap's scale range no snap applies (docs/adr/0163 §5).
        if !draft.snap || !draft.snap_in_range(screen_scale(view.world_length(1.0))) {
            return None;
        }
        let tol = view.world_length(draft.snap_aperture);
        let extras = SnapExtras {
            // What rests acquired: ends' extensions and edges' directions (§2).
            extensions: tracking.extensions(),
            parallels: tracking.parallels(),
            // The object being drawn, with `snap.self` (§3).
            draft: path.filter(|_| draft.snap_self).into_iter().collect(),
            grid: draft
                .snap_grid
                .iter()
                .all(|&g| g > 0.0)
                .then_some(draft.snap_grid),
            grid_frame: draft.ucs,
            layers,
        };
        Some((from, tol, extras))
    }

    /// After the snap for the cursor at `at`: object tracking and the snap
    /// additions' rests follow it (docs/adr/0085, 0163 §2), as the desktop's
    /// pointer does. `draft` is the one the snap was taken with (a one-shot
    /// snap's kinds); Paralel rests on the straight edge under the cursor
    /// when no point is snapped there.
    pub fn follow(
        &self,
        tracking: &mut ObjectTracking,
        spatial: &Spatial,
        at: Vec2,
        view: &dyn View,
        draft: &Draft,
        snap: Option<&SnapHit>,
    ) {
        let aids = if self.tracks() {
            draft.aids(screen_scale(view.world_length(1.0)))
        } else {
            Aids::default()
        };
        let edge = (aids.parallel && snap.is_none_or(|s| s.kind == SnapKind::Nearest))
            .then(|| spatial.direction_at(at, view.world_length(draft.snap_aperture)))
            .flatten();
        tracking.update(
            aids,
            snap,
            at,
            self.snap_from(),
            draft.polar,
            view.world_length(TRACK_PX),
            edge,
        );
    }

    pub fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.prime(cx);
        self.cursor = Some(p.world);
        match &mut self.tool {
            Some(tool) => tool.pointer_move(p, cx),
            None => self.select.pointer_move(p, cx),
        }
        // Akış leaves corners as the cursor moves: the locks follow them too.
        self.follow_locks(cx);
    }

    /// The left button went down on the drawing.
    pub fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.prime(cx);
        if let Some(pick) = self.lock_pick {
            self.pick_pressed = true;
            self.pick_edge_now(pick, p, cx);
            return;
        }
        // Geçici izleme noktası: the press is a tracking point, not a corner (docs/adr/0270 §3).
        if self.track_wait {
            self.pick_pressed = true;
            self.set_track_point(p.world, cx);
            return;
        }
        // Referans noktası and Yapım kipi: the press is the reference, not a corner (§5).
        if self.takes_reference() {
            self.pick_pressed = true;
            self.set_reference(p.world, cx);
            return;
        }
        let depth = self.parents.len();
        // A click on a temporary dimension's square switches its reference or fixed end (docs/adr/0728 §2).
        if self.tool.is_none() && !p.shift && self.select.switch_at(p.screen, cx) {
            self.pick_pressed = true;
            return;
        }
        // A click on a temporary dimension's number opens its text field (docs/adr/0701).
        if self.tool.is_none()
            && !p.shift
            && let Some(field) = self.select.temporary_at(p.screen, cx)
        {
            self.run(field);
            self.activate(cx);
            self.pick_pressed = true;
            return;
        }
        let before = self.snap_from();
        let given = self
            .asks_point()
            .then(|| crate::points::constrain(before, p, cx).0);
        match &mut self.tool {
            Some(tool) => tool.pointer_down(p, cx),
            None => self.select.pointer_down(p, cx),
        }
        if given.is_some() {
            self.note_point(before, given);
        }
        self.settle(cx);
        // The press that ended a tool run over a command (Pencere yakınlaştır's
        // second corner): its release is that tool's, not the command's (docs/adr/0283).
        if self.parents.len() < depth {
            self.pick_pressed = true;
        }
    }

    /// The left button came up (on the drawing, or wherever a press on it ended).
    pub fn pointer_up(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.prime(cx);
        // The release of the press that picked a lock's edge is the pick's.
        if std::mem::take(&mut self.pick_pressed) {
            return;
        }
        match &mut self.tool {
            Some(tool) => tool.pointer_up(p, cx),
            None => self.select.pointer_up(p, cx),
        }
        self.settle(cx);
    }

    /// The point the locks are measured from (docs/adr/0166 §1): the running
    /// command's last point, or where a grip being moved was; none when no
    /// point is expected after another.
    pub fn lock_reference(&self) -> Option<Vec2> {
        match &self.tool {
            Some(_) => self.reference.or_else(|| self.snap_from()),
            None if self.select.grip_active() => self.select.snap_from(),
            None => None,
        }
    }

    /// The unit direction the object being drawn travels at its last point:
    /// Sapma turns from it (docs/adr/0166 §1).
    pub fn travel(&self) -> Option<Vec2> {
        self.tool.as_ref().and_then(|t| t.travel())
    }

    /// Locks the next point's length (metres) at the lock reference, said
    /// on the command line; false (and why) without a reference.
    pub fn lock_length(&self, metres: f64, cx: &mut Context<'_>) -> bool {
        let Some(at) = self.lock_reference() else {
            cx.say(Level::Warn, NO_LOCK_REFERENCE.to_owned());
            return false;
        };
        cx.locks.lock_length(metres, at);
        self.say_locks(cx);
        true
    }

    /// Locks the next point's east or north coordinate (metres in the drawing's UCS, docs/adr/0267 §1) at the
    /// lock reference; false (and why) without one.
    pub fn lock_coordinate(&self, north: bool, metres: f64, cx: &mut Context<'_>) -> bool {
        let Some(at) = self.lock_reference() else {
            cx.say(Level::Warn, NO_LOCK_REFERENCE.to_owned());
            return false;
        };
        self.prime(cx);
        cx.locks.lock_coordinate(north, metres, at);
        self.say_locks(cx);
        true
    }

    /// Locks the next point's direction at the lock reference; a deflection
    /// needs an edge to turn from. False (and why) when it cannot.
    pub fn lock_toward(&self, toward: Toward, cx: &mut Context<'_>) -> bool {
        let Some(at) = self.lock_reference() else {
            cx.say(Level::Warn, NO_LOCK_REFERENCE.to_owned());
            return false;
        };
        if matches!(toward, Toward::Deflection(_)) && self.travel().is_none() {
            cx.say(Level::Warn, NO_TRAVEL.to_owned());
            return false;
        }
        self.prime(cx);
        cx.locks.lock_toward(toward, at);
        self.say_locks(cx);
        true
    }

    /// Grip `index` of `slot` turns hot (the grip menu's Esnet, docs/adr/0279); false while a
    /// command runs.
    pub fn heat_grip(
        &mut self,
        slot: kentos_domain::Slot,
        index: usize,
        origin: Vec2,
        cx: &mut Context<'_>,
    ) -> bool {
        if self.tool.is_some() {
            return false;
        }
        self.select.heat(slot, index, origin, cx);
        cx.say(
            Level::Info,
            "Esnet: tutamacın yeni yerini tıklayın ya da yazın (Esc vazgeçer).".to_owned(),
        );
        true
    }

    /// A point computed elsewhere (the locks' Enter in the value field,
    /// docs/adr/0166 §6), given to the running tool as if clicked, or to a
    /// grip being moved; false when the step takes none.
    pub fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.prime(cx);
        let taken = match &mut self.tool {
            Some(tool) => tool.accepts_points() && tool.accept_point(p, cx),
            None => self.select.accept_point(p, cx),
        };
        if taken {
            self.last_point = Some(p);
        } else {
            cx.say(Level::Warn, NO_POINT_NOW.to_owned());
        }
        self.settle(cx);
        taken
    }

    /// Kalıcı on or off for the running command (docs/adr/0166 §1).
    pub fn keep_locks(&self, keep: bool, cx: &mut Context<'_>) {
        cx.locks.keep = keep;
        cx.say(
            Level::Info,
            if keep {
                "Kilitler kalıcı: sonraki noktalarda da durur."
            } else {
                "Kilitler tek seferlik: nokta konunca kalkar."
            }
            .to_owned(),
        );
    }

    /// Kilitleri kaldır.
    pub fn clear_locks(&self, cx: &mut Context<'_>) {
        if cx.locks.any() {
            cx.locks.clear();
            cx.say(Level::Info, LOCKS_GONE.to_owned());
        }
    }

    /// What is locked now, on the command line: “Kilit: Uzunluk 12.500 m · Açı 45.0000°.”
    fn say_locks(&self, cx: &mut Context<'_>) {
        let words = cx.locks.words(&cx.format());
        cx.say(Level::Info, format!("Kilit: {}.", words.join(" · ")));
    }

    /// After an event: the locks follow the reference (one-shot ones go when
    /// a point was placed); with no command and no grip, nothing is locked.
    fn follow_locks(&mut self, cx: &mut Context<'_>) {
        if self.tool.is_none() && !self.select.grip_active() {
            cx.locks.reset();
            return;
        }
        // A one-shot reference is done once the tool's own last point moved:
        // a corner was placed from it, or taken back (docs/adr/0166 §5).
        if self.reference.is_some()
            && !self.takes_reference()
            && self.snap_from() != self.reference_from
        {
            self.reference = None;
        }
        self.prime(cx);
        cx.locks.follow(self.lock_reference());
    }

    /// The selection box being drawn: the select tool's while no command
    /// runs, a modify tool's while it picks its objects.
    pub fn select_box(&self) -> Option<SelectBox> {
        match &self.tool {
            Some(tool) => tool.select_box(),
            None => self.select.select_box(),
        }
    }

    /// Typed text for the running tool; false when it does not understand it
    /// or no tool runs.
    /// A text field's answer for the running tool (Yazı).
    pub fn text_typed(&mut self, text: Option<&str>, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.text_typed(text, cx);
        }
        self.settle(cx);
    }

    /// What the running tool's text field holds as it is typed.
    pub fn text_draft(&mut self, text: &str, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.text_draft(text, cx);
        }
    }

    /// The paragraph editor's answer for the running tool (Çok satırlı yazı, docs/adr/0182 §4).
    pub fn paragraph_typed(
        &mut self,
        typed: Option<(
            &str,
            &[kentos_commands::TextRun],
            Option<&kentos_commands::ParagraphLayout>,
        )>,
        cx: &mut Context<'_>,
    ) {
        if let Some(tool) = self.tool.as_mut() {
            tool.paragraph_typed(typed, cx);
        }
        self.settle(cx);
    }

    /// The values window's answer for the running tool (Blok ekle).
    pub fn values_given(
        &mut self,
        values: Option<&std::collections::BTreeMap<String, String>>,
        cx: &mut Context<'_>,
    ) {
        if let Some(tool) = self.tool.as_mut() {
            tool.values_given(values, cx);
        }
        self.settle(cx);
    }

    pub fn previews_input(&self) -> bool {
        self.tool.as_ref().is_some_and(|t| t.previews_input())
    }

    pub fn preview_input(&mut self, text: Option<&str>, cx: &Context<'_>) -> crate::InputPreview {
        self.tool
            .as_mut()
            .map_or(crate::InputPreview::Off, |t| t.preview_input(text, cx))
    }

    pub fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        // #ad: a point's place by its name (docs/adr/0152 §4).
        if let Some(name) = point_name(text) {
            self.named_point(name, cx);
            self.settle(cx);
            return true;
        }
        // `<45`: the next point's direction locked at that angle (docs/adr/0166 §6).
        if let Some(LockText::Angle(a)) = parse_lock_text(text)
            && (self.tool.is_some() || self.select.grip_active())
            && !self.tool.as_ref().is_some_and(|t| t.takes_angle())
        {
            self.lock_toward(Toward::Angle(a), cx);
            return true;
        }
        self.prime(cx);
        // Geçici izleme noktası: a typed point is the tracking point (docs/adr/0270 §3).
        if self.track_wait
            && let Some(p) = cx.typed_point(text, self.lock_reference(), self.cursor)
        {
            self.set_track_point(p, cx);
            return true;
        }
        // Referans noktası and Yapım kipi: a typed point is the reference (§5).
        if self.takes_reference()
            && let Some(p) = cx.typed_point(text, self.lock_reference(), self.cursor)
        {
            self.set_reference(p, cx);
            return true;
        }
        // An option by its name in full (docs/adr/0281): “kopya” is K. A tool taking words (a style's
        // name) reads the text first.
        let words = self.takes_words();
        // An option by its standard word, short or in full: “c”, “close” (docs/adr/9505 §3).
        if !words
            && (self.tool.is_some() || self.select.grip_active())
            && let Some(key) = self.prompt().option_for_standard(text).map(|o| o.key)
        {
            return self.send_option(key, cx);
        }
        if !words && let Some(taken) = self.option_word(text, false, cx) {
            return taken;
        }
        let before = self.snap_from();
        cx.locks.typed.set(None);
        let taken = match self.tool.as_mut() {
            Some(tool) => tool.input(text, cx),
            // A typed point places a grip being moved.
            None => self.select.input(text, cx),
        };
        if taken && let Some(p) = cx.locks.typed.take() {
            self.note_point(before, Some(p));
        }
        self.settle(cx);
        if taken {
            return true;
        }
        // Then the start of one option's name (“kop”); a start several fit is said with them.
        self.option_word(text, true, cx).unwrap_or(false)
    }

    /// The running command's (or a hot grip's) option a typed word names, sent as its key: Enter's
    /// confirms, Esc's cancels. `None` when the word names none.
    fn option_word(&mut self, text: &str, starts: bool, cx: &mut Context<'_>) -> Option<bool> {
        if !self.takes_text() {
            return None;
        }
        let prompt = self.prompt();
        let key = match prompt.option_for_word(text, starts) {
            Ok(Some(o)) => o.key,
            Ok(None) => return None,
            Err(labels) => {
                cx.say(
                    Level::Warn,
                    format!(
                        "“{}” birden çok seçeneğin başı: {}. Seçeneğin adını tam yazın ya da harfine basın.",
                        text.trim(),
                        labels.join(", ")
                    ),
                );
                return Some(true);
            }
        };
        // The word is the key itself (a one-letter key typed as a word is the tool's).
        if fold_tr(text.trim()) == fold_tr(key) {
            return None;
        }
        Some(self.send_option(key, cx))
    }

    /// The running command's (or a hot grip's) option chosen by its own key: Enter's confirms, Esc's cancels.
    fn send_option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        match key {
            "Enter" => {
                self.confirm(cx);
                true
            }
            "Esc" => self.cancel(cx),
            key => {
                let taken = match self.tool.as_mut() {
                    Some(tool) => tool.input(key, cx),
                    None => self.select.input(key, cx),
                };
                self.settle(cx);
                taken
            }
        }
    }

    /// `#ad` typed where a point is asked
    /// (docs/adr/0152 §4): the place of the point named so, given to the running
    /// tool as if clicked (as the point calculator gives one), or to a grip
    /// being moved. The name is matched with the points' labels, the spaces
    /// round them dropped; hidden layers count too: a name is an identity.
    /// Why no point was taken is said.
    fn named_point(&mut self, name: &str, cx: &mut Context<'_>) {
        let line = match named_point_at(cx.doc, name) {
            Err(line) => line,
            Ok(p) => {
                // A tool that takes computed points.
                let taken = match &mut self.tool {
                    Some(tool) => tool.accepts_points() && tool.accept_point(p, cx),
                    None => self.select.accept_point(p, cx),
                };
                if taken {
                    self.last_point = Some(p);
                    return;
                }
                format!("#{name}: bu adımda nokta istenmiyor.")
            }
        };
        cx.say(Level::Warn, line);
    }

    /// The file the running tool asked for (Metin dosyası yerleştir): its
    /// name and bytes, or none (the picker cancelled).
    pub fn file_given(&mut self, file: Option<(&str, &[u8])>, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.file_given(file, cx);
        }
        self.settle(cx);
    }
    /// The object Bilgi's card went to among the click's hits: the tool rings it.
    pub fn info_shown(&mut self, slot: kentos_domain::Slot, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.info_shown(slot, cx);
        }
        self.settle(cx);
    }

    /// The picture the running tool asked for (Resim ekle, docs/adr/0192 §5).
    pub fn image_given(&mut self, file: Option<crate::tool::ImageFile>, cx: &mut Context<'_>) {
        if let Some(tool) = self.tool.as_mut() {
            tool.image_given(file, cx);
        }
        self.settle(cx);
    }

    pub fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let taken = self
            .tool
            .as_mut()
            .is_some_and(|tool| tool.configure(key, value, cx));
        self.settle(cx);
        taken
    }

    /// One of the values of the running tool's option `key` chosen, as
    /// typing the key and then `typed`; false when this step takes none.
    pub fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        let taken = self
            .tool
            .as_mut()
            .is_some_and(|tool| tool.choose_option(key, typed, cx));
        self.settle(cx);
        taken
    }

    /// A tool that finished with that call leaves: the web's modify tools
    /// call `ctx.tools.exit()` once their transform is written. One run over
    /// a suspended command hands it its point, and the command may finish
    /// with that point in turn.
    fn settle(&mut self, cx: &mut Context<'_>) {
        while self.tool.as_ref().is_some_and(|t| t.finished()) {
            if !self.parents.is_empty() {
                let point = self.tool.as_ref().and_then(|t| t.computed());
                self.unnest(point, cx);
            } else {
                self.end_tool(cx);
            }
        }
        if self.tool.is_none() {
            self.select.see_temporary(cx);
        }
        self.follow_locks(cx);
        self.see_layer(cx);
    }

    /// Enter, Space or a quick right click while a tool runs: it commits what
    /// it has, or leaves when it has nothing.
    pub fn confirm(&mut self, cx: &mut Context<'_>) {
        self.prime(cx);
        // A transparent tool that takes no confirm ends with it (docs/adr/0283).
        if self.over_transparent() && self.tool.as_ref().is_some_and(|t| !t.confirms()) {
            self.unnest(None, cx);
            self.follow_locks(cx);
            return;
        }
        match &mut self.tool {
            Some(tool) => {
                if tool.confirm(cx) == Flow::Exit {
                    if !self.parents.is_empty() {
                        let point = self.tool.as_ref().and_then(|t| t.computed());
                        self.unnest(point, cx);
                        self.settle(cx);
                    } else {
                        self.end_tool(cx);
                    }
                }
            }
            None => {
                self.select.confirm(cx);
            }
        }
        self.follow_locks(cx);
    }

    /// The card's answer wrote what the running tool's write asked (docs/adr/9407 decision 17): the tool goes on as
    /// after its own write, or ends as its confirm would.
    pub fn answered(&mut self, cx: &mut Context<'_>) {
        if self
            .tool
            .as_mut()
            .is_some_and(|t| t.answered(cx) == Flow::Exit)
        {
            if self.parents.is_empty() {
                self.end_tool(cx);
            } else {
                self.unnest(None, cx);
                self.settle(cx);
            }
        }
        self.follow_locks(cx);
    }

    /// Ctrl+Z while a tool runs: its newest step goes first. False when it
    /// had none (or no tool runs): the drawing is undone then (ADR 0018).
    pub fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        match &mut self.tool {
            Some(tool) => tool.undo_step(cx),
            None => self.select.undo_step(cx),
        }
    }

    /// Where the selected opening's temporary dimensions show their numbers, while no tool runs (docs/adr/0701).
    pub fn temporary_numbers(&self) -> Vec<Vec2> {
        if self.tool.is_some() {
            return Vec::new();
        }
        self.select.temporary_numbers()
    }

    /// Where the selected wall's length number stands, while no tool runs (docs/adr/0728 §3).
    pub fn temporary_length(&self) -> Option<Vec2> {
        if self.tool.is_some() {
            return None;
        }
        self.select.temporary_length()
    }

    /// Where the temporary dimensions' squares stand, those that switch a reference or a fixed end (docs/adr/0728).
    pub fn temporary_squares(&self) -> Vec<Vec2> {
        if self.tool.is_some() {
            return Vec::new();
        }
        self.select.temporary_squares()
    }

    /// Where the temporary dimensions' padlocks stand, while no tool runs (docs/adr/0770 §3).
    pub fn temporary_locks(&self) -> Vec<Vec2> {
        if self.tool.is_some() {
            return Vec::new();
        }
        self.select.temporary_locks()
    }

    /// Where the temporary dimensions' + stand, those that write a permanent dimension, while no tool runs
    /// (docs/adr/8019).
    pub fn temporary_permanents(&self) -> Vec<Vec2> {
        if self.tool.is_some() {
            return Vec::new();
        }
        self.select.temporary_permanents()
    }

    /// What to draw over the drawing while a tool runs, or a grip moves.
    pub fn preview(&self, format: &Format) -> Option<Preview> {
        let top = match &self.tool {
            Some(tool) => Some(tool.preview(format)),
            None => self.select.preview(format),
        };
        // Under a transparent tool the command's draft waits, drawn as it was (docs/adr/0283).
        match self.parents.last() {
            Some(Nest {
                below: Suspended::Tool(tool),
                over: Over::Transparent,
                ..
            }) => Some(with_waiting(top.unwrap_or_default(), tool.preview(format))),
            _ => top,
        }
    }
}

/// The transparent tool's preview over the suspended command's draft: the
/// draft's lines, areas and ghosts as they were, without its tag, markers
/// and tracking ray, which speak for the pointer the transparent tool has now.
fn with_waiting(mut top: Preview, below: Preview) -> Preview {
    let mut strokes = Vec::new();
    if below.path.len() > 1 {
        strokes.push(crate::tool::Stroke::solid(below.path, false));
    }
    if let Some(ring) = below.ring {
        strokes.push(crate::tool::Stroke::solid(ring, true));
    }
    strokes.extend(below.strokes);
    strokes.append(&mut top.strokes);
    top.strokes = strokes;
    let mut guides = below.guides;
    guides.append(&mut top.guides);
    top.guides = guides;
    let mut areas = below.areas;
    areas.append(&mut top.areas);
    top.areas = areas;
    let mut marks = below.marks;
    marks.append(&mut top.marks);
    top.marks = marks;
    let mut hatch = below.hatch;
    hatch.append(&mut top.hatch);
    top.hatch = hatch;
    let mut texts = below.texts;
    texts.append(&mut top.texts);
    top.texts = texts;
    let mut cells = below.cells;
    cells.append(&mut top.cells);
    top.cells = cells;
    top
}
