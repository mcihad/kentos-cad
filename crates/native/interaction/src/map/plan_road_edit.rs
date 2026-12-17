//! Yol düzenle (docs/adr/9255 §22): a drawn road takes the width chosen. Over a road the blocks it would leave are
//! shown with what the change does (“2 ada değişir · 3 parsele girer”); a click writes it, one step “Yol düzenle”,
//! the blocks following. The width is Yol's own (the same choice). It writes through `cad.zoning.roads.edit`: its
//! preview is the command's plan, its click the command. The tool stays for the next road.

use kentos_commands::{CommandResult, Entity, ZoningRoadsEdit, ZoningRoadsEditPlan};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_road_edit;
use kentos_native_application::zoning_roads::{number_text, road_values};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points;
use crate::prompt::Prompt;
use crate::tool::{Area, Context, Cursor, Flow, Memory, Pointer, Preview, Tag, Tone, Tool};
use crate::tool_settings::Setting;

/// Yol düzenle's id: its command is `tool.planRoadEdit`.
pub const ID: &str = "planRoadEdit";

/// The road under the cursor and what the change would do there.
#[derive(Clone, Debug)]
struct Seen {
    uid: String,
    /// The road's width now and its kind's name.
    width: f64,
    kind: &'static str,
    /// The width it would take, and the document's revision then: the plan is asked again when either changes.
    to: f64,
    revision: String,
    blocks: Vec<Vec<Vec<Vec2>>>,
    changed: u32,
    parcels: usize,
}

/// Yol düzenle.
#[derive(Clone, Debug, Default)]
pub struct PlanRoadEdit {
    hover: Option<Vec2>,
    seen: Option<Seen>,
    /// The tools' memory as last seen, for the settings (the width).
    memory: Memory,
}

/// The plan's road nearest `p` within reach (half its width, at least 3 mm on paper), by its object.
fn road_at<'d>(cx: &'d Context<'_>, p: Vec2) -> Option<&'d Entity> {
    let doc = &*cx.doc;
    let least = 3.0 * doc.settings().plot_scale / 1000.0;
    let at = points::wire(p);
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| zoning_road_edit::is_road(e) && crate::edge::unlocked(e, doc))
        .filter_map(|e| {
            let d = kentos_native_application::zoning_signs::road_distance(e, at)?;
            let half = road_values(e).map_or(0.0, |(w, _, _)| w / 2.0);
            (d <= half.max(least)).then_some((d, e))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, e)| e)
}

/// A preview's rings of an object of the plan (a block).
fn rings(e: &Entity) -> Vec<Vec<Vec2>> {
    kentos_domain::plan_sources::areas_of(e)
        .iter()
        .flat_map(|a| std::iter::once(&a.outer).chain(a.holes.iter()))
        .map(|r| r.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect())
        .collect()
}

/// A sidewalk's, median's or lane's field: its length, or “—” when the road keeps its own.
fn section_text(v: f64) -> String {
    if v < 0.0 {
        "—".into()
    } else {
        format!("{} m", number_text(v))
    }
}

impl PlanRoadEdit {
    pub fn new() -> Self {
        Self::default()
    }

    fn request(uid: &str, width: f64, m: &Memory) -> ZoningRoadsEdit {
        let given = |v: f64| (v >= 0.0).then_some(v);
        ZoningRoadsEdit {
            uids: vec![uid.to_owned()],
            width: Some(width),
            kind: None,
            turn: None,
            sidewalk: given(m.plan_road_sidewalk),
            median: given(m.plan_road_median),
            cycle: given(m.plan_road_cycle),
            trim_parcels: m.plan_trim_parcels,
            expected_revision: None,
        }
    }

    /// The road under `p` and the plan's answer for it, asked again only when the road, the width or the drawing
    /// changed.
    fn find(&mut self, p: Vec2, cx: &Context<'_>) {
        self.memory = *cx.memory;
        let to = cx.memory.plan_road_width;
        let revision = cx.doc.revision().to_string();
        let Some(e) = road_at(cx, p) else {
            self.seen = None;
            return;
        };
        let Some(uid) = cx
            .doc
            .uid(kentos_domain::Slot(e.base().id))
            .map(|u| u.to_string())
        else {
            self.seen = None;
            return;
        };
        if self
            .seen
            .as_ref()
            .is_some_and(|s| s.uid == uid && s.to == to && s.revision == revision)
        {
            return;
        }
        let Some((width, kind, _)) = road_values(e) else {
            self.seen = None;
            return;
        };
        let plan: Option<ZoningRoadsEditPlan> =
            match zoning_road_edit::plan_in(cx.doc, &Self::request(&uid, to, cx.memory)) {
                CommandResult::Completed { output, .. } => Some(output),
                _ => None,
            };
        self.seen = plan.map(|o| Seen {
            uid,
            width,
            kind: kind.label(),
            to,
            revision,
            blocks: o.blocks.iter().map(rings).collect(),
            changed: o.changed_blocks,
            parcels: o.parcels.len(),
        });
    }
}

