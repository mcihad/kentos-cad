//! Köşe yuvarla and Pah: the web's `FilletTool` and `ChamferTool` on their
//! shared `CornerTool`, step for step
//! (docs/adr/0047):
//!
//! - point at a corner (a polyline's or a closed area's vertex between two
//!   straight edges, or where two lines meet end to end): it is ringed;
//!   click it; or pick two lines (or two neighbouring edges of one polyline)
//!   one after the other, each keeping the side it was picked on;
//! - with a size known, the second pick (or the corner's click) applies it at once, and Shift on the second pick
//!   makes a sharp corner (docs/adr/9505 §5). The size is an option of the first step: Yarıçap (R) or Mesafe (M);
//!   Fareyle (F) there forgets it;
//! - with none known, pull the mouse along a side: the rounding or the cut grows live
//!   and a click applies it; a typed radius (Köşe yuvarla) or distance, `d`
//!   or `d1,d2` (Pah), applies exactly; Enter reuses the last one, or joins
//!   two separate lines at their meeting point;
//! - Kırp (K) off leaves the sides alone and only adds the arc or the cut;
//!   it, the last radius and the last distances stay for as long as the app
//!   lives ([`crate::tool::Memory`]);
//! - Esc steps back to finding a corner; with none picked, the tool leaves.
//!
//! The sides take their new geometry and the arc or the cut is a new object
//! from the first side, in one undo step through `cad.entities.fillet` or
//! `cad.entities.chamfer` (docs/adr/0250), whose plan is the preview. The
//! corner found, its reach, the pulled size and every piece are the shared
//! core's (`corner_near`, `pulled_distance`, `corner_of_path`,
//! `fillet_lines`, `chamfer_lines`, `fillet_arc`, `chamfer_line`).

mod plan;
mod site;

use kentos_commands::{
    CommandResult, CornerPick, EntitiesChamfer, EntitiesFillet, Entity, TrimPick,
};
use kentos_domain::Slot;
use kentos_geometry_core::tools::drawing::offset_along;
use kentos_geometry_core::tools::editing::{fillet_radius_for, pulled_distance};
use kentos_native_application::corner::{Request, plan_in as corner_plan};
use kentos_native_application::geometry::shape;
use kentos_native_application::{ExecutionContext, entities_chamfer, entities_fillet};

use crate::edge::{self, Outline};
use crate::format::Format;
use crate::log::Level;
use crate::made::Made;
use crate::points::{self, plain_number};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{
    Context, Cursor, Flow, Label, Marker, MarkerShape, Memory, Pointer, Preview, Stroke, Tag, Tone,
    Tool,
};
use crate::{InputPreview, Vec2, trim_white};
use plan::Op;
use site::{Corner, Site, editable};

/// The fillet tool's id: its command is `tool.fillet`.
pub const FILLET_ID: &str = "fillet";
/// The chamfer tool's id: its command is `tool.chamfer`.
pub const CHAMFER_ID: &str = "chamfer";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fillet,
    Chamfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Find,
    Second,
    Size,
    /// Yarıçap or Mesafe: the size for this corner and the next ones is typed.
    Ask,
}

/// A typed chamfer size in metres: [`parse_cut`]'s numbers in the project's unit, or the lengths with their own
/// unit or as sums (`2cm`, `(1+0.5),2`; docs/adr/0266).
pub(crate) fn cut_lengths(text: &str, f: &kentos_project::format::Format) -> Option<(f64, f64)> {
    use kentos_geometry_core::tools::point_text::{parse_length, parse_length_pair};
    let m = |n: f64| f.to_metres(n);
    parse_cut(text)
        .map(|(a, b)| (m(a), m(b)))
        .or_else(|| parse_length_pair(text).map(|(a, b)| (a.metres(m), b.metres(m))))
        .or_else(|| parse_length(text).map(|a| (a.metres(m), a.metres(m))))
}

