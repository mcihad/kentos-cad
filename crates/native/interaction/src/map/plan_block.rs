//! Ada (docs/adr/9255 §29): a block of the zoning plan defined by a click inside the region the line work closes (road
//! edges, parcel lines, a closed line), through `cad.zoning.blocks.define`: the region is written on the plan's
//! decision layer with its number, one step “Ada tanımla”. The region under the cursor is shown with the number it
//! would take; a place already a block says which. The number typed (Ada no) goes to the next block, else the next
//! number. Son ada no numbers every block afresh from the north-west clockwise, after the neighbourhood's last number,
//! through `cad.zoning.blocks.number` (§32). The tool stays for the next block.

use kentos_commands::{EntitiesBoundary, NewLook, TrimBoundaries, ZoningBlocksDefine};
use kentos_geometry_core::entity::polygon_ring;
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::region::net_area;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::region::RegionCache;
use kentos_native_application::{ExecutionContext, entities_boundary, zoning_blocks};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_brush;
use crate::points::{self, wire};
use crate::prompt::Prompt;
use crate::tool::{self, Context, Cursor, Flow, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::Setting;

/// Ada's id: its command is `tool.planBlock`.
pub const ID: &str = "planBlock";
pub const LABEL: &str = "Ada";

/// What is under the cursor.
#[derive(Clone, Debug)]
enum Under {
    /// A region that would become a block.
    Region(Area),
    /// A block already: its rings and its number.
    Block(Vec<Vec<Vec2>>, String),
    /// No closed region.
    Nothing,
}

/// Ada.
#[derive(Default)]
pub struct PlanBlock {
    hover: Option<(Vec2, Under)>,
    /// The number typed for the next block; none: the next number.
    number: Option<String>,
    /// The next number, as the plan is now.
    next: String,
    cache: RegionCache,
}

impl PlanBlock {
    pub fn new() -> Self {
        Self::default()
    }

    /// The view's line work: what bounds a region.
    fn view_box(cx: &Context<'_>) -> TrimBoundaries {
        let view = cx.view.visible();
        TrimBoundaries::Area {
            min: wire(Vec2::new(view.min_x, view.min_y)),
            max: wire(Vec2::new(view.max_x, view.max_y)),
        }
    }

    fn find(&mut self, p: Vec2, cx: &Context<'_>) {
        self.next = zoning_blocks::next_number(cx.doc);
        let under = if let Some(slot) = plan_brush::area_at(p, cx) {
            let number = cx
                .doc
                .get(slot)
                .and_then(|e| {
                    e.base()
                        .attrs
                        .get(kentos_commands::BLOCK_NUMBER_FIELD)
                        .cloned()
                })
                .unwrap_or_default();
            Under::Block(plan_brush::rings(slot, cx), number)
        } else {
            let input = EntitiesBoundary {
                at: wire(p),
                layer_id: cx.doc.layers().active().to_owned(),
                boundaries: Some(Self::view_box(cx)),
                boundary_layer: None,
                islands: Some(true),
                look: NewLook {
                    color: None,
                    line_weight: None,
                    attrs: None,
                    label: None,
                    symbol: None,
                },
                expected_revision: None,
            };
            match entities_boundary::region_in(
                cx.doc,
                Some(cx.spatial.store()),
                &input,
                &mut self.cache,
            ) {
                Some(area) => Under::Region(area),
                None => Under::Nothing,
            }
        };
        self.hover = Some((p, under));
    }

    fn number_now(&self) -> String {
        self.number.clone().unwrap_or_else(|| self.next.clone())
    }
}

impl Tool for PlanBlock {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(
            LABEL,
            "ada olacak, çizgilerle çevrili alanın içine tıklayın",
        )
        .option_with("Ada no", "N", self.number_now())
    }

    fn point_count(&self) -> usize {
        0
    }

    fn snaps(&self) -> bool {
        false
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.next = zoning_blocks::next_number(cx.doc);
        Flow::Stay
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.find(p.raw, cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.find(p.raw, cx);
        match &self.hover {
            Some((_, Under::Block(_, n))) => {
                let which = if n.is_empty() {
                    String::new()
                } else {
                    format!(" (Ada {n})")
                };
                cx.say(
                    Level::Info,
                    format!("Burası zaten bir ada{which}. Kullanımını Kullanım, koşullarını Yapılaşma verir."),
                );
                return;
            }
            Some((_, Under::Nothing)) | None => {
                cx.say(
                    Level::Warn,
                    "Tıklanan yer çizgilerle kapalı bir alanın içinde değil. Alanı saran çizgiler birleşmeli ya da kesişmeli; görünüm dışındaki çizgiler sayılmaz.",
                );
                return;
            }
            Some((_, Under::Region(_))) => {}
        }
        let input = ZoningBlocksDefine {
            at: wire(p.raw),
            number: self.number.clone(),
            boundaries: Some(Self::view_box(cx)),
            boundary_layer: None,
            expected_revision: None,
        };
        let result = zoning_blocks::execute(
            &mut ExecutionContext::with_store(cx.doc, cx.spatial.store()),
            input,
        );
        let Some(done) = points::written(result, cx) else {
            return;
        };
        cx.say(
            Level::Success,
            format!(
                "Ada {} tanımlandı. Kullanımını Kullanım, koşullarını Yapılaşma verir; sıradaki adanın içine tıklayın.",
                done.number
            ),
        );
        self.number = None;
        self.find(p.raw, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.configure("N", text, cx)
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        if key == "S" {
            let v = trim_white(value).trim().replace('.', "");
            let Ok(after) = (if v.is_empty() {
                Ok(0)
            } else {
                v.parse::<u64>()
            }) else {
                return false;
            };
            let input = kentos_commands::ZoningBlocksNumber {
                after,
                uids: None,
                expected_revision: None,
            };
            let result = kentos_native_application::zoning_block_numbers::execute(
                &mut ExecutionContext::new(cx.doc),
                input,
            );
            if let Some(done) = points::written(result, cx) {
                let range = match (done.blocks.first(), done.blocks.last()) {
                    (Some(a), Some(b)) if a.number != b.number => {
                        format!("{}–{}", a.number, b.number)
                    }
                    (Some(a), _) => a.number.clone(),
                    _ => String::new(),
                };
                cx.say(
                    Level::Success,
                    format!(
                        "{} ada kuzeybatıdan saat yönünde numaralandı: {range}.",
                        done.blocks.len()
                    ),
                );
                self.next = zoning_blocks::next_number(cx.doc);
            }
            return true;
        }
        if key != "N" {
            return false;
        }
        let v = trim_white(value).trim();
        let v = v.strip_prefix("Ada").map_or(v, str::trim);
        if v.chars().count() > kentos_commands::MAX_BLOCK_NUMBER {
            return false;
        }
        self.number = (!v.is_empty()).then(|| v.to_owned());
        true
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        vec![
            Setting::text("N", "Ada no", self.number_now()),
            Setting::text("S", "Adaları numarala · son ada no", String::new()),
            Setting::hint(
                "P",
                "Nasıl",
                "Ada olacak alanın içine tıklayın: yolların, parsellerin ya da kapalı bir çizginin çevirdiği alan ada \
                 olur, Karar alanları katmanına numarasıyla yazılır (içteki kapalı çizgiler delik). Numara boşsa \
                 sıradaki verilir. Sonra Kullanım ile kullanımını, Yapılaşma ile koşullarını verin. Adaları numarala'ya \
                 mahallenin son ada numarası yazılınca bütün adalar kuzeybatıdan saat yönünde ondan sonra numaralanır.",
            ),
        ]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, format: &Format) -> Preview {
        let Some((at, under)) = &self.hover else {
            return Preview::default();
        };
        let (areas, lines, tone) = match under {
            Under::Region(area) => (
                vec![tool::Area {
                    rings: std::iter::once(&area.outer)
                        .chain(&area.holes)
                        .map(|r| polygon_ring(&r.pts, r.bulges.as_deref()))
                        .collect(),
                    fill: 0.18,
                    width: 2.0,
                    dash: None,
                    fill_tone: Tone::Accent,
                }],
                vec![
                    format!("Ada {}", self.number_now()),
                    format.area(net_area(area)),
                ],
                Tone::Accent,
            ),
            Under::Block(rings, n) => (
                vec![plan_brush::ghost(rings, false)],
                vec![if n.is_empty() {
                    "Zaten ada".to_owned()
                } else {
                    format!("Zaten ada · Ada {n}")
                }],
                Tone::Accent,
            ),
            Under::Nothing => (Vec::new(), vec!["Kapalı alan yok".to_owned()], Tone::Danger),
        };
        Preview {
            areas,
            tag: Some(Tag { at: *at, lines }),
            tag_tone: tone,
            ..Preview::default()
        }
    }
}
