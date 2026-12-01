//! Sembol yerleştir (usage review G30-38, docs/adr/9377): a library point symbol placed at each click, through
//! `cad.symbols.place`, each its own undo step; the tool stays for the next.
//!
//! - **Sembol (S):** the library item's id or a word of its name (“ağaç”): the project's library, then KentOS's; the
//!   host's Sembol kitaplığı panel chooses it too.
//! - **Boyut (B):** the symbol's size typed, or two points shown (their distance); **Birim (R):** kâğıtta (mm at the
//!   drawing scale) or gerçek boy (m).
//! - **Dönüş (Ç):** degrees typed, or two points shown (along a line: its two ends); turns counter-clockwise.
//! - **Biçim (F):** as the library's symbol (it stays linked), as a drawing (its lines, areas and texts) or as a block.
//!
//! The ghost at the cursor is the command's drawing of the symbol (its plan as a drawing, made once for the size,
//! turn and symbol at the origin and moved to the cursor). The objects go on the active layer.

use kentos_commands::{
    CommandResult, Entity, SymbolPlaceAs, SymbolSizeUnit, SymbolsPlace, SymbolsPlaced,
};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::{ExecutionContext, symbols_place};

use crate::Vec2;
use crate::format::Format;
pub use crate::kept::LongName;
use crate::log::Level;
use crate::points::{self, Taken, wire};
use crate::prompt::{Prompt, fold_tr, upper_tr};
use crate::tool::{
    Area, Context, Flow, Marker, MarkerShape, OptionChoice, Pointer, Preview, Stroke, Tag,
    TextGhost, Tone, Tool,
};

/// The tool's id: its command is `tool.symbolPlace`.
pub const ID: &str = "symbolPlace";
pub const LABEL: &str = "Sembol yerleştir";

/// What the tool remembers for as long as the app lives (`Memory::symbol_place`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    /// The library item's id; empty until one is chosen.
    pub symbol: LongName,
    pub size: f64,
    pub world: bool,
    /// Degrees, counter-clockwise.
    pub angle: f64,
    pub place_as: SymbolPlaceAs,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            symbol: LongName::EMPTY,
            // MPYY's legend draws its signs about 3 mm on paper.
            size: 3.0,
            world: false,
            angle: 0.0,
            place_as: SymbolPlaceAs::Symbol,
        }
    }
}

impl Kept {
    fn unit(&self) -> SymbolSizeUnit {
        if self.world {
            SymbolSizeUnit::World
        } else {
            SymbolSizeUnit::Paper
        }
    }

    /// The size as the prompt writes it: “3 mm (kâğıtta)”, “2.5 m”.
    pub fn size_text(&self) -> String {
        let n = kentos_commands::table_formula::shortest(self.size);
        if self.world {
            format!("{n} m")
        } else {
            format!("{n} mm (kâğıtta)")
        }
    }