/// A typed chamfer size: `d` or `d1,d2`, plain decimals (the web's
/// `/^(\d+(?:\.\d+)?)(?:\s*[,;]\s*(\d+(?:\.\d+)?))?$/`). Tüm köşelere pah reads its
/// distances the same way.
pub(crate) fn parse_cut(text: &str) -> Option<(f64, f64)> {
    let t = trim_white(text);
    let decimal = |s: &str| {
        let (whole, frac) = match s.split_once('.') {
            Some((w, f)) => (w, Some(f)),
            None => (s, None),
        };
        let digits = |d: &str| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit());
        (digits(whole) && frac.is_none_or(digits))
            .then(|| s.parse::<f64>().ok())
            .flatten()
    };
    match t.find([',', ';']) {
        Some(at) => {
            let d1 = decimal(t[..at].trim_end_matches([' ', '\t']))?;
            let d2 = decimal(t[at + 1..].trim_start_matches([' ', '\t']))?;
            Some((d1, d2))
        }
        None => decimal(t).map(|d| (d, d)),
    }
}

/// The fillet or the chamfer tool.
#[derive(Clone, Debug)]
pub struct CornerTool {
    kind: Kind,
    stage: Stage,
    corner: Option<Corner>,
    /// The first line or edge picked, and where.
    first: Option<(Slot, Vec2)>,
    /// The pointer's world point, before snapping.
    mouse: Option<Vec2>,
    drawn: Preview,
    seen: Option<(Memory, Format)>,
    /// None: mouse preview; Some(None): invalid editor text; Some(Some): typed size.
    input_draft: Option<Option<Op>>,
    input_ready: bool,
    /// The corners written since the tool started, for Geri.
    made: Made,
}

impl CornerTool {
    fn with(kind: Kind) -> Self {
        Self {
            kind,
            stage: Stage::Find,
            corner: None,
            first: None,
            mouse: None,
            drawn: Preview::default(),
            seen: None,
            input_draft: None,
            input_ready: false,
            made: Made::default(),
        }
    }

    pub fn fillet() -> Self {
        Self::with(Kind::Fillet)
    }

    pub fn chamfer() -> Self {
        Self::with(Kind::Chamfer)
    }

