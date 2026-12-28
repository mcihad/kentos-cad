//! How objects are picked with the pointer and the command line, one set of rules for the pointer without a command
//! and for every step that asks for objects (docs/adr/9506):
//!
//! - without a command a click selects the object alone, Shift adds it or takes it out, and a click on empty space lets
//!   the selection go: nothing follows the pointer once the button is up;
//! - a command's step collects: every pick is added, Shift takes out, and a click on empty space is a box's first
//!   corner and the next click its second;
//! - a press on empty space dragged past 4 px draws a box, which ends where the button comes up;
//! - typed letters start a box, a fence or a polygon, bring the last object, the previous selection or every object,
//!   turn to taking out and back, and give the last pick back;
//! - picks without a command can be made to add too (`drafting.pickAdd`), and a region can be drawn by two clicks
//!   everywhere or by a lasso, which Boşluk turns from what it touches to what it holds to what its path crosses
//!   (`drafting.pickDrag`).
//!
//! [`Picker`] knows the gestures only. Whoever owns it says what a click means and what the set is; [`Set`] is the
//! set of a command's step, with its answers and its undo.

use kentos_commands::groups::same_group_name;
use kentos_commands::{PolygonSelectMode, SelectRegion};
use kentos_domain::Slot;
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::store::polygon::ring_problem;
use kentos_geometry_core::tools::lasso::simple_ring;
use kentos_num::hypot;

use crate::Vec2;
use crate::log::Level;
use crate::points::SAME;
use crate::prompt::{Prompt, fold_tr};
use crate::select::SelectBox;
use crate::selectable;
use crate::tool::{
    Area, Context, Cursor, Marker, MarkerShape, PickDrag, Pointer, Preview, Stroke, Tone,
};

/// How far the pointer must move with the button down to draw a region, logical pixels.
pub const DRAG_THRESHOLD: f64 = 4.0;
/// How far the pointer must move for the lasso's next corner, logical pixels.
const LASSO_STEP: f64 = 3.0;
/// The most corners a lasso keeps: past them its last one follows the pointer.
const LASSO_POINTS: usize = 2000;
/// A drawn region's dash and gap, logical pixels.
const DASH: [f32; 2] = [5.0, 4.0];
/// A fence's dash and gap, logical pixels.
const FENCE_DASH: [f32; 2] = [7.0, 4.0];

/// What a drawn outline takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Pencere: the objects wholly inside.
    Window,
    /// Kesen: inside or touching.
    Crossing,
    /// Çit: what the path crosses.
    Fence,
}

/// A press on the drawing that is not decided yet: a click, or the start of a lasso.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Press {
    screen: [f64; 2],
    world: Vec2,
    /// It went down on an object and moved: it stays that object's click.
    held: bool,
}

/// A region being drawn.
#[derive(Clone, Debug, PartialEq)]
enum Drawn {
    /// A box asked for by its letter: its first corner is next.
    Corner(Reach),
    /// The box from its first corner to the pointer; `reach` when a letter chose it, else its direction does.
    /// `screen` is where the view last showed the corner; `held` is one drawn by dragging, which ends with the button.
    Box {
        from: Vec2,
        screen: [f64; 2],
        reach: Option<Reach>,
        held: bool,
    },
    /// A lasso, drawn with the button down.
    Lasso { path: Vec<Vec2>, reach: Reach },
    /// A fence or a polygon, corner by corner.
    Path { pts: Vec<Vec2>, reach: Reach },
    /// Grup: a group's name is next.
    Group,
}

/// What a pointer event or a typed point ended.
#[derive(Clone, Debug, PartialEq)]
pub enum Picked {
    /// Nothing yet.
    Nothing,
    /// A click on the drawing: the owner looks what is under it, and calls [`Picker::open`] when nothing is.
    Click(Vec2),
    /// A region: the owner asks which objects are in it.
    Region(SelectRegion),
    /// The objects of the group named.
    Group(Vec<Slot>),
    /// A region with nothing in it (a lasso with no area).
    Empty,
}

/// What a typed text did.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// It is not one of the picking's words.
    Unknown,
    /// It changed what is being drawn.
    Taken,
    /// It ended a region.
    Ended(Picked),
    /// A word about the set, for [`Set::word`].
    Word(Word),
}

