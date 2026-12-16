//! Yol ızgarası (docs/adr/9255 §17): a grid of the zoning plan's roads in three points through `cad.zoning.roads.grid`:
//! the rectangle's first corner, the end of its first side (the grid's direction), then its depth across, while the
//! roads and the blocks they would leave are shown, worked out by the command's own plan. The third click writes the
//! grid in one step “Yol ızgarası”; the blocks follow in the same step. A twelve-block grid is three clicks.
//!
//! - **Ada boyu (B)**, **Ada derinliği (R):** a block's length along the first side and its depth, between the roads'
//!   edges; **Genişlik (G)** and **Tür (T)** are Yol's; **Kenarlar (K):** roads on the rectangle's sides too.
//!   They stay for as long as the app lives.

use kentos_commands::{CommandResult, Entity, ZoningRoadsGrid};
use kentos_geometry_core::geometry::dist;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_grid;
use kentos_native_application::zoning_roads::number_text;

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_road_axis::{blocks_in, kind_choices, kind_of, ring_points};
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{
    Area, Context, Flow, Memory, OptionChoice, Pointer, Preview, Stroke, Tag, Tone, Tool,
};
use crate::tool_settings::Setting;

/// Yol ızgarası's id: its command is `tool.planRoadGrid`.
pub const ID: &str = "planRoadGrid";
pub const LABEL: &str = "Yol ızgarası";

/// What the plan would have with the grid: its road axes and blocks to draw, how many of each.
#[derive(Clone, Debug, Default)]
struct Ghost {
    axes: Vec<Vec<Vec2>>,
    rings: Vec<Vec<Vec<Vec2>>>,
}

/// Yol ızgarası.
#[derive(Clone, Debug, Default)]
pub struct PlanRoadGrid {
    pts: Vec<Vec2>,
    hover: Option<Vec2>,
    seen: Option<Memory>,
    ghost: Option<Ghost>,
    sign_layer: Option<String>,
}

fn wire(p: Vec2) -> kentos_commands::Vec2 {
    kentos_commands::Vec2 { x: p.x, y: p.y }
}

