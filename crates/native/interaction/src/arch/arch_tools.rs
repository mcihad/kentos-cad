//! Aks, Kolon, Merdiven, Rampa and Aksları numarala (docs/adr/0343 §5, plan/cad.md `CAD-ARCH-31`–`36`). The tools say
//! what was clicked and chosen; `cad.grids.create`, `cad.columns.create`, `cad.stairs.create`, `cad.ramps.create` and
//! `cad.arch.edit` compute and write, one undo step each, and their plan is the preview.
//!
//! - Aks: two clicks a grid, its label the next one (A, B … or Etiket (E) typed); Seri (S) types the spacings
//!   (“6 6 4.5”): the first grid's two points, then a click on the side the others go.
//! - Aks: Kesik (C) draws only its ends so long on paper (docs/adr/0725 §5).
//! - Kolon: a click its reference point; near where two grids cross it stands there, tied to them. Biçim (B:
//!   Dikdörtgen, Daire, L), En (E), Boy (Y), L kolları (L), Döndür (D), Hiza (H: which of its box's nine points stands
//!   there, docs/adr/0725 §2), Etiket (K); Aks kesişimleri (A) puts one at every crossing of the grids shown.
//! - Dikme (docs/adr/8070 §8): Kolon writing a post, a member of type POST: its own Yükseklik (Ü; empty: its storey's)
//!   and Malzeme (M; Çelik until changed), 10/10 until changed, not darkened; no grid crossings.
//! - Merdiven and Rampa: the walking line's points (two to four), Enter writes. A stair from its Yükseklik (Y; Etkin
//!   kat's height until one is typed, docs/adr/0713): En fazla
//!   rıht (R), Rıht sayısı (S, else from the height), Basamak (D), Genişlik (G), Sahanlık (H), Kesme (K), Numaralar
//!   (N); its last flight ends at its last riser (docs/adr/0704). A ramp's Yükseklik (Y) and Eğim (E). Their checks
//!   are said, never refused; the same values are in the tool's settings pane. Biçim (B) Döner, and Döner merdiven
//!   (docs/adr/0709): its centre, its walking line's start, then the way it turns as the pointer goes round; it ends at
//!   its last riser, or where clicked, or at a turn typed in degrees.
//! - Aksları numarala: Başlangıç (B), then the grids clicked in order; Enter writes.

use kentos_commands::{
    ArchEdit, ArchOperation, ColumnAnchor, ColumnCrossings, ColumnShape, ColumnsCreate,
    CommandResult, Entity, GridSeries, GridsCreate, NewColumn, NewGrid, NewRamp, NewStair,
    Railings, RampsCreate, SeriesSide, StairsCreate,
};
use kentos_domain::Slot;
use kentos_domain::arch_follow::grid_edge;
use kentos_geometry_core::geom::arch;
use kentos_geometry_core::tools::point_text::{parse_number, trim_white};
use kentos_native_application::geometry::shape;
use kentos_native_application::{
    ExecutionContext, arch_edit, columns_create, grids_create, ramps_create, stairs_create,
};

use crate::Vec2;
use crate::edge::Outline;
use crate::format::Format;
use crate::log::Level;
use crate::points;
use crate::prompt::{Prompt, upper_tr};
use crate::tool::{
    Context, Cursor, Flow, Label, Marker, MarkerShape, OptionChoice, Pointer, Preview, Tag,
    TextGhost, Tone, Tool,
};
use crate::tool_settings::Setting;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "arch_tools/column.rs"]
mod column;
#[path = "arch_tools/grid_numbers.rs"]
mod grid_numbers;
#[path = "arch_tools/stair.rs"]
mod stair;
pub use column::*;
pub use grid_numbers::*;
pub use stair::*;