/// The words about the set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Last,
    Previous,
    All,
    Remove,
    Add,
    Undo,
    Help,
}

/// The picking gesture in progress.
#[derive(Clone, Debug, Default)]
pub struct Picker {
    press: Option<Press>,
    drawn: Option<Drawn>,
    /// Where the pointer last was: the box's other corner, the next one of a path.
    at: Option<([f64; 2], Vec2)>,
    /// The press ended a region or gave it a corner: its release ends one only when it moved from here.
    down: Option<[f64; 2]>,
}

impl Picker {
    /// Whether a region is being drawn: Esc drops it, typed points and its letters are its own.
    pub fn drawing(&self) -> bool {
        self.drawn.is_some()
    }

    /// Whether the pointer or a region is busy: nothing is hovered then.
    pub fn busy(&self) -> bool {
        self.press.is_some() || self.drawn.is_some()
    }

    /// Forgets the gesture.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The pointer's capture was lost: what the button held goes; a box or a path given by clicks stays.
    pub fn release(&mut self) {
        self.press = None;
        self.down = None;
        if matches!(
            self.drawn,
            Some(Drawn::Lasso { .. } | Drawn::Box { held: true, .. })
        ) {
            self.drawn = None;
        }
    }

    /// The crosshair for a region's corners, else the pick box.
    pub fn cursor(&self) -> Cursor {
        if self.drawing() && !matches!(self.drawn, Some(Drawn::Group)) {
            Cursor::Cross
        } else {
            Cursor::Pick
        }
    }

    /// The button went down.
    pub fn down(&mut self, p: &Pointer, cx: &Context<'_>) -> Picked {
        self.at = Some((p.screen, p.raw));
        match &mut self.drawn {
            Some(Drawn::Corner(reach)) => {
                self.drawn = Some(Drawn::Box {
                    from: p.raw,
                    screen: p.screen,
                    reach: Some(*reach),
                    held: false,
                });
                self.down = Some(p.screen);
                Picked::Nothing
            }
            Some(Drawn::Box { from, reach, .. }) => {
                let region = box_region(*from, p.raw, *reach, cx);
                self.drawn = None;
                Picked::Region(region)
            }
            Some(Drawn::Path { pts, .. }) => {
                add_corner(pts, p.raw);
                Picked::Nothing
            }
            Some(Drawn::Lasso { .. } | Drawn::Group) | None => {
                self.drawn = None;
                self.press = Some(Press {
                    screen: p.screen,
                    world: p.raw,
                    held: false,
                });
                Picked::Nothing
            }
        }
    }

    /// The pointer moved.
    pub fn moved(&mut self, p: &Pointer, cx: &Context<'_>) {
        self.at = Some((p.screen, p.raw));
        if let Some(Drawn::Lasso { path, .. }) = &mut self.drawn {
            let far = path.last().is_none_or(|q| {
                let s = cx.view.to_screen(*q);
                hypot(p.screen[0] - s[0], p.screen[1] - s[1]) >= LASSO_STEP
            });
            if far && path.len() < LASSO_POINTS {
                path.push(p.raw);
            }
            return;
        }
        // A corner stays on the drawing through a pan or a zoom (docs/adr/0277).
        if let Some(Drawn::Box { from, screen, .. }) = &mut self.drawn {
            *screen = cx.view.to_screen(*from);
        }
        let Some(press) = self.press.as_mut().filter(|press| !press.held) else {
            return;
        };
        press.screen = cx.view.to_screen(press.world);
        let dx = p.screen[0] - press.screen[0];
        if hypot(dx, p.screen[1] - press.screen[1]) <= DRAG_THRESHOLD {
            return;
        }
        if on_object(press.world, cx) {
            press.held = true;
            return;
        }
        let from = press.world;
        let screen = press.screen;
        self.press = None;
        // By two clicks only, the drag's start is the first corner and its end is not the second.
        let held = cx.draft.pick_drag != PickDrag::Clicks;
        self.down = held.then_some(screen);
        self.drawn = Some(match cx.draft.pick_drag {
            PickDrag::Window | PickDrag::Clicks => Drawn::Box {
                from,
                screen,
                reach: None,
                held,
            },
            PickDrag::Lasso | PickDrag::Both => Drawn::Lasso {
                path: vec![from, p.raw],
                reach: if dx < 0.0 {
                    Reach::Crossing
                } else {
                    Reach::Window
                },
            },
        });
    }

