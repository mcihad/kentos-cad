//! Yapılaşma koşulu (docs/adr/9255 §12): the zoning plan's blocks given building conditions through
//! `cad.zoning.areas.assign`, as Kullanım gives uses: a click inside a block, or a press dragged over blocks, writes the
//! brush's conditions to every block it passes when it is let go, in one undo step “Yapılaşma koşulu”. Shift with a
//! click takes the block's own conditions into the brush.
//!
//! - **Nizam (N):** Ayrık, İkiz, Bitişik, Blok; **Kat (K)**, **Hmax (Y)** metres, **TAKS (T)**, **KAKS (E)**, **Ön,
//!   Yan, Arka çekme (O, S, R)** metres. An empty value is not written (the block keeps its own); `-` takes the block's
//!   away. Beside the empty ones the tool says what the regulation applies where the plan gives none (Planlı Alanlar
//!   İmar Yönetmeliği 5/6, 8/5, 9, 23), KAKS as TAKS × kat when both are given.
//! - **İşaretler (İ):** on, a block given a condition takes its sign (Yerleşim, TAKS/KAKS, Yençok) on the active layer
//!   when it has none yet; a sign already bound shows the new values by itself.

use kentos_commands::ZoningAreasAssign;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_roads::number_text;
use kentos_native_application::{ExecutionContext, zoning_uses};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_brush::{self, Stroke, Under};
use crate::points;
use crate::prompt::{Prompt, fold_tr};
use crate::tool::{Context, Cursor, Flow, OptionChoice, Pointer, Preview, Tag, Tool};
use crate::tool_settings::{Setting, choices};

/// Yapılaşma koşulu's id: its command is `tool.planConditions`.
pub const ID: &str = "planConditions";
pub const LABEL: &str = "Yapılaşma koşulu";

/// One condition of the brush: left as the block has it, written, or taken away.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Cond<T> {
    #[default]
    Leave,
    Set(T),
    Remove,
}

impl<T: Copy> Cond<T> {
    /// As the command takes it: absent, a value, or null.
    fn wire(self) -> Option<Option<T>> {
        match self {
            Cond::Leave => None,
            Cond::Set(v) => Some(Some(v)),
            Cond::Remove => Some(None),
        }
    }
}

/// What the brush holds for as long as the app lives (`Memory::plan_conditions`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kept {
    /// An index of the profile's building orders.
    pub order: Cond<u8>,
    pub floors: Cond<u32>,
    pub height: Cond<f64>,
    pub taks: Cond<f64>,
    pub kaks: Cond<f64>,
    pub front: Cond<f64>,
    pub side: Cond<f64>,
    pub rear: Cond<f64>,
    /// Whether a block given a condition takes its sign.
    pub signs: bool,
}

impl Default for Kept {
    fn default() -> Self {
        Self {
            order: Cond::Leave,
            floors: Cond::Leave,
            height: Cond::Leave,
            taks: Cond::Leave,
            kaks: Cond::Leave,
            front: Cond::Leave,
            side: Cond::Leave,
            rear: Cond::Leave,
            signs: true,
        }
    }
}

impl Kept {
    fn any(&self) -> bool {
        [
            self.order != Cond::Leave,
            self.floors != Cond::Leave,
            self.height != Cond::Leave,
            self.taks != Cond::Leave,
            self.kaks != Cond::Leave,
            self.front != Cond::Leave,
            self.side != Cond::Leave,
            self.rear != Cond::Leave,
        ]
        .contains(&true)
    }
}

/// The word that takes a value away.
const REMOVE: &str = "-";

/// Yapılaşma koşulu.
#[derive(Clone, Debug, Default)]
pub struct PlanConditionsTool {
    hover: Option<Vec2>,
    under: Under,
    stroke: Option<Stroke>,
    seen: Option<Kept>,
    /// The profile's building orders, code and name.
    orders: Vec<(String, String)>,
}

/// A number as the panel writes it: Turkish, its own digits.
fn shown(v: f64) -> String {
    number_text(v).replace('.', ",")
}

/// A ratio (TAKS, KAKS) as plans write it: at least two decimals (0,30), its own digits beyond them.
fn ratio_shown(v: f64) -> String {
    let text = number_text(v);
    let decimals = text.split_once('.').map_or(0, |(_, d)| d.len());
    let padded = match decimals {
        0 => format!("{text}.00"),
        1 => format!("{text}0"),
        _ => text,
    };
    padded.replace('.', ",")
}

