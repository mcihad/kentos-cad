//! İç nesneyi kopyala (docs/adr/9508): the objects clicked inside blocks copied into the drawing as objects of their
//! own; the blocks stay. A click takes the piece under it, however deep; Enter ends the picking, then a base point and
//! the copies' place are asked.
//!
//! Nothing is computed here: the piece is what `cad.entities.explode` makes of the block on a reading copy of the
//! drawing, `cad.entities.copy` takes it from there, and `cad.entities.paste` puts it into the drawing.

use kentos_commands::{
    Clip, CommandResult, EntitiesCopy, EntitiesExplode, EntitiesPaste, Entity,
    Vec2 as ContractPoint,
};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::geom::affine::translation;
use kentos_geometry_core::store::Store;
use kentos_geometry_core::store::pick::edge_distance;
use kentos_native_application::{
    ExecutionContext, entities_copy, entities_explode, entities_paste, geometry::drawing_font,
};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::modify::{MAX_GHOSTS, ghosts};
use crate::prompt::Prompt;
use crate::spatial::record;
use crate::tool::{Context, Cursor, Flow, Pointer, Preview, Stroke, Tool};

/// The tool's id: its command is `tool.nestedCopy`.
pub const ID: &str = "nestedCopy";
const LABEL: &str = "İç nesneyi kopyala";
/// How many blocks one inside another a click goes through.
const DEEPEST: usize = 32;

#[derive(Default)]
pub struct NestedCopy {
    /// The objects taken, one copy each.
    clips: Vec<Clip>,
    /// The picking is over: points are asked.
    placing: bool,
    base: Option<Vec2>,
    hover: Option<Vec2>,
    store: Option<Store>,
    ghosts: Vec<Stroke>,
    done: bool,
}

