//! 3B görünüm (docs/adr/0910 §4–§6, 8073, 8119, `scene3d.view`): the drawing's building in the model viewer
//! (crates/model-view-ui, kentos-model-view): its tree, details and section with it, its model made off this thread
//! (scene3d_building.rs). This file only adapts: the window, its events and what a trace presses in it.
//!
//! The window opens beside the plan in an operating-system window of its own (shell/windows/, docs/adr/8060 §9); its
//! look is scene3d_view.rs. Beside the plan the main window is free, so the scene follows the drawing
//! ([`App::follow_scene3d`]).

use std::sync::{Arc, Mutex};

use iced::Task;
use kentos_model_view_ui::scene::Seen;
#[cfg(any(test, feature = "testing"))]
use kentos_model_view_ui::scene::{Picked, Scene};
#[cfg(any(test, feature = "testing"))]
use kentos_scene3d::{Camera, Exaggeration};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::scene3d_building::{Building3d, Made};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("scene3d.view", |app, _id| app.open_scene3d())];

/// The window as the shell knows it (dialogs.rs).
pub static SCENE3D: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("scene3d", "Scene3d", App::scene3d_view)
        .titled(|_| crate::scene3d_window::TITLE.to_owned())
        .answered(App::scene3d_control)
        .closing(|app| {
            app.scene3d_window = None;
        });

#[path = "scene3d_view.rs"]
mod view;

pub(crate) use view::{View3d, sky};

/// The window's title, which a trace names it by.
pub const TITLE: &str = "3B görünüm";
#[derive(Debug)]
pub struct Window {
    /// The building shown in the model viewer (scene3d_building.rs).
    pub building: Building3d,
    /// What the scene drew last: the viewer's.
    pub seen: Arc<Mutex<Seen>>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Orbit(f32, f32),
    Pan(f32, f32),
    Dolly(f32),
    /// A click at a place of the view (logical pixels from its top left) of a size.
    Pick(f32, f32, f32, f32),
    /// The scene's size at its first frame and when it changes.
    Sized(f32, f32),
    View(usize),
    Fit,
    SeeThrough,
    /// A building's storey shown or hidden, by its place.
    Storey(usize),
    /// Every storey of a building shown again.
    AllStoreys,
    /// A building's viewer's own message (its tree, details, section, switches and scene).
    Viewer(kentos_model_view_ui::Message),
    /// A building's model made (by its making's number), or why not; empty: stopped.
    Made(u64, Result<Arc<Made>, String>),
    /// The camera turned to look north, its height and distance kept (the north arrow).
    North,
    /// The legend over the scene folded or opened.
    Legend,
    /// Paftaya koy: the building's view drawn and placed on the sheet in front (docs/adr/8175 §3.2).
    ToSheet,
    /// Its picture made, or why not.
    Pictured(Result<Arc<crate::scene3d_sheet::Picture>, String>),
    /// Güneş (docs/adr/8177 §4): on or off, its day, its hour.
    Sun(crate::scene3d_sun::SunChange),
    Close,
}

fn msg(event: Event) -> Message {
    Message::Scene3d(event)
}

#[cfg(any(test, feature = "testing"))]
impl Window {
    /// The scene drawn: the viewer's.
    fn drawn(&self) -> &Arc<Scene> {
        self.building.viewer.scene()
    }

    /// The camera the scene is drawn with and its exaggeration (a building is seen as it is).
    pub fn drawn_camera(&self) -> (Camera, Exaggeration) {
        (self.building.viewer.camera(), Exaggeration::NONE)
    }

    /// An object's key in the scene as a test names it: the drawing's objects by their persistent ids (their
    /// GlobalIds in the viewer), anything else as it is.
    fn named(&self, key: &str) -> String {
        crate::scene3d_building::uid_of(key).map_or_else(|| key.to_owned(), |u| u.to_string())
    }

    /// The scene's key of an object a test names (the inverse of [`Window::named`]).
    fn key_of(&self, owner: &str) -> String {
        kentos_domain::Uuid::parse_str(owner).map_or_else(
            |_| owner.to_owned(),
            |u| kentos_ifc::step::guid(u.as_u128()),
        )
    }

    /// The point last picked: the viewer's.
    pub(crate) fn drawn_picked(&self) -> Option<&Picked> {
        self.building.viewer.picked.as_ref()
    }

    /// The object of the point last picked, as a test names it.
    pub fn picked_owner(&self) -> Option<String> {
        self.drawn_picked()
            .and_then(|p| p.owner.as_deref())
            .map(|k| self.named(k))
    }

    /// The scene's triangles, as its sources have them.
    pub fn scene_triangles(&self) -> usize {
        self.drawn().triangles()
    }

    /// The middle of the `n`th triangle of a source mesh of `part` (its real height): a point the pictures click.
    pub fn point_on(&self, part: u32, n: usize) -> Option<[f64; 3]> {
        let m = self.drawn().meshes().iter().find(|m| m.part == part)?;
        let t = m.triangles.get(n.min(m.triangles.len().checked_sub(1)?))?;
        let [a, b, c] = t.map(|k| m.vertices[k as usize]);
        Some([
            (a[0] + b[0] + c[0]) / 3.0,
            (a[1] + b[1] + c[1]) / 3.0,
            (a[2] + b[2] + c[2]) / 3.0,
        ])
    }

