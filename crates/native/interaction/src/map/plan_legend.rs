//! İmar planı lejandı (docs/adr/9255 §21): a click places the legend of the uses the plan has, its top left there, on
//! the plan's notes layer (the active layer when the drawing has none), the old legend taken away: one undo step. The
//! swatches follow the cursor as the command would draw them. It writes through `cad.zoning.legend`: its preview is
//! the command's plan, its click the command. The tool leaves once the legend is placed.

use kentos_commands::{CommandResult, EntityGeometry, ZoningLegend, codes};
use kentos_native_application::{ExecutionContext, zoning_legend, zoning_roads};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, wire};
use crate::prompt::Prompt;
use crate::tool::{Area, Context, Cursor, Flow, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::Setting;

/// İmar planı lejandı's id: its command is `tool.planLegend`.
pub const ID: &str = "planLegend";

/// What the plan answered: how many uses and the swatches' rings.
type Seen = (usize, Vec<Vec<Vec2>>);

/// İmar planı lejandı.
#[derive(Clone, Debug, Default)]
pub struct PlanLegend {
    hover: Option<Vec2>,
    /// The plan's answer as the pointer last moved: its uses and its swatches, or why it would be refused.
    seen: Option<Result<Seen, String>>,
    done: bool,
}

/// The layer the legend goes on: the plan's notes layer, else the active one.
pub fn layer_of(cx: &Context<'_>) -> String {
    zoning_roads::class_layer(cx.doc, "plan-notu")
        .unwrap_or_else(|| cx.doc.layers().active().to_owned())
}

impl PlanLegend {
    pub fn new() -> Self {
        Self::default()
    }

    fn request(at: Vec2, cx: &Context<'_>) -> ZoningLegend {
        ZoningLegend {
            at: wire(at),
            layer_id: layer_of(cx),
            height: None,
            expected_revision: None,
        }
    }
}

impl Tool for PlanLegend {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        zoning_legend::STEP
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn point_count(&self) -> usize {
        0
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(zoning_legend::STEP, "lejandın sol üst köşesine tıklayın")
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if zoning_legend::rows(cx.doc).is_empty() {
            cx.say(
                Level::Info,
                "Planda kullanımı yazılı karar alanı yok: önce Kullanım'la adalara kullanım verin.",
            );
            return Flow::Exit;
        }
        Flow::Stay
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        let input = Self::request(p.world, cx);
        self.seen = Some(match zoning_legend::plan_in(cx.doc, &input) {
            CommandResult::Completed { output, .. } => {
                let swatches = output
                    .objects
                    .iter()
                    .filter_map(|o| match &o.geometry {
                        EntityGeometry::Polygon { pts, .. }
                        | EntityGeometry::Polyline { pts, .. } => {
                            Some(pts.iter().map(|q| Vec2::new(q.x, q.y)).collect())
                        }
                        _ => None,
                    })
                    .collect();
                Ok((output.rows.len(), swatches))
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Err(match error.code.as_str() {
                codes::NO_PLAN_AREAS => "Planda kullanım yok".to_owned(),
                _ => error.message,
            }),
            CommandResult::Queued { .. } | CommandResult::Cancelled => Err(String::new()),
        });
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let input = Self::request(p.world, cx);
        let result = zoning_legend::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        let Some(made) = points::written(result, cx) else {
            return;
        };
        let replaced = if made.removed.is_empty() {
            ""
        } else {
            "; eskisinin yerini aldı"
        };
        cx.say(
            Level::Success,
            format!(
                "İmar planı lejandı yerleşti: {} kullanım{replaced}.",
                made.rows.len()
            ),
        );
        self.done = true;
    }

    fn input(&mut self, _text: &str, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        vec![Setting::hint(
            "P",
            "Nasıl",
            "Lejandın sol üst köşesine tıklayın. Yalnız planda olan kullanımlar yazılır: MPYY lejandının grup adlarının \
             altında, plandaki dolgularıyla. Lejant Plan notları katmanına çizilir; yeniden çizilince eskisinin yerini \
             alır.",
        )]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn finished(&self) -> bool {
        self.done
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        let Some(at) = self.hover else {
            return preview;
        };
        let line = match &self.seen {
            Some(Ok((n, swatches))) => {
                for ring in swatches {
                    preview.areas.push(Area {
                        rings: vec![ring.clone()],
                        fill: 0.14,
                        width: 1.2,
                        dash: None,
                        fill_tone: Tone::Accent,
                    });
                }
                format!("Lejant: {n} kullanım")
            }
            Some(Err(why)) => why.clone(),
            None => String::new(),
        };
        preview.tag = Some(Tag {
            at,
            lines: vec![line],
        });
        preview.tag_tone = if matches!(self.seen, Some(Ok(_))) {
            Tone::Accent
        } else {
            Tone::Danger
        };
        preview
    }
}
