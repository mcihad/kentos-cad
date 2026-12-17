//! Yapı yaklaşma sınırı (docs/adr/9255 §19): the setback lines of a parcel, or of every parcel of a block, through
//! `cad.zoning.setbacks.draw`. The parcel under the cursor is shown, else the block (with Shift the block always: every
//! parcel of it); a click draws, one step
//! “Yapı yaklaşma sınırı”, and says how many lines and where TAKS is the smaller. The tool stays for the next.

use kentos_commands::{CommandResult, Entity, PARCEL_LAYER, ZoningSetbacksDraw};
use kentos_native_application::zoning_setbacks;

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_brush;
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Area, Context, Cursor, Flow, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::Setting;

/// Yapı yaklaşma sınırı's id: its command is `tool.planSetbacks`.
pub const ID: &str = "planSetbacks";
pub const LABEL: &str = "Yapı yaklaşma sınırı";

/// Yapı yaklaşma sınırı.
#[derive(Clone, Debug, Default)]
pub struct PlanSetbacks {
    hover: Option<Vec2>,
    /// The object under the cursor and whether it is a parcel; its rings.
    under: Option<(kentos_domain::Slot, bool)>,
    rings: Vec<Vec<Vec2>>,
    /// Shift held: the block.
    whole: bool,
}

/// The parcel under `p`: an area of the parcel layer, the smallest.
fn parcel_at(p: Vec2, cx: &Context<'_>) -> Option<kentos_domain::Slot> {
    cx.spatial
        .containing(p)
        .into_iter()
        .map(|(s, _)| s)
        .find(|s| {
            cx.doc.get(*s).is_some_and(|e| {
                matches!(e, Entity::Polygon(_))
                    && e.base().layer_id == PARCEL_LAYER
                    && crate::edge::unlocked(e, cx.doc)
            })
        })
}

impl PlanSetbacks {
    pub fn new() -> Self {
        Self::default()
    }

    fn find(&mut self, p: Vec2, cx: &Context<'_>) {
        let parcel = if self.whole { None } else { parcel_at(p, cx) };
        self.under = parcel
            .map(|s| (s, true))
            .or_else(|| plan_brush::area_at(p, cx).map(|s| (s, false)));
        self.rings = self
            .under
            .map(|(s, _)| plan_brush::rings(s, cx))
            .unwrap_or_default();
    }

    fn draw(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.find(p, cx);
        let Some((slot, _)) = self.under else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde parsel ya da ada yok; parselin ya da adanın içine tıklayın.",
            );
            return;
        };
        let input = ZoningSetbacksDraw {
            uids: vec![crate::edge::uid(cx.doc, slot)],
            expected_revision: None,
        };
        let result = zoning_setbacks::execute(
            &mut kentos_native_application::ExecutionContext::new(cx.doc),
            input,
        );
        if let Some(out) = points::written(result, cx) {
            let taks = out.parcels.iter().filter(|r| r.taks_governs).count();
            let mut said = format!("{} parselin yapı yaklaşma sınırı çizildi.", out.uids.len());
            if taks > 0 {
                said.push_str(&format!(
                    " {taks} parselde TAKS daha küçük; o geçerli (PAİY 20/3)."
                ));
            }
            cx.say(Level::Success, said);
        }
    }
}

impl Tool for PlanSetbacks {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(LABEL, "sınırı çizilecek parsele ya da adaya tıklayın")
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if crate::plan_brush::said_no_blocks(cx) {
            return Flow::Exit;
        }
        Flow::Stay
    }

    fn snaps(&self) -> bool {
        false
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.draw(p, cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.raw);
        self.whole = p.shift;
        self.find(p.raw, cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.whole = p.shift;
        self.draw(p.raw, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        match cx.typed_point(text, None, self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        vec![Setting::hint(
            "H",
            "Nasıl",
            "Parsele tıklayın; Shift ile tıklayınca adanın bütün parsellerine çizilir. Yola bakan kenar ön, karşısı arka, kalanlar yan bahçedir; \
             mesafeler adanın çekmeleri, yoksa yönetmeliğinkiler (ön 5, yan ve arka 3 m, 4 katın üstündeki her kat \
             0,50 m). Sınır kesik çizgiyle çizilir, öncekinin yerine geçer.",
        )]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        let (Some(h), Some((_, parcel))) = (self.hover, self.under) else {
            return preview;
        };
        preview.areas.push(Area {
            rings: self.rings.clone(),
            fill: 0.14,
            width: 1.4,
            dash: None,
            fill_tone: Tone::Accent,
        });
        preview.tag = Some(Tag {
            at: h,
            lines: vec![if parcel {
                "Parsel".to_owned()
            } else {
                "Adanın bütün parselleri".to_owned()
            }],
        });
        preview
    }
}

/// The written answer's line count, for a reader that runs the command itself.
pub fn lines_of(result: &CommandResult<kentos_commands::ZoningSetbacksDrawn>) -> Option<usize> {
    match result {
        CommandResult::Completed { output, .. } => Some(output.uids.len()),
        _ => None,
    }
}