pub const GRID_ID: &str = "grid";
pub const COLUMN_ID: &str = "column";
/// Dikme (docs/adr/8070 §8).
pub const POST_ID: &str = "post";
pub const STAIR_ID: &str = "stair";
/// Döner merdiven (docs/adr/0709): the stair tool started curved.
pub const SPIRAL_ID: &str = "stairCurved";
pub const RAMP_ID: &str = "ramp";
pub const GRID_NUMBER_ID: &str = "gridNumber";

/// How near a crossing a column's click is taken to it, pixels' worth of the pick aperture.
const CROSSING_REACH: f64 = 2.0;

/// The objects of a plan drawn as the preview's strokes.
fn drawn(entities: &[Entity], out: &mut Preview) {
    for e in entities {
        out.strokes
            .extend(Outline::of(&shape(e), None, 2.0, Tone::Accent).strokes);
    }
}

/// The plan's objects, or why there are none; its warnings' words.
fn planned<P>(
    result: CommandResult<P>,
    objects: impl FnOnce(P) -> Vec<Entity>,
) -> (Vec<Entity>, Option<String>, Vec<String>) {
    match result {
        CommandResult::Completed { output, warnings } => (
            objects(output),
            None,
            warnings.into_iter().map(|w| w.message).collect(),
        ),
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => (Vec::new(), Some(error.message), Vec::new()),
        CommandResult::Queued { .. } | CommandResult::Cancelled => (Vec::new(), None, Vec::new()),
    }
}

/// The grids shown, with their paths.
fn grids_shown(
    cx: &Context<'_>,
) -> Vec<(Slot, String, kentos_geometry_core::geom::intersect::Edge)> {
    cx.doc
        .entities()
        .filter_map(|e| match e {
            Entity::Grid(g) if cx.doc.layers().is_visible(&e.base().layer_id) => {
                let slot = Slot(e.base().id);
                Some((slot, cx.doc.uid(slot)?.to_string(), grid_edge(&g.grid)?))
            }
            _ => None,
        })
        .collect()
}

/// The grid under the pointer.
fn grid_at(at: Vec2, cx: &Context<'_>) -> Option<Slot> {
    cx.spatial
        .hits(at, cx.pick_tolerance())
        .into_iter()
        .find(|s| matches!(cx.doc.get(*s), Some(Entity::Grid(_))))
}

/// What a tool waits for after its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Label,
    Spacings,
    Width,
    Depth,
    Turn,
    Risers,
    Tread,
    Landing,
    /// En uzun kol (docs/adr/0723 §1).
    RampRun,
    /// A ramp's start: its level's, over it, or its own (docs/adr/0723 §2).
    RampBase,
    Rise,
    Slope,
    Height,
    MaxRiser,
    Cut,
    /// A curved stair's centre post (docs/adr/0724 §3).
    Post,
    /// An L column's legs (docs/adr/0725 §3).
    Legs,
    /// A gapped grid's ends (docs/adr/0725 §5).
    Ends,
    /// A balanced stair's winders either side of each turn (docs/adr/8045 §1).
    Winders,
    /// A post's own height (docs/adr/8070 §8).
    OwnHeight,
    /// A post's material (docs/adr/8070 §8).
    Material,
}