    /// How many things the scene shows.
    pub fn scene_sources(&self) -> usize {
        self.drawn().sources()
    }

    /// The middle of the `n`th triangle of the `k`th source mesh of `part` and that mesh's object: a place a click
    /// meets it, unless something stands in front.
    pub fn owner_on(&self, part: u32, k: usize, n: usize) -> Option<([f64; 3], String)> {
        let m = self
            .drawn()
            .meshes()
            .iter()
            .filter(|m| m.part == part)
            .nth(k)?;
        let t = m.triangles.get(n)?;
        let [a, b, c] = t.map(|i| m.vertices[i as usize]);
        let owner = self.named(m.owner.as_deref()?);
        Some((
            [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ],
            owner,
        ))
    }

    /// The parts of the source meshes of an object.
    pub fn parts_of(&self, owner: &str) -> Vec<u32> {
        let key = self.key_of(owner);
        self.drawn()
            .meshes()
            .iter()
            .filter(|m| m.owner.as_deref() == Some(key.as_str()))
            .map(|m| m.part)
            .collect()
    }

    /// The parts its tiles carry, a section's caps' layer with them (docs/adr/8171 §2.2).
    pub fn scene_parts(&self) -> Vec<u32> {
        let mut parts = self.drawn().parts();
        if let Some(caps) = self.building.viewer.caps() {
            parts.extend(caps.parts());
            parts.sort_unstable();
            parts.dedup();
        }
        parts
    }
}

impl App {
    /// 3B görünüm: the drawing's building in the model viewer (scene3d_building.rs).
    pub(crate) fn open_scene3d(&mut self) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return Task::none();
        }
        self.open_building3d()
    }

    /// The window closes: its scene goes, and the main window's dialog when the window was over the drawing.
    pub(crate) fn scene3d_gone(&mut self) {
        self.scene3d_window = None;
        self.surface_away(crate::windows::Surface::Scene3d);
    }

    /// 3B görünüm follows the drawing while it is open (shell/app/update.rs, after every message): beside the plan
    /// the main window is free, so an edit, an undo or another drawing opened shows in 3D at once, and a building
    /// takes the plan's selection and the findings chosen in Denetim, its model made again off this thread
    /// (scene3d_building.rs). The camera stays where the user put it. The drawing closed, or nothing left to show,
    /// closes the window and says why.
    pub(crate) fn follow_scene3d(&mut self) -> Task<Message> {
        if self.scene3d_window.is_none() {
            return Task::none();
        }
        if self.document.is_none() {
            self.scene3d_gone();
            return Task::none();
        }
        self.building3d_follow()
    }

    /// An event of 3B görünüm: the window's own buttons as the viewer's messages, Katlar's
    /// ticks as the storeys' eyes in its tree (scene3d_building.rs).
    pub(crate) fn scene3d_event(&mut self, event: Event) -> Task<Message> {
        use kentos_model_view_ui::Message as V;
        use kentos_model_view_ui::scene::Gesture;
        let viewer = match event {
            Event::Made(id, result) => return self.building3d_made(id, result),
            Event::ToSheet => return self.building3d_to_sheet(),
            Event::Pictured(made) => return self.building3d_pictured(made),
            Event::Sun(change) => {
                self.building3d_sun(change);
                return Task::none();
            }
            Event::Viewer(m) => m,
            Event::Orbit(dx, dy) => V::Gesture(Gesture::Orbit(dx, dy)),
            Event::Pan(dx, dy) => V::Gesture(Gesture::Pan(dx, dy)),
            Event::Dolly(steps) => V::Gesture(Gesture::Dolly(steps)),
            Event::Pick(x, y, width, height) => V::Gesture(Gesture::Pick(x, y, width, height)),
            Event::Sized(width, height) => V::Gesture(Gesture::Size(width, height)),
            Event::View(i) => V::View(i),
            Event::Fit => V::Fit,
            Event::North => V::North,
            Event::Legend => V::Legend,
            Event::SeeThrough => V::SeeThrough,
            Event::Close => V::Close,
            Event::Storey(i) => {
                if let Some(b) = self.scene3d_window.as_mut().map(|w| &mut w.building) {
                    b.toggle_storey(i);
                }
                return Task::none();
            }
            Event::AllStoreys => {
                if let Some(b) = self.scene3d_window.as_mut().map(|w| &mut w.building) {
                    b.show_all_storeys();
                }
                return Task::none();
            }
        };
        self.building3d_viewer(viewer);
        Task::none()
    }

    pub(crate) fn scene3d_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        let Some(w) = self.scene3d_window.as_ref() else {
            return Err(format!("{TITLE} penceresi açık değil"));
        };
        if let Some(m) = w.building.control(&control) {
            return Ok(Some(m));
        }
        crate::ifc_viewer::viewer_control(&w.building.viewer, control, TITLE)
            .map(|m| Some(msg(Event::Viewer(m))))
    }
}
