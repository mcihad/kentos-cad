//! Katmana göre yap (docs/adr/9507 §13), on the selection-first base ([`crate::modify`]): the selected objects (picked
//! first when nothing is selected) give up their own colour, line type, weight and transparency, so each follows its
//! layer. When blocks are among them the tool asks whether their contents follow their layers too, Evet by default.
//! One `cad.entities.set` with `byLayer`, one undo step.

use kentos_commands::{EntitiesSetProperties, Entity, PropertiesOperation};
use kentos_geometry_core::geom::affine::Affine;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, set};

use crate::Vec2;
use crate::log::Level;
use crate::modify::{Modify, Stages};
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow};

/// Its command is `tool.setByLayer`.
pub const ID: &str = "setByLayer";
const LABEL: &str = "Katmana göre yap";

#[derive(Clone, Debug)]
pub struct ByLayer;

impl ByLayer {
    pub fn tool() -> Modify<Self> {
        Modify::with(Self)
    }
}

fn write(blocks: bool, cx: &mut Context<'_>) -> Flow {
    let uids: Vec<String> = cx
        .selection
        .ids()
        .iter()
        .filter_map(|s| cx.doc.uid(*s))
        .map(|u| u.to_string())
        .collect();
    let chosen = uids.len();
    let mut input = EntitiesSetProperties::new(uids, PropertiesOperation::ByLayer);
    input.by_layer = true;
    input.blocks = blocks;
    let result = set::execute(&mut ExecutionContext::new(cx.doc), input);
    if let Some(out) = points::written(result, cx) {
        let words = match (out.changed.len(), out.blocks.len()) {
            (0, 0) => {
                cx.say(
                    Level::Info,
                    format!("{chosen} nesnenin görünüşü zaten katmanına göre."),
                );
                return Flow::Exit;
            }
            (n, 0) => format!(
                "{n} nesne katmanının rengini, çizgi tipini, kalınlığını ve saydamlığını aldı."
            ),
            (0, b) => format!(
                "{b} bloğun içindeki nesneler katmanına göre oldu; bloğun bütün yerleştirmeleri değişti."
            ),
            (n, b) => format!(
                "{n} nesne ve {b} bloğun içindekiler katmanına göre oldu; o blokların bütün yerleştirmeleri değişti."
            ),
        };
        cx.say(Level::Success, words);
    }
    Flow::Exit
}

impl Stages for ByLayer {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        let blocks = cx
            .selection
            .ids()
            .iter()
            .any(|s| matches!(cx.doc.get(*s), Some(Entity::Insert(_))));
        if blocks {
            return Flow::Stay;
        }
        write(false, cx)
    }

    fn anchor(&self) -> Option<Vec2> {
        None
    }

    fn snaps(&self) -> bool {
        false
    }

    fn prompt(&self, _n: usize) -> Prompt {
        Prompt::new(
            LABEL,
            "blokların içindekiler de katmanına göre olsun mu? <Evet>",
        )
        .option("Evet", "E")
        .option("Hayır", "H")
    }

    /// A click in the drawing answers nothing.
    fn point(&mut self, _p: Vec2, _cx: &mut Context<'_>) -> Flow {
        Flow::Stay
    }

    fn typed_points(&self) -> bool {
        false
    }

    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow> {
        match upper_tr(trim_white(text)).as_str() {
            "E" | "EVET" => Some(write(true, cx)),
            "H" | "HAYIR" => Some(write(false, cx)),
            _ => None,
        }
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        write(true, cx)
    }

    fn preview(&self, _hover: Vec2) -> Option<Affine> {
        None
    }
}
