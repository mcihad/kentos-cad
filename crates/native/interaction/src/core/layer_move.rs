//! Katmanı eşle, Katmana kopyala (docs/adr/0177 §2) and Etkin katmana taşı (docs/adr/9507 §4), on the
//! selection-first base ([`crate::modify`]): the selected objects (picked first when nothing is
//! selected) go to, or are copied to, a target layer: the layer of an object
//! clicked, or the active one (Etkin katman, E); Etkin katmana taşı asks for none and takes the active one.
//!
//! - One undo step named after the tool: Katmanı eşle through
//!   `cad.entities.set`'s layer, Katmana kopyala through
//!   `cad.entities.transform` (the copies in place with every property), the
//!   copies selected.
//! - Objects on a locked layer are left out and counted; a locked target
//!   refuses and the tool waits for another; the commands' own warnings (a
//!   hidden target) are said.

use kentos_commands::{EntitiesSetProperties, PropertiesOperation};
use kentos_domain::Slot;
use kentos_geometry_core::geom::affine::Affine;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, set};

use crate::Vec2;
use crate::edge;
use crate::format::Format;
use crate::log::Level;
use crate::modify::{Modify, Stages};
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{Context, Flow, Pointer};

/// Katmanı eşle's id: its command is `tool.layerMatch`.
pub const MATCH_ID: &str = "layerMatch";
/// Katmana kopyala's id: its command is `tool.copyToLayer`.
pub const COPY_ID: &str = "copyToLayer";

/// Etkin katmana taşı's id: its command is `tool.layerCurrent` (docs/adr/9507 §4).
pub const CURRENT_ID: &str = "layerCurrent";

/// What the tool does with the selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    /// To a clicked object's layer.
    Match,
    /// Copies onto a clicked object's layer.
    Copy,
    /// To the active layer, asked for nothing.
    Current,
}

/// Katmanı eşle, Katmana kopyala or Etkin katmana taşı, after the selection.
#[derive(Clone, Debug)]
pub struct LayerMove {
    act: Act,
    /// The hovered object's layer name, for the tag.
    target: Option<String>,
}

impl LayerMove {
    fn with(act: Act) -> Modify<Self> {
        Modify::with(Self { act, target: None })
    }

    pub fn layer_match() -> Modify<Self> {
        Self::with(Act::Match)
    }

    pub fn copy_to_layer() -> Modify<Self> {
        Self::with(Act::Copy)
    }

    pub fn to_current() -> Modify<Self> {
        Self::with(Act::Current)
    }

    fn name(&self) -> &'static str {
        match self.act {
            Act::Match => "Katmanı eşle",
            Act::Copy => "Katmana kopyala",
            Act::Current => "Etkin katmana taşı",
        }
    }

    /// The layer of the object at `p`, or what is said when there is none.
    fn to_layer_at(&self, p: Vec2, cx: &mut Context<'_>) -> Flow {
        let layer = cx
            .spatial
            .pick(p, cx.pick_tolerance())
            .and_then(|slot| cx.doc.get(slot))
            .map(|e| e.base().layer_id.clone());
        match layer {
            Some(layer) => self.to_layer(&layer, cx),
            None => {
                cx.say(
                    Level::Warn,
                    "Hedef katmanın bir nesnesine tıklayın ya da Etkin katman (E) seçin.",
                );
                Flow::Stay
            }
        }
    }

    /// Moves or copies the selection to `layer`, then the tool leaves; a
    /// locked target keeps it waiting.
    fn to_layer(&self, layer: &str, cx: &mut Context<'_>) -> Flow {
        let name = cx
            .doc
            .layers()
            .get(layer)
            .map_or_else(|| layer.to_owned(), |n| n.name.clone());
        if cx.doc.layers().is_locked(layer) {
            let verb = if self.act == Act::Copy {
                "kopyalanamaz"
            } else {
                "geçemez"
            };
            cx.say(
                Level::Warn,
                format!(
                    "“{name}” katmanı kilitli; nesneler oraya {verb}. Kilidini Katmanlar panelinden açın."
                ),
            );
            return Flow::Stay;
        }
        let doc = &*cx.doc;
        let all: Vec<Slot> = cx
            .selection
            .ids()
            .iter()
            .copied()
            .filter(|s| doc.get(*s).is_some())
            .collect();
        let free: Vec<Slot> = all
            .iter()
            .copied()
            .filter(|s| doc.get(*s).is_some_and(|e| edge::unlocked(e, doc)))
            .collect();
        if free.len() < all.len() {
            cx.say(
                Level::Warn,
                format!(
                    "{} nesne kilitli katmanda olduğu için atlandı.",
                    all.len() - free.len()
                ),
            );
        }
        let copy = self.act == Act::Copy;
        let objects: Vec<Slot> = if copy {
            free.clone()
        } else {
            free.iter()
                .copied()
                .filter(|s| cx.doc.get(*s).is_some_and(|e| e.base().layer_id != layer))
                .collect()
        };
        if objects.is_empty() {
            if !copy && !free.is_empty() {
                cx.say(
                    Level::Info,
                    format!("Seçili nesneler zaten “{name}” katmanında."),
                );
            }
        } else if copy {
            copy_to(&objects, layer, &name, cx);
        } else {
            move_to(self.name(), &objects, layer, &name, cx);
        }
        Flow::Exit
    }
}

