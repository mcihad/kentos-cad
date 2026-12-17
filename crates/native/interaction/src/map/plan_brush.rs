//! What Kullanım and Yapılaşma koşulu share (docs/adr/9255 §12): the zoning plan's decision area under the pointer, the
//! blocks a press passes over before it is let go (one stroke, one command, one undo step), and their preview.
//!
//! A decision area is a block or an area drawn by hand of the plan, or a polygon of the profile's decision layer
//! (`zoning_uses::is_decision`); of those around the pointer the smallest is taken, on an unlocked layer.

use std::collections::BTreeMap;

use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_native_application::zoning_uses;

use crate::Vec2;
use crate::edge;
use crate::tool::{Area, Context, Tone};

/// The decision area around `p`: the smallest, on an unlocked layer.
/// What a tool that works on blocks says on a plan without one (docs/adr/9255 §28): what a block is and how one comes.
pub const NO_BLOCKS: &str = "Planda henüz ada yok. Ada tanımlamak için Plan › İmar planı çiz › Ada ile çizgilerle \
     çevrili alanın içine tıklayın; numarası kendiliğinden verilir. Plan sınırı ve yolları çizerseniz adalar yolların \
     arasında kendiliğinden de oluşur.";

/// The plan's blocks and areas that carry a decision (a use), by persistent id, with their words (“Ada 105, İlkokul
/// alanı”): what a road tool says of the ones its road takes away (docs/adr/9255 §39).
pub fn decided_blocks(cx: &Context<'_>) -> Vec<(kentos_domain::Uuid, String)> {
    let labels = kentos_native_application::zoning_uses::uses();
    let doc = &*cx.doc;
    doc.plan_slots()
        .filter_map(|s| Some((doc.uid(s)?, doc.get(s)?)))
        .filter(|(_, e)| {
            matches!(
                e.base().look.plan_part,
                Some(kentos_commands::PlanPart::Block | kentos_commands::PlanPart::Area)
            )
        })
        .filter_map(|(uid, e)| {
            let usage = e
                .base()
                .attrs
                .get(kentos_commands::ZONING_USE_FIELD)?
                .trim()
                .to_owned();
            if usage.is_empty() {
                return None;
            }
            let label = labels
                .iter()
                .find(|u| u.code == usage)
                .map_or(usage.clone(), |u| u.label.clone());
            let words = match e.base().attrs.get(kentos_commands::BLOCK_NUMBER_FIELD) {
                Some(n) if !n.trim().is_empty() => format!("Ada {}, {label}", n.trim()),
                _ => label,
            };
            Some((uid, words))
        })
        .collect()
}

/// What a road tool adds to its message of the decided blocks `before` it took away: empty when none went.
pub fn gone_words(before: &[(kentos_domain::Uuid, String)], cx: &Context<'_>) -> String {
    let gone: Vec<&str> = before
        .iter()
        .filter(|(uid, _)| cx.doc.slot_of(*uid).is_none())
        .map(|(_, w)| w.as_str())
        .collect();
    if gone.is_empty() {
        String::new()
    } else {
        format!(
            " Kararıyla kalkan {}: {}.",
            if gone.len() == 1 { "ada" } else { "adalar" },
            gone.join("; ")
        )
    }
}

/// Whether the plan has no block, said with [`NO_BLOCKS`] when so: the block tools leave then.
pub fn said_no_blocks(cx: &mut Context<'_>) -> bool {
    let none = kentos_native_application::zoning_uses::decision_slots(cx.doc).is_empty();
    if none {
        cx.say(crate::log::Level::Info, NO_BLOCKS);
    }
    none
}

pub fn area_at(p: Vec2, cx: &Context<'_>) -> Option<Slot> {
    cx.spatial
        .containing(p)
        .into_iter()
        .map(|(slot, _)| slot)
        .find(|slot| {
            cx.doc
                .get(*slot)
                .is_some_and(|e| zoning_uses::is_decision(cx.doc, e) && edge::unlocked(e, cx.doc))
        })
}

/// The block under the pointer as the preview shows it: its rings and its fields, read when the pointer moved onto it
/// (the preview does not read the drawing).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Under {
    pub slot: Option<Slot>,
    pub rings: Vec<Vec<Vec2>>,
    pub attrs: BTreeMap<String, String>,
}

impl Under {
    /// The block under `p` read again when it is another than before.
    pub fn at(&mut self, p: Vec2, cx: &Context<'_>) {
        let slot = area_at(p, cx);
        if slot == self.slot && slot.is_some() {
            return;
        }
        *self = Self::read(slot, cx);
    }

    /// The block at `slot` read; nothing for none.
    pub fn read(slot: Option<Slot>, cx: &Context<'_>) -> Self {
        match slot.and_then(|s| Some((s, cx.doc.get(s)?))) {
            Some((s, e)) => Self {
                slot: Some(s),
                rings: rings(s, cx),
                attrs: e.base().attrs.clone(),
            },
            None => Self::default(),
        }
    }

    /// Its field, trimmed; empty when it has none.
    pub fn field(&self, name: &str) -> String {
        self.attrs
            .get(name)
            .map(|v| v.trim().to_owned())
            .unwrap_or_default()
    }
}

/// A press's blocks, in the order it passed over them, each once, with their rings for the preview.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stroke {
    pub slots: Vec<Slot>,
    pub rings: Vec<Vec<Vec<Vec2>>>,
}

impl Stroke {
    /// The area under `p` taken into the stroke; whether it was new to it.
    pub fn pass(&mut self, p: Vec2, cx: &Context<'_>) -> bool {
        match area_at(p, cx) {
            Some(slot) if !self.slots.contains(&slot) => {
                self.slots.push(slot);
                self.rings.push(rings(slot, cx));
                true
            }
            _ => false,
        }
    }

    /// The blocks' persistent ids, for the command.
    pub fn uids(&self, cx: &Context<'_>) -> Vec<String> {
        self.slots.iter().map(|s| edge::uid(cx.doc, *s)).collect()
    }
}

/// The rings of the area at `slot`, as the preview fills it.
pub fn rings(slot: Slot, cx: &Context<'_>) -> Vec<Vec<Vec2>> {
    crate::holes::rings_of(slot, cx)
}

/// The preview's fill of the stroke's blocks (`strong`) or of the one under the pointer.
pub fn ghost(rings: &[Vec<Vec2>], strong: bool) -> Area {
    Area {
        rings: rings.to_vec(),
        fill: if strong { 0.32 } else { 0.16 },
        width: if strong { 2.0 } else { 1.4 },
        dash: None,
        fill_tone: Tone::Accent,
    }
}

/// The stroke's blocks filled, then the one under the pointer when the stroke has it not.
pub fn ghosts(stroke: Option<&Stroke>, under: &Under) -> Vec<Area> {
    let mut out: Vec<Area> = stroke
        .map(|s| s.rings.iter().map(|r| ghost(r, true)).collect())
        .unwrap_or_default();
    let painted = stroke.is_some_and(|s| under.slot.is_some_and(|u| s.slots.contains(&u)));
    if under.slot.is_some() && !painted {
        out.push(ghost(&under.rings, false));
    }
    out
}

/// An object's field, trimmed; empty when it has none.
pub fn field(e: &Entity, name: &str) -> String {
    e.base()
        .attrs
        .get(name)
        .map(|v| v.trim().to_owned())
        .unwrap_or_default()
}
