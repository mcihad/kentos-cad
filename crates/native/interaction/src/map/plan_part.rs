//! Plandaki yeri (docs/adr/9255): an object drawn before given its part in the zoning plan by a click on its edge,
//! through `cad.zoning.parts.set`, each its own undo step “Plandaki yeri”; the blocks are worked out again in the same
//! step. The parts: Sınır (the plan's boundary: an area, a closed line or a circle), Yol (a line made a road at Yol's
//! width and kind), Bölme çizgisi (a line that divides the blocks it crosses), Elle alan (an area the blocks go round)
//! and Planda değil (no part any more). While the plan has no boundary the tool starts at Sınır.
//!
//! Sınır needs nothing drawn before (docs/adr/9255 §28): a click where no line is starts the boundary's corners, each
//! click one more, Enter closes it (at least three), Backspace takes the last back and Esc drops them; the polygon is
//! drawn and made the plan's boundary in one step “Plan sınırı”.

use kentos_commands::{CommandResult, PlanPart, ZoningPartsSet, ZoningRoadKind};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, zoning_roads};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Memory, OptionChoice, Pointer, Preview, Tag, Tool};
use crate::tool_settings::Setting;

/// Plandaki yeri's id: its command is `tool.planPart`.
pub const ID: &str = "planPart";
pub const LABEL: &str = "Plandaki yeri";

/// The parts the tool gives, by `Memory::plan_part`; the last is none.
pub const PARTS: [(Option<PlanPart>, &str, &str); 5] = [
    (Some(PlanPart::Boundary), "Sınır", "sinir"),
    (Some(PlanPart::Road), "Yol", "yol"),
    (Some(PlanPart::Divider), "Bölme çizgisi", "bolme"),
    (Some(PlanPart::Area), "Elle alan", "alan"),
    (None, "Planda değil", "yok"),
];

/// Plandaki yeri.
#[derive(Clone, Debug, Default)]
pub struct PlanPartTool {
    hover: Option<Vec2>,
    seen: Option<(Memory, Format)>,
    /// Whether the plan has a boundary: the part to start at.
    has_boundary: bool,
    /// The boundary's corners being drawn.
    corners: Vec<Vec2>,
}

/// The step a boundary drawn with the tool is.
pub const BOUNDARY_STEP: &str = "Plan sınırı";

/// Whether the drawing's plan has a boundary.
fn has_boundary(cx: &Context<'_>) -> bool {
    cx.doc
        .entities()
        .any(|e| e.base().look.plan_part == Some(PlanPart::Boundary))
}

