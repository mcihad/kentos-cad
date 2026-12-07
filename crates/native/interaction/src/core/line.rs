//! Çizgi (docs/adr/0027):
//!
//! - points come from clicks (ortho and polar tracking applied) and from
//!   typed text (the shared grammar, `point_text`); a second point on the
//!   same place adds nothing;
//! - every point after the first writes one line from the last point, its
//!   own object and its own undo step, through the product command
//!   `cad.line.create`; a refused line (a locked layer) adds no point;
//! - Geri (G) takes the chain's last line back: as an undo when the drawing
//!   has not changed since it was written, so a later Ctrl+Z cannot bring it
//!   back, else by deleting it through `cad.entities.delete` (a line on a
//!   layer locked since stays, and so does the chain); Kapat (K), with three
//!   points or more, draws a line back to the first point and ends the chain;
//! - a confirm ends the chain (saying how many lines it wrote) and the tool
//!   stays for the next one; with no point it leaves;
//! - Ctrl+Z takes back the newest step (ADR 0018): the chain's last line,
//!   else the draft's first point, else the drawing's undo;
//! - Z ile çiz (Z, docs/adr/9407 decision 35, `draw_z.rs`): the lines are written with Zs, each end the Z of what it
//!   snapped to or the working elevation; on a data layer its geometry column decides.
//!
//! Every calculation is the shared core's (`kentos-geometry-core`); none is written here.

use kentos_commands::{EntitiesDelete, LineCreate};
use kentos_domain::Slot;
use kentos_geometry_core::geometry::{bearing_grad, dist};
use kentos_geometry_core::ops::cogo;
use kentos_geometry_core::tools::point_input::{AngleFrom, Tracking};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, delete, line};

use crate::Vec2;
use crate::draw_z::{self, Snapped, ZMode};
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, SAME};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Pointer, Preview, Tag, Tool, ToolOption};

/// The line tool's id: its command is `tool.line`.
pub const ID: &str = "line";
pub const LABEL: &str = "Çizgi";
/// Points before Kapat (K) is offered: a closed chain needs a triangle.
const CLOSE_MIN: usize = 3;

/// The line tool: a chain of lines.
#[derive(Clone, Debug, Default)]
pub struct Line {
    pts: Vec<Vec2>,
    /// The effective cursor from the last pointer move.
    hover: Option<Vec2>,
    tracking: Option<Tracking>,
    /// Lines of this chain, newest last, so G can take the last one back
    /// (Geri al).
    created: Vec<Slot>,
    /// Objects written for the chain being drawn, newest last.
    made: Vec<Slot>,
    /// The drawing's revision right after the newest of them was written or taken back.
    made_at: Option<u64>,
    /// The text a point was typed as, while it is being accepted; none for a
    /// click (Kayıtlı ölçüler, docs/adr/0180 §2).
    typed: Option<String>,
    /// Who decides whether the lines have Zs, as last seen (docs/adr/9407 decision 35).
    z_mode: ZMode,
    /// The Zs the chain's points snapped to.
    snapped: Snapped,
    /// The Z the cursor's point would take, when the lines have Zs.
    hover_z: Option<f64>,
}

impl Line {
    pub fn new() -> Self {
        Self::default()
    }

    fn last(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        points::echo(p, cx);
        // A first point starts a new chain: what was written before is the drawing's to undo.
        if self.pts.is_empty() {
            self.made.clear();
        }
        self.on_point(p, cx);
    }