fn ask_words(ask: Ask) -> &'static str {
    match ask {
        Ask::Label => "etiketi yazın",
        Ask::Spacings => "aralıkları boşlukla yazın (6 6 4.5 gibi; boş: seri yok)",
        Ask::Width => "genişliği yazın",
        Ask::Depth => "boyu yazın",
        Ask::Turn => "dönüşü derece olarak yazın",
        Ask::Risers => "rıht sayısını yazın (0: yükseklikten hesaplanır)",
        Ask::Height => "merdivenin yüksekliğini yazın (iki kat arası)",
        Ask::MaxRiser => "en yüksek rıhtı yazın",
        Ask::Cut => "planın kesme yüksekliğini yazın (0: kesme yok)",
        Ask::Tread => "basamak derinliğini yazın",
        Ask::Landing => "sahanlığın boyunu yazın",
        Ask::RampRun => "en uzun eğimli kolu yazın (boş: sahanlık yalnız dönüşlerde)",
        Ask::RampBase => {
            "başlangıç kotunu yazın (boş ya da kat: katın kotu; kat+0.15: kattan fark; sayı: kendi kotu)"
        }
        Ask::Rise => "yükseklik farkını yazın",
        Ask::Slope => "eğimi yüzde olarak yazın",
        Ask::Post => "merkez direğinin çapını yazın (0: yok)",
        Ask::Legs => "L kolonun iki kolunun kalınlığını yazın (0.25 0.30; boş: yarısı)",
        Ask::Ends => "kesik aksın uçlarını kâğıtta mm olarak yazın (boş ya da 0: bütün aks)",
        Ask::Winders => "dönüşün iki yanında dengelenecek basamak sayısını yazın (boş: sahanlık)",
        Ask::OwnHeight => "dikmenin yüksekliğini yazın (boş: katın yüksekliği)",
        Ask::Material => "malzemesini yazın (Çelik, Ahşap gibi; boş: Betonarme)",
    }
}

/// A stair's balancing as an option shows it (docs/adr/8045 §1): "Yok" (landings) or its winders either side.
fn winders_words(winders: Option<u32>) -> String {
    winders.map_or_else(|| "Yok".into(), |n| format!("{n} basamak"))
}

/// A gapped grid's ends as a setting shows them.
pub(crate) fn ends_words(ends: Option<f64>) -> String {
    ends.map_or_else(|| "Yok".into(), |v| format!("{} mm", crate::fixed(v, 1)))
}

/// A gapped grid's ends typed: empty, “yok” or 0 none; else millimetres above 0, at most 1000.
pub(crate) fn read_ends(text: &str) -> Option<Option<f64>> {
    let t = upper_tr(trim_white(text));
    let t = t.trim_end_matches("MM").trim();
    if t.is_empty() || t == "YOK" {
        return Some(None);
    }
    let v = parse_number(t)?;
    if v == 0.0 {
        Some(None)
    } else if v.is_finite() && v > 0.0 && v <= 1000.0 {
        Some(Some(v))
    } else {
        None
    }
}

// ── Aks ────────────────────────────────────────────────────────────────────────────────────────────────────────

/// Aks.
#[derive(Clone, Debug, Default)]
pub struct GridTool {
    label: Option<String>,
    spacings: Option<Vec<f64>>,
    /// A gapped grid's ends, millimetres on paper (docs/adr/0725 §5).
    ends: Option<f64>,
    pts: Vec<Vec2>,
    hover: Option<Vec2>,
    ask: Option<Ask>,
    drawn: Preview,
    why: Option<String>,
    shown: Option<String>,
}

impl GridTool {
    pub fn new() -> Self {
        Self::default()
    }

    fn made(&self, cx: &Context<'_>) -> Option<GridsCreate> {
        let at = self.hover?;
        let mut input = GridsCreate {
            // The axes' layer (docs/adr/8008).
            layer_id: crate::arch_layer::planned(&crate::arch_layer::Kind::Grid, cx),
            grids: Vec::new(),
            series: None,
            system: None,
            radial: None,
            color: cx.draft.color_text(),
            line_weight: cx.draft.line_weight,
            expected_revision: None,
        };
        match (&self.spacings, self.pts.as_slice()) {
            (None, [a]) => input.grids.push(NewGrid {
                pts: points::wire_all(&[*a, at]),
                label: self.label.clone(),
                ends: self.ends,
                ..NewGrid::default()
            }),
            (Some(spacings), [a, b]) => {
                let side = if (b.x - a.x) * (at.y - a.y) - (b.y - a.y) * (at.x - a.x) >= 0.0 {
                    SeriesSide::Left
                } else {
                    SeriesSide::Right
                };
                input.series = Some(GridSeries {
                    from: points::wire(*a),
                    to: points::wire(*b),
                    spacings: spacings.clone(),
                    side: Some(side),
                    start: self.label.clone(),
                    bubbles: None,
                    bubble_size: None,
                    ends: self.ends,
                    arch: None,
                });
            }
            (Some(_), [a]) => input.grids.push(NewGrid {
                pts: points::wire_all(&[*a, at]),
                label: self.label.clone(),
                ends: self.ends,
                ..NewGrid::default()
            }),
            _ => return None,
        }
        Some(input)
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.drawn = Preview::default();
        self.why = None;
        self.shown = None;
        let Some(input) = self.made(cx) else { return };
        let (made, why, _) = planned(grids_create::plan_in(cx.doc, &input), |p| p.grids);
        self.shown = made.iter().find_map(|e| match e {
            Entity::Grid(g) => Some(g.grid.label.clone()),
            _ => None,
        });
        drawn(&made, &mut self.drawn);
        self.why = why;
    }