    fn as_text(&self) -> &'static str {
        match self.place_as {
            SymbolPlaceAs::Symbol => "Kitaplık sembolü",
            SymbolPlaceAs::Drawing => "Çizim olarak",
            SymbolPlaceAs::Block => "Blok olarak",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ask {
    Symbol,
    Size,
    Angle,
}

/// The ghost: the symbol's drawing at the origin, as of the settings it was made for.
#[derive(Clone, Debug, Default)]
struct Ghost {
    made_for: Option<(String, u64, bool, u64, u64)>,
    strokes: Vec<Stroke>,
    areas: Vec<Area>,
    texts: Vec<TextGhost>,
}

/// The tool.
#[derive(Clone, Debug, Default)]
pub struct SymbolPlace {
    d: Taken,
    ask: Option<Ask>,
    /// The first of two points shown for a size or a turn.
    first: Option<Vec2>,
    seen: Option<(Kept, Format, f64)>,
    ghost: Ghost,
}

/// The library's marker whose id is `typed`, else the first whose name or id holds it (Turkish case folded): the
/// project's library first, then KentOS's.
pub fn find_symbol(doc: &kentos_domain::Document, typed: &str) -> Option<(String, String)> {
    let typed = trim_white(typed);
    if typed.is_empty() {
        return None;
    }
    let marker = |v: &serde_json::Value| {
        v.pointer("/symbol/type")
            .and_then(serde_json::Value::as_str)
            == Some("marker")
    };
    let named = |v: &serde_json::Value| {
        let id = v.get("id").and_then(serde_json::Value::as_str)?.to_owned();
        let name = v
            .get("name")
            .and_then(serde_json::Value::as_str)
            .unwrap_or(&id)
            .to_owned();
        Some((id, name))
    };
    let project: Vec<(String, String)> = doc
        .styles()
        .items
        .iter()
        .filter(|v| marker(v))
        .filter_map(named)
        .collect();
    let system: Vec<(String, String)> = kentos_style_library::system::library()
        .items(None)
        .into_iter()
        .filter(|(i, _)| marker(i.value()))
        .filter_map(|(i, _)| named(i.value()))
        .collect();
    let all = || project.iter().chain(system.iter());
    if let Some(hit) = all().find(|(id, _)| id == typed) {
        return Some(hit.clone());
    }
    let word = fold_tr(typed);
    if word.chars().count() < 3 {
        return None;
    }
    all()
        .find(|(id, name)| fold_tr(name).contains(&word) || fold_tr(id).contains(&word))
        .cloned()
}

impl SymbolPlace {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some((
            cx.memory.symbol_place,
            cx.format(),
            cx.doc.settings().plot_scale,
        ));
        self.make_ghost(cx);
    }

    fn kept(&self) -> Kept {
        self.seen.map_or_else(Kept::default, |(k, _, _)| k)
    }

    fn input_at(
        &self,
        k: &Kept,
        at: &[Vec2],
        place_as: SymbolPlaceAs,
        cx: &Context<'_>,
    ) -> SymbolsPlace {
        SymbolsPlace {
            layer_id: cx.doc.layers().active().to_owned(),
            symbol: k.symbol.as_str().to_owned(),
            at: at.iter().map(|p| wire(*p)).collect(),
            size: k.size,
            unit: k.unit(),
            angle: k.angle,
            place_as,
            color: cx.draft.color_text(),
            attrs: None,
            expected_revision: None,
        }
    }

    /// The ghost of the symbol at the origin: the command's plan as a drawing, made again when the symbol, its size,
    /// unit or turn, or the drawing scale changed.
    fn make_ghost(&mut self, cx: &Context<'_>) {
        let k = cx.memory.symbol_place;
        let key = (
            k.symbol.as_str().to_owned(),
            k.size.to_bits(),
            k.world,
            k.angle.to_bits(),
            cx.doc.settings().plot_scale.to_bits(),
        );
        if self.ghost.made_for.as_ref() == Some(&key) {
            return;
        }
        self.ghost = Ghost {
            made_for: Some(key),
            ..Ghost::default()
        };
        if k.symbol.as_str().is_empty() {
            return;
        }
        let input = self.input_at(&k, &[Vec2::new(0.0, 0.0)], SymbolPlaceAs::Drawing, cx);
        let CommandResult::Completed { output, .. } = symbols_place::plan_on(cx.doc, None, &input)
        else {
            return;
        };
        for e in &output.entities {
            match e {
                Entity::Line(l) => self.ghost.strokes.push(Stroke::solid(
                    vec![Vec2::new(l.a.x, l.a.y), Vec2::new(l.b.x, l.b.y)],
                    false,
                )),
                Entity::Polyline(p) => self.ghost.strokes.push(Stroke::solid(
                    p.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect(),
                    p.closed,
                )),
                Entity::Hatch(h) => self.ghost.areas.push(Area {
                    rings: std::iter::once(&h.ring)
                        .chain(h.holes.iter().flatten())
                        .map(|r| r.iter().map(|q| Vec2::new(q.x, q.y)).collect())
                        .collect(),
                    fill: 0.45,
                    width: 1.0,
                    dash: None,
                    fill_tone: Tone::Accent,
                }),
                Entity::Text(t) => self.ghost.texts.push(TextGhost {
                    p: Vec2::new(t.p.x, t.p.y),
                    text: t.text.clone(),
                    height: t.height,
                    rotation: t.rotation,
                    align: t
                        .align
                        .and_then(|a| kentos_geometry_core::text::TextAlign::from_name(a.name())),
                    mask: false,
                    face: (*t.face).clone(),
                    width_factor: 1.0,
                }),
                _ => {}
            }
        }
    }

    fn option(&mut self, key: &str, cx: &mut Context<'_>) -> bool {
        self.first = None;
        match key {
            "S" => self.ask = Some(Ask::Symbol),
            "B" => self.ask = Some(Ask::Size),
            "Ç" | "C" => self.ask = Some(Ask::Angle),
            "R" => {
                let k = &mut cx.memory.symbol_place;
                k.world = !k.world;
                self.ask = None;
            }
            "F" => {
                let k = &mut cx.memory.symbol_place;
                k.place_as = match k.place_as {
                    SymbolPlaceAs::Symbol => SymbolPlaceAs::Drawing,
                    SymbolPlaceAs::Drawing => SymbolPlaceAs::Block,
                    SymbolPlaceAs::Block => SymbolPlaceAs::Symbol,
                };
                self.ask = None;
            }
            _ => return false,
        }
        true
    }

    /// The symbol chosen by its id or a word of its name.
    fn choose_symbol(&mut self, typed: &str, cx: &mut Context<'_>) -> bool {
        match find_symbol(cx.doc, typed) {
            Some((id, name)) => match LongName::new(&id) {
                Some(n) => {
                    cx.memory.symbol_place.symbol = n;
                    cx.say(Level::Info, format!("{LABEL}: {name}"));
                    self.ask = None;
                    true
                }
                None => false,
            },
            None => {
                cx.say(
                    Level::Warn,
                    format!(
                        "Kitaplıkta “{}” adlı ya da kimlikli nokta sembolü yok.",
                        trim_white(typed)
                    ),
                );
                true
            }
        }
    }

    fn set_size(&mut self, n: f64, cx: &mut Context<'_>) {
        if !(n.is_finite() && n > 0.0) {
            cx.say(Level::Warn, "Sembolün boyu 0'dan büyük olmalı.");
            return;
        }
        cx.memory.symbol_place.size = n;
        self.ask = None;
    }

    /// Two points shown while a size or a turn is asked: their distance (on paper at the drawing scale for a paper
    /// size) or their direction.
    fn two_points(&mut self, a: Vec2, b: Vec2, cx: &mut Context<'_>) {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        match self.ask {
            Some(Ask::Size) => {
                let metres = kentos_num::hypot(dx, dy);
                let k = cx.memory.symbol_place;
                let n = if k.world {
                    metres
                } else {
                    metres * 1000.0 / cx.doc.settings().plot_scale
                };
                self.set_size(n, cx);
            }
            Some(Ask::Angle) => {
                if dx == 0.0 && dy == 0.0 {
                    cx.say(Level::Warn, "İki nokta aynı yerde: yön yok.");
                    return;
                }
                cx.memory.symbol_place.angle = kentos_num::atan2(dy, dx).to_degrees();
                self.ask = None;
            }
            _ => {}
        }
    }