    fn on_point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let last = self.last();
        if last.is_some_and(|last| dist(last, p) <= SAME) {
            return;
        }
        if let Some(last) = last {
            let Some(slot) = self.create(last, p, cx) else {
                return;
            };
            self.created.push(slot);
        }
        self.pts.push(p);
    }

    /// Writes one segment through the product command `cad.line.create`
    /// (docs/adr/0027): its own object and undo step. Everything it depends on
    /// is explicit in its input (CMD-07): the active layer, the current colour
    /// and the ends' Zs when it has them (docs/adr/9407 decision 35). The new line's slot, or `None` with the
    /// command's message when it refused.
    fn create(&mut self, a: Vec2, b: Vec2, cx: &mut Context<'_>) -> Option<Slot> {
        // A polar point typed as `d<a` records its values as the line's Kayıtlı
        // uzunluk and, in a GIS project with grads, Kayıtlı semt: the texts as
        // typed (docs/adr/0180 §2). A clicked point records nothing, and a
        // program without a survey's options (KentOS Mimari, docs/adr/0802) none.
        let typed = self
            .typed
            .as_deref()
            .filter(|_| cx.draft.offers.has(ToolOption::Recorded));
        let recorded = typed.and_then(|text| {
            let format = cx.format();
            let angles = format.angles();
            let convention = if angles.from == AngleFrom::North {
                "gis"
            } else {
                "cad"
            };
            let unit = if angles.grads { "grad" } else { "deg" };
            cogo::record(text, convention, unit, format.length_unit_label())
                .map(|attrs| attrs.0.into_iter().collect())
        });
        let [a, b] =
            <[_; 2]>::try_from(draw_z::coords(&[a, b], ZMode::of(cx), &self.snapped, cx)).ok()?;
        let input = LineCreate {
            line_type: cx.draft.line_type,
            layer_id: cx.doc.layers().active().to_owned(),
            a,
            b,
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            attrs: cx.template_attrs(recorded),
            expected_revision: None,
            label: cx.template_label(),
            symbol: cx.template_symbol(),
        };
        let result = line::execute(&mut ExecutionContext::new(cx.doc), input);
        let slot = Slot(points::written(result, cx)?.id);
        self.made.push(slot);
        self.made_at = Some(cx.doc.revision());
        Some(slot)
    }

    /// Takes back the newest object this chain wrote, as an undo, when the
    /// drawing has not changed since: a later Ctrl+Z on the drawing then
    /// cannot bring it back. False otherwise.
    fn undo_last_made(&mut self, cx: &mut Context<'_>) -> bool {
        if self.made.is_empty() || self.made_at != Some(cx.doc.revision()) {
            return false;
        }
        self.made.pop();
        cx.doc.undo();
        self.made_at = Some(cx.doc.revision());
        true
    }

    /// A line of the chain deleted through the product command
    /// `cad.entities.delete` (docs/adr/0029), as the erase tool deletes: one
    /// undo step, “Sil”. Its lock rule holds: a line on a locked layer is not
    /// deleted and the refusal is said. A line already gone counts as
    /// deleted. Whether it is gone.
    fn erase_line(&mut self, slot: Slot, cx: &mut Context<'_>) -> bool {
        let Some(uid) = cx.doc.uid(slot) else {
            return true;
        };
        let input = EntitiesDelete {
            uids: vec![uid.to_string()],
            expected_revision: None,
        };
        let result = delete::execute(&mut ExecutionContext::new(cx.doc), input);
        if points::written(result, cx).is_none() {
            return false;
        }
        // The deletion is the newest step now: what the chain wrote before it can only be deleted too.
        self.made.clear();
        true
    }

    /// Option letters: G (Geri) while the chain has a line, K (Kapat) with
    /// three points or more. False when the key is neither now.
    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        if draw_z::toggle(key, cx) {
            self.z_mode = ZMode::of(cx);
            return true;
        }
        if key == "G"
            && let Some(&slot) = self.created.last()
        {
            // Taken back as an undo when nothing changed since, so a later Ctrl+Z cannot bring the line back;
            // else deleted. A line it may not delete (on a layer locked since) stays, and so does the chain.
            if !self.undo_last_made(cx) && !self.erase_line(slot, cx) {
                return true;
            }
            self.created.pop();
            self.pts.pop();
            return true;
        }
        if key != "K" || self.pts.len() < CLOSE_MIN {
            return false;
        }
        self.on_point(self.pts[0], cx);
        self.finish(cx);
        true
    }

    /// Ends the chain, saying how many lines it wrote, and starts over.
    fn finish(&mut self, cx: &mut Context<'_>) {
        if !self.created.is_empty() {
            cx.say(
                Level::Success,
                format!("{} çizgi eklendi.", self.created.len()),
            );
        }
        self.created.clear();
        self.reset();
    }

    fn reset(&mut self) {
        self.pts.clear();
        self.made.clear();
        self.snapped.clear();
    }
}