    /// The button came up.
    pub fn up(&mut self, p: &Pointer, cx: &Context<'_>) -> Picked {
        self.at = Some((p.screen, p.raw));
        let down = self.down.take();
        if let Some(press) = self.press.take() {
            return Picked::Click(if press.held { press.world } else { p.raw });
        }
        match &mut self.drawn {
            Some(Drawn::Lasso { path, reach }) => {
                add_corner(path, p.raw);
                let picked = lasso_region(path, *reach, cx);
                self.drawn = None;
                picked
            }
            // A box drawn with the button down ends where it comes up.
            Some(Drawn::Box {
                from, reach, held, ..
            }) => {
                let far = down.is_some_and(|d| {
                    hypot(p.screen[0] - d[0], p.screen[1] - d[1]) > DRAG_THRESHOLD
                });
                if !far {
                    // Brought back to where it began, a dragged one is given up; it never stays open.
                    if *held {
                        self.drawn = None;
                    }
                    return Picked::Nothing;
                }
                let region = box_region(*from, p.raw, *reach, cx);
                self.drawn = None;
                Picked::Region(region)
            }
            _ => Picked::Nothing,
        }
    }

    /// The click at `at` took nothing: on empty space it is a box's first corner, unless the settings draw regions by
    /// dragging only. On an object that was refused (the selection filter, Otomatik seçim off, a field's kinds) none
    /// opens: the next click is meant for another object. Whether a box is open now.
    pub fn open(&mut self, at: Vec2, cx: &Context<'_>) -> bool {
        if cx.draft.pick_drag == PickDrag::Lasso || selectable::on_any(cx, at) {
            return false;
        }
        self.drawn = Some(Drawn::Box {
            from: at,
            screen: cx.view.to_screen(at),
            reach: None,
            held: false,
        });
        true
    }

    /// Enter, Space or a quick right click while a region is drawn: a lasso takes its next reach, a path ends, a box
    /// is dropped. `None` when nothing is being drawn.
    pub fn confirm(&mut self, cx: &mut Context<'_>) -> Option<Picked> {
        match self.drawn.as_mut()? {
            Drawn::Lasso { reach, .. } => {
                *reach = match *reach {
                    Reach::Window => Reach::Fence,
                    Reach::Fence => Reach::Crossing,
                    Reach::Crossing => Reach::Window,
                };
                Some(Picked::Nothing)
            }
            Drawn::Path { pts, reach } => {
                if pts.is_empty() {
                    self.drawn = None;
                    return Some(Picked::Nothing);
                }
                let region = match *reach {
                    Reach::Fence => {
                        if pts.len() < 2 {
                            cx.say(
                                Level::Warn,
                                "Çit için en az iki nokta gerekir; ikinci noktayı gösterin.",
                            );
                            return Some(Picked::Nothing);
                        }
                        fence(pts, cx)
                    }
                    reach => {
                        if let Some(problem) = ring_problem(pts) {
                            cx.say(Level::Warn, problem);
                            return Some(Picked::Nothing);
                        }
                        polygon(pts, reach)
                    }
                };
                self.drawn = None;
                Some(Picked::Region(region))
            }
            Drawn::Box { .. } | Drawn::Corner(_) | Drawn::Group => {
                self.drawn = None;
                Some(Picked::Nothing)
            }
        }
    }

    /// Esc: drops the region being drawn; whether there was one.
    pub fn cancel(&mut self) -> bool {
        let drawing = self.drawn.is_some();
        self.reset();
        drawing
    }

    /// Ctrl+Z while a region is drawn: the path's last corner, else the region. Whether there was one.
    pub fn undo(&mut self) -> bool {
        match &mut self.drawn {
            Some(Drawn::Path { pts, .. }) if !pts.is_empty() => {
                pts.pop();
                true
            }
            Some(Drawn::Lasso { .. }) | None => false,
            Some(_) => {
                self.drawn = None;
                true
            }
        }
    }