    fn accept(&mut self, p: Vec2, cx: &mut Context<'_>) {
        if matches!(self.ask, Some(Ask::Size | Ask::Angle)) {
            match self.first.take() {
                None => self.first = Some(p),
                Some(a) => self.two_points(a, p, cx),
            }
            return;
        }
        let k = cx.memory.symbol_place;
        if k.symbol.as_str().is_empty() {
            cx.say(
                Level::Warn,
                "Önce bir sembol seçin: Sembol kitaplığından ya da S ile adını yazarak.",
            );
            self.ask = Some(Ask::Symbol);
            return;
        }
        self.d.begin(p, cx);
        let input = self.input_at(&k, &[p], k.place_as, cx);
        let result: CommandResult<SymbolsPlaced> =
            symbols_place::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            for &id in &out.ids {
                self.d.note(id, cx);
            }
        }
    }
}

impl Tool for SymbolPlace {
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
        let step = match (self.ask, self.first) {
            (Some(Ask::Symbol), _) => "sembolün adını ya da kimliğini yazın".to_owned(),
            (Some(Ask::Size), None) => "boyutu yazın ya da ilk noktayı gösterin".to_owned(),
            (Some(Ask::Size), Some(_)) => "boyutun ikinci noktasını gösterin".to_owned(),
            (Some(Ask::Angle), None) => {
                "dönüşü derece olarak yazın ya da yönün ilk noktasını gösterin".to_owned()
            }
            (Some(Ask::Angle), Some(_)) => "yönün ikinci noktasını gösterin".to_owned(),
            (None, _) if k.symbol.as_str().is_empty() => {
                "kitaplıktan bir sembol seçin (Sembol kitaplığı ya da S)".to_owned()
            }
            (None, _) => "sembolün yerine tıklayın".to_owned(),
        };
        let symbol = if k.symbol.as_str().is_empty() {
            "seçilmedi".to_owned()
        } else {
            k.symbol.as_str().to_owned()
        };
        Prompt::new(LABEL, step)
            .option_with("Sembol", "S", symbol)
            .option_with("Boyut", "B", k.size_text())
            .option_with("Birim", "R", if k.world { "gerçek boy" } else { "kâğıtta" })
            .option_with(
                "Dönüş",
                "Ç",
                format!("{}°", kentos_commands::table_formula::shortest(k.angle)),
            )
            .option_with("Biçim", "F", k.as_text())
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        let k = self.kept();
        let choice = |label: &str, typed: &str, checked: bool| OptionChoice {
            label: label.to_owned(),
            typed: typed.to_owned(),
            icon: None,
            preview: None,
            checked,
            command: None,
        };
        match key {
            "R" => vec![
                choice("Kâğıtta (mm, çizim ölçeğiyle)", "kâğıtta", !k.world),
                choice("Gerçek boy (m)", "gerçek", k.world),
            ],
            "F" => vec![
                choice(
                    "Kitaplık sembolü (bağlı kalır)",
                    "sembol",
                    k.place_as == SymbolPlaceAs::Symbol,
                ),
                choice(
                    "Çizim olarak (çizgi, alan, yazı)",
                    "çizim",
                    k.place_as == SymbolPlaceAs::Drawing,
                ),
                choice("Blok olarak", "blok", k.place_as == SymbolPlaceAs::Block),
            ],
            "S" => vec![OptionChoice {
                command: Some("symbols.library"),
                ..choice("Sembol kitaplığı…", "", false)
            }],
            _ => Vec::new(),
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        let word = fold_tr(trim_white(typed));
        let k = &mut cx.memory.symbol_place;
        let taken = match key {
            "R" => {
                k.world = word.starts_with("gerçek") || word.starts_with("gercek");
                true
            }
            "F" => {
                k.place_as = if word.starts_with("çizim") || word.starts_with("cizim") {
                    SymbolPlaceAs::Drawing
                } else if word.starts_with("blok") {
                    SymbolPlaceAs::Block
                } else {
                    SymbolPlaceAs::Symbol
                };
                true
            }
            _ => false,
        };
        if taken {
            self.ask = None;
            self.first = None;
        }
        self.see(cx);
        taken
    }

