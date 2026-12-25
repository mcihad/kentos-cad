//! Nokta and Kot noktası (docs/adr/0032, 0057, 0152 §2):
//!
//! - Nokta: every point, clicked (snaps, ortho and polar tracking applied)
//!   or typed (the shared grammar, `#ad` included), writes one point object
//!   through `cad.point.create`: its own object and its own undo step; the
//!   point's echo is its message. Kot (Z) is typed, kept for the session
//!   ([`Memory`]) and given to the points after it; an empty answer clears it;
//! - Kot noktası: after each point the elevation is typed (clicks wait
//!   meanwhile; “Kot?” beside the point); the point goes on the spot
//!   elevations' layer (`kot`) with the elevation, its text (two decimals)
//!   and its attributes (Tür, Z (m));
//! - neither holds a point, so a confirm (Enter, Space, a quick right click)
//!   leaves;
//! - Ctrl+Z takes the newest point back as an undo while the drawing has not
//!   changed since; with nothing of its own it undoes the drawing.
//!
//! Nothing else is drawn while they run but the cursor and the snap marker.
//! A point typed `X,Y,Z` is not taken: its elevation is Kot's (docs/adr/9407 decision 46).

use std::collections::BTreeMap;

use kentos_commands::PointCreate;
use kentos_native_application::{ExecutionContext, point};

use crate::Vec2;
use crate::draw_z;
use crate::format::{Format, fixed};
use crate::log::Level;
use crate::points::{self, Taken, wire};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Memory, Pointer, Preview, Tag, Tool};

/// The point tool's id: its command is `tool.point`.
pub const ID: &str = "point";
pub const LABEL: &str = "Nokta";
/// The spot elevation tool's id: its command is `tool.spot` (docs/adr/0057). Its name says that it adds one: a point's
/// elevation is read with Kot oku (docs/adr/9335).
pub const SPOT_ID: &str = "spot";
pub const SPOT_LABEL: &str = "Kot noktası ekle";
/// The layer spot elevations go on.
pub const SPOT_LAYER: &str = "kot";
/// What Nokta is asking.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Stage {
    /// A point's place.
    #[default]
    Points,
    /// Kot (Z): the elevation typed.
    Z,
}

/// The point tool, or with `spot` the spot elevation tool.
#[derive(Clone, Debug, Default)]
pub struct Point {
    d: Taken,
    spot: bool,
    /// Kot noktası: the point waiting for its elevation.
    pending_z: Option<Vec2>,
    stage: Stage,
    /// The session's values and the project's units when last seen: what the prompt shows.
    seen: Option<(Memory, Format)>,
}

impl Point {
    pub fn new() -> Self {
        Self::default()
    }

    /// Kot noktası: a point, then its elevation.
    pub fn spot() -> Self {
        Self {
            spot: true,
            ..Self::default()
        }
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((*cx.memory, cx.format()));
    }

    /// The point is echoed, and a new point makes what was written before the drawing's to undo.
    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.d.begin(p, cx);
        if self.spot {
            self.pending_z = Some(p);
        } else {
            self.write_point(p, cx);
        }
        self.see(cx);
    }

    /// Nokta's point through `cad.point.create` (docs/adr/0152 §2): the
    /// active layer, its elevation, the current colour explicit in its input
    /// (CMD-07), and an object template's symbol, attributes and label
    /// (docs/adr/0176 §3b).
    fn write_point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let input = PointCreate {
            layer_id: cx.doc.layers().active().to_owned(),
            p: wire(p),
            z: cx.memory.point_z,
            label: cx.template_label(),
            color: cx.draft.color_text(),
            attrs: cx.template_attrs(None),
            expected_revision: None,
            symbol: cx.template_symbol(),
            name_text: false,
        };
        let result = point::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(written) = points::written(result, cx) {
            self.d.note(written.id, cx);
        }
    }

    /// Kot noktası's point through `cad.point.create` (docs/adr/0032,
    /// 0057): the spot elevations' layer with its elevation, text and
    /// attributes, and the current colour explicit in its input (CMD-07; the
    /// web's `writePoint`).
    fn write_spot(&mut self, p: Vec2, z: f64, cx: &mut Context<'_>) {
        // Another active layer would not help: the spot layer's lock is said in the tool's own words (docs/adr/0067).
        let layers = cx.doc.layers();
        if let Some(node) = layers.get(SPOT_LAYER)
            && layers.is_locked(SPOT_LAYER)
        {
            let text = format!(
                "“{}” katmanı kilitli; {SPOT_LABEL} bu katmana yazar. Kilidi Katmanlar panelinden açın.",
                node.name
            );
            cx.say(Level::Warn, text);
            return;
        }
        // A drawing without the spot layer gets it, in the point's own undo step (docs/adr/0067).
        let Ok(opened) = crate::standard_layer::open_if_missing(SPOT_LAYER, "kot noktası", cx)
        else {
            return;
        };
        let input = PointCreate {
            layer_id: SPOT_LAYER.to_owned(),
            p: wire(p),
            z: Some(z),
            // Labelled in the unit it was typed in; kept, and its attribute written, in metres (docs/adr/0165 §2).
            label: Some(fixed(cx.format().from_metres(z), 2)),
            color: cx.draft.color_text(),
            attrs: Some(BTreeMap::from([
                ("Tür".to_owned(), "Kot noktası".to_owned()),
                ("Z (m)".to_owned(), fixed(z, 3)),
            ])),
            expected_revision: None,
            symbol: None,
            name_text: false,
        };
        let result = point::execute(&mut ExecutionContext::new(cx.doc), input);
        match points::written(result, cx) {
            Some(written) => {
                if let Some(opened) = opened {
                    opened.keep(cx);
                }
                self.d.note(written.id, cx);
            }
            None => {
                if let Some(opened) = opened {
                    opened.drop(cx);
                }
            }
        }
    }
}

