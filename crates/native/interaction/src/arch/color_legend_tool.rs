//! Renk planı lejandı (docs/adr/8176 §3.3): a click places the colour plan's legend of the active storey's rooms, its
//! top left there, on the legends' layer (MM-XXXX-LEJANT), the old legend taken away: one undo step. Without a colour
//! plan it says where to choose one. The tool leaves once the legend is placed. It writes through `cad.legends.colors`:
//! its preview is the command's plan, its click the command.

use kentos_commands::{CommandResult, LegendsColors, codes};
use kentos_native_application::{ExecutionContext, color_legend};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, wire};
use crate::prompt::Prompt;
use crate::tool::{Context, Cursor, Flow, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::Setting;

pub const ID: &str = "colorLegend";

/// Renk planı lejandı.
#[derive(Clone, Debug, Default)]
pub struct ColorLegendTool {
    hover: Option<Vec2>,
    /// The plan's answer as the pointer last moved: its rows, or why it would be refused.
    seen: Option<Result<usize, String>>,
    done: bool,
}

impl ColorLegendTool {
    pub fn new() -> Self {
        Self::default()
    }

    fn request(at: Vec2, layer: String, cx: &Context<'_>) -> LegendsColors {
        LegendsColors {
            at: wire(at),
            layer_id: layer,
            level: cx.level.map(str::to_owned),
            height: None,
            expected_revision: None,
        }
    }
}

impl Tool for ColorLegendTool {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        color_legend::STEP
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        Some(crate::arch_layer::Kind::Legend)
    }

    fn point_count(&self) -> usize {
        0
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(color_legend::STEP, "lejandın sol üst köşesine tıklayın")
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if cx.doc.color_plan().is_none() {
            cx.say(
                Level::Info,
                "Renk planı kapalı: önce Mahal ▸ Renk planı'ndan bir şema seçin.",
            );
            return Flow::Exit;
        }
        Flow::Stay
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        let layer = crate::arch_layer::planned(&crate::arch_layer::Kind::Legend, cx);
        let input = Self::request(p.world, layer, cx);
        self.seen = Some(match color_legend::plan_in(cx.doc, &input) {
            CommandResult::Completed { output, .. } => Ok(output.rows.len()),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Err(match error.code.as_str() {
                codes::NO_COLOR_PLAN => "Renk planı kapalı".to_owned(),
                codes::NO_SPACES => "Bu katta mahal yok".to_owned(),
                _ => error.message,
            }),
            CommandResult::Queued { .. } | CommandResult::Cancelled => Err(String::new()),
        });
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let mut out = None;
        // The legend's layer, opened when the drawing lacks it, and the legend: one undo step under the tool's name.
        let group = cx.doc.begin_group(color_legend::STEP);
        crate::arch_layer::writing(&crate::arch_layer::Kind::Legend, cx, |layer, cx| {
            let input = Self::request(p.world, layer.to_owned(), cx);
            let result = color_legend::execute(
                &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
                input,
            );
            out = points::written(result, cx);
            out.is_some()
        });
        let Some(made) = out else {
            cx.doc.cancel_group(group);
            return;
        };
        cx.doc.end_group(group);
        cx.say(
            Level::Success,
            format!("Renk planı lejandı yerleşti: {} satır.", made.rows.len()),
        );
        self.done = true;
    }

    fn input(&mut self, _text: &str, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        vec![Setting::hint(
            "P",
            color_legend::STEP,
            "Etkin katın mahallerinin renk planı lejandını tıklanan yere çizer: her renk, mahal sayısı ve alanıyla. \
             Lejant yeniden çizilince eskisinin yerini alır. Renk planı Mahal ▸ Renk planı'ndan seçilir.",
        )]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn finished(&self) -> bool {
        self.done
    }

    fn preview(&self, _format: &Format) -> Preview {
        Preview {
            tag: self.hover.map(|at| Tag {
                at,
                lines: vec![match &self.seen {
                    Some(Ok(n)) => format!("Lejant: {n} satır"),
                    Some(Err(why)) => why.clone(),
                    None => String::new(),
                }],
            }),
            tag_tone: if matches!(self.seen, Some(Ok(_))) {
                Tone::Accent
            } else {
                Tone::Danger
            },
            ..Preview::default()
        }
    }
}
