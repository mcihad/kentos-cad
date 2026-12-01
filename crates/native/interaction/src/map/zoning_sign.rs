//! İmar sembolü (usage review G30-41, docs/adr/9378): a zoning sign bound to the decision area clicked, through
//! `cad.zoning.symbols.place`, each its own undo step; the tool stays for the next.
//!
//! - a click inside a decision area places the sign of the chosen kind there, bound to that area: it says the area's
//!   values and follows them;
//! - **Tür (T):** Yerleşim, TAKS, KAKS, Emsal, Yençok, Yol genişliği (a click on a road axis: the sign on it, along the
//!   piece clicked), Plan notu, Fonksiyon adı (docs/adr/9383); **Boyut (B):** paper mm (empty: the library's own);
//!   **Dönüş (Ç):** degrees;
//! - **Toplu (O):** a sign of the kind in every decision area without one, each at its inner point.
//!
//! The signs go on the active layer.

use kentos_commands::{CommandResult, ZoningSymbolKind, ZoningSymbolsPlace, ZoningSymbolsPlaced};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, zoning_signs};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::points::{self, Taken, wire};
use crate::prompt::{Prompt, fold_tr, upper_tr};
use crate::tool::{
    Context, Flow, Marker, MarkerShape, OptionChoice, Pointer, Preview, Tag, Tone, Tool,
};

/// The tool's id: its command is `tool.zoningSign`.
pub const ID: &str = "zoningSign";
pub const LABEL: &str = "İmar sembolü";

/// What the tool remembers for as long as the app lives (`Memory::zoning_sign`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    pub kind: ZoningSymbolKind,
    /// Paper mm; none: the library's own.
    pub size: Option<f64>,
    pub angle: f64,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            kind: ZoningSymbolKind::Settlement,
            size: None,
            angle: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Size,
    Angle,
}

/// The tool.
#[derive(Clone, Debug, Default)]
pub struct ZoningSign {
    d: Taken,
    ask: Option<Ask>,
    seen: Option<Kept>,
}

/// The decision area holding `p`, by persistent id: the profile's decision layer's areas, the last drawn first (the
/// one on top).
fn area_at(cx: &Context<'_>, p: Vec2) -> Option<String> {
    let layer = zoning_signs::decision_layer_of(cx.doc)?;
    let doc = &*cx.doc;
    doc.entities()
        .filter(|e| e.base().layer_id == layer && e.kind() == "polygon")
        .filter(|e| zoning_signs::holds(e, wire(p)))
        .last()
        .and_then(|e| doc.uid(kentos_domain::Slot(e.base().id)))
        .map(|u| u.to_string())
}

/// The road axis nearest `p` within reach (half its width, at least the sign's 18 mm on paper), by persistent id, and
/// its piece's direction there (docs/adr/9383).
fn road_at(cx: &Context<'_>, p: Vec2) -> Option<(String, f64)> {
    let layer = zoning_signs::road_layer_of(cx.doc)?;
    let doc = &*cx.doc;
    let at = wire(p);
    let least = 18.0 * doc.settings().plot_scale / 1000.0;
    doc.entities()
        .filter(|e| zoning_signs::is_target(e, &layer, ZoningSymbolKind::RoadWidth))
        .filter_map(|e| {
            let d = zoning_signs::road_distance(e, at)?;
            let half = e
                .base()
                .attrs
                .get("Genislik")
                .and_then(|w| w.trim().parse::<f64>().ok())
                .filter(|w| w.is_finite() && *w > 0.0)
                .map_or(0.0, |w| w / 2.0);
            (d <= half.max(least)).then_some((d, e))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .and_then(|(_, e)| {
            let uid = doc.uid(kentos_domain::Slot(e.base().id))?.to_string();
            Some((uid, zoning_signs::road_direction_near(e, at).unwrap_or(0.0)))
        })
}

impl ZoningSign {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some(cx.memory.zoning_sign);
    }

    fn kept(&self) -> Kept {
        self.seen.unwrap_or_default()
    }

    fn command_input(
        &self,
        k: &Kept,
        areas: Option<Vec<String>>,
        at: Option<Vec<Vec2>>,
        cx: &Context<'_>,
    ) -> ZoningSymbolsPlace {
        ZoningSymbolsPlace {
            layer_id: cx.doc.layers().active().to_owned(),
            kind: k.kind,
            areas,
            at: at.map(|a| a.into_iter().map(wire).collect()),
            size: k.size,
            angle: (k.angle != 0.0).then_some(k.angle),
            expected_revision: None,
        }
    }

    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let mut k = cx.memory.zoning_sign;
        let target = if k.kind.on_road() {
            road_at(cx, p).map(|(uid, deg)| {
                // Along the piece clicked, unless a turn of its own is given.
                if k.angle == 0.0 {
                    k.angle = deg;
                }
                uid
            })
        } else {
            area_at(cx, p)
        };
        let Some(area) = target else {
            cx.say(
                Level::Warn,
                if k.kind.on_road() {
                    "Tıklanan yerin yanında imar planının yol aksı yok; yol genişliği bir yol aksının üstüne konur."
                } else {
                    "Tıklanan yerde imar planının karar alanı yok; sembol bir karar alanının içine konur."
                },
            );
            return;
        };
        self.d.begin(p, cx);
        let input = self.command_input(&k, Some(vec![area]), Some(vec![p]), cx);
        let result: CommandResult<ZoningSymbolsPlaced> =
            zoning_signs::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            for &id in &out.ids {
                self.d.note(id, cx);
            }
        }
    }

    /// Toplu: every decision area without a sign of the kind.
    fn all(&mut self, cx: &mut Context<'_>) {
        let k = cx.memory.zoning_sign;
        let input = self.command_input(&k, None, None, cx);
        let result: CommandResult<ZoningSymbolsPlaced> =
            zoning_signs::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            let mut said = format!(
                "{} {} {} sembolü kondu.",
                out.ids.len(),
                if k.kind.on_road() {
                    "yol aksına"
                } else {
                    "karar alanına"
                },
                k.kind.label()
            );
            if out.skipped > 0 {
                said.push_str(&format!(" {} alanda zaten vardı.", out.skipped));
            }
            cx.say(Level::Success, said);
        }
    }

    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        match key {
            "B" => self.ask = Some(Ask::Size),
            "Ç" | "C" => self.ask = Some(Ask::Angle),
            "T" => {
                let k = &mut cx.memory.zoning_sign;
                let at = ZoningSymbolKind::ALL
                    .iter()
                    .position(|x| *x == k.kind)
                    .unwrap_or(0);
                k.kind = ZoningSymbolKind::ALL[(at + 1) % ZoningSymbolKind::ALL.len()];
                self.ask = None;
            }
            "O" => {
                self.ask = None;
                self.all(cx);
            }
            _ => return false,
        }
        true
    }
}