impl Tool for Line {
    /// A point computed by the point calculator, as if clicked.
    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.accept(p, cx);
        true
    }
    fn id(&self) -> &'static str {
        ID
    }

    /// Perpendicular and tangent snaps are taken from the last point.
    fn snap_from(&self) -> Option<Vec2> {
        self.last()
    }

    /// The chain's last line's direction (docs/adr/0166 §1).
    fn travel(&self) -> Option<Vec2> {
        let n = self.pts.len();
        (n >= 2)
            .then(|| (self.pts[n - 1] - self.pts[n - 2]).try_unit(kentos_num::tol::SAME_PLACE))
            .flatten()
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let n = self.pts.len();
        if n == 0 {
            return self.z_mode.chip(Prompt::new(LABEL, "ilk noktayı belirtin"));
        }
        let mut prompt = Prompt::new(LABEL, "sonraki noktayı belirtin");
        if !self.created.is_empty() {
            prompt = prompt.option("Geri", "G");
        }
        if n >= CLOSE_MIN {
            prompt = prompt.option("Kapat", "K");
        }
        self.z_mode.chip(prompt.option("Bitir", "Enter"))
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.z_mode = ZMode::of(cx);
        Flow::Stay
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let (point, tracking) = points::constrain(self.last(), p, cx);
        self.tracking = tracking;
        self.hover = Some(point);
        self.z_mode = ZMode::of(cx);
        self.hover_z = self.z_mode.on().then(|| {
            draw_z::snapped(point, p.snap, cx)
                .unwrap_or_else(|| cx.doc.settings().working_elevation())
        });
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let (point, tracking) = points::constrain(self.last(), p, cx);
        self.tracking = tracking;
        self.snapped.note(point, draw_z::snapped(point, p.snap, cx));
        self.accept(point, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if self.option(&upper_tr(trim_white(text)), cx) {
            return true;
        }
        // A point typed with its Z (plan/geometri.md GM-42), or why the Z is not taken.
        match draw_z::typed(text, ZMode::of(cx), self.last(), self.hover, cx) {
            Some(Ok((p, z))) => {
                self.snapped.note(p, Some(z));
                self.typed = Some(text.to_owned());
                self.accept(p, cx);
                self.typed = None;
                return true;
            }
            Some(Err(why)) => {
                cx.say(Level::Warn, why);
                return true;
            }
            None => {}
        }
        // Object tracking has no line on the desktop yet: a bare number follows the cursor.
        match cx.typed_point(text, self.last(), self.hover) {
            Some(p) => {
                self.typed = Some(text.to_owned());
                self.accept(p, cx);
                self.typed = None;
                true
            }
            None => false,
        }
    }

    /// Enter, Space or the menu's Bitir: a chain that wrote lines ends and the tool closes, so the next click selects
    /// (UR2-001); Enter in an idle drawing opens Çizgi again (docs/adr/0018). A single point with no line yet is let go
    /// and the tool waits for a new first point; with no point it leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.pts.is_empty() {
            return Flow::Exit;
        }
        let wrote = !self.created.is_empty();
        self.finish(cx);
        if wrote { Flow::Exit } else { Flow::Stay }
    }

    /// Ctrl+Z while the tool runs (ADR 0018): newest first, its own Geri (G),
    /// then a line written for the chain (as an undo), then the draft's point.
    /// It does not step back a point at a time: with no line left, the chain starts over.
    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.pts.is_empty() && self.option("G", cx) {
            return true;
        }
        if self.undo_last_made(cx) {
            return true;
        }
        if self.pts.is_empty() {
            return false;
        }
        self.reset();
        true
    }

    fn preview(&self, format: &Format) -> Preview {
        let path = self.pts.iter().copied().chain(self.hover).collect();
        // The Z the cursor's point takes, when the lines have Zs (docs/adr/9407 decision 35).
        let z = self.hover_z.map(|z| format!("Z {}", format.length_bare(z)));
        let tag = match (self.last(), self.hover) {
            (Some(last), Some(hover)) => Some(Tag {
                at: hover,
                lines: [
                    format.length(dist(last, hover)),
                    format!(
                        "{} {}",
                        format.direction_name(),
                        format.direction(bearing_grad(last, hover))
                    ),
                ]
                .into_iter()
                .chain(z)
                .collect(),
            }),
            (None, Some(hover)) => z.map(|z| Tag {
                at: hover,
                lines: vec![z],
            }),
            _ => None,
        };
        Preview {
            path,
            ring: None,
            guides: Vec::new(),
            tracking: tag.as_ref().and(self.tracking),
            tag,
            ..Preview::default()
        }
    }
}
