//! Paralel yol (docs/adr/9255 §23, §42): a road drawn parallel to a road of the plan, straight or broken, a block's depth
//! away on the side the cursor is (of the road's segment nearest it): its axis `depth + (the road's width + the new
//! width) / 2` from the road's, its corners mitred (sharp ones bevelled), so the block between them is `depth` deep
//! from edge to edge. Along its line, its ends running on straight, it runs between what stops it nearest on both sides
//! of the cursor: the plan's boundary or another road's axis (there it meets it, a junction). The blocks it would leave follow
//! the cursor; a click writes it through `cad.zoning.roads.create` (one step “Yol”) with Yol's width, kind and width
//! sign. The tool stays for the next.

use kentos_commands::{CommandResult, Entity, PlanPart, ZoningRoad, ZoningRoadsCreate};
use kentos_geometry_core::geom::intersect::line_line;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_road_edit::is_road;
use kentos_native_application::zoning_roads::{self, number_text, road_values};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Area, Context, Cursor, Flow, Memory, Pointer, Preview, Stroke, Tag, Tone, Tool};
use crate::tool_settings::Setting;

/// Paralel yol's id: its command is `tool.planRoadParallel`.
pub const ID: &str = "planRoadParallel";
pub const LABEL: &str = "Paralel yol";

/// The road the cursor is over and the parallel road there.
#[derive(Clone, Debug)]
struct Seen {
    axis: Vec<Vec2>,
    blocks: Vec<Vec<Vec<Vec2>>>,
}

/// Paralel yol.
#[derive(Clone, Debug, Default)]
pub struct PlanRoadParallel {
    hover: Option<Vec2>,
    seen: Option<Result<Seen, String>>,
    memory: Memory,
    sign_layer: Option<String>,
}

fn v(p: kentos_commands::Vec2) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn core(p: Vec2) -> kentos_geometry_core::Vec2 {
    kentos_geometry_core::Vec2::new(p.x, p.y)
}

/// The parallel road's line measured along: its vertices, each segment's length and where it starts, its ends running
/// on straight beyond the first and the last vertex.
struct Along {
    pts: Vec<Vec2>,
    lengths: Vec<f64>,
    starts: Vec<f64>,
    total: f64,
}

impl Along {
    /// None when the line has no length.
    fn of(pts: Vec<Vec2>) -> Option<Along> {
        let lengths: Vec<f64> = pts
            .windows(2)
            .map(|w| kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y))
            .collect();
        if lengths.is_empty() || lengths.iter().any(|l| *l <= 0.0) {
            return None;
        }
        let mut starts = Vec::with_capacity(lengths.len());
        let mut total = 0.0;
        for l in &lengths {
            starts.push(total);
            total += l;
        }
        Some(Along {
            pts,
            lengths,
            starts,
            total,
        })
    }

    /// Where segment `i`'s parameter `t` may lie: in [0, 1], the first segment before 0 too, the last beyond 1.
    fn reaches(&self, i: usize, t: f64) -> bool {
        let last = self.lengths.len() - 1;
        (t >= 0.0 || i == 0) && (t <= 1.0 || i == last)
    }

    /// The place along the line nearest `p`.
    fn place(&self, p: Vec2) -> f64 {
        (0..self.lengths.len())
            .map(|i| {
                let (a, b) = (self.pts[i], self.pts[i + 1]);
                let l = self.lengths[i];
                let raw = ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (l * l);
                let last = self.lengths.len() - 1;
                let t = match (i == 0, i == last) {
                    (true, true) => raw,
                    (true, false) => raw.min(1.0),
                    (false, true) => raw.max(0.0),
                    (false, false) => raw.clamp(0.0, 1.0),
                };
                let q = Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                (
                    kentos_num::hypot(p.x - q.x, p.y - q.y),
                    self.starts[i] + t * l,
                )
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map_or(0.0, |(_, s)| s)
    }

    /// Where the segment `stop` crosses the line, as places along it.
    fn crossings(&self, [s, t]: [Vec2; 2]) -> Vec<f64> {
        (0..self.lengths.len())
            .filter_map(|i| {
                let h = line_line(self.pts[i], self.pts[i + 1], s, t)?;
                ((0.0..=1.0).contains(&h.u) && self.reaches(i, h.t))
                    .then(|| self.starts[i] + h.t * self.lengths[i])
            })
            .collect()
    }

    /// The point at place `s` along the line.
    fn point(&self, s: f64) -> Vec2 {
        let last = self.lengths.len() - 1;
        let i = (0..=last)
            .find(|&i| s < self.starts[i] + self.lengths[i])
            .unwrap_or(last);
        let i = if s < 0.0 { 0 } else { i };
        let (a, b) = (self.pts[i], self.pts[i + 1]);
        let t = (s - self.starts[i]) / self.lengths[i];
        Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
    }

    /// The line from place `from` to place `to`: its ends and the vertices between.
    fn between(&self, from: f64, to: f64) -> Vec<Vec2> {
        let mut out = vec![self.point(from)];
        for k in 1..self.pts.len() - 1 {
            if self.starts[k] > from && self.starts[k] < to {
                out.push(self.pts[k]);
            }
        }
        out.push(self.point(to));
        out
    }
}

/// The plan's road nearest `p` within its half width (at least 3 mm on paper): its object.
fn road_at<'d>(cx: &'d Context<'_>, p: Vec2) -> Option<&'d Entity> {
    let doc = &*cx.doc;
    let least = 3.0 * doc.settings().plot_scale / 1000.0;
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| is_road(e))
        .filter_map(|e| {
            let d = kentos_native_application::zoning_signs::road_distance(e, points::wire(p))?;
            let half = road_values(e).map_or(0.0, |(w, _, _)| w / 2.0);
            (d <= half.max(least)).then_some((d, e))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, e)| e)
}