    fn takes_words(&self) -> bool {
        self.ask == Some(Ask::Symbol)
    }

    fn point_count(&self) -> usize {
        self.d.pts.len()
    }

    /// Without a symbol chosen yet the host's Sembol kitaplığı opens: the choice starts the tool again with it.
    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if cx.memory.symbol_place.symbol.as_str().is_empty() {
            cx.view_changes
                .push(crate::tool::ViewChange::Command("symbols.library"));
        }
        self.see(cx);
        Flow::Stay
    }

    fn snap_from(&self) -> Option<Vec2> {
        self.first.or(self.d.last())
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
        let done = if self.ask != Some(Ask::Symbol) && self.option(&key, cx) {
            true
        } else if self.ask == Some(Ask::Symbol) {
            self.choose_symbol(text, cx)
        } else if let (Some(Ask::Size), Some(n)) = (self.ask, points::plain_number(text)) {
            self.set_size(n, cx);
            true
        } else if let (Some(Ask::Angle), Some(n)) = (self.ask, points::plain_number(text)) {
            if n.is_finite() {
                cx.memory.symbol_place.angle = n;
                self.ask = None;
            }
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

    /// Enter keeps what is asked as it was; with nothing asked it leaves.
    fn confirm(&mut self, cx: &mut Context<'_>) -> Flow {
        if self.ask.take().is_some() {
            self.first = None;
            self.see(cx);
            return Flow::Stay;
        }
        Flow::Exit
    }

    fn cancel(&mut self, cx: &mut Context<'_>) -> bool {
        if self.ask.take().is_some() {
            self.first = None;
            self.see(cx);
            return true;
        }
        false
    }

    fn undo_step(&mut self, cx: &mut Context<'_>) -> bool {
        self.d.undo_step(false, cx)
    }

    /// The symbol's drawing at the cursor, its place marked; while two points are shown, the line between them.
    fn preview(&self, format: &Format) -> Preview {
        let Some(h) = self.d.hover else {
            return Preview::default();
        };
        if let Some(a) = self.first {
            return Preview {
                strokes: vec![Stroke::dashed(vec![a, h], false, [5.0, 4.0]).tone(Tone::Snap)],
                ..Preview::default()
            };
        }
        let moved = |p: Vec2| Vec2::new(p.x + h.x, p.y + h.y);
        let k = self.kept();
        let _ = format.length(k.size);
        Preview {
            strokes: self
                .ghost
                .strokes
                .iter()
                .map(|s| Stroke {
                    pts: s.pts.iter().map(|p| moved(*p)).collect(),
                    ..s.clone()
                })
                .collect(),
            areas: self
                .ghost
                .areas
                .iter()
                .map(|a| Area {
                    rings: a
                        .rings
                        .iter()
                        .map(|r| r.iter().map(|p| moved(*p)).collect())
                        .collect(),
                    ..a.clone()
                })
                .collect(),
            texts: self
                .ghost
                .texts
                .iter()
                .map(|t| TextGhost {
                    p: moved(t.p),
                    ..t.clone()
                })
                .collect(),
            markers: vec![Marker {
                at: h,
                shape: MarkerShape::Plus(6.0),
                tone: Tone::Snap,
            }],
            tag: (!k.symbol.as_str().is_empty()).then(|| Tag {
                at: h,
                lines: vec![format!(
                    "{} · {} · {}°",
                    k.symbol.as_str(),
                    k.size_text(),
                    kentos_commands::table_formula::shortest(k.angle)
                )],
            }),
            ..Preview::default()
        }
    }
}