impl Tool for Point {
    /// A point computed by the point calculator or named by `#ad`, as if
    /// clicked: only where a place is asked.
    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        if self.stage != Stage::Points || self.pending_z.is_some() {
            return false;
        }
        self.accept(p, cx);
        true
    }

    fn id(&self) -> &'static str {
        if self.spot { SPOT_ID } else { ID }
    }

    fn label(&self) -> &'static str {
        if self.spot { SPOT_LABEL } else { LABEL }
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        Flow::Stay
    }

    fn prompt(&self) -> Prompt {
        if self.spot {
            let step = if self.pending_z.is_some() {
                // Typed in the project's unit (docs/adr/0165 §2).
                let unit = self.seen.map(|(_, f)| f).unwrap_or_default();
                format!("kot değerini yazın ({})", unit.length_unit_label())
            } else {
                "nokta konumunu belirtin".to_owned()
            };
            return Prompt::new(SPOT_LABEL, step);
        }
        let (m, format) = self.seen.unwrap_or_default();
        match self.stage {
            Stage::Z => Prompt::new(LABEL, "noktaların kotunu yazın, metre (boş Enter: kotsuz)"),
            Stage::Points => {
                let z = m
                    .point_z
                    .map_or_else(|| "yok".to_owned(), |z| format.length(z));
                Prompt::new(LABEL, "nokta konumunu belirtin").option_with("Kot", "Z", z)
            }
        }
    }

    fn point_count(&self) -> usize {
        self.d.pts.len()
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.d.last()
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.d.hover = Some(self.d.constrain(p, cx));
    }

    /// While an elevation is asked for, a click waits.
    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.pending_z.is_some() || self.stage != Stage::Points {
            return;
        }
        let at = self.d.constrain(p, cx);
        self.accept(at, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if let Some(p) = self.pending_z {
            let Some(z) = cx.typed_length(text) else {
                return false;
            };
            self.write_spot(p, z, cx);
            self.pending_z = None;
            return true;
        }
        let taken = match self.stage {
            Stage::Z => match cx.typed_length(text) {
                Some(z) => {
                    cx.memory.point_z = Some(z);
                    self.stage = Stage::Points;
                    true
                }
                None => false,
            },
            Stage::Points if !self.spot && upper_tr(crate::trim_white(text)) == "Z" => {
                self.stage = Stage::Z;
                true
            }
            Stage::Points => {
                let refused = if self.spot {
                    None
                } else {
                    draw_z::refused(text, false)
                };
                if let Some(why) = refused {
                    cx.say(Level::Warn, why);
                    true
                } else if let Some(p) = cx.typed_point(text, self.d.last(), self.d.hover) {
                    self.accept(p, cx);
                    true
                } else {
                    false
                }
            }
        };
        self.see(cx);
        taken
    }

    /// Enter: an empty one in Kot clears it; otherwise it leaves (it never
    /// holds a point), an elevation not yet typed with it.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        match self.stage {
            Stage::Z => {
                cx.memory.point_z = None;
                self.stage = Stage::Points;
                self.see(cx);
                Flow::Stay
            }
            Stage::Points => Flow::Exit,
        }
    }

    /// Esc: out of Kot; otherwise the tool leaves.
    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        let asking = self.stage == Stage::Z;
        self.stage = Stage::Points;
        asking
    }

    /// Ctrl+Z: out of Kot first (as Esc); then the newest point as an undo
    /// while the drawing has not changed since; else the drawing's undo.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.stage == Stage::Z {
            self.stage = Stage::Points;
            return true;
        }
        if !self.d.undo_step(false, cx) {
            return false;
        }
        self.see(cx);
        true
    }

    /// “Kot?” beside the point waiting for its elevation.
    fn preview(&self, _format: &Format) -> Preview {
        let tag = self.pending_z.map(|at| Tag {
            at,
            lines: vec!["Kot?".to_owned()],
        });
        Preview {
            tag,
            ..Preview::default()
        }
    }
}