impl PlanRoadGrid {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some(*cx.memory);
        self.sign_layer = crate::plan_road_axis::sign_layer(cx);
    }

    fn memory(&self) -> Memory {
        self.seen.unwrap_or_default()
    }

    /// The depth across the first side at `p`: its distance from the side's line, positive on the left.
    fn depth_at(&self, p: Vec2) -> Option<f64> {
        let [c, a] = [*self.pts.first()?, *self.pts.get(1)?];
        let length = dist(c, a);
        (length > 0.0).then(|| ((a.x - c.x) * (p.y - c.y) - (a.y - c.y) * (p.x - c.x)) / length)
    }

    fn command(&self, depth: f64) -> Option<ZoningRoadsGrid> {
        let [c, a] = [*self.pts.first()?, *self.pts.get(1)?];
        let m = self.memory();
        Some(ZoningRoadsGrid {
            layer_id: None,
            corner: wire(c),
            along: wire(a),
            depth,
            block_length: m.plan_grid_length,
            block_depth: m.plan_grid_depth,
            width: m.plan_road_width,
            cross_width: None,
            kind: kind_of(&m),
            edges: m.plan_grid_edges,
            sign_layer_id: self.sign_layer.clone(),
            expected_revision: None,
        })
    }

    /// The grid's roads and blocks with the depth at `p`, by the command's plan.
    fn work_out(&mut self, p: Vec2, cx: &Context<'_>) {
        self.ghost = self
            .depth_at(p)
            .and_then(|d| self.command(d))
            .and_then(|input| match zoning_grid::plan_in(cx.doc, &input) {
                CommandResult::Completed { output, .. } => Some(Ghost {
                    axes: output
                        .entities
                        .iter()
                        .filter_map(|e| match e {
                            Entity::Polyline(l) => {
                                Some(l.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect())
                            }
                            _ => None,
                        })
                        .collect(),
                    rings: output
                        .blocks
                        .iter()
                        .filter_map(|e| match e {
                            Entity::Polygon(b) => {
                                let mut rings = vec![ring_points(&b.pts, b.bulges.as_deref())];
                                for h in b.holes.iter().flatten() {
                                    rings.push(ring_points(&h.pts, h.bulges.as_deref()));
                                }
                                Some(rings)
                            }
                            _ => None,
                        })
                        .collect(),
                }),
                _ => None,
            });
    }

    /// The grid written with the depth at `p`; the points start over.
    fn write(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(input) = self.depth_at(p).and_then(|d| self.command(d)) else {
            return;
        };
        let before = blocks_in(cx);
        let result = zoning_grid::execute(
            &mut kentos_native_application::ExecutionContext::new(cx.doc),
            input,
        );
        if let Some(out) = points::written(result, cx) {
            let after = blocks_in(cx);
            cx.say(
                Level::Success,
                format!(
                    "Yol ızgarası çizildi: {} yol. Planda {} ada{}.",
                    out.uids.len(),
                    out.blocks,
                    if after > before {
                        format!(" ({} yeni)", after - before)
                    } else {
                        String::new()
                    }
                ),
            );
        }
        self.pts.clear();
        self.ghost = None;
    }

    fn take(&mut self, p: Vec2, cx: &mut Context<'_>) {
        self.see(cx);
        if self.pts.len() < 2 {
            if self.pts.first().is_some_and(|c| dist(*c, p) < 1.0) {
                cx.say(
                    Level::Warn,
                    "İlk kenarın ucu köşeden en az 1 m uzakta olmalı.",
                );
                return;
            }
            self.pts.push(p);
            return;
        }
        self.write(p, cx);
    }

    fn set(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let length = || cx.typed_length(trim_white(value).trim_end_matches('m').trim());
        let taken = match key {
            "B" | "R" => match length() {
                Some(v) if v > 0.0 && v <= kentos_commands::MAX_GRID_BLOCK => {
                    if key == "B" {
                        cx.memory.plan_grid_length = v;
                    } else {
                        cx.memory.plan_grid_depth = v;
                    }
                    true
                }
                _ => false,
            },
            "G" => match length() {
                Some(w) if w > 0.0 && w <= kentos_commands::MAX_PLAN_ROAD_WIDTH => {
                    cx.memory.plan_road_width = w;
                    true
                }
                _ => false,
            },
            "T" => match kentos_commands::ZoningRoadKind::ALL
                .iter()
                .position(|k| k.code() == trim_white(value) || k.label() == trim_white(value))
                .and_then(|i| u8::try_from(i).ok())
            {
                Some(i) => {
                    cx.memory.plan_road_kind = i;
                    true
                }
                None => false,
            },
            "K" => {
                cx.memory.plan_grid_edges = trim_white(value) == "yes";
                true
            }
            "Y" => {
                cx.memory.plan_road_signs = trim_white(value) == "yes";
                true
            }
            _ => false,
        };
        if !taken {
            cx.say(
                Level::Warn,
                "Değer okunamadı: uzunluğu metre olarak yazın (ada 0'dan büyük, en çok 2000 m; genişlik en çok 200 m).",
            );
        }
        self.see(cx);
        taken
    }
}