/// The write of Katmanı eşle and Etkin katmana taşı: one `cad.entities.set` in the step `label`.
fn move_to(label: &str, objects: &[Slot], layer: &str, name: &str, cx: &mut Context<'_>) {
    let input = EntitiesSetProperties {
        line_weight_default: false,
        line_pattern: None,
        line_type: None,
        line_type_scale: None,
        transparency: None,
        wipeout: None,
        uids: objects
            .iter()
            .filter_map(|s| cx.doc.uid(*s))
            .map(|u| u.to_string())
            .collect(),
        layer_id: Some(layer.to_owned()),
        color: None,
        line_weight: None,
        symbol: None,
        attrs: None,
        label: None,
        operation: PropertiesOperation::Layer,
        expected_revision: None,
        unlink: false,
        name_text: false,
        by_layer: false,
        blocks: false,
        attachments: None,
    };
    let group = cx.doc.begin_group(label);
    let result = set::execute(&mut ExecutionContext::new(cx.doc), input);
    match points::written(result, cx) {
        Some(out) => {
            cx.doc.end_group(group);
            cx.say(
                Level::Success,
                format!("{} nesne “{name}” katmanına geçti.", out.changed.len()),
            );
        }
        None => cx.doc.cancel_group(group),
    }
}

/// Katmana kopyala's write: `cad.entities.transform`'s copy onto the layer, unmoved, in the step “Katmana kopyala”
/// (docs/adr/0622 §9); every copy keeps its look, attributes, label and symbol, and the copies become the selection.
fn copy_to(objects: &[Slot], layer: &str, name: &str, cx: &mut Context<'_>) {
    let input = kentos_commands::EntitiesTransform {
        uids: objects
            .iter()
            .filter_map(|s| cx.doc.uid(*s))
            .map(|u| u.to_string())
            .collect(),
        transform: kentos_commands::Transform::Move {
            dx: 0.0,
            dy: 0.0,
            dz: None,
        },
        copy: Some(true),
        layer_id: Some(layer.to_owned()),
        expected_revision: None,
    };
    let result =
        kentos_native_application::transform::execute(&mut ExecutionContext::new(cx.doc), input);
    let Some(output) = points::written(result, cx) else {
        return;
    };
    let slots: Vec<Slot> = output
        .created
        .iter()
        .filter_map(|u| kentos_domain::Uuid::parse_str(u).ok())
        .filter_map(|u| cx.doc.slot_of(u))
        .collect();
    let n = slots.len();
    cx.selection.set(slots);
    cx.say(
        Level::Success,
        format!("{n} nesnenin kopyası “{name}” katmanına yazıldı."),
    );
}

impl Stages for LayerMove {
    fn id(&self) -> &'static str {
        match self.act {
            Act::Match => MATCH_ID,
            Act::Copy => COPY_ID,
            Act::Current => CURRENT_ID,
        }
    }

    /// The copies stay selected.
    fn keeps_selection(&self) -> bool {
        self.act == Act::Copy
    }

    fn label(&self) -> &'static str {
        self.name()
    }

    fn begin(&mut self, cx: &mut Context<'_>) -> Flow {
        self.target = None;
        if self.act == Act::Current {
            let active = cx.doc.layers().active().to_owned();
            // A locked active layer is said and the tool leaves: it has no other target to wait for.
            self.to_layer(&active, cx);
            return Flow::Exit;
        }
        Flow::Stay
    }

    fn anchor(&self) -> Option<Vec2> {
        None
    }

    fn snaps(&self) -> bool {
        false
    }

    fn prompt(&self, _n: usize) -> Prompt {
        Prompt::new(self.name(), "hedef katmanın bir nesnesine tıklayın")
            .option("Etkin katman", "E")
    }

    /// A typed point: the object there names the layer.
    fn point(&mut self, p: Vec2, cx: &mut Context<'_>) -> Flow {
        self.to_layer_at(p, cx)
    }

    /// Etkin katman (E): the active layer is the target.
    fn typed(&mut self, text: &str, cx: &mut Context<'_>) -> Option<Flow> {
        if upper_tr(trim_white(text)) != "E" {
            return None;
        }
        let active = cx.doc.layers().active().to_owned();
        Some(self.to_layer(&active, cx))
    }

    fn preview(&self, _hover: Vec2) -> Option<Affine> {
        None
    }

    fn tag(&self, _hover: Vec2, _format: &Format) -> Vec<String> {
        match &self.target {
            Some(name) => vec![
                format!("Hedef: {name}"),
                if self.act == Act::Copy {
                    "Tıklayın: kopyala"
                } else {
                    "Tıklayın: taşı"
                }
                .to_owned(),
            ],
            None => Vec::new(),
        }
    }

    /// A move lights the object under the cursor; a press takes its layer.
    fn pointer(&mut self, p: &Pointer, down: bool, cx: &mut Context<'_>) -> Option<Flow> {
        if down {
            return Some(self.to_layer_at(p.raw, cx));
        }
        let hit = cx.spatial.pick(p.raw, cx.pick_tolerance());
        cx.selection.set_hover(hit);
        self.target = hit.and_then(|slot| cx.doc.get(slot)).map(|e| {
            let id = &e.base().layer_id;
            cx.doc
                .layers()
                .get(id)
                .map_or_else(|| id.clone(), |n| n.name.clone())
        });
        None
    }
}