/// The object under `at` in `hit`: itself, or the innermost piece of a block. The refusal's words otherwise.
fn taken(doc: &Document, hit: Uuid, at: Vec2) -> Result<Clip, String> {
    let mut read = doc.reading_copy();
    let font = drawing_font(doc.settings().drawing_font);
    let mut uid = hit;
    for _ in 0..DEEPEST {
        let slot = read.slot_of(uid);
        if !matches!(slot.and_then(|s| read.get(s)), Some(Entity::Insert(_))) {
            break;
        }
        let input = EntitiesExplode {
            uids: vec![uid.to_string()],
            density: None,
            expected_revision: None,
        };
        let pieces = match entities_explode::execute(&mut ExecutionContext::new(&mut read), input) {
            CommandResult::Completed { output, .. } => output,
            CommandResult::Failed { error } => return Err(error.message),
            _ => return Err("Bloğun nesneleri okunamadı.".into()),
        };
        let nearest = pieces
            .changed
            .iter()
            .chain(&pieces.created)
            .filter_map(|u| Uuid::parse_str(u).ok())
            .filter_map(|u| {
                let e = read.get(read.slot_of(u)?)?;
                let (_, _, _, shape) = record(e);
                Some((u, edge_distance(&shape, at, font)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        match nearest {
            Some((piece, _)) => uid = piece,
            None => return Err("Blokta kopyalanacak nesne yok.".into()),
        }
    }
    let input = EntitiesCopy {
        uids: vec![uid.to_string()],
        base: Some(ContractPoint { x: at.x, y: at.y }),
    };
    match entities_copy::answer(&read, &input) {
        CommandResult::Completed { output, .. } => Ok(output),
        CommandResult::Failed { error } => Err(error.message),
        _ => Err("Nesne kopyalanamadı.".into()),
    }
}

/// Whether two copies hold the same object: its shape and look, whatever its new id.
fn same(a: &Clip, b: &Clip) -> bool {
    a.objects == b.objects
}

impl NestedCopy {
    fn pick(&mut self, hit: Slot, at: Vec2, cx: &mut Context<'_>) {
        let locked = cx
            .doc
            .get(hit)
            .is_some_and(|e| cx.doc.layers().is_locked(&e.base().layer_id));
        if locked {
            cx.say(
                Level::Warn,
                "Bu nesne kilitli katmanda; kopyalanmaz. Kilidi Katmanlar panelinden açın.",
            );
            return;
        }
        let Some(uid) = cx.doc.uid(hit) else {
            return;
        };
        match taken(cx.doc, uid, at) {
            Ok(clip) if self.clips.iter().any(|c| same(c, &clip)) => {}
            Ok(clip) => {
                self.clips.push(clip);
                self.store = None;
                self.refresh();
            }
            Err(why) => cx.say(Level::Warn, why),
        }
    }

    fn refresh(&mut self) {
        let clips = &self.clips;
        let store = self.store.get_or_insert_with(|| {
            let mut store = Store::new();
            store.put_many(
                clips
                    .iter()
                    .flat_map(|c| &c.objects)
                    .enumerate()
                    .map(|(i, e)| {
                        let (_, layer, label, shape) = record(e);
                        ((i + 1) as f64, layer, label, shape)
                    }),
            );
            store
        });
        let n = clips.iter().map(|c| c.objects.len()).sum::<usize>();
        let shown = n.min(MAX_GHOSTS);
        let ids: Vec<f64> = (1..=shown).map(|i| i as f64).collect();
        let by = match (self.base, self.hover) {
            (Some(base), Some(at)) => translation(at.x - base.x, at.y - base.y),
            _ => translation(0.0, 0.0),
        };
        self.ghosts = ghosts(&store.transform_outlines(&ids, &[by], shown)).0;
    }

    fn point(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(base) = self.base else {
            self.base = Some(p);
            return;
        };
        self.place(p.x - base.x, p.y - base.y, cx);
    }

    /// The copies moved by (`dx`, `dy`), one undo step.
    fn place(&mut self, dx: f64, dy: f64, cx: &mut Context<'_>) {
        let mut slots = Vec::new();
        let clips = std::mem::take(&mut self.clips);
        let n = clips.len();
        let refused = cx.doc.transact(LABEL, |doc| {
            for clip in clips {
                let at = ContractPoint {
                    x: clip.base.x + dx,
                    y: clip.base.y + dy,
                };
                let input = EntitiesPaste {
                    clip,
                    at: Some(at),
                    as_block: None,
                    conflicts: Default::default(),
                    expected_revision: None,
                };
                match entities_paste::execute(&mut ExecutionContext::new(doc), input) {
                    CommandResult::Completed { output, .. } => slots.extend(
                        output
                            .created
                            .iter()
                            .filter_map(|u| Uuid::parse_str(u).ok())
                            .filter_map(|u| doc.slot_of(u)),
                    ),
                    CommandResult::Failed { error } => return Err(error.message),
                    _ => return Err("Kopya yazılamadı.".to_owned()),
                }
            }
            Ok(())
        });
        self.done = true;
        self.ghosts.clear();
        match refused {
            Ok(()) => {
                cx.selection.set(slots);
                cx.say(Level::Success, format!("{n} iç nesne çizime kopyalandı."));
            }
            Err(why) => cx.say(Level::Error, why),
        }
    }
}

impl Tool for NestedCopy {
    fn cursor(&self) -> Cursor {
        if self.placing {
            Cursor::Cross
        } else {
            Cursor::Pick
        }
    }

    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        if !self.placing {
            return Prompt::new(
                LABEL,
                format!(
                    "blokların içindeki nesnelere tıklayın, Enter ile bitirin ({} seçildi)",
                    self.clips.len()
                ),
            );
        }
        Prompt::new(
            LABEL,
            if self.base.is_none() {
                "taban noktasını belirtin"
            } else {
                "kopyanın yerini belirtin ya da koordinat yazın"
            },
        )
    }

    fn point_count(&self) -> usize {
        usize::from(self.base.is_some())
    }

    fn snaps(&self) -> bool {
        self.placing
    }

    fn accepts_points(&self) -> bool {
        self.placing
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.point(p, cx);
        true
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.base
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.placing {
            self.hover = Some(p.world);
            self.refresh();
        } else {
            let hit = cx.spatial.pick(p.raw, cx.pick_tolerance());
            cx.selection.set_hover(hit);
        }
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        if self.placing {
            self.point(p.world, cx);
        } else if let Some(hit) = cx.spatial.pick(p.raw, cx.pick_tolerance()) {
            self.pick(hit, p.raw, cx);
        }
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        if !self.placing {
            return false;
        }
        let Some(at) = cx.typed_point(text, self.base, self.hover) else {
            return false;
        };
        self.point(at, cx);
        true
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.placing || self.clips.is_empty() {
            return Flow::Exit;
        }
        self.placing = true;
        cx.selection.set_hover(None);
        Flow::Stay
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        if self.base.take().is_some() {
            self.refresh();
            return true;
        }
        if !self.placing && self.clips.pop().is_some() {
            self.store = None;
            self.refresh();
            return true;
        }
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        Preview {
            strokes: self.ghosts.clone(),
            ..Preview::default()
        }
    }

    fn finished(&self) -> bool {
        self.done
    }
}