/// What stops a parallel road: the plan boundary's edges and the other roads' axes, as segments.
fn stoppers(cx: &Context<'_>, source: &Entity) -> Vec<[Vec2; 2]> {
    let doc = &*cx.doc;
    let mut out = Vec::new();
    for e in doc.plan_slots().filter_map(|s| doc.get(s)) {
        if e.base().id == source.base().id {
            continue;
        }
        if e.base().look.plan_part == Some(PlanPart::Boundary) {
            for a in kentos_domain::plan_sources::areas_of(e) {
                for r in std::iter::once(&a.outer).chain(a.holes.iter()) {
                    let pts: Vec<Vec2> = r.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect();
                    for i in 0..pts.len() {
                        out.push([pts[i], pts[(i + 1) % pts.len()]]);
                    }
                }
            }
        } else if is_road(e) {
            let axis = zoning_roads::centre_line(e);
            out.extend(axis.windows(2).map(|w| [v(w[0]), v(w[1])]));
        }
    }
    out
}

impl PlanRoadParallel {
    pub fn new() -> Self {
        Self::default()
    }

    fn road(&self, axis: &[Vec2]) -> ZoningRoad {
        let m = self.memory;
        ZoningRoad {
            pts: points::wire_all(axis),
            bulges: None,
            closed: false,
            width: m.plan_road_width,
            kind: crate::plan_road_axis::kind_of(&m),
            turn: (m.plan_road_turn > 0.0).then_some(m.plan_road_turn),
        }
    }

    fn command(&self, axis: &[Vec2]) -> ZoningRoadsCreate {
        ZoningRoadsCreate {
            layer_id: None,
            roads: vec![self.road(axis)],
            sign_layer_id: self.sign_layer.clone(),
            expected_revision: None,
        }
    }