    fn title(&self) -> &'static str {
        match self.kind {
            Kind::Fillet => "Köşe yuvarla",
            Kind::Chamfer => "Pah",
        }
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((*cx.memory, cx.format()));
    }

    fn memory(&self) -> Memory {
        self.seen.map(|(m, _)| m).unwrap_or_default()
    }

    fn format(&self) -> Format {
        self.seen.map(|(_, f)| f).unwrap_or_default()
    }

    /// A chamfer's distances as the web says them: `2.000 m`, `1.500 ile 2.000 m`.
    fn cut_text(&self, d1: f64, d2: f64) -> String {
        let f = self.format();
        if d1 == d2 {
            f.length(d1)
        } else {
            format!("{} ile {}", f.length_bare(d1), f.length(d2))
        }
    }

    /// The last size, for Enter.
    fn last(&self) -> Option<Op> {
        let m = self.memory();
        match self.kind {
            Kind::Fillet => m.fillet_radius.map(Op::Radius),
            Kind::Chamfer => m.chamfer.map(|(d1, d2)| Op::Cut(d1, d2)),
        }
    }

    fn remember(&self, op: Op, cx: &mut Context<'_>) {
        match op {
            Op::Radius(r) => cx.memory.fillet_radius = Some(r),
            Op::Cut(d1, d2) => cx.memory.chamfer = Some((d1, d2)),
        }
    }

    /// The size a pull gives: a fillet's radius meets the side where the
    /// cursor is (tangent length), a chamfer cuts there.
    fn op_for_pull(&self, t: f64, c: &Corner) -> Op {
        if matches!(c.site, Site::Curves { .. }) {
            return Op::Radius(t);
        }
        match self.kind {
            Kind::Fillet => Op::Radius(fillet_radius_for(t, c.geom.phi)),
            Kind::Chamfer => Op::Cut(t, t),
        }
    }

    /// A typed size: a plain number above or at zero (Köşe yuvarla), `d` or
    /// `d1,d2` (Pah, the web's `/^(\d+(?:\.\d+)?)(?:\s*[,;]\s*(\d+(?:\.\d+)?))?$/`).
    fn op_for_text(&self, text: &str) -> Option<Op> {
        // Typed in the project's unit (docs/adr/0165 §2).
        let f = self.format();
        match self.kind {
            Kind::Fillet => plain_number(text)
                .map(|n| f.to_metres(n))
                .or_else(|| {
                    kentos_geometry_core::tools::point_text::parse_length(text)
                        .map(|n| n.metres(|n| f.to_metres(n)))
                })
                .filter(|n| n.is_finite() && *n >= 0.0)
                .map(Op::Radius),
            Kind::Chamfer => cut_lengths(text, &f).map(|(d1, d2)| Op::Cut(d1, d2)),
        }
    }

    fn describe(&self, op: Op) -> String {
        match op {
            Op::Radius(r) => format!("Yarıçap {}", self.format().length(r)),
            Op::Cut(d1, d2) => format!("Pah {}", self.cut_text(d1, d2)),
        }
    }

    fn done(&self, op: Op) -> String {
        match op {
            Op::Radius(r) if r > 0.0 => {
                format!("Köşe {} yarıçapla yuvarlandı.", self.format().length(r))
            }
            Op::Cut(d1, d2) if d1 > 0.0 || d2 > 0.0 => {
                format!("Pah kırıldı: {}.", self.cut_text(d1, d2))
            }
            _ => "Çizgiler köşede birleştirildi.".to_owned(),
        }
    }

    /// How far the cursor has been pulled along the nearer side, in steps
    /// that suit the zoom (four pixels), from the core.
    fn pulled_distance(&self, c: &Corner, cx: &Context<'_>) -> f64 {
        if matches!(c.site, Site::Curves { .. }) {
            return self.mouse.map_or(0., |p| {
                kentos_num::hypot(p.x - c.geom.at.x, p.y - c.geom.at.y)
            });
        }
        pulled_distance(&c.geom, self.mouse, cx.view.world_length(4.0))
    }

    fn lock(&mut self, c: Corner, cx: &mut Context<'_>) {
        self.corner = Some(c);
        self.stage = Stage::Size;
        cx.selection.set_hover(None);
    }

    /// The size's question is over: back to the pick it was asked at.
    fn answered(&mut self) {
        self.stage = if self.first.is_some() {
            Stage::Second
        } else {
            Stage::Find
        };
    }

    fn reset(&mut self) {
        self.input_draft = None;
        self.input_ready = false;
        self.stage = Stage::Find;
        self.corner = None;
        self.first = None;
        self.drawn = Preview::default();
    }

    /// The command's corner: a path's vertex, or two lines and their picks.
    fn pick_of(c: &Corner, cx: &Context<'_>) -> CornerPick {
        match c.site {
            Site::Vertex { slot, vertex } => CornerPick::Vertex {
                uid: edge::uid(cx.doc, slot),
                index: u32::try_from(vertex).unwrap_or(u32::MAX),
            },
            Site::Lines {
                first,
                pick1,
                second,
                pick2,
            }
            | Site::Curves {
                first,
                pick1,
                second,
                pick2,
            } => CornerPick::Lines {
                first: TrimPick {
                    uid: edge::uid(cx.doc, first),
                    at: points::wire(pick1),
                },
                second: TrimPick {
                    uid: edge::uid(cx.doc, second),
                    at: points::wire(pick2),
                },
            },
        }
    }

    /// Writes the corner through `cad.entities.fillet` or `.chamfer`
    /// (docs/adr/0250): the sides take their whole new geometry, the arc or the cut is a new object
    /// from the first side; without Kırp only the arc or the cut is added. A refusal leaves the
    /// corner picked.
    fn commit(&mut self, op: Op, cx: &mut Context<'_>) {
        if self.write(op, cx) {
            self.remember(op, cx);
        }
    }

    /// The corner is known: the known size is applied at once, a sharp corner with `sharp` (Shift, the known size
    /// kept); with none known, or refused, the size step follows.
    fn corner_known(&mut self, c: Corner, sharp: bool, cx: &mut Context<'_>) {
        self.lock(c, cx);
        if sharp && matches!(c.site, Site::Lines { .. }) {
            let op = self.op_for_pull(0.0, &c);
            self.write(op, cx);
        } else if let Some(op) = self.last() {
            self.write(op, cx);
        }
        self.see(cx);
        self.redraw(cx);
    }

    /// Geri: the newest corner goes, when the drawing has not changed since.
    fn take_back(&mut self, cx: &mut Context<'_>) {
        if self.made.take_back(cx) {
            self.reset();
        }
    }

    /// The write itself; true when it was done, and the tool looks for the next corner.
    fn write(&mut self, op: Op, cx: &mut Context<'_>) -> bool {
        let Some(c) = self.corner else {
            return false;
        };
        let trim = self.memory().corner_trim;
        let corner = Self::pick_of(&c, cx);
        let mut ecx = ExecutionContext::new(cx.doc);
        let result = match op {
            Op::Radius(radius) => entities_fillet::execute(
                &mut ecx,
                EntitiesFillet {
                    corner,
                    radius,
                    trim: Some(trim),
                    expected_revision: None,
                },
            ),
            Op::Cut(distance, second) => entities_chamfer::execute(
                &mut ecx,
                EntitiesChamfer {
                    corner,
                    distance,
                    second: Some(second),
                    trim: Some(trim),
                    expected_revision: None,
                },
            ),
        };
        if points::written(result, cx).is_none() {
            return false;
        }
        self.made.note(cx);
        let text = if trim {
            self.done(op)
        } else {
            format!("{} Kenarlar kırpılmadı.", self.done(op))
        };
        cx.say(Level::Success, text);
        self.reset();
        true
    }

    /// The preview: the first pick; or the corner ringed,
    /// its objects, and with a size the reach along both sides, the result
    /// and the size beside the cursor.
    fn redraw(&mut self, cx: &Context<'_>) {
        self.input_ready = false;
        self.drawn = Preview::default();
        let doc = &*cx.doc;
        if self.stage == Stage::Second {
            if let Some(e) = self.first.and_then(|(slot, _)| doc.get(slot)) {
                let out = Outline::of(&shape(e), None, 2.0, Tone::Accent);
                self.drawn.strokes = out.strokes;
            }
            if self.kind == Kind::Chamfer
                && let Some((_, at)) = self.first
            {
                self.drawn.labels.push(Label {
                    at,
                    text: "1. kenar".into(),
                    offset: [10., -18.],
                    tone: Tone::Accent,
                });
            }
            return;
        }
        let Some(c) = self.corner else { return };
        let mut out = Outline::default();
        for slot in c.slots() {
            if let Some(e) = doc.get(slot) {
                out = out.and(Outline::of(&shape(e), None, 1.5, Tone::Accent));
            }
        }
        self.drawn.markers.push(Marker {
            at: c.geom.at,
            shape: MarkerShape::Ring(7.0),
            tone: Tone::Accent,
        });
        if self.stage == Stage::Find {
            self.drawn.strokes = out.strokes;
            self.drawn.tag = Some(Tag {
                at: c.geom.at,
                lines: vec!["Köşeyi seçmek için tıklayın".to_owned()],
            });
            return;
        }
        let pulled = self.op_for_pull(self.pulled_distance(&c, cx), &c);
        let op = match self.input_draft {
            Some(Some(op)) => op,
            Some(None) => {
                self.drawn.strokes = out.strokes;
                self.drawn.tag = Some(Tag {
                    at: self.mouse.unwrap_or(c.geom.at),
                    lines: vec![match self.kind {
                        Kind::Fillet => "Geçerli bir yarıçap yazın (ör. 25cm).".into(),
                        Kind::Chamfer => "İki kenar mesafesini yazın (ör. 10cm;20cm).".into(),
                    }],
                });
                return;
            }
            None => pulled,
        };
        if self.kind == Kind::Chamfer {
            for (i, u) in [c.geom.u1, c.geom.u2].into_iter().enumerate() {
                self.drawn.labels.push(Label {
                    at: offset_along(c.geom.at, u, cx.view.world_length(60.)),
                    text: format!("{}. kenar", i + 1),
                    offset: [10., -18.],
                    tone: Tone::Accent,
                });
            }
        }
        // The command's plan: the sides as they would be dashed, the arc or the cut solid.
        let request = Request {
            corner: &Self::pick_of(&c, cx),
            size: op,
            trim: self.memory().corner_trim,
            expected_revision: None,
        };
        let planned = corner_plan(doc, request);
        if let CommandResult::Completed { output, .. } = &planned {
            self.input_ready = true;
            // Reach guides must describe this exact typed/mouse plan, and
            // must never imply a valid result when the semantic plan failed.
            let reaches = match op {
                Op::Cut(a, b) => [a, b],
                Op::Radius(r) => {
                    let factor = fillet_radius_for(1., c.geom.phi);
                    [if factor > 1e-12 { r / factor } else { 0. }; 2]
                }
            };
            if !matches!(c.site, Site::Curves { .. }) {
                for (u, reach) in [c.geom.u1, c.geom.u2].into_iter().zip(reaches) {
                    out.strokes.push(
                        Stroke::solid(vec![c.geom.at, offset_along(c.geom.at, u, reach)], false)
                            .width(2.)
                            .tone(Tone::Snap),
                    );
                }
            }
            for e in &output.changed {
                out = out.and(Outline::of(&shape(e), Some([5.0, 3.0]), 2.0, Tone::Accent));
            }
            for e in &output.created {
                out = out.and(Outline::of(&shape(e), None, 2.5, Tone::Accent));
            }
            if let Some(mouse) = self.mouse {
                self.drawn.tag = Some(Tag {
                    at: mouse,
                    lines: {
                        let mut lines = vec![
                            self.describe(op),
                            if self.input_draft.is_some() {
                                "Enter veya tıkla: yazılan değeri uygula".to_owned()
                            } else {
                                "Tıkla: bu önizlemeyi uygula".to_owned()
                            },
                        ];
                        if self.input_draft.is_none()
                            && let Some(last) = self.last()
                        {
                            lines.push(format!("Enter: son değer — {}", self.describe(last)));
                        }
                        lines
                    },
                });
            }
        } else if let CommandResult::Failed { error } = planned
            && let Some(mouse) = self.mouse
        {
            let mut lines = vec![self.describe(op)];
            let mut line = String::new();
            for word in error.message.split_whitespace() {
                if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > 44 {
                    lines.push(std::mem::take(&mut line));
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(word);
            }
            if !line.is_empty() {
                lines.push(line);
            }
            self.drawn.tag = Some(Tag { at: mouse, lines });
        }
        self.drawn.strokes = out.strokes;
        self.drawn.marks = out.marks;
    }
}

