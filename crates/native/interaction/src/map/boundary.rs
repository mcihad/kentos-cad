//! İçine tıklayarak alan: the web's `BoundaryTool` (`apps/web/src/tools/areaTools.ts`),
//! step for step (docs/adr/0065). A click inside a region the visible line
//! work closes makes it an area on the active layer; closed groups inside it are holes unless Adalar
//! is off. The boundary set is the view's visible objects, or one layer's,
//! picked by an object of it (Sınır katmanı, K). The product command
//! `cad.entities.boundary` does the work (docs/adr/0254 §6): the region
//! under the cursor is its own (`region_in`, its faces kept while the
//! drawing and the view stay), the click its execute, one undo step
//! “Alan oluştur” on the active layer; its refusals and warnings are the tool's.

use kentos_commands::{EntitiesBoundary, NewLook, TrimBoundaries};
use kentos_domain::Slot;
use kentos_geometry_core::entity::polygon_ring;
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::region::net_area;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::region::RegionCache;
use kentos_native_application::{ExecutionContext, entities_boundary};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, wire};
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{self, Context, Flow, Memory, Pointer, Preview, Tag, Tone, Tool};

/// The tool's id: its command is `tool.boundary`.
pub const ID: &str = "boundary";
pub const LABEL: &str = "İçine tıklayarak alan";

/// The boundary tool.
#[derive(Default)]
pub struct Boundary {
    picking_layer: bool,
    /// Only this layer's line work bounds the regions; none, every visible layer's.
    layer: Option<String>,
    layer_name: Option<String>,
    /// The command's faces, kept while the drawing, the view and the layer stay.
    cache: RegionCache,
    /// Where the cursor is and the region around it.
    hover: Option<(Vec2, Option<Area>)>,
    memory: Memory,
}

impl Boundary {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.memory = *cx.memory;
        self.layer_name = self.layer.as_deref().map(|id| {
            cx.doc
                .layers()
                .get(id)
                .map_or_else(|| "—".to_owned(), |n| n.name.clone())
        });
    }

    /// The command's input for a click at `p`: the view's objects (or the
    /// boundary layer's), the active layer, the current colour and weight.
    fn request(&self, p: Vec2, cx: &Context<'_>) -> EntitiesBoundary {
        let view = cx.view.visible();
        EntitiesBoundary {
            at: wire(p),
            layer_id: cx.doc.layers().active().to_owned(),
            boundaries: Some(TrimBoundaries::Area {
                min: wire(Vec2::new(view.min_x, view.min_y)),
                max: wire(Vec2::new(view.max_x, view.max_y)),
            }),
            boundary_layer: self.layer.clone(),
            islands: Some(cx.memory.boundary_islands),
            look: NewLook {
                color: cx.draft.color_text(),
                line_weight: cx.draft.line_weight,
                attrs: cx.template_attrs(None),
                label: cx.template_label(),
                symbol: cx.template_symbol(),
            },
            expected_revision: None,
        }
    }

    fn face_at(&mut self, p: Vec2, cx: &Context<'_>) -> Option<Area> {
        let input = self.request(p, cx);
        entities_boundary::region_in(cx.doc, Some(cx.spatial.store()), &input, &mut self.cache)
    }

    /// The region around `p` becomes an area (the web's `pointerDown`).
    fn make(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(area) = self.face_at(p, cx) else {
            cx.say(
                Level::Warn,
                "Tıklanan yer kapalı bir bölgenin içinde değil. Bölgeyi saran çizgiler birleşmeli ya da kesişmeli; görünüm dışındaki çizgiler sayılmaz.",
            );
            return;
        };
        // The same region already an area on the target layer (UR2-013: a second click wrote a second, unseen copy):
        // it is selected and said; a copy is drawn on purpose with another layer active.
        let layer = cx.doc.layers().active().to_owned();
        if let Some(slot) = same_area(cx.doc, &layer, &area) {
            cx.selection.set([slot]);
            let name = cx
                .doc
                .layers()
                .get(&layer)
                .map_or_else(|| layer.clone(), |n| n.name.clone());
            cx.say(
                Level::Info,
                format!(
                    "Bu bölge “{name}” katmanında zaten bir alan (#{}); yeni alan yazılmadı, var olan seçildi. Kopya \
                     için başka bir katmanı etkin yapın.",
                    slot.0
                ),
            );
            return;
        }
        let input = self.request(p, cx);
        let result = {
            let mut ecx = ExecutionContext::with_store(cx.doc, cx.spatial.store());
            entities_boundary::execute(&mut ecx, input)
        };
        let Some(out) = points::written(result, cx) else {
            return;
        };
        let slots: Vec<Slot> = out.ids.iter().map(|&id| Slot(id)).collect();
        cx.selection.set(slots);
        let holes = if area.holes.is_empty() {
            String::new()
        } else {
            format!(", {} ada (delik)", area.holes.len())
        };
        let size = cx.format().area(net_area(&area));
        cx.say(Level::Success, format!("Alan oluşturuldu: {size}{holes}."));
    }
}