    /// The letters and points a region takes while it is drawn: a box turns into a fence or a polygon from its first
    /// corner, a path takes its last corner back, a typed point is the next corner.
    pub fn typed_corner(&mut self, text: &str, cx: &mut Context<'_>) -> Said {
        if matches!(self.drawn, Some(Drawn::Group)) {
            return self.typed_group(text.trim(), cx);
        }
        let word = fold_tr(text.trim());
        if let Some(Drawn::Box { from, .. }) = &self.drawn
            && let Some(reach) = path_word(&word)
        {
            self.drawn = Some(Drawn::Path {
                pts: vec![*from],
                reach,
            });
            return Said::Taken;
        }
        if let Some(Drawn::Path { pts, .. }) = &mut self.drawn
            && matches!(word.as_str(), "U" | "G" | "UNDO" | "GERI")
        {
            pts.pop();
            return Said::Taken;
        }
        let cursor = self.at.map(|(_, w)| w);
        match &mut self.drawn {
            Some(Drawn::Corner(reach)) => {
                let reach = Some(*reach);
                match cx.typed_point(text, None, cursor) {
                    Some(from) => {
                        self.drawn = Some(Drawn::Box {
                            from,
                            screen: cx.view.to_screen(from),
                            reach,
                            held: false,
                        });
                        Said::Taken
                    }
                    None => Said::Unknown,
                }
            }
            Some(Drawn::Box { from, reach, .. }) => match cx.typed_point(text, Some(*from), cursor)
            {
                Some(to) => {
                    let region = box_region(*from, to, *reach, cx);
                    self.drawn = None;
                    Said::Ended(Picked::Region(region))
                }
                None => Said::Unknown,
            },
            Some(Drawn::Path { pts, .. }) => {
                match cx.typed_point(text, pts.last().copied(), cursor) {
                    Some(p) => {
                        add_corner(pts, p);
                        Said::Taken
                    }
                    None => Said::Unknown,
                }
            }
            Some(Drawn::Lasso { .. } | Drawn::Group) | None => Said::Unknown,
        }
    }

    /// A group's name: its objects, whether or not a click on one of them picks them all.
    fn typed_group(&mut self, name: &str, cx: &mut Context<'_>) -> Said {
        let found = cx
            .doc
            .groups()
            .iter()
            .find(|g| same_group_name(&g.name, name))
            .map(|g| {
                g.members
                    .iter()
                    .filter_map(|m| cx.doc.object_of(m))
                    .collect()
            });
        match found {
            Some(ids) => {
                self.drawn = None;
                Said::Ended(Picked::Group(ids))
            }
            None => {
                cx.say(
                    Level::Warn,
                    format!(
                        "“{name}” adlı grup çizimde yok. Grubun adını yazın ya da Esc ile vazgeçin."
                    ),
                );
                Said::Taken
            }
        }
    }

    /// The words of a step that asks for objects, in English letters or by their names.
    pub fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Said {
        if self.drawing() {
            return self.typed_corner(text, cx);
        }
        let word = fold_tr(text.trim());
        if let Some(reach) = path_word(&word) {
            self.drawn = Some(Drawn::Path {
                pts: Vec::new(),
                reach,
            });
            return Said::Taken;
        }
        if matches!(word.as_str(), "G" | "GROUP" | "GRUP") {
            if cx.doc.groups().is_empty() {
                cx.say(Level::Info, "Çizimde nesne grubu yok.");
            } else {
                self.drawn = Some(Drawn::Group);
            }
            return Said::Taken;
        }
        let corner = match word.as_str() {
            "W" | "WINDOW" | "PENCERE" => Some(Reach::Window),
            "C" | "CROSSING" | "KESEN" => Some(Reach::Crossing),
            _ => None,
        };
        if let Some(reach) = corner {
            self.drawn = Some(Drawn::Corner(reach));
            return Said::Taken;
        }
        Said::Word(match word.as_str() {
            "L" | "LAST" | "SON" => Word::Last,
            "P" | "PREVIOUS" | "ONCEKI" => Word::Previous,
            "ALL" | "TUMU" => Word::All,
            "R" | "REMOVE" | "CIKAR" => Word::Remove,
            "A" | "ADD" | "EKLE" => Word::Add,
            "U" | "UNDO" | "GERI" => Word::Undo,
            "?" => Word::Help,
            _ => return Said::Unknown,
        })
    }