impl PlanPartTool {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((*cx.memory, cx.format()));
    }

    fn memory(&self) -> Memory {
        self.seen.map(|(m, _)| m).unwrap_or_default()
    }

    /// The part chosen: the one kept, else Sınır while the plan has no boundary and Bölme çizgisi when it has one.
    fn index(&self) -> usize {
        match self.memory().plan_part {
            Some(i) => usize::from(i).min(PARTS.len() - 1),
            None if self.has_boundary => 2,
            None => 0,
        }
    }

    fn choices(&self) -> Vec<OptionChoice> {
        let now = self.index();
        PARTS
            .iter()
            .enumerate()
            .map(|(i, (_, label, typed))| OptionChoice {
                label: (*label).to_owned(),
                typed: (*typed).to_owned(),
                icon: None,
                preview: None,
                checked: i == now,
                command: None,
            })
            .collect()
    }

    fn choose(&mut self, typed: &str, cx: &mut Context<'_>) -> bool {
        let word = upper_tr(trim_white(typed));
        let Some(i) = PARTS
            .iter()
            .position(|(_, label, code)| upper_tr(label) == word || upper_tr(code) == word)
        else {
            return false;
        };
        cx.memory.plan_part = Some(i as u8);
        self.see(cx);
        true
    }

    /// The object whose edge is at `p` given the part chosen; for Sınır, where no line is (or once corners are being
    /// drawn), a corner of the boundary.
    fn give(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let boundary = PARTS[self.index()].0 == Some(PlanPart::Boundary);
        let picked = if self.corners.is_empty() {
            crate::continuation::pick_at(p, cx)
        } else {
            None
        };
        if boundary && picked.is_none() {
            self.corners.push(p);
            if self.corners.len() == 1 {
                cx.say(
                    Level::Info,
                    "Sınırın köşelerini sırayla tıklayın; Enter sınırı kapatır, Geri tuşu son köşeyi alır, Esc bırakır.",
                );
            }
            return;
        }
        let Some(slot) = picked else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde çizgi ya da alan yok; plandaki yeri verilecek nesnenin kenarına tıklayın.",
            );
            return;
        };
        self.give_all(&[slot], cx);
    }

    /// The objects `slots` given the part chosen, in one step (Çizgiden yol: the lines selected, Enter).
    fn give_all(&mut self, slots: &[kentos_domain::Slot], cx: &mut Context<'_>) -> bool {
        let (part, label, _) = PARTS[self.index()];
        let m = self.memory();
        let road = part == Some(PlanPart::Road);
        let input = ZoningPartsSet {
            uids: slots.iter().map(|s| crate::edge::uid(cx.doc, *s)).collect(),
            part,
            width: road.then_some(m.plan_road_width),
            kind: road.then(|| {
                ZoningRoadKind::ALL
                    [usize::from(m.plan_road_kind).min(ZoningRoadKind::ALL.len() - 1)]
            }),
            turn: None,
            expected_revision: None,
        };
        let result = zoning_roads::parts::execute(&mut ExecutionContext::new(cx.doc), input);
        let Some(out) = points::written(result, cx) else {
            return false;
        };
        let what = match out.uids.len() {
            1 => "Nesne".to_owned(),
            n => format!("{n} nesne"),
        };
        let said = match part {
            Some(_) => format!(
                "{what} planın {} oldu. Planda {} ada.",
                label.to_lowercase(),
                out.blocks
            ),
            None => format!(
                "{what} artık planın parçası değil. Planda {} ada.",
                out.blocks
            ),
        };
        cx.say(Level::Success, said);
        self.has_boundary = has_boundary(cx);
        true
    }
}

impl PlanPartTool {
    /// The boundary's corners drawn as a polygon and made the plan's boundary, one step “Plan sınırı”.
    fn close_boundary(&mut self, cx: &mut Context<'_>) {
        if self.corners.len() < 3 {
            cx.say(
                Level::Warn,
                "Sınırın en az üç köşesi olur; köşeleri tıklamayı sürdürün ya da Esc ile bırakın.",
            );
            return;
        }
        let pts = points::wire_all(&self.corners);
        let group = cx.doc.begin_group(BOUNDARY_STEP);
        let made = points::write_objects(
            vec![kentos_commands::EntityGeometry::Polygon {
                pts,
                bulges: None,
                holes: None,
                zs: None,
                parts: None,
            }],
            None,
            cx,
        );
        let Some(made) = made else {
            cx.doc.cancel_group(group);
            return;
        };
        let input = ZoningPartsSet {
            uids: made.created,
            part: Some(PlanPart::Boundary),
            width: None,
            kind: None,
            turn: None,
            expected_revision: None,
        };
        let result = zoning_roads::parts::execute(&mut ExecutionContext::new(cx.doc), input);
        let Some(out) = points::written(result, cx) else {
            cx.doc.cancel_group(group);
            return;
        };
        cx.doc.end_group(group);
        cx.say(
            Level::Success,
            format!(
                "Plan sınırı çizildi: {} köşe. Şimdi Yol ya da Izgara ile yolları çizin; adalar yolların arasında kendiliğinden oluşur. Planda {} ada.",
                self.corners.len(),
                out.blocks
            ),
        );
        self.corners.clear();
        self.has_boundary = true;
        // Done with the boundary: the next click gives a part, by default a dividing line.
        cx.memory.plan_part = None;
        self.see(cx);
    }
}

