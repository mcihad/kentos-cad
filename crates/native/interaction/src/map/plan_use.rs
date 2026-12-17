//! Kullanım (docs/adr/9255 §12): the zoning plan's blocks painted with a use through `cad.zoning.areas.assign`. A click
//! inside a block gives it the use; a press dragged over blocks gives every block it passes the use when it is let go,
//! in one undo step “Kullanım”. The block takes the use's MPYY area symbol at the plan's level, so its fill is the
//! regulation's colour. Shift with a click takes the block's own use into the brush.
//!
//! - **Kullanım (K):** the uses with an MPYY area symbol at the plan's level, under their legend groups, each with its
//!   colour; Kullanımsız takes the use away. A use typed by its code or name, or the start of it when only one use
//!   starts so (`ilk`: İlkokul alanı), chooses it.
//! - A point typed gives the use to the block around it.

use kentos_commands::{ZONING_USE_FIELD, ZoningAreasAssign};
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_native_application::zoning_uses::PaletteUse;
use kentos_native_application::{ExecutionContext, zoning_uses};

use crate::Vec2;
use crate::format::Format;
use crate::log::Level;
use crate::plan_brush::{self, Stroke, Under};
use crate::points;
use crate::prompt::{Prompt, fold_tr};
use crate::tool::{Context, Cursor, Flow, Memory, OptionChoice, Pointer, Preview, Tag, Tool};
use crate::tool_settings::Setting;

/// Kullanım's id: its command is `tool.planUse`.
pub const ID: &str = "planUse";
pub const LABEL: &str = "Kullanım";
/// `Memory::plan_use` for Kullanımsız.
pub const NO_USE: u8 = u8::MAX;
/// Kullanımsız's name and what typing gives it.
const NONE_LABEL: &str = "Kullanımsız";
const NONE_TYPED: &str = "yok";

/// Kullanım.
#[derive(Clone, Debug, Default)]
pub struct PlanUseTool {
    hover: Option<Vec2>,
    under: Under,
    stroke: Option<Stroke>,
    seen: Option<Memory>,
    /// The plan's level and what it offers there.
    level: String,
    palette: Vec<PaletteUse>,
    /// The profile's uses, code and name, in its order (`Memory::plan_use` is an index of it).
    uses: Vec<(String, String)>,
    /// The block under the cursor's effect with the chosen use: for which block, use and revision, and its lines.
    effect: Option<(EffectKey, Vec<String>)>,
}

/// What an effect was worked out for: the block's persistent id, the use's code and the drawing's revision.
type EffectKey = (String, String, u64);

/// What changes when a block takes a use, as the tag says it: the population, EK-2's rows whose balance moves (the
/// first three), the green area a person has.
fn effect_lines(
    now: &kentos_commands::ZoningAnalyzed,
    then: &kentos_commands::ZoningAnalyzed,
    f: &Format,
) -> Vec<String> {
    let mut out = Vec::new();
    let (a, b) = (now.population.people, then.population.people);
    if (a - b).abs() >= 0.5 {
        out.push(format!(
            "Nüfus {} → {} kişi",
            kentos_num::round_half_up(a),
            kentos_num::round_half_up(b)
        ));
    }
    let balance = |d: f64| {
        if d < 0.0 {
            format!("{} eksik", f.area(-d))
        } else {
            format!("{} fazla", f.area(d))
        }
    };
    for (r0, r1) in now
        .standards
        .rows
        .iter()
        .zip(&then.standards.rows)
        .filter(|(r0, r1)| r0.id == r1.id && (r0.difference - r1.difference).abs() >= 0.5)
        .take(3)
    {
        out.push(format!(
            "{}: {} → {}",
            r0.label,
            balance(r0.difference),
            balance(r1.difference)
        ));
    }
    if let (Some(g0), Some(g1)) = (now.green.per_person, then.green.per_person)
        && (g0 - g1).abs() >= 0.005
    {
        out.push(format!(
            "Yeşil alan kişi başına {} → {}",
            f.area(g0),
            f.area(g1)
        ));
    }
    out
}