    /// What the region being drawn waits for, with its options; `None` when none is.
    pub fn prompt(&self, tool: Option<&'static str>) -> Option<Prompt> {
        let new = |step: &'static str| match tool {
            Some(tool) => Prompt::new(tool, step),
            None => Prompt::untitled(step),
        };
        Some(match self.drawn.as_ref()? {
            Drawn::Corner(_) => new("ilk köşeyi belirtin"),
            Drawn::Group => new("grubun adını yazın"),
            Drawn::Box { held: true, .. } => {
                new(if self.select_box().is_some_and(|b| b.crossing()) {
                    "kesen pencere: dokunduğu nesneler"
                } else {
                    "pencere: içinde kalanlar"
                })
            }
            Drawn::Box { reach: None, .. } => new("karşı köşeyi belirtin")
                .option("Çit", "F")
                .option("Pencere çokgeni", "WP")
                .option("Kesen çokgen", "CP"),
            Drawn::Box { .. } => new("karşı köşeyi belirtin"),
            Drawn::Lasso { reach, .. } => new(match reach {
                Reach::Window => "pencere kementi: içinde kalanlar",
                Reach::Crossing => "kesen kement: dokunduğu nesneler",
                Reach::Fence => "çit kementi: kestiği nesneler",
            })
            .note("Boşluk: sonraki tür"),
            Drawn::Path { pts, reach } => {
                let prompt = new(match (reach, pts.is_empty()) {
                    (Reach::Fence, true) => "çitin ilk noktasını belirtin",
                    (Reach::Fence, false) => "çitin sonraki noktasını belirtin",
                    (_, true) => "çokgenin ilk köşesini belirtin",
                    (_, false) => "çokgenin sonraki köşesini belirtin",
                });
                if pts.is_empty() {
                    prompt
                } else {
                    prompt.option("Geri", "U").option("Bitir", "Enter")
                }
            }
        })
    }

    /// The box from its first corner to the pointer.
    pub fn select_box(&self) -> Option<SelectBox> {
        let (
            Some(Drawn::Box {
                from,
                screen,
                reach,
                ..
            }),
            Some((to, world)),
        ) = (&self.drawn, self.at)
        else {
            return None;
        };
        Some(SelectBox {
            from: *screen,
            to,
            worlds: Some((*from, world)),
            crossing: reach.map(|r| r == Reach::Crossing),
        })
    }

    /// The lasso or the path so far.
    pub fn preview(&self) -> Preview {
        let mut out = Preview::default();
        let (mut line, reach, corners) = match &self.drawn {
            Some(Drawn::Lasso { path, reach }) => (path.clone(), *reach, false),
            Some(Drawn::Path { pts, reach }) if !pts.is_empty() => (pts.clone(), *reach, true),
            _ => return out,
        };
        if corners {
            out.markers = line
                .iter()
                .map(|&at| Marker {
                    at,
                    shape: MarkerShape::Ring(3.0),
                    tone: Tone::Accent,
                })
                .collect();
        }
        line.extend(self.at.map(|(_, w)| w));
        if line.len() < 2 {
            return out;
        }
        match reach {
            Reach::Fence => {
                out.strokes
                    .push(Stroke::dashed(line, false, FENCE_DASH).width(1.5));
            }
            reach => {
                // As the box's two looks: what holds is solid in the accent, what touches dashed in the snap colour.
                let (tone, dash) = match reach {
                    Reach::Crossing => (Tone::Snap, Some(DASH)),
                    _ => (Tone::Accent, None),
                };
                if line.len() >= 3 {
                    out.areas.push(Area {
                        rings: vec![line.clone()],
                        fill: 0.1,
                        width: 1.0,
                        dash,
                        fill_tone: tone,
                    });
                }
                out.strokes.push(Stroke {
                    tone,
                    dash,
                    ..Stroke::solid(line, true)
                });
            }
        }
        out
    }
}