impl Tool for CornerTool {
    /// An object is picked.
    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn id(&self) -> &'static str {
        match self.kind {
            Kind::Fillet => FILLET_ID,
            Kind::Chamfer => CHAMFER_ID,
        }
    }

    fn label(&self) -> &'static str {
        self.title()
    }

    fn prompt(&self) -> Prompt {
        let m = self.memory();
        let f = self.format();
        let trim = if m.corner_trim { "evet" } else { "hayır" };
        let title = self.title();
        // The size as an option of the first step, its value beside it.
        let size = |p: Prompt| match self.kind {
            Kind::Fillet => match m.fillet_radius {
                Some(r) => p.option_with("Yarıçap", "R", f.length(r)),
                None => p.option("Yarıçap", "R"),
            }
            .also("Radius"),
            Kind::Chamfer => match m.chamfer {
                Some((d1, d2)) => p.option_with("Mesafe", "M", self.cut_text(d1, d2)),
                None => p.option("Mesafe", "M"),
            }
            .also("Distance"),
        };
        let back = |p: Prompt| {
            if self.made.any() {
                p.option("Geri", "G").also("Undo")
            } else {
                p
            }
        };
        match (self.stage, self.kind) {
            (Stage::Ask, kind) => {
                let last = match kind {
                    Kind::Fillet => m.fillet_radius.map(|r| f.length(r)),
                    Kind::Chamfer => m.chamfer.map(|(d1, d2)| self.cut_text(d1, d2)),
                };
                let last = last.map_or(String::new(), |v| format!(" (Enter: {v})"));
                let step = match kind {
                    Kind::Fillet => "köşe yarıçapını yazın",
                    Kind::Chamfer => "kenar mesafesini ya da iki mesafeyi yazın (10cm;20cm)",
                };
                Prompt::new(title, format!("{step}{last}")).option("Fareyle", "F")
            }
            (Stage::Second, Kind::Fillet) => size(Prompt::new(
                title,
                "ikinci çizgiyi, yayı veya daireyi birleşecek tarafa yakın seçin (Shift: keskin köşe)",
            )),
            (Stage::Second, _) => size(Prompt::new(
                title,
                "ikinci çizgiyi ya da aynı çoklu çizginin komşu kenarını seçin (Shift: keskin köşe)",
            )),
            (Stage::Find, Kind::Fillet) => {
                let p = Prompt::new(
                    title,
                    "köşeyi ya da sırayla iki çizgi, yay veya daire seçin",
                );
                back(size(p).option_with("Kırp", "K", trim).also("Trim"))
            }
            (Stage::Find, Kind::Chamfer) => {
                let p = Prompt::new(
                    title,
                    "kesilecek köşeye tıklayın ya da sırayla iki çizgi seçin",
                );
                back(size(p).option_with("Kırp", "K", trim).also("Trim"))
            }
            (Stage::Size, Kind::Fillet) => {
                let p = Prompt::new(
                    title,
                    if self
                        .corner
                        .is_some_and(|c| matches!(c.site, Site::Curves { .. }))
                    {
                        "fareyle yarıçapı belirleyin veya birimli yarıçap yazın"
                    } else {
                        "fareyi kenar boyunca kaydırıp tıklayın ya da yarıçap yazın"
                    },
                );
                let p = match m.fillet_radius {
                    Some(r) => p.option_with("Son yarıçap", "Enter", f.length(r)),
                    None => p,
                };
                p.option_with("Kırp", "K", trim).also("Trim")
            }
            (Stage::Size, Kind::Chamfer) => {
                let p = Prompt::new(
                    title,
                    "ilk ve ikinci kenar mesafesini yazın (10cm;20cm) veya fareyle eşit pah belirleyin",
                );
                let p = match m.chamfer {
                    Some((d1, d2)) => p.option_with("Son mesafe", "Enter", self.cut_text(d1, d2)),
                    None => p,
                };
                p.option_with("Kırp", "K", trim).also("Trim")
            }
        }
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        Flow::Stay
    }

    fn snaps(&self) -> bool {
        false
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.mouse = Some(p.raw);
        if self.stage == Stage::Ask {
            return;
        }
        if self.stage == Stage::Find {
            self.corner = site::corner_at(p, cx);
            if self.corner.is_some() {
                cx.selection.set_hover(None);
                return self.redraw(cx);
            }
        }
        if self.stage != Stage::Size {
            let fillet = self.kind == Kind::Fillet;
            edge::hover(p, cx, |e, d| {
                editable(e, d) && (fillet || !matches!(e, Entity::Arc(_) | Entity::Circle(_)))
            });
        }
        self.redraw(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.mouse = Some(p.raw);
        if self.stage == Stage::Size {
            if let Some(c) = self.corner {
                match self.input_draft {
                    Some(Some(op)) => self.commit(op, cx),
                    Some(None) => cx.say(
                        Level::Warn,
                        "Önce geçerli bir değer yazın veya Esc ile iptal edin.",
                    ),
                    None => self.commit(self.op_for_pull(self.pulled_distance(&c, cx), &c), cx),
                }
            }
            self.see(cx);
            return self.redraw(cx);
        }
        // A click while the size is typed picks nothing: the question stands.
        if self.stage == Stage::Ask {
            return;
        }
        if self.stage == Stage::Find
            && let Some(c) = site::corner_at(p, cx)
        {
            return self.corner_known(c, false, cx);
        }
        let said = cx.log.len();
        let fillet = self.kind == Kind::Fillet;
        let Some(slot) = edge::pick_said(p, cx, |e, d| {
            editable(e, d) && (fillet || !matches!(e, Entity::Arc(_) | Entity::Circle(_)))
        }) else {
            // Keep the actionable locked-layer/filter reason; do not hide it
            // behind a second generic warning in the status bar.
            if cx.log.len() == said {
                let under = cx.spatial.pick_edge(p.raw, cx.pick_tolerance(), |_| true);
                cx.say(Level::Warn, if under.is_some() && fillet {
                    "Yuvarlama için çizgi, yay veya daire seçin. Elips/NURBS ve yaylı çoklu çizgi henüz desteklenmiyor."
                } else if under.is_some() {
                    "Bu araç düz çizgi veya çoklu çizginin düz kenarları arasındaki köşeyi işler. Yay, daire, elips ya da eğri yerine iki düz kenar seçin."
                } else {
                    "Bir köşeye ya da düzenlenebilir bir çizgi veya çoklu çizgi kenarına tıklayın."
                });
            }
            return;
        };
        if self.stage == Stage::Find {
            self.first = Some((slot, p.raw));
            self.stage = Stage::Second;
            cx.selection.set_hover(None);
            return self.redraw(cx);
        }
        let Some(first) = self.first else { return };
        match site::corner_of_picks(first, (slot, p.raw), cx, fillet) {
            Err(error) => cx.say(Level::Warn, error),
            Ok(c) => self.corner_known(c, p.shift, cx),
        }
    }

    fn previews_input(&self) -> bool {
        self.stage == Stage::Size
    }

    fn preview_input(&mut self, text: Option<&str>, cx: &Context<'_>) -> InputPreview {
        self.see(cx);
        if self.stage != Stage::Size {
            self.input_draft = None;
            return InputPreview::Off;
        }
        self.input_draft = text.map(|text| {
            if trim_white(text).is_empty() {
                self.last().or_else(|| {
                    self.corner
                        .filter(|c| matches!(c.site, Site::Lines { .. }))
                        .map(|c| self.op_for_pull(0., &c))
                })
            } else {
                self.op_for_text(text)
            }
        });
        self.redraw(cx);
        if self.input_draft.is_none() {
            InputPreview::Off
        } else if self.input_ready {
            InputPreview::Ready
        } else {
            InputPreview::Invalid
        }
    }

    /// K turns Kırp over (not while the second line is picked), R or M asks the size, G takes the last corner back; in
    /// the size step a typed size applies at once.
    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        let key = upper_tr(trim_white(text));
        let picks = matches!(self.stage, Stage::Find | Stage::Second);
        match (key.as_str(), self.kind) {
            ("K", _) if matches!(self.stage, Stage::Find | Stage::Size) => {
                cx.memory.corner_trim = !cx.memory.corner_trim;
                self.see(cx);
                self.redraw(cx);
                return true;
            }
            ("R", Kind::Fillet) | ("M", Kind::Chamfer) if picks => {
                self.stage = Stage::Ask;
                return true;
            }
            ("G", _) if self.stage == Stage::Find && self.made.any() => {
                self.take_back(cx);
                self.see(cx);
                return true;
            }
            _ => {}
        }
        if self.stage == Stage::Ask {
            // Fareyle: no size known, so the next corner's is pulled.
            if key == "F" {
                match self.kind {
                    Kind::Fillet => cx.memory.fillet_radius = None,
                    Kind::Chamfer => cx.memory.chamfer = None,
                }
            } else if let Some(op) = self.op_for_text(text) {
                self.remember(op, cx);
            } else {
                cx.say(
                    Level::Warn,
                    match self.kind {
                        Kind::Fillet => {
                            "Sıfır veya pozitif bir yarıçap yazın (örnek: 2 ya da 25cm)."
                        }
                        Kind::Chamfer => {
                            "Bir mesafe veya sırasıyla iki kenar mesafesi yazın (örnek: 10cm;20cm)."
                        }
                    },
                );
                return true;
            }
            self.answered();
            self.see(cx);
            return true;
        }
        if self.stage != Stage::Size {
            return false;
        }
        let Some(op) = self.op_for_text(text) else {
            cx.say(Level::Warn, match self.kind {
                Kind::Fillet => "Sıfır veya pozitif bir yarıçap yazın (örnek: 2 ya da 25cm). Enter son yarıçapı uygular; Esc köşe seçimine döner.",
                Kind::Chamfer => "Bir mesafe veya sırasıyla iki kenar mesafesi yazın (örnek: 10cm;20cm). Enter son mesafeleri uygular; Esc köşe seçimine döner.",
            });
            return true;
        };
        self.commit(op, cx);
        self.see(cx);
        self.redraw(cx);
        true
    }

    /// In the size step: the last size, or two separate lines joined at their
    /// meeting point. Anywhere else the tool leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        if self.stage == Stage::Ask {
            self.answered();
            return Flow::Stay;
        }
        if self.stage != Stage::Size {
            return Flow::Exit;
        }
        let Some(c) = self.corner else {
            return Flow::Exit;
        };
        let fallback = matches!(c.site, Site::Lines { .. }).then(|| self.op_for_pull(0.0, &c));
        let op = match self.input_draft {
            Some(op) => op,
            None => self.last().or(fallback),
        };
        match op {
            Some(op) => self.commit(op, cx),
            None => cx.say(
                Level::Warn,
                "Önce fareyle boyutu gösterip tıklayın ya da bir değer yazın.",
            ),
        }
        self.see(cx);
        self.redraw(cx);
        Flow::Stay
    }

    /// Esc steps back to finding a corner; with none picked, the tool leaves.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        if self.stage == Stage::Find {
            return false;
        }
        if self.stage == Stage::Ask {
            self.answered();
            return true;
        }
        self.reset();
        true
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        self.drawn.clone()
    }
}