/// A field's text as the tool shows it: a number in Turkish (a ratio with two decimals), anything else as written.
fn field_shown(text: &str, ratio: bool) -> String {
    match typed_number(text) {
        Some(v) if ratio => ratio_shown(v),
        Some(v) => shown(v),
        None => text.to_owned(),
    }
}

/// A number typed: a dot or a comma before its decimals.
fn typed_number(text: &str) -> Option<f64> {
    trim_white(text)
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
}

impl PlanConditionsTool {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some(cx.memory.plan_conditions);
    }

    fn kept(&self) -> Kept {
        self.seen.unwrap_or_default()
    }

    fn order_choices(&self) -> Vec<OptionChoice> {
        let now = self.kept().order;
        let mut items: Vec<(String, String)> = vec![("bos".into(), "Yazma".into())];
        items.extend(self.orders.iter().map(|(c, l)| (c.clone(), l.clone())));
        items.push(("kaldir".into(), "Kaldır".into()));
        let selected = match now {
            Cond::Leave => "bos".to_owned(),
            Cond::Remove => "kaldir".to_owned(),
            Cond::Set(i) => self
                .orders
                .get(usize::from(i))
                .map_or_else(|| "bos".to_owned(), |(c, _)| c.clone()),
        };
        let pairs: Vec<(&str, &str)> = items
            .iter()
            .map(|(c, l)| (c.as_str(), l.as_str()))
            .collect();
        choices(&pairs, &selected)
    }

    /// The text a condition is shown with: empty when it is not written, `-` when it is taken away.
    fn text_of<T: Copy>(c: Cond<T>, show: impl Fn(T) -> String) -> String {
        match c {
            Cond::Leave => String::new(),
            Cond::Set(v) => show(v),
            Cond::Remove => REMOVE.to_owned(),
        }
    }

    /// A number condition from what is typed: empty not written, `-` taken away; none for text that is neither.
    fn read_cond(text: &str) -> Option<Cond<f64>> {
        let t = trim_white(text);
        if t.is_empty() {
            return Some(Cond::Leave);
        }
        if t == REMOVE || fold_tr(t) == "KALDIR" || fold_tr(t) == "YOK" {
            return Some(Cond::Remove);
        }
        typed_number(t).map(Cond::Set)
    }

    /// A setting changed: whether it was taken.
    fn set(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        let k = &mut cx.memory.plan_conditions;
        let taken = match key {
            "N" => {
                let v = fold_tr(trim_white(value));
                if v.is_empty() || v == "BOS" || v == "YAZMA" {
                    k.order = Cond::Leave;
                    true
                } else if v == "KALDIR" || v == REMOVE {
                    k.order = Cond::Remove;
                    true
                } else {
                    match self
                        .orders
                        .iter()
                        .position(|(c, l)| fold_tr(c) == v || fold_tr(l) == v)
                        .and_then(|i| u8::try_from(i).ok())
                    {
                        Some(i) => {
                            k.order = Cond::Set(i);
                            true
                        }
                        None => false,
                    }
                }
            }
            "K" => match Self::read_cond(value) {
                Some(Cond::Set(v)) if v.fract() == 0.0 && (1.0..=200.0).contains(&v) => {
                    k.floors = Cond::Set(v as u32);
                    true
                }
                Some(Cond::Leave) => {
                    k.floors = Cond::Leave;
                    true
                }
                Some(Cond::Remove) => {
                    k.floors = Cond::Remove;
                    true
                }
                _ => false,
            },
            "Y" | "T" | "E" | "O" | "S" | "R" => match Self::read_cond(value) {
                Some(c) => {
                    match key {
                        "Y" => k.height = c,
                        "T" => k.taks = c,
                        "E" => k.kaks = c,
                        "O" => k.front = c,
                        "S" => k.side = c,
                        _ => k.rear = c,
                    }
                    true
                }
                None => false,
            },
            "İ" | "I" => {
                k.signs = matches!(fold_tr(trim_white(value)).as_str(), "YES" | "ACIK" | "EVET");
                true
            }
            _ => false,
        };
        if !taken {
            cx.say(
                Level::Warn,
                "Değer okunamadı: sayıyı noktalı ya da virgüllü yazın, boş bırakın ya da kaldırmak için - yazın.",
            );
        }
        self.see(cx);
        taken
    }

    /// The conditions as one line: “A-4 · TAKS 0,30 · KAKS 1,20 · Hmax 12,50”.
    fn line_of(&self, order: &str, floors: &str, taks: &str, kaks: &str, height: &str) -> String {
        let mut parts = Vec::new();
        match (order.is_empty(), floors.is_empty()) {
            (false, false) => parts.push(format!("{order}-{floors}")),
            (false, true) => parts.push(order.to_owned()),
            (true, false) => parts.push(format!("{floors} kat")),
            (true, true) => {}
        }
        if !taks.is_empty() {
            parts.push(format!("TAKS {taks}"));
        }
        if !kaks.is_empty() {
            parts.push(format!("KAKS {kaks}"));
        }
        if !height.is_empty() {
            parts.push(format!("Hmax {height}"));
        }
        if parts.is_empty() {
            "koşulsuz".to_owned()
        } else {
            parts.join(" · ")
        }
    }

    /// The block's conditions as the line writes them.
    fn block_line(&self, u: &Under) -> String {
        let num = |f: &str, ratio: bool| field_shown(&u.field(f), ratio);
        self.line_of(
            &u.field(zoning_uses::ORDER_FIELD),
            &u.field(zoning_uses::FLOORS_FIELD),
            &num(zoning_uses::TAKS_FIELD, true),
            &num(zoning_uses::KAKS_FIELD, true),
            &num(zoning_uses::HEIGHT_FIELD, false),
        )
    }

    /// What the block would have after the brush.
    fn after_line(&self, u: &Under) -> String {
        let k = self.kept();
        let num = |c: Cond<f64>, f: &str, ratio: bool| match c {
            Cond::Leave => field_shown(&u.field(f), ratio),
            Cond::Set(v) if ratio => ratio_shown(v),
            Cond::Set(v) => shown(v),
            Cond::Remove => String::new(),
        };
        let order = match k.order {
            Cond::Leave => u.field(zoning_uses::ORDER_FIELD),
            Cond::Set(i) => self
                .orders
                .get(usize::from(i))
                .map(|(c, _)| c.clone())
                .unwrap_or_default(),
            Cond::Remove => String::new(),
        };
        let floors = match k.floors {
            Cond::Leave => u.field(zoning_uses::FLOORS_FIELD),
            Cond::Set(n) => n.to_string(),
            Cond::Remove => String::new(),
        };
        self.line_of(
            &order,
            &floors,
            &num(k.taks, zoning_uses::TAKS_FIELD, true),
            &num(k.kaks, zoning_uses::KAKS_FIELD, true),
            &num(k.height, zoning_uses::HEIGHT_FIELD, false),
        )
    }

    /// Shift and a click: the block's conditions into the brush (a value it lacks is not written).
    fn take_from(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(slot) = plan_brush::area_at(p, cx) else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde ada yok; koşulları alınacak adanın içine tıklayın Burası ada değilse önce Ada ile tanımlayın.",
            );
            return;
        };
        let u = Under::read(Some(slot), cx);
        let num = |f: &str| typed_number(&u.field(f)).map_or(Cond::Leave, Cond::Set);
        let order = u.field(zoning_uses::ORDER_FIELD);
        let k = &mut cx.memory.plan_conditions;
        k.order = self
            .orders
            .iter()
            .position(|(c, _)| *c == order)
            .and_then(|i| u8::try_from(i).ok())
            .map_or(Cond::Leave, Cond::Set);
        k.floors = typed_number(&u.field(zoning_uses::FLOORS_FIELD))
            .filter(|v| v.fract() == 0.0 && (1.0..=200.0).contains(v))
            .map_or(Cond::Leave, |v| Cond::Set(v as u32));
        k.height = num(zoning_uses::HEIGHT_FIELD);
        k.taks = num(zoning_uses::TAKS_FIELD);
        k.kaks = num(zoning_uses::KAKS_FIELD);
        k.front = num(zoning_uses::FRONT_FIELD);
        k.side = num(zoning_uses::SIDE_FIELD);
        k.rear = num(zoning_uses::REAR_FIELD);
        self.see(cx);
        cx.say(Level::Info, format!("Fırça: {}.", self.block_line(&u)));
    }

    /// The conditions given to the blocks, one step.
    fn paint(&mut self, uids: Vec<String>, cx: &mut Context<'_>) {
        if uids.is_empty() {
            return;
        }
        let k = self.kept();
        if !k.any() {
            cx.say(
                Level::Warn,
                "Fırçada koşul yok: önce ayarlardan nizam, kat, Hmax, TAKS ya da KAKS yazın.",
            );
            return;
        }
        let order = match k.order {
            Cond::Leave => None,
            Cond::Set(i) => Some(self.orders.get(usize::from(i)).map(|(c, _)| c.clone())),
            Cond::Remove => Some(None),
        };
        let input = ZoningAreasAssign {
            uids,
            usage: None,
            order,
            floors: k.floors.wire(),
            height: k.height.wire(),
            taks: k.taks.wire(),
            kaks: k.kaks.wire(),
            front: k.front.wire(),
            side: k.side.wire(),
            rear: k.rear.wire(),
            sign_layer_id: k.signs.then(|| cx.doc.layers().active().to_owned()),
            expected_revision: None,
        };
        let result = zoning_uses::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            let said = match (out.uids.len(), out.signs.len()) {
                (0, 0) => "Adalarda bu koşullar zaten var.".to_owned(),
                (n, 0) => format!("{n} adaya yapılaşma koşulu verildi."),
                (n, s) => format!("{n} adaya yapılaşma koşulu verildi; {s} işaret kondu."),
            };
            cx.say(Level::Success, said);
        }
    }

    /// What the regulation applies where the plan gives none, for the brush's empty values.
    fn defaults_hint(&self) -> Option<String> {
        let k = self.kept();
        let mut lines = Vec::new();
        if k.order == Cond::Leave {
            lines.push("nizam yoksa ayrık (8/5)");
        }
        if k.taks == Cond::Leave {
            lines.push(
                "TAKS yoksa ayrık ve blokta en çok 0,40; KAKS verilip TAKS verilmemişse en çok 0,60 (5/6)",
            );
        }
        let product;
        if k.kaks == Cond::Leave {
            product = match (k.taks, k.floors) {
                (Cond::Set(t), Cond::Set(n)) => format!(
                    "KAKS yoksa TAKS × kat adedi: {} × {n} = {} (5/6)",
                    ratio_shown(t),
                    ratio_shown(t * f64::from(n))
                ),
                _ => "KAKS yoksa TAKS × kat adedi (5/6)".to_owned(),
            };
            lines.push(product.as_str());
        }
        if k.floors == Cond::Leave && k.height == Cond::Leave {
            lines.push("kat ve yükseklik yoksa yol genişliğine göre: 7 m'ye kadar 2, 10 m'ye kadar 3, 12 m'ye kadar 4 kat (9)");
        }
        if k.front == Cond::Leave || k.side == Cond::Leave || k.rear == Cond::Leave {
            lines.push("çekme yoksa ön 5,00 m, yan ve arka 3,00 m; 4 katın üstündeki her kat yan ve arkaya 0,50 m ekler (23)");
        }
        (!lines.is_empty()).then(|| {
            format!(
                "Planda verilmeyen değerde Planlı Alanlar İmar Yönetmeliği uygulanır: {}.",
                lines.join("; ")
            )
        })
    }
}