/// A colour written `#RRGGBB`, kept for as long as the program runs so a menu may name it (`OptionChoice::preview`).
fn interned(color: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static SEEN: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut seen = SEEN
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(s) = seen.get(color) {
        return s;
    }
    let s: &'static str = Box::leak(color.to_owned().into_boxed_str());
    seen.insert(s);
    s
}

impl PlanUseTool {
    pub fn new() -> Self {
        Self::default()
    }

    fn see(&mut self, cx: &Context<'_>) {
        self.seen = Some(*cx.memory);
    }

    /// The level, palette and use list read again (a project's kept symbol choices may change them).
    fn read(&mut self, cx: &Context<'_>) {
        self.level = zoning_uses::plan_level(cx.doc);
        self.palette = zoning_uses::palette(cx.doc, &self.level);
        self.uses = zoning_uses::uses()
            .into_iter()
            .map(|u| (u.code, u.label))
            .collect();
    }

    /// The use chosen, code and name; none for Kullanımsız. The palette's first while none is kept.
    fn chosen(&self) -> Option<(String, String)> {
        match self.seen.and_then(|m| m.plan_use) {
            Some(NO_USE) => None,
            Some(i) => self.uses.get(usize::from(i)).cloned(),
            None => self
                .palette
                .first()
                .map(|u| (u.code.clone(), u.label.clone())),
        }
    }

    /// The block under the cursor's effect on the plan if it took the chosen use (docs/adr/9255 §53): the analysis now
    /// and with it, worked out again only when the block, the use or the drawing changed.
    fn weigh(&mut self, cx: &Context<'_>) {
        let (Some(slot), Some((code, _))) = (self.under.slot, self.chosen()) else {
            self.effect = None;
            return;
        };
        let Some(uid) = cx.doc.uid(slot).map(|u| u.to_string()) else {
            self.effect = None;
            return;
        };
        let key = (uid.clone(), code.clone(), cx.doc.revision());
        if self.effect.as_ref().is_some_and(|(k, _)| *k == key) {
            return;
        }
        let f = cx.format();
        let lines = kentos_native_application::zoning_analysis::what_if(cx.doc, &uid, &code)
            .map(|(now, then)| effect_lines(&now, &then, &f))
            .unwrap_or_default();
        self.effect = Some((key, lines));
    }

    fn chosen_label(&self) -> String {
        self.chosen()
            .map_or_else(|| NONE_LABEL.to_owned(), |(_, label)| label)
    }

    /// A use's name by its code; the code itself for one the profile lacks.
    fn label_of(&self, code: &str) -> String {
        self.uses
            .iter()
            .find(|(c, _)| c == code)
            .map_or_else(|| code.to_owned(), |(_, l)| l.clone())
    }

    fn choices(&self) -> Vec<OptionChoice> {
        let now = self.chosen().map(|(code, _)| code);
        let mut out = Vec::with_capacity(self.palette.len() + 16);
        let mut group = "";
        for u in &self.palette {
            if u.group != group {
                group = &u.group;
                out.push(OptionChoice {
                    label: u.group.clone(),
                    typed: String::new(),
                    icon: None,
                    preview: None,
                    checked: false,
                    command: None,
                });
            }
            out.push(OptionChoice {
                label: u.label.clone(),
                typed: u.code.clone(),
                icon: None,
                preview: u.color.as_deref().map(interned),
                checked: now.as_deref() == Some(u.code.as_str()),
                command: None,
            });
        }
        out.push(OptionChoice {
            label: NONE_LABEL.to_owned(),
            typed: NONE_TYPED.to_owned(),
            icon: None,
            preview: None,
            checked: now.is_none(),
            command: None,
        });
        out
    }