/// An area on `layer` bounded as `area` is: its outer ring and holes the same corners, from any start and either way
/// round, straight edges alike (a bulge's region is never taken for a straight one).
fn same_area(doc: &kentos_domain::Document, layer: &str, area: &Area) -> Option<Slot> {
    fn same_ring(a: &[kentos_commands::Vec2], b: &[Vec2]) -> bool {
        let n = a.len();
        if n != b.len() || n < 3 {
            return false;
        }
        let eq = |p: &kentos_commands::Vec2, q: &Vec2| p.x == q.x && p.y == q.y;
        (0..n).any(|s| {
            (0..n).all(|i| eq(&a[(s + i) % n], &b[i]))
                || (0..n).all(|i| eq(&a[(s + n - i) % n], &b[i]))
        })
    }
    let straight = |r: &kentos_geometry_core::geom::arrangement::Ring| {
        r.bulges
            .as_ref()
            .is_none_or(|b| b.iter().all(|x| *x == 0.0))
    };
    if !straight(&area.outer) || !area.holes.iter().all(straight) {
        return None;
    }
    doc.layer_slots(layer)
        .find_map(|(_, slot)| match doc.get(slot)? {
            kentos_commands::Entity::Polygon(p)
                if p.bulges
                    .as_ref()
                    .is_none_or(|b| b.iter().all(|x| *x == 0.0))
                    && same_ring(&p.pts, &area.outer.pts)
                    && p.holes.as_ref().map_or(0, Vec::len) == area.holes.len()
                    && area.holes.iter().all(|h| {
                        p.holes.iter().flatten().any(|ph| {
                            ph.bulges
                                .as_ref()
                                .is_none_or(|b| b.iter().all(|x| *x == 0.0))
                                && same_ring(&ph.pts, &h.pts)
                        })
                    }) =>
            {
                Some(slot)
            }
            _ => None,
        })
}

impl Tool for Boundary {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        if self.picking_layer {
            return Prompt::new(LABEL, "sınır olacak katmandan bir nesneye tıklayın")
                .option("Tüm katmanlar", "K");
        }
        Prompt::new(LABEL, "alanı oluşturulacak bölgenin içine tıklayın")
            .option_with(
                "Adalar",
                "A",
                if self.memory.boundary_islands {
                    "delik olur"
                } else {
                    "yok sayılır"
                },
            )
            .option_with(
                "Sınır katmanı",
                "K",
                self.layer_name.clone().unwrap_or_else(|| "tümü".to_owned()),
            )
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
        if self.picking_layer {
            let hit = cx.spatial.pick(p.raw, cx.pick_tolerance());
            cx.selection.set_hover(hit);
            return;
        }
        let area = self.face_at(p.raw, cx);
        self.hover = Some((p.raw, area));
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        if self.picking_layer {
            let Some(layer) = cx
                .spatial
                .pick(p.raw, cx.pick_tolerance())
                .and_then(|s| cx.doc.get(s))
                .map(|e| e.base().layer_id.clone())
            else {
                cx.say(
                    Level::Warn,
                    "Sınır katmanını seçmek için bir nesneye tıklayın.",
                );
                return;
            };
            self.layer = Some(layer);
            self.picking_layer = false;
            cx.selection.set_hover(None);
            self.see(cx);
            return;
        }
        self.make(p.raw, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let done = match upper_tr(trim_white(text)).as_str() {
            "A" if !self.picking_layer => {
                cx.memory.boundary_islands = !cx.memory.boundary_islands;
                if let Some((at, _)) = self.hover {
                    let area = self.face_at(at, cx);
                    self.hover = Some((at, area));
                }
                true
            }
            "K" => {
                if self.picking_layer || self.layer.is_some() {
                    self.layer = None;
                    self.picking_layer = false;
                } else {
                    self.picking_layer = true;
                }
                cx.selection.set_hover(None);
                true
            }
            _ => false,
        };
        self.see(cx);
        done
    }

    /// Enter, Space or a quick right click leave the tool.
    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    /// Esc leaves the layer picking first.
    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if !self.picking_layer {
            return false;
        }
        self.picking_layer = false;
        cx.selection.set_hover(None);
        true
    }

    /// The tool takes nothing back itself: Ctrl+Z is the drawing's.
    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    /// The region under the cursor filled lightly, its area and holes by it.
    fn preview(&self, format: &Format) -> Preview {
        let Some((at, Some(area))) = self.hover.as_ref().filter(|_| !self.picking_layer) else {
            return Preview::default();
        };
        let mut lines = vec![format.area(net_area(area))];
        if !area.holes.is_empty() {
            lines.push(format!("{} ada", area.holes.len()));
        }
        Preview {
            areas: vec![tool::Area {
                rings: std::iter::once(&area.outer)
                    .chain(&area.holes)
                    .map(|r| polygon_ring(&r.pts, r.bulges.as_deref()))
                    .collect(),
                fill: 0.16,
                width: 2.0,
                dash: None,
                fill_tone: Tone::Accent,
            }],
            tag: Some(Tag { at: *at, lines }),
            ..Preview::default()
        }
    }
}