    fn write(&mut self, input: GridsCreate, cx: &mut Context<'_>) {
        let n = input.grids.len() + input.series.as_ref().map_or(0, |s| s.spacings.len() + 1);
        let written =
            crate::arch_layer::writing(&crate::arch_layer::Kind::Grid, cx, |layer, cx| {
                let input = GridsCreate {
                    layer_id: layer.to_owned(),
                    ..input
                };
                let result = grids_create::execute(&mut ExecutionContext::new(cx.doc), input);
                points::written(result, cx).is_some()
            });
        if written {
            cx.say(Level::Success, format!("{n} aks çizildi."));
            self.label = None;
            self.pts.clear();
        }
    }

    fn ready(&self) -> bool {
        match &self.spacings {
            None => self.pts.len() == 2,
            Some(_) => self.pts.len() == 3,
        }
    }
}

impl Tool for GridTool {
    fn layer_kind(&self, _cx: &Context<'_>) -> Option<crate::arch_layer::Kind> {
        Some(crate::arch_layer::Kind::Grid)
    }

    fn id(&self) -> &'static str {
        GRID_ID
    }

    fn label(&self) -> &'static str {
        "Aks"
    }

    fn cursor(&self) -> Cursor {
        Cursor::Cross
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.pts.last().copied()
    }

    fn point_count(&self) -> usize {
        self.pts.len()
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        if self.pts.pop().is_some() {
            self.see(cx);
            return true;
        }
        false
    }

    fn prompt(&self) -> Prompt {
        if let Some(ask) = self.ask {
            return Prompt::new("Aks", ask_words(ask)).option("Geri", "G");
        }
        let step = match (self.spacings.is_some(), self.pts.len()) {
            (_, 0) => "aksın başına tıklayın",
            (_, 1) => "aksın sonuna tıklayın",
            _ => "diğer aksların gideceği yana tıklayın",
        };
        Prompt::new("Aks", step)
            .option_with(
                "Etiket",
                "E",
                self.label.clone().unwrap_or_else(|| "Sıradaki".into()),
            )
            .option_with(
                "Seri aralıkları",
                "S",
                self.spacings.as_ref().map_or_else(
                    || "Yok".into(),
                    |s| {
                        s.iter()
                            .map(|d| d.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    },
                ),
            )
            .option_with("Kesik uçlar", "C", ends_words(self.ends))
            .option("Bitir", "Enter")
    }

    fn settings(&self, f: &Format) -> Vec<Setting> {
        vec![
            Setting::text(
                "E",
                "Etiket",
                self.label.clone().unwrap_or_else(|| "Sıradaki".into()),
            ),
            Setting::text(
                "S",
                "Seri aralıkları",
                self.spacings.as_ref().map_or_else(
                    || "Yok".into(),
                    |s| s.iter().map(|d| f.plain(*d)).collect::<Vec<_>>().join(" "),
                ),
            ),
            Setting::text("C", "Kesik uçlar", ends_words(self.ends)),
            Setting::hint(
                "H",
                "Aks",
                "Seri: ilk aksın iki noktası, sonra öbür aksların gideceği yan. Kesik aks yalnız uçlarında bu \
                 boyda (kâğıtta) çizilir; ortası boş kalır.",
            ),
        ]
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let ok = match key {
            "E" => {
                let t = trim_white(value);
                self.label = (!t.is_empty() && upper_tr(t) != "SIRADAKİ").then(|| t.to_owned());
                true
            }
            "S" => {
                let words = upper_tr(trim_white(value));
                if words.is_empty() || words == "YOK" {
                    self.spacings = None;
                    true
                } else {
                    match crate::grid_system::spacings(value, |t| cx.typed_length(t)) {
                        Some(l) if !l.is_empty() => {
                            self.spacings = Some(l);
                            true
                        }
                        _ => false,
                    }
                }
            }
            "C" => match read_ends(value) {
                Some(v) => {
                    self.ends = v;
                    true
                }
                None => false,
            },
            _ => false,
        };
        if ok {
            self.ask = None;
            self.see(cx);
        } else {
            cx.say(
                Level::Warn,
                match key {
                    "S" => "Aralıkları sıfırdan büyük uzunluklar olarak boşlukla yazın: 6 6 4.5, 3*6 ya da 18/3.",
                    "C" => "Kesik uçları 0'dan büyük, en çok 1000 mm yazın; boş ya da 0 bütün aksı çizer.",
                    _ => "Geçerli bir değer yazın.",
                },
            );
        }
        ok
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.hover = Some(p.world);
        self.see(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.accept_point(p.world, cx);
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.hover = Some(p);
        self.pts.push(p);
        if self.ready() {
            self.pts.pop();
            if let Some(input) = self.made(cx) {
                self.write(input, cx);
            }
        }
        self.see(cx);
        true
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let key = upper_tr(trim_white(text));
        if let Some(ask) = self.ask {
            if key == "G" {
                self.ask = None;
                return true;
            }
            match ask {
                Ask::Label => {
                    let t = trim_white(text);
                    self.label = (!t.is_empty()).then(|| t.to_owned());
                }
                Ask::Ends => {
                    self.configure("C", text, cx);
                    return true;
                }
                _ if trim_white(text).is_empty() => self.spacings = None,
                _ => match crate::grid_system::spacings(text, |t| cx.typed_length(t)) {
                    Some(l) if !l.is_empty() => self.spacings = Some(l),
                    _ => {
                        cx.say(
                            Level::Warn,
                            "Aralıklar okunamadı: sayıları boşlukla yazın (6 6 4.5, 3*6 ya da 18/3 gibi).",
                        );
                        return true;
                    }
                },
            }
            self.ask = None;
            self.see(cx);
            return true;
        }
        match key.as_str() {
            "E" => self.ask = Some(Ask::Label),
            "S" => self.ask = Some(Ask::Spacings),
            "C" => self.ask = Some(Ask::Ends),
            _ => {
                if let Some(p) = cx.typed_point(text, self.pts.last().copied(), self.hover) {
                    return self.accept_point(p, cx);
                }
                return false;
            }
        }
        self.see(cx);
        true
    }

    fn takes_words(&self) -> bool {
        self.ask.is_some()
    }

    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.ask.take().is_some() {
            return true;
        }
        if !self.pts.is_empty() {
            self.pts.clear();
            self.see(cx);
            return true;
        }
        false
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut out = self.drawn.clone();
        out.path = self.pts.clone();
        if let Some(h) = self.hover
            && !self.pts.is_empty()
        {
            out.path.push(h);
        }
        out.tag = self.hover.map(|at| Tag {
            at,
            lines: match (&self.why, &self.shown) {
                (Some(why), _) => vec!["Aks".into(), why.clone()],
                (None, Some(l)) => vec![format!("Aks {l}")],
                _ => vec!["Aks".into()],
            },
        });
        out.tag_tone = if self.why.is_some() {
            Tone::Danger
        } else {
            Tone::Accent
        };
        out
    }
}