    /// The use `typed` names: a code or name, else the start of only one; Kullanımsız by its word.
    fn choose(&mut self, typed: &str, cx: &mut Context<'_>) -> bool {
        let word = fold_tr(trim_white(typed));
        if word.is_empty() {
            return false;
        }
        if word == fold_tr(NONE_TYPED) || word == fold_tr(NONE_LABEL) {
            cx.memory.plan_use = Some(NO_USE);
            self.see(cx);
            return true;
        }
        let exact = self
            .uses
            .iter()
            .position(|(code, label)| fold_tr(code) == word || fold_tr(label) == word);
        let found = exact.or_else(|| {
            let starts: Vec<usize> = self
                .uses
                .iter()
                .enumerate()
                .filter(|(_, (code, label))| {
                    fold_tr(code).starts_with(&word) || fold_tr(label).starts_with(&word)
                })
                .map(|(i, _)| i)
                .collect();
            (starts.len() == 1).then(|| starts[0])
        });
        let Some(i) = found.and_then(|i| u8::try_from(i).ok()) else {
            return false;
        };
        cx.memory.plan_use = Some(i);
        self.see(cx);
        true
    }

    /// Shift and a click: the block's use into the brush.
    fn take_from(&mut self, p: Vec2, cx: &mut Context<'_>) {
        let Some(e) = plan_brush::area_at(p, cx).and_then(|s| cx.doc.get(s)) else {
            cx.say(
                Level::Warn,
                "Tıklanan yerde ada yok; kullanımı alınacak adanın içine tıklayın Burası ada değilse önce Ada ile tanımlayın.",
            );
            return;
        };
        let code = plan_brush::field(e, ZONING_USE_FIELD);
        if code.is_empty() {
            cx.memory.plan_use = Some(NO_USE);
            self.see(cx);
            cx.say(Level::Info, "Adanın kullanımı yok; fırça Kullanımsız oldu.");
            return;
        }
        if self.choose(&code, cx) {
            cx.say(Level::Info, format!("Fırça: {}.", self.chosen_label()));
        } else {
            cx.say(
                Level::Warn,
                format!("Adanın kullanımı “{code}” imar planı profilinin listesinde yok; fırça değişmedi."),
            );
        }
    }

    /// The use given to the blocks, one step.
    fn paint(&mut self, uids: Vec<String>, cx: &mut Context<'_>) {
        if uids.is_empty() {
            return;
        }
        let chosen = self.chosen();
        let input = ZoningAreasAssign {
            uids,
            usage: Some(chosen.as_ref().map(|(code, _)| code.clone())),
            order: None,
            floors: None,
            height: None,
            taks: None,
            kaks: None,
            front: None,
            side: None,
            rear: None,
            sign_layer_id: None,
            expected_revision: None,
        };
        let result = zoning_uses::execute(&mut ExecutionContext::new(cx.doc), input);
        if let Some(out) = points::written(result, cx) {
            let said = match (out.uids.len(), &chosen) {
                (0, _) => "Adalar zaten bu kullanımda.".to_owned(),
                (n, Some((_, label))) => format!("{n} ada: {label}."),
                (n, None) => format!("{n} adanın kullanımı kaldırıldı."),
            };
            cx.say(Level::Success, said);
        }
    }
}