impl Tool for ZoningSign {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        self.accept(p, cx);
        self.see(cx);
        true
    }

    fn prompt(&self) -> Prompt {
        let k = self.kept();
        let step = match self.ask {
            Some(Ask::Size) => "boyutu kâğıtta mm olarak yazın (boş: kitaplığın kendi boyu)",
            Some(Ask::Angle) => "dönüşü derece olarak yazın",
            None => "sembolün konacağı karar alanının içine tıklayın",
        };
        let size = k.size.map_or_else(
            || "kitaplığın".to_owned(),
            |s| format!("{} mm", kentos_commands::table_formula::shortest(s)),
        );
        Prompt::new(LABEL, step)
            .option_with("Tür", "T", k.kind.label())
            .option_with("Boyut", "B", size)
            .option_with(
                "Dönüş",
                "Ç",
                format!("{}°", kentos_commands::table_formula::shortest(k.angle)),
            )
            .option("Toplu", "O")
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key != "T" {
            return Vec::new();
        }
        let k = self.kept();
        ZoningSymbolKind::ALL
            .iter()
            .map(|kind| OptionChoice {
                label: kind.label().to_owned(),
                typed: kind.label().to_owned(),
                icon: None,
                preview: None,
                checked: *kind == k.kind,
                command: None,
            })
            .collect()
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        if key != "T" {
            return false;
        }
        let word = fold_tr(trim_white(typed));
        // A typed TAKS or KAKS is the TAKS/KAKS sign: one sign says both (docs/adr/9399).
        let Some(kind) = ZoningSymbolKind::ALL.into_iter().find(|k| {
            fold_tr(k.label()) == word
                || (*k == ZoningSymbolKind::TaksKaks
                    && (word == fold_tr("TAKS") || word == fold_tr("KAKS")))
        }) else {
            return false;
        };
        cx.memory.zoning_sign.kind = kind;
        self.ask = None;
        self.see(cx);
        true
    }

    fn point_count(&self) -> usize {
        self.d.pts.len()
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        self.see(cx);
        Flow::Stay
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.d.last()
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.d.hover = Some(self.d.constrain(p, cx));
        self.see(cx);
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        let p = self.d.constrain(p, cx);
        self.accept(p, cx);
        self.see(cx);
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        let key = upper_tr(trim_white(text));
        let done = if self.option(&key, cx) {
            true
        } else if self.ask == Some(Ask::Size) && trim_white(text).is_empty() {
            cx.memory.zoning_sign.size = None;
            self.ask = None;
            true
        } else if let (Some(ask), Some(n)) = (self.ask, points::plain_number(text)) {
            match ask {
                Ask::Size if n.is_finite() && n > 0.0 => cx.memory.zoning_sign.size = Some(n),
                Ask::Size => cx.say(Level::Warn, "Sembolün boyu 0'dan büyük olmalı."),
                Ask::Angle if n.is_finite() => cx.memory.zoning_sign.angle = n,
                Ask::Angle => {}
            }
            self.ask = None;
            true
        } else {
            match cx.typed_point(text, self.d.last(), self.d.hover) {
                Some(p) => {
                    self.accept(p, cx);
                    true
                }
                None => false,
            }
        };
        self.see(cx);
        done
    }

    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.ask.take().is_some() {
            self.see(cx);
            return Flow::Stay;
        }
        Flow::Exit
    }

    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.ask.take().is_some() {
            self.see(cx);
            return true;
        }
        false
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        self.d.undo_step(false, cx)
    }

    fn preview(&self, _format: &Format) -> Preview {
        let Some(h) = self.d.hover else {
            return Preview::default();
        };
        Preview {
            markers: vec![Marker {
                at: h,
                shape: MarkerShape::Plus(6.0),
                tone: Tone::Snap,
            }],
            tag: Some(Tag {
                at: h,
                lines: vec![format!("{} sembolü", self.kept().kind.label())],
            }),
            ..Preview::default()
        }
    }
}