/// A corner, unless it is on the last one.
fn add_corner(pts: &mut Vec<Vec2>, p: Vec2) {
    if pts.last().is_none_or(|q| dist(*q, p) > SAME) {
        pts.push(p);
    }
}

/// The word that starts a fence or a polygon.
fn path_word(word: &str) -> Option<Reach> {
    match word {
        "F" | "FENCE" | "CIT" => Some(Reach::Fence),
        "WP" | "WPOLYGON" | "PENCERE COKGENI" => Some(Reach::Window),
        "CP" | "CPOLYGON" | "KESEN COKGEN" => Some(Reach::Crossing),
        _ => None,
    }
}

/// Whether a press at `at` is on an object rather than in an area: it is that object's click, however far it goes.
fn on_object(at: Vec2, cx: &Context<'_>) -> bool {
    let tol = cx.pick_tolerance();
    cx.spatial.pick_edge(at, tol, |_| true).is_some()
        || cx
            .spatial
            .pick(at, tol)
            .and_then(|s| cx.doc.get(s))
            .is_some_and(|e| {
                matches!(
                    e.kind(),
                    "point" | "text" | "insert" | "wall" | "opening" | "tag"
                )
            })
}

/// The box between two corners as the view draws it; `reach` when a letter chose it, else right to left touches.
fn box_region(from: Vec2, to: Vec2, reach: Option<Reach>, cx: &Context<'_>) -> SelectRegion {
    let crossing = match reach {
        Some(reach) => reach == Reach::Crossing,
        // The box as it was drawn decides: one rule for the look and the query.
        None => cx.view.to_screen(to)[0] < cx.view.to_screen(from)[0],
    };
    selectable::box_region(cx, from, to, crossing)
}

fn fence(pts: &[Vec2], cx: &Context<'_>) -> SelectRegion {
    SelectRegion::Fence {
        points: pts.iter().copied().map(selectable::point).collect(),
        tolerance: cx.pick_tolerance(),
    }
}

fn polygon(pts: &[Vec2], reach: Reach) -> SelectRegion {
    SelectRegion::Polygon {
        points: pts.iter().copied().map(selectable::point).collect(),
        mode: if reach == Reach::Crossing {
            PolygonSelectMode::Crossing
        } else {
            PolygonSelectMode::Inside
        },
    }
}

/// What a lasso takes: its loop without the crossings the hand made; a stroke with no area holds nothing, and touches
/// what it crosses.
fn lasso_region(path: &[Vec2], reach: Reach, cx: &Context<'_>) -> Picked {
    if reach == Reach::Fence {
        return Picked::Region(fence(path, cx));
    }
    match (simple_ring(path), reach) {
        (Some(ring), _) => Picked::Region(polygon(&ring, reach)),
        (None, Reach::Crossing) => Picked::Region(fence(path, cx)),
        (None, _) => Picked::Empty,
    }
}

/// What a pick without a command does with what it found: it takes the selection's place, and nothing found lets the
/// selection go; Shift adds, and takes out the one object clicked that is selected already. With `drafting.pickAdd` it
/// joins the selection and Shift takes out. Whether the selection changed.
pub fn join(found: Vec<Slot>, shift: bool, cx: &mut Context<'_>) -> bool {
    let before = cx.selection.version();
    let add = cx.draft.pick_add;
    let own = found.iter().all(|s| cx.selection.contains(*s));
    if shift && (add || (found.len() == 1 && own)) {
        cx.selection.remove(&found);
    } else if !add && !shift {
        cx.selection.set(found);
    } else if !own {
        cx.selection.add(found);
    }
    cx.selection.version() != before
}

/// The object a click means among those it could: the most specific, and with Shift (or while taking out) the most
/// specific that is selected.
pub fn clicked(candidates: &[Slot], out: bool, cx: &Context<'_>) -> Option<Slot> {
    out.then(|| {
        candidates
            .iter()
            .copied()
            .find(|s| cx.selection.contains(*s))
    })
    .flatten()
    .or(candidates.first().copied())
}

/// The set of a step that asks for objects: what a pick does to it, what is answered, and its undo.
#[derive(Clone, Debug, Default)]
pub struct Set {
    /// Picks take objects out instead of adding them.
    pub removing: bool,
    /// The selection before each pick, for Geri.
    before: Vec<Vec<Slot>>,
}