impl Tool for PlanPartTool {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let (_, label, _) = PARTS[self.index()];
        Prompt::new(
            LABEL,
            "plandaki yeri verilecek çizginin ya da alanın kenarına tıklayın",
        )
        .option_with("Yer", "Y", label)
    }

    fn point_count(&self) -> usize {
        self.corners.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.has_boundary = has_boundary(cx);
        self.see(cx);
        Flow::Stay
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.give(p, cx);
        self.see(cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.hover = Some(p.world);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.accept_point(p.world, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        let typed = upper_tr(trim_white(text));
        if typed == "Y" {
            let next = (self.index() + 1) % PARTS.len();
            cx.memory.plan_part = Some(next as u8);
            self.see(cx);
            return true;
        }
        if self.choose(text, cx) {
            return true;
        }
        // A point typed: the object whose edge is there.
        match cx.typed_point(text, None, self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key == "Y" {
            self.choices()
        } else {
            Vec::new()
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        key == "Y" && self.choose(typed, cx)
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let (part, _, _) = PARTS[self.index()];
        let mut out = vec![Setting::choice("Y", "Yer", self.choices())];
        if part == Some(PlanPart::Road) {
            out.push(
                Setting::text("G", "Genişlik", f.length(self.memory().plan_road_width)).read_only(),
            );
        }
        out.push(Setting::hint(
            "H",
            "Nasıl",
            match part {
                Some(PlanPart::Boundary) => {
                    "Plan onama sınırı olacak kapalı çizginin, alanın ya da dairenin kenarına tıklayın. Adalar sınırın \
                     içinde, yolların bıraktığı yerde oluşur."
                }
                Some(PlanPart::Road) => {
                    "Yol yapılacak çizginin kenarına tıklayın; Yol aracının genişliği ve türüyle yol olur, adalar \
                     ona göre yeniden oluşur. Çizgiler seçiliyken Enter hepsini tek adımda yol yapar."
                }
                Some(PlanPart::Divider) => {
                    "Adayı bölecek çizgiye tıklayın: ada ayrım çizgisi, farklı kullanım ya da yapılaşma koşulunun \
                     sınırı. Ucu adanın içinde kalırsa ilk değdiği kenara uzar."
                }
                Some(_) => {
                    "Elle çizilmiş alanın kenarına tıklayın: adalar onun çevresinden geçer, yollar değişse de \
                     korunur."
                }
                None => "Planın parçası olmaktan çıkacak nesnenin kenarına tıklayın.",
            },
        ));
        out
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        key == "Y" && self.choose(value, cx)
    }

    /// Enter closes the boundary being drawn; with objects selected it gives them all the part, one step (Çizgiden
    /// yol); with neither, the tool leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if !self.corners.is_empty() {
            self.close_boundary(cx);
            return Flow::Stay;
        }
        let selected: Vec<kentos_domain::Slot> = cx.selection.ids().to_vec();
        if selected.is_empty() {
            return Flow::Exit;
        }
        if self.give_all(&selected, cx) {
            cx.selection.clear();
        }
        Flow::Stay
    }

    /// Esc drops the boundary's corners being drawn.
    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        let had = !self.corners.is_empty();
        self.corners.clear();
        had
    }

    /// Backspace takes the last corner back; else nothing of its own: Ctrl+Z undoes the drawing's last step.
    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        self.corners.pop().is_some()
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        if let Some(h) = self.hover {
            let (_, label, _) = PARTS[self.index()];
            let line = if self.corners.is_empty() {
                label.to_owned()
            } else {
                // The boundary being drawn, closed through the cursor.
                let mut ring = self.corners.clone();
                ring.push(h);
                preview.ring = Some(ring);
                format!("Sınır · {} köşe · Enter kapatır", self.corners.len() + 1)
            };
            preview.tag = Some(Tag {
                at: h,
                lines: vec![line],
            });
        }
        preview
    }
}

/// The written result's blocks, for a reader that runs the command itself.
pub fn blocks_of(result: &CommandResult<kentos_commands::ZoningPartsSetDone>) -> Option<u32> {
    match result {
        CommandResult::Completed { output, .. } => Some(output.blocks),
        _ => None,
    }
}
