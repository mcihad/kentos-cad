//! Z ile çiz (docs/adr/9407 §4, decision 35): whether a new object of Çizgi, Çoklu çizgi and Kapalı alan has Zs, and
//! the Z each of its vertices takes. Dikdörtgen, Düzgün çokgen, Daire and Yay offer it too, their shape on one level
//! ([`level`]); Nokta follows it (decision 47).
//!
//! - On a data layer its geometry column decides, whatever the program: a column with Z gives every new object Zs,
//!   one without none.
//! - Elsewhere it is the user's Z ile çiz (Z), where the program offers it (Harita, Yol); off at start. A program that
//!   does not offer it (Mimari: a building's elements take their Zs from the storey; CBS off a data layer) draws
//!   without Zs, as before.
//! - A vertex of an object drawn with Zs takes the Z of what the pointer snapped to, where the vertex is the snap's
//!   place: a vertex's, a point's, a kind in a plane's ([`crate::elevation::elevation_at`]). A point typed with a third
//!   number, `Y,X,Z`, takes that Z ([`typed`], plan/geometri.md GM-42). Any other vertex (a free click, a point typed
//!   with two numbers, a point the tool made) takes the project's working elevation (Çalışma kotu). No Z is read off
//!   a vertex's place by search.
//! - İzle's corners take the traced line work's Z there, as a snap's (decision 48).
//! - Sürdür and Biçim değiştir keep the edited object's dimension (decision 48): on an object with Zs the choice (or
//!   its data layer's column) decides as for a new object, and off the command asks as before; an object without Zs
//!   takes none ([`ZMode::Flat`]).

use kentos_commands::Coord;
use kentos_domain::Slot;
use kentos_geometry_core::store::snap::SnapHit;
use kentos_num::hypot;

use crate::Vec2;
use crate::log::Level;
use crate::points::{SAME, wire};
use crate::prompt::Prompt;
use crate::tool::{Context, ToolOption};

/// The option's name and its key.
pub(crate) const LABEL: &str = "Z ile çiz";
pub(crate) const KEY: &str = "Z";

/// Who decides whether a new object has Zs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ZMode {
    /// The program does not offer the choice and no data layer decides: the object has no Zs.
    #[default]
    Off,
    /// The user's Z ile çiz, on or off.
    Choice(bool),
    /// The active data layer's geometry column: with Z or without.
    Layer(bool),
    /// The edited object has no Zs (Sürdür, Biçim değiştir): its new vertices take none, an edit does not make it XYZ.
    Flat,
}

impl ZMode {
    /// Who decides now: the active layer's geometry column when it is a data layer's, else the user where the program
    /// offers the choice.
    pub(crate) fn of(cx: &Context<'_>) -> ZMode {
        Self::on_layer(cx.doc.layers().active(), cx)
    }

    /// Who decides for an object written on `layer`: its geometry column when it is a data layer's, else the user
    /// where the program offers the choice (Nokta writes to the standard Nokta layer where the drawing has one).
    pub(crate) fn on_layer(layer: &str, cx: &Context<'_>) -> ZMode {
        let column = cx
            .doc
            .layers()
            .get(layer)
            .and_then(|l| l.data.as_ref())
            .and_then(|d| d.geometry.as_ref());
        match column {
            Some(column) => ZMode::Layer(column.z),
            None if cx.draft.offers.has(ToolOption::DrawZ) => ZMode::Choice(cx.memory.draw_z),
            None => ZMode::Off,
        }
    }

    /// Whether the new object has Zs.
    pub(crate) fn on(self) -> bool {
        matches!(self, ZMode::Choice(true) | ZMode::Layer(true))
    }

    /// The prompt with the choice's chip where it is the user's, or the layer's word where the layer gives Zs.
    pub(crate) fn chip(self, prompt: Prompt) -> Prompt {
        match self {
            ZMode::Choice(on) => prompt.toggle(LABEL, KEY, on),
            ZMode::Layer(true) => prompt.note("Z'li katman: köşeler Z alır"),
            _ => prompt,
        }
    }
}

/// `key` typed as an option: Z turns the choice over and says what it does now. False where the key is not Z or the
/// choice is not the user's here (a data layer decides, or the program does not offer it).
pub(crate) fn toggle(key: &str, cx: &mut Context<'_>) -> bool {
    if key != KEY || !matches!(ZMode::of(cx), ZMode::Choice(_)) {
        return false;
    }
    cx.memory.draw_z = !cx.memory.draw_z;
    let text = if cx.memory.draw_z {
        let level = cx
            .format()
            .length_bare(cx.doc.settings().working_elevation());
        format!(
            "{LABEL} açık: her köşe kenetlendiği noktanın Z'sini, kenet Z vermezse çalışma kotunu ({level}) alır."
        )
    } else {
        format!("{LABEL} kapalı: yeni nesneler Z'siz çizilir.")
    };
    cx.say(Level::Info, text);
    true
}