impl Set {
    /// The object a click at `at` picks for the set ([`clicked`]); `inside`: the inside of a closed outline picks it.
    pub fn hit(&self, at: Vec2, shift: bool, inside: bool, cx: &mut Context<'_>) -> Option<Slot> {
        if !shift && !self.removing {
            return selectable::pick_at(cx, at, inside);
        }
        let candidates = selectable::candidates_at(cx, at, inside);
        clicked(&candidates, true, cx)
    }

    /// What a pick found joins the set, or with Shift leaves it, and is counted. Where Shift adds without a command
    /// (`drafting.pickAdd` off) it adds here too when nothing it found is in the set: the hand does not lose a pick.
    pub fn take(&mut self, found: Vec<Slot>, shift: bool, cx: &mut Context<'_>) {
        let n = found.len();
        if n == 0 {
            cx.say(Level::Info, "0 bulundu.");
            return;
        }
        let had: Vec<Slot> = cx.selection.ids().to_vec();
        let before = cx.selection.version();
        let known = found.iter().filter(|s| cx.selection.contains(**s)).count();
        let out = self.removing || (shift && (cx.draft.pick_add || known > 0));
        if out {
            cx.selection.remove(&found);
        } else if known < n {
            cx.selection.add(found);
        }
        if cx.selection.version() != before {
            self.before.push(had);
        }
        let total = cx.selection.len();
        let words = if out {
            format!("{n} bulundu, {known} çıkarıldı")
        } else if known > 0 {
            format!("{n} bulundu ({known} zaten seçili)")
        } else {
            format!("{n} bulundu")
        };
        cx.say(Level::Info, format!("{words}, toplam {total}."));
    }

    /// Gives the last pick back; false when there is none.
    pub fn undo(&mut self, cx: &mut Context<'_>) -> bool {
        let Some(ids) = self.before.pop() else {
            return false;
        };
        cx.selection.put_back(ids);
        let total = cx.selection.len();
        cx.say(
            Level::Info,
            format!("Son seçim geri alındı, toplam {total}."),
        );
        true
    }

    /// A word about the set. `query` asks for a region's objects as the step does, `takes` says which of them it
    /// takes (every one, unless it is a field's).
    pub fn word(
        &mut self,
        word: Word,
        cx: &mut Context<'_>,
        query: impl Fn(&mut Context<'_>, SelectRegion) -> Vec<Slot>,
        takes: impl Fn(Slot, &Context<'_>) -> bool,
    ) {
        match word {
            Word::Remove => self.removing = true,
            Word::Add => self.removing = false,
            Word::Undo => {
                if !self.undo(cx) {
                    cx.say(Level::Info, "Geri alınacak seçim yok.");
                }
            }
            Word::Help => cx.say(
                Level::Info,
                "Pencere (W), Kesen (C), Çit (F), Pencere çokgeni (WP), Kesen çokgen (CP), Son (L), Önceki (P), \
                 Tümü (ALL), Grup (G), Çıkar (R), Ekle (A), Geri (U).",
            ),
            Word::Previous => {
                let ids: Vec<Slot> = cx
                    .selection
                    .previous()
                    .iter()
                    .copied()
                    .filter(|s| cx.doc.get(*s).is_some() && takes(*s, cx))
                    .collect();
                if ids.is_empty() {
                    cx.say(Level::Info, "Önceki seçim yok.");
                } else {
                    self.take(ids, false, cx);
                }
            }
            Word::Last | Word::All => {
                let mut ids = query(cx, SelectRegion::All);
                ids.retain(|s| takes(*s, cx));
                if word == Word::All {
                    // A locked layer's objects are not part of everything: no edit would take them.
                    let layers = cx.doc.layers();
                    ids.retain(|s| {
                        cx.doc
                            .get(*s)
                            .is_some_and(|e| !layers.is_locked(&e.base().layer_id))
                    });
                } else {
                    // The newest object has the highest slot.
                    ids = ids.into_iter().max_by_key(|s| s.0).into_iter().collect();
                }
                self.take(ids, false, cx);
            }
        }
    }
}