impl Tool for PlanConditionsTool {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        let k = self.kept();
        let order = match k.order {
            Cond::Set(i) => self
                .orders
                .get(usize::from(i))
                .map(|(c, _)| c.clone())
                .unwrap_or_default(),
            _ => String::new(),
        };
        let floors = match k.floors {
            Cond::Set(n) => n.to_string(),
            _ => String::new(),
        };
        let num = |c: Cond<f64>, ratio: bool| match c {
            Cond::Set(v) if ratio => ratio_shown(v),
            Cond::Set(v) => shown(v),
            _ => String::new(),
        };
        Prompt::new(
            LABEL,
            "koşul verilecek adaya tıklayın ya da basılı tutup adaların üstünden geçin",
        )
        .option_with(
            "Koşul",
            "N",
            self.line_of(
                &order,
                &floors,
                &num(k.taks, true),
                &num(k.kaks, true),
                &num(k.height, false),
            ),
        )
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if crate::plan_brush::said_no_blocks(cx) {
            return Flow::Exit;
        }
        self.orders = zoning_uses::orders()
            .into_iter()
            .map(|o| (o.code, o.label))
            .collect();
        self.see(cx);
        Flow::Stay
    }

    fn document_changed(&mut self, cx: &Context<'_>) {
        self.stroke = None;
        self.under = Under::read(self.hover.and_then(|h| plan_brush::area_at(h, cx)), cx);
    }

    fn snaps(&self) -> bool {
        false
    }

    fn cursor(&self) -> Cursor {
        Cursor::Pick
    }

    fn accepts_points(&self) -> bool {
        true
    }

    fn accept_point(&mut self, p: Vec2, cx: &mut Context<'_>) -> bool {
        match plan_brush::area_at(p, cx) {
            Some(slot) => {
                let uid = crate::edge::uid(cx.doc, slot);
                self.paint(vec![uid], cx);
            }
            None => cx.say(
                Level::Warn,
                "Bu noktada ada yok; koşul adanın içindeki bir noktaya verilir.",
            ),
        }
        self.see(cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.hover = Some(p.raw);
        self.under.at(p.raw, cx);
        if let Some(stroke) = &mut self.stroke {
            stroke.pass(p.raw, cx);
        }
    }

    fn pointer_down(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        if p.shift {
            self.take_from(p.raw, cx);
            return;
        }
        let mut stroke = Stroke::default();
        if stroke.pass(p.raw, cx) {
            self.stroke = Some(stroke);
        } else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde ada yok; koşul adanın içine tıklanarak verilir Burası ada değilse önce Ada ile tanımlayın.",
            );
        }
    }

    fn pointer_up(&mut self, _p: &Pointer, cx: &mut Context<'_>) {
        if let Some(stroke) = self.stroke.take() {
            let uids = stroke.uids(cx);
            self.paint(uids, cx);
            self.see(cx);
            self.under = Under::read(self.under.slot, cx);
        }
    }

    fn pointer_cancel(&mut self, _cx: &mut Context<'_>) {
        self.stroke = None;
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        match cx.typed_point(text, None, self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key == "N" {
            self.order_choices()
        } else {
            Vec::new()
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        key == "N" && self.set("N", typed, cx)
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        let k = self.kept();
        let mut out = vec![
            Setting::choice("N", "Nizam", self.order_choices()),
            Setting::text("K", "Kat adedi", Self::text_of(k.floors, |n| n.to_string())),
            Setting::text("Y", "Hmax (m)", Self::text_of(k.height, shown)),
            Setting::text("T", "TAKS", Self::text_of(k.taks, ratio_shown)),
            Setting::text("E", "KAKS (emsal)", Self::text_of(k.kaks, ratio_shown)),
            Setting::text("O", "Ön çekme (m)", Self::text_of(k.front, shown)),
            Setting::text("S", "Yan çekme (m)", Self::text_of(k.side, shown)),
            Setting::text("R", "Arka çekme (m)", Self::text_of(k.rear, shown)),
            Setting::toggle("İ", "İşaretler", k.signs),
        ];
        if let Some(hint) = self.defaults_hint() {
            out.push(Setting::hint("P", "Planda yoksa", hint));
        }
        out.push(Setting::hint(
            "H",
            "Nasıl",
            "Adanın içine tıklayın ya da basılı tutup adaların üstünden geçin: bıraktığınızda geçtiğiniz bütün adalar \
             tek adımda bu koşulları alır. Boş bırakılan değer adaya yazılmaz, - yazılan adadan kaldırılır. Shift ile \
             tıklayınca adanın koşulları fırçaya alınır. İşaretler açıkken koşul verilen adaya işareti etkin katmana \
             konur.",
        ));
        out
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        self.set(key, value, cx)
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        self.stroke.take().is_some()
    }

    /// Nothing of its own to take back: Ctrl+Z undoes the drawing's last step.
    fn undo_step(&mut self, _cx: &mut Context<'_>) -> bool {
        false
    }

    fn preview(&self, _format: &Format) -> Preview {
        let mut preview = Preview {
            areas: plan_brush::ghosts(self.stroke.as_ref(), &self.under),
            ..Preview::default()
        };
        let Some(h) = self.hover else {
            return preview;
        };
        let line = match (&self.stroke, self.under.slot) {
            (Some(stroke), _) => format!("{} ada", stroke.slots.len()),
            (None, None) => "Ada yok".to_owned(),
            (None, Some(_)) => format!(
                "{} → {}",
                self.block_line(&self.under),
                self.after_line(&self.under)
            ),
        };
        preview.tag = Some(Tag {
            at: h,
            lines: vec![line],
        });
        preview
    }
}