impl Tool for PlanRoadEdit {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        zoning_road_edit::STEP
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
        Prompt::new(zoning_road_edit::STEP, "genişliği değişecek yola tıklayın")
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
        let Some(seen) = self.seen.clone() else {
            cx.say(
                Level::Info,
                "Burada planın yolu yok; yolun eksenine tıklayın.",
            );
            return;
        };
        let decided = crate::plan_brush::decided_blocks(cx);
        let result = zoning_road_edit::execute(
            &mut kentos_native_application::ExecutionContext::with_store(
                cx.doc,
                cx.spatial.store(),
            ),
            Self::request(&seen.uid, seen.to, cx.memory),
        );
        let Some(done) = points::written(result, cx) else {
            return;
        };
        let cut = match (done.parcels.len(), done.trimmed.len()) {
            (0, _) => String::new(),
            (n, 0) => format!(
                "; {n} parsele giriyor, parseller yeniden bölünmedi (Parsellere böl adaya tıklanınca eskilerin yerine yenilerini böler)"
            ),
            (n, k) => format!(
                "; {n} parsele giriyor, {k} parsel yol kenarına kırpıldı (yeniden bölmek için Parsellere böl'le adaya tıklayın)"
            ),
        };
        let gone = crate::plan_brush::gone_words(&decided, cx);
        cx.say(
            if done.parcels.is_empty() && gone.is_empty() {
                Level::Success
            } else {
                Level::Warn
            },
            format!(
                "{} {} m: {} ada değişti{cut}.{gone}",
                seen.kind,
                number_text(seen.to),
                done.changed_blocks
            ),
        );
        self.seen = None;
        self.find(p.world, cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.configure("G", text, cx)
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        if key == "K" {
            cx.memory.plan_trim_parcels = trim_white(value) == "yes";
            self.memory = *cx.memory;
            self.seen = None;
            if let Some(h) = self.hover {
                self.find(h, cx);
            }
            return true;
        }
        // Kaldırım, Refüj, Bisiklet şeridi: a length, 0 takes it away, empty or “—” leaves the road's.
        if let Some(field) = match key {
            "S" => Some(&mut cx.memory.plan_road_sidewalk),
            "R" => Some(&mut cx.memory.plan_road_median),
            "B" => Some(&mut cx.memory.plan_road_cycle),
            _ => None,
        } {
            let words = trim_white(value).trim_end_matches('m').trim().to_owned();
            let v = if words.is_empty() || words == "—" || words == "-" {
                -1.0
            } else {
                match words.replace(',', ".").parse::<f64>() {
                    Ok(v)
                        if v.is_finite()
                            && (0.0..=kentos_commands::MAX_PLAN_ROAD_WIDTH).contains(&v) =>
                    {
                        v
                    }
                    _ => return false,
                }
            };
            *field = v;
            self.memory = *cx.memory;
            self.seen = None;
            if let Some(h) = self.hover {
                self.find(h, cx);
            }
            return true;
        }
        if key != "G" {
            return false;
        }
        match cx.typed_length(trim_white(value).trim_end_matches('m').trim()) {
            Some(w) if w > 0.0 && w <= kentos_commands::MAX_PLAN_ROAD_WIDTH => {
                cx.memory.plan_road_width = w;
                self.memory = *cx.memory;
                if let Some(h) = self.hover {
                    self.find(h, cx);
                }
                true
            }
            _ => false,
        }
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        vec![
            Setting::choice(
                "G",
                "Genişlik",
                crate::plan_road_axis::width_choices(&self.memory, f),
            )
            .open(),
            Setting::toggle("K", "Parselleri kırp", self.memory.plan_trim_parcels),
            Setting::text(
                "S",
                "Kaldırım",
                section_text(self.memory.plan_road_sidewalk),
            ),
            Setting::text("R", "Refüj", section_text(self.memory.plan_road_median)),
            Setting::text(
                "B",
                "Bisiklet şeridi",
                section_text(self.memory.plan_road_cycle),
            ),
            Setting::hint(
                "P",
                "Nasıl",
                "Yolun eksenine tıklayın: yol seçilen genişliği alır, adalar onu izler. İmleç yolun üstündeyken kaç \
                 adanın değişeceği ve yeni genişliğin kaç parsele gireceği görünür. Parselleri kırp açıksa giren \
                 parseller yeni yol kenarına kırpılır; parseller yeniden bölünmez. Genişlik Yol aracınınkiyle aynıdır. \
                 Kaldırım ve bisiklet şeridi her yandakidir, refüj ortadaki; yazılanı tıklanan yol alır, 0 kaldırır, \
                 boş bırakılan yolun kendi değeridir.",
            ),
        ]
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview::default();
        let (Some(h), Some(s)) = (self.hover, &self.seen) else {
            return preview;
        };
        for rings in &s.blocks {
            preview.areas.push(Area {
                rings: rings.clone(),
                fill: 0.10,
                width: 1.2,
                dash: Some([6.0, 4.0]),
                fill_tone: Tone::Accent,
            });
        }
        let mut lines = vec![format!(
            "{} {} → {} m",
            s.kind,
            number_text(s.width),
            number_text(s.to)
        )];
        lines.push(if s.parcels > 0 {
            format!("{} ada değişir · {} parsele girer", s.changed, s.parcels)
        } else {
            format!("{} ada değişir", s.changed)
        });
        preview.tag = Some(Tag { at: h, lines });
        preview.tag_tone = if s.parcels > 0 {
            Tone::Danger
        } else {
            Tone::Accent
        };
        preview
    }
}