impl Tool for PlanUseTool {
    fn id(&self) -> &'static str {
        ID
    }

    fn label(&self) -> &'static str {
        LABEL
    }

    fn prompt(&self) -> Prompt {
        Prompt::new(
            LABEL,
            "kullanım verilecek adaya tıklayın ya da basılı tutup adaların üstünden geçin",
        )
        .option_with("Kullanım", "K", self.chosen_label())
    }

    fn point_count(&self) -> usize {
        0
    }

    fn activate(&mut self, cx: &mut Context<'_>) -> Flow {
        if crate::plan_brush::said_no_blocks(cx) {
            return Flow::Exit;
        }
        self.read(cx);
        self.see(cx);
        Flow::Stay
    }

    fn document_changed(&mut self, cx: &Context<'_>) {
        // Undo may take blocks away: a slot kept from before names nothing, or another object.
        self.stroke = None;
        self.under = Under::read(self.hover.and_then(|h| plan_brush::area_at(h, cx)), cx);
        self.read(cx);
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
                "Bu noktada ada yok; kullanım adanın içindeki bir noktaya verilir.",
            ),
        }
        self.see(cx);
        true
    }

    fn pointer_move(&mut self, p: &Pointer, cx: &mut Context<'_>) {
        self.see(cx);
        self.hover = Some(p.raw);
        self.under.at(p.raw, cx);
        self.weigh(cx);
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
                "Tıklanan yerde ada yok; kullanım adanın içine tıklanarak verilir. Burası ada değilse önce Ada ile tanımlayın.",
            );
        }
    }

    fn pointer_up(&mut self, _p: &Pointer, cx: &mut Context<'_>) {
        if let Some(stroke) = self.stroke.take() {
            let uids = stroke.uids(cx);
            self.paint(uids, cx);
            self.see(cx);
            // The block under the pointer has its new use now.
            self.under = Under::read(self.under.slot, cx);
        }
    }

    fn pointer_cancel(&mut self, _cx: &mut Context<'_>) {
        self.stroke = None;
    }

    fn input(&mut self, text: &str, cx: &mut Context<'_>) -> bool {
        self.see(cx);
        if self.choose(text, cx) {
            return true;
        }
        match cx.typed_point(text, None, self.hover) {
            Some(p) => self.accept_point(p, cx),
            None => false,
        }
    }

    fn option_choices(&self, key: &str) -> Vec<OptionChoice> {
        if key == "K" {
            self.choices()
        } else {
            Vec::new()
        }
    }

    fn choose_option(&mut self, key: &str, typed: &str, cx: &mut Context<'_>) -> bool {
        key == "K" && self.choose(typed, cx)
    }

    fn settings(&self, _f: &Format) -> Vec<Setting> {
        let level = match self.level.as_str() {
            "uip" => "Uygulama imar planı".to_owned(),
            "nip" => "Nazım imar planı".to_owned(),
            other => other.to_uppercase(),
        };
        vec![
            Setting::choice("K", "Kullanım", self.choices()),
            Setting::text("D", "Kademe", level).read_only(),
            Setting::hint(
                "H",
                "Nasıl",
                "Adanın içine tıklayın ya da basılı tutup adaların üstünden geçin: bıraktığınızda geçtiğiniz bütün \
                 adalar tek adımda bu kullanımı ve yönetmeliğin rengini alır. Shift ile tıklayınca adanın kullanımı \
                 fırçaya alınır. Kullanımı adıyla ya da başıyla yazarak da seçebilirsiniz (park, ilk, cami).",
            ),
        ]
    }

    fn configure(&mut self, key: &str, value: &str, cx: &mut Context<'_>) -> bool {
        key == "K" && self.choose(value, cx)
    }

    fn confirm(&mut self, _cx: &mut Context<'_>) -> Flow {
        Flow::Exit
    }

    fn cancel(&mut self, _cx: &mut Context<'_>) -> bool {
        // Esc during a press drops the stroke; else it ends the tool.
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
        let to = self.chosen_label();
        match &self.stroke {
            Some(stroke) => {
                preview.tag = Some(Tag {
                    at: h,
                    lines: vec![format!("{} ada → {to}", stroke.slots.len())],
                });
            }
            None => {
                let now = self.under.field(ZONING_USE_FIELD);
                let line = match (self.under.slot, now.is_empty()) {
                    (None, _) => "Ada yok".to_owned(),
                    (Some(_), true) => format!("{NONE_LABEL} → {to}"),
                    (Some(_), false) => format!("{} → {to}", self.label_of(&now)),
                };
                let mut lines = vec![line];
                if let Some((_, effect)) = &self.effect {
                    lines.extend(effect.iter().cloned());
                }
                preview.tag = Some(Tag { at: h, lines });
            }
        }
        preview
    }
}