/// The Z of what the pointer snapped to, where `p` is the snap's place: the snapped object's Z there. None when `p`
/// is elsewhere (ortho or tracking moved it), the snap is to no object, or the object has no Z there.
pub(crate) fn snapped(p: Vec2, snap: Option<SnapHit>, cx: &Context<'_>) -> Option<f64> {
    let hit = snap?;
    if !(0.0..=f64::from(u32::MAX)).contains(&hit.id)
        || hypot(hit.point.x - p.x, hit.point.y - p.y) > SAME
    {
        return None;
    }
    crate::elevation::elevation_at(cx.doc.get(Slot(hit.id as u32))?, hit.point)
}

/// The Zs the tool's vertices snapped to or were typed with, by their places: a vertex given where a snap or the text
/// gave a Z takes it when the object is written. Places, not indices: the tools add, take back and close vertices in many ways.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Snapped(Vec<(Vec2, f64)>);

impl Snapped {
    /// A vertex given at `p` with the snap's Z there, if any.
    pub(crate) fn note(&mut self, p: Vec2, z: Option<f64>) {
        if let Some(z) = z {
            self.0.push((p, z));
        }
    }

    /// The Z the snap gave at `p`, the latest first.
    pub(crate) fn at(&self, p: Vec2) -> Option<f64> {
        self.0
            .iter()
            .rev()
            .find(|(q, _)| hypot(q.x - p.x, q.y - p.y) <= SAME)
            .map(|(_, z)| *z)
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

/// A point typed with a third number, `Y,X,Z` (plan/geometri.md GM-42): its place (the two numbers read as any typed
/// point, in the drawing's UCS) and its Z in metres, where the new object has Zs; why the Z is not taken otherwise. None
/// for text without a third number, which is read as before.
pub(crate) fn typed(
    text: &str,
    mode: ZMode,
    last: Option<Vec2>,
    cursor: Option<Vec2>,
    cx: &Context<'_>,
) -> Option<Result<(Vec2, f64), String>> {
    let (pair, z) = kentos_geometry_core::tools::point_text::split_rise(text)?;
    let format = cx.format();
    let why = match mode {
        _ if pair.starts_with('@') => Some(
            "Göreli girişte Z yazılmaz: köşenin Z'sini Y,X,Z ile mutlak yazın ya da @dY,dX ile göreli yazın.",
        ),
        ZMode::Choice(true) | ZMode::Layer(true) => None,
        ZMode::Choice(false) => Some(
            "Z ile çiz kapalı: yazılan Z alınmaz. Z'yi almak için Z ile çiz'i açın (Z) ya da noktayı Y,X olarak yazın.",
        ),
        ZMode::Layer(false) => Some(
            "Etkin katmanın geometri sütunu Z almaz: yazılan Z alınmaz. Noktayı Y,X olarak yazın ya da Z'li bir katmana çizin.",
        ),
        ZMode::Flat => Some("Düzenlenen nesne Z'siz: yazılan Z alınmaz. Noktayı Y,X olarak yazın."),
        ZMode::Off => Some(
            "Burada yeni nesnelerin Z'si yazılmaz (Z'yi katın kotu ya da veri katmanının sütunu verir): noktayı Y,X olarak yazın.",
        ),
    };
    if let Some(why) = why {
        return Some(Err(format.axes_text(why)));
    }
    let p = cx.typed_point(pair, last, cursor)?;
    Some(Ok((p, z.metres(|v| format.to_metres(v)))))
}

/// The Z a vertex at `p` takes when the object has Zs: the snap's there, else the working elevation.
pub(crate) fn vertex(p: Vec2, snapped: &Snapped, cx: &Context<'_>) -> f64 {
    snapped
        .at(p)
        .unwrap_or_else(|| cx.doc.settings().working_elevation())
}

/// The Z of a shape that lies in a plane (Dikdörtgen, Düzgün çokgen, Daire, Yay; plan/geometri.md GM-40) when `mode`
/// gives Zs: the Z of the first of its `given` points that snapped to one, else the working elevation. None otherwise.
pub(crate) fn level(
    given: &[Vec2],
    mode: ZMode,
    snapped: &Snapped,
    cx: &Context<'_>,
) -> Option<f64> {
    mode.on().then(|| {
        given
            .iter()
            .find_map(|p| snapped.at(*p))
            .unwrap_or_else(|| cx.doc.settings().working_elevation())
    })
}

/// A new object's points as the drawing commands take them: each with its vertex's Z when `mode` gives Zs, none
/// otherwise.
pub(crate) fn coords(pts: &[Vec2], mode: ZMode, snapped: &Snapped, cx: &Context<'_>) -> Vec<Coord> {
    pts.iter()
        .map(|p| Coord::at(wire(*p), mode.on().then(|| Some(vertex(*p, snapped, cx)))))
        .collect()
}