    /// The parallel road at `p` and the blocks it would leave, or why there is none.
    fn find(&mut self, p: Vec2, cx: &Context<'_>) {
        self.memory = *cx.memory;
        self.sign_layer = crate::plan_road_axis::sign_layer(cx);
        let Some(e) = road_at(cx, p) else {
            self.seen = None;
            return;
        };
        let axis: Vec<Vec2> = zoning_roads::centre_line(e).into_iter().map(v).collect();
        let bent = matches!(e, Entity::Polyline(pl) if pl.bulges.as_ref().is_some_and(|b| b.iter().any(|x| *x != 0.0)));
        if bent || axis.len() < 2 {
            self.seen = Some(Err("Kavisli yola paralel yol çizilmez".into()));
            return;
        }
        let Some((width, _, _)) = road_values(e) else {
            self.seen = None;
            return;
        };
        // The cursor's side of the road's segment nearest it: left of the road's direction is +1.
        let Some(k) = (0..axis.len() - 1).min_by(|&i, &j| {
            let d = |s: usize| {
                kentos_geometry_core::geometry::dist_to_segment(
                    core(p),
                    core(axis[s]),
                    core(axis[s + 1]),
                )
            };
            d(i).total_cmp(&d(j))
        }) else {
            self.seen = None;
            return;
        };
        let (a, b) = (axis[k], axis[k + 1]);
        let side = if (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let m = self.memory;
        let off = side * (m.plan_grid_depth + (width + m.plan_road_width) / 2.0);
        let core_axis: Vec<_> = axis.iter().map(|q| core(*q)).collect();
        let path: Vec<Vec2> =
            kentos_geometry_core::geom::offset::offset_path(&core_axis, off, false)
                .into_iter()
                .map(|q| Vec2::new(q.x, q.y))
                .collect();
        let Some(line) = Along::of(path) else {
            self.seen = None;
            return;
        };
        // Along the new line, the stops nearest the cursor's place on it on both sides; none: the road's own ends.
        let at = line.place(p);
        let mut before = 0.0_f64.min(at);
        let mut after = line.total.max(at);
        let (mut got_before, mut got_after) = (false, false);
        for stop in stoppers(cx, e) {
            for along in line.crossings(stop) {
                if along <= at && (!got_before || along > before) {
                    before = along;
                    got_before = true;
                } else if along > at && (!got_after || along < after) {
                    after = along;
                    got_after = true;
                }
            }
        }
        if after - before <= m.plan_road_width {
            self.seen = Some(Err("Burada paralel yola yer yok".into()));
            return;
        }
        let axis = line.between(before, after);
        self.seen = Some(match zoning_roads::plan_in(cx.doc, &self.command(&axis)) {
            CommandResult::Completed { output, .. } => Ok(Seen {
                axis,
                blocks: output
                    .blocks
                    .iter()
                    .map(|b| {
                        kentos_domain::plan_sources::areas_of(b)
                            .iter()
                            .flat_map(|a| std::iter::once(&a.outer).chain(a.holes.iter()))
                            .map(|r| r.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect())
                            .collect()
                    })
                    .collect(),
            }),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Err(error.message),
            CommandResult::Queued { .. } | CommandResult::Cancelled => Err(String::new()),
        });
    }
}

impl Tool for PlanRoadParallel {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn point_count(&self) -> usize {
        0
    }

    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(LABEL, "yolun, paralel yolun çizileceği yanına tıklayın")
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.memory = *cx.memory;
        Flow::Stay
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        self.find(p.world, cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.find(p.world, cx);
        let axis = match &self.seen {
            Some(Ok(s)) => s.axis.clone(),
            Some(Err(why)) => {
                cx.say(Level::Info, format!("{why}."));
                return;
            }
            None => {
                cx.say(
                    Level::Info,
                    "Burada planın yolu yok; yolun, paralel yolun çizileceği yanına tıklayın.",
                );
                return;
            }
        };
        let decided = crate::plan_brush::decided_blocks(cx);
        let result = zoning_roads::execute(
            &mut kentos_native_application::ExecutionContext::with_store(
                cx.doc,
                cx.spatial.store(),
            ),
            self.command(&axis),
        );
        let Some(done) = points::written(result, cx) else {
            return;
        };
        let m = self.memory;
        let gone = crate::plan_brush::gone_words(&decided, cx);
        cx.say(
            if gone.is_empty() {
                Level::Success
            } else {
                Level::Warn
            },
            format!(
                "{} {} m paralel yol, ada derinliği {} m: planın {} adası var.{gone}",
                crate::plan_road_axis::kind_of(&m).label(),
                number_text(m.plan_road_width),
                number_text(m.plan_grid_depth),
                done.blocks
            ),
        );
        self.seen = None;
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.configure("A", text, cx)
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let length = cx.typed_length(trim_white(value).trim_end_matches('m').trim());
        let ok = match (key, length) {
            ("A", Some(d)) if d > 0.0 && d <= kentos_commands::MAX_GRID_BLOCK => {
                cx.memory.plan_grid_depth = d;
                true
            }
            ("G", Some(w)) if w > 0.0 && w <= kentos_commands::MAX_PLAN_ROAD_WIDTH => {
                cx.memory.plan_road_width = w;
                true
            }
            _ => false,
        };
        if ok {
            self.memory = *cx.memory;
            if let Some(h) = self.hover {
                self.find(h, cx);
            }
        }
        ok
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        vec![
            Setting::text("A", "Ada derinliği", f.length(self.memory.plan_grid_depth)),
            Setting::choice(
                "G",
                "Genişlik",
                crate::plan_road_axis::width_choices(&self.memory, f),
            )
            .open(),
            Setting::hint(
                "P",
                "Nasıl",
                "Var olan düz bir yolun, yenisinin çizileceği yanına tıklayın: yeni yol aradaki ada derinliği \
                 kadar ötede, ona paralel çizilir; uçları planın sınırına ya da öbür yollara varır. Genişlik, tür ve \
                 genişlik yazısı Yol aracınınkilerdir.",
            ),
        ]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        let Some(h) = self.hover else {
            return preview;
        };
        let lines = match &self.seen {
            Some(Ok(s)) => {
                for rings in &s.blocks {
                    preview.areas.push(Area {
                        rings: rings.clone(),
                        fill: 0.10,
                        width: 1.2,
                        dash: Some([6.0, 4.0]),
                        fill_tone: Tone::Accent,
                    });
                }
                preview
                    .strokes
                    .push(Stroke::solid(s.axis.clone(), false).tone(Tone::Accent));
                vec![format!(
                    "Paralel yol · ada derinliği {} m",
                    number_text(self.memory.plan_grid_depth)
                )]
            }
            Some(Err(why)) => vec![why.clone()],
            None => return preview,
        };
        preview.tag = Some(Tag { at: h, lines });
        preview.tag_tone = if matches!(self.seen, Some(Ok(_))) {
            Tone::Accent
        } else {
            Tone::Danger
        };
        preview
    }
}