impl Tool for PlanRoadGrid {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let m = self.memory();
        let what = match self.pts.len() {
            0 => "ızgaranın ilk köşesini verin",
            1 => "ilk kenarın ucunu verin (ızgaranın yönü)",
            _ => "ızgaranın derinliğini verin",
        };
        Prompt::new(LABEL, what).option_with(
            "Ada",
            "B",
            format!(
                "{} × {} m",
                number_text(m.plan_grid_length),
                number_text(m.plan_grid_depth)
            ),
        )
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        Flow::Stay
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.take(p, cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.hover = Some(p.world);
        if self.pts.len() == 2 {
            self.work_out(p.world, cx);
        }
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.take(p.world, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        // The third point may be typed as the depth itself, a number of metres.
        if self.pts.len() == 2
            && let Some(d) = cx.typed_length(trim_white(text))
            && !text.contains(',')
        {
            let [c, a] = [self.pts[0], self.pts[1]];
            let l = dist(c, a);
            let p = Vec2::new(c.x - (a.y - c.y) / l * d, c.y + (a.x - c.x) / l * d);
            self.write(p, cx);
            return true;
        }
        match cx.typed_point(text, self.pts.last().copied(), self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key == "T" {
            kind_choices(&self.memory())
        } else {
            Vec::new()
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        self.set(key, typed, cx)
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        let m = self.memory();
        vec![
            Setting::text("B", "Ada boyu", f.length(m.plan_grid_length)),
            Setting::text("R", "Ada derinliği", f.length(m.plan_grid_depth)),
            Setting::text("G", "Yol genişliği", f.length(m.plan_road_width)),
            Setting::choice("T", "Tür", kind_choices(&m)),
            Setting::toggle("K", "Kenarlarda yol", m.plan_grid_edges),
            Setting::toggle("Y", "Genişlik yazısı", m.plan_road_signs),
            Setting::hint(
                "H",
                "Nasıl",
                "Izgaranın ilk köşesine, sonra ilk kenarının ucuna tıklayın (ızgaranın yönü ve boyu), sonra derinliğe: \
                 yollar ve doğacak adalar imleçle birlikte görünür, üçüncü tık bütün ızgarayı tek adımda yazar. Ada boyu \
                 ve derinliği yolların kenarları arasındadır. Kenarlarda yol kapalıyken dış adaların kenarı plan sınırıdır.",
            ),
        ]
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        self.set(key, value, cx)
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        if self.pts.is_empty() {
            return false;
        }
        self.pts.clear();
        self.ghost = None;
        true
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        if self.pts.pop().is_some() {
            self.ghost = None;
            true
        } else {
            false
        }
    }

    fn preview(&self, f: &Format) -> Preview {
        let mut preview = Preview::default();
        let Some(h) = self.hover else {
            return preview;
        };
        match self.pts.as_slice() {
            [c] => preview.strokes.push(Stroke::solid(vec![*c, h], false)),
            [c, a] => {
                if let Some(d) = self.depth_at(h) {
                    let l = dist(*c, *a);
                    let (vx, vy) = (-(a.y - c.y) / l * d, (a.x - c.x) / l * d);
                    preview.strokes.push(Stroke {
                        pts: vec![
                            *c,
                            *a,
                            Vec2::new(a.x + vx, a.y + vy),
                            Vec2::new(c.x + vx, c.y + vy),
                        ],
                        closed: true,
                        dash: Some([6.0, 4.0]),
                        width: 1.0,
                        tone: Tone::Accent,
                    });
                }
                if let Some(g) = &self.ghost {
                    for rings in &g.rings {
                        preview.areas.push(Area {
                            rings: rings.clone(),
                            fill: 0.14,
                            width: 1.2,
                            dash: None,
                            fill_tone: Tone::Accent,
                        });
                    }
                    for axis in &g.axes {
                        preview.strokes.push(Stroke {
                            pts: axis.clone(),
                            closed: false,
                            dash: Some([8.0, 3.0]),
                            width: 1.4,
                            tone: Tone::Accent,
                        });
                    }
                    preview.tag = Some(Tag {
                        at: h,
                        lines: vec![
                            format!("{} yol · {} ada", g.axes.len(), g.rings.len()),
                            format!(
                                "derinlik {}",
                                f.length(self.depth_at(h).unwrap_or_default().abs())
                            ),
                        ],
                    });
                }
            }
            _ => {}
        }
        preview
    }
}
