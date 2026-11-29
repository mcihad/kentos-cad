//! The architectural objects' source model (docs/adr/0339, plan/cad.md §14.1 `CAD-ARCH-01` … `05`, `12`): a wall is
//! its own kind, the path it was drawn along (its base line), its width, where the body lies across the path and the
//! components it is built of; its two faces, ends, component lines and hatches are drawn from that, never stored. The
//! level, phase, construction status and discipline every architectural object carries are typed fields
//! ([`ArchInfo`]); the project's levels, wall styles and how walls are shown at a scale are project settings.
//!
//! Lengths are metres in the drawing's plane (`length`), heights metres (`elevation`), whatever unit the project shows
//! (docs/adr/0165 §2, 0256). A wall's left and right are those of its path's travel.

use serde::{Deserialize, Serialize};
#[cfg(feature = "ts")]
use ts_rs::TS;

use crate::entity::{EntityBase, Vec2};

#[path = "site.rs"]
mod site;
pub use site::*;
#[path = "plan_note.rs"]
mod plan_note;
pub use plan_note::*;
#[path = "color_plan.rs"]
mod color_plan;
pub use color_plan::*;

/// The most vertices one wall's path may have.
pub const MAX_WALL_POINTS: usize = 10_000;
/// The most components one wall (or wall style) may have.
pub const MAX_WALL_COMPONENTS: usize = 16;
/// The widest wall, metres: wider is a mistake of unit, not a wall.
pub const MAX_WALL_WIDTH: f64 = 100.0;
/// A new wall's width when neither its input nor its style gives one, metres.
pub const DEFAULT_WALL_WIDTH: f64 = 0.2;
/// Up to 1:30 the walls are drawn in detail, up to 1:75 for construction, beyond schematically (`ArchDisplay`).
pub const DETAILED_UP_TO: f64 = 30.0;
pub const STANDARD_UP_TO: f64 = 75.0;

/// Where the wall's body lies across its path (its justification): `Left`, the path is the wall's
/// left face and the body to its right; `Center`, the path is its middle; `Right`, the path is its right face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WallJustify {
    Left,
    #[default]
    Center,
    Right,
}

impl WallJustify {
    pub const ALL: [WallJustify; 3] = [WallJustify::Left, WallJustify::Center, WallJustify::Right];

    /// Its name in the interface.
    pub fn label(self) -> &'static str {
        match self {
            WallJustify::Left => "Sol",
            WallJustify::Center => "Orta",
            WallJustify::Right => "Sağ",
        }
    }

    /// The left face's distance from the justification line, positive to the left, for a wall `width` wide.
    pub fn left_face(self, width: f64) -> f64 {
        match self {
            WallJustify::Left => 0.0,
            WallJustify::Center => width / 2.0,
            WallJustify::Right => width,
        }
    }
}

/// Whether an open wall's ends are closed by a line across it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WallCaps {
    #[default]
    Closed,
    Open,
}

impl WallCaps {
    pub fn label(self) -> &'static str {
        match self {
            WallCaps::Closed => "Kapalı",
            WallCaps::Open => "Açık",
        }
    }
}

/// How much of a wall is drawn (`CAD-ARCH-12`), the least first: `Schematic` its outline and its style's fill,
/// `Standard` the components shown at construction scales, `Detailed` every component.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WallDetail {
    Schematic,
    #[default]
    Standard,
    Detailed,
}

impl WallDetail {
    pub const ALL: [WallDetail; 3] = [
        WallDetail::Schematic,
        WallDetail::Standard,
        WallDetail::Detailed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WallDetail::Schematic => "Şematik",
            WallDetail::Standard => "Uygulama",
            WallDetail::Detailed => "Ayrıntılı",
        }
    }

    /// The detail a drawing at 1:`scale` shows: up to 1:30 detailed, up to 1:75 standard, beyond schematic.
    pub fn at_scale(scale: f64) -> WallDetail {
        if scale <= DETAILED_UP_TO {
            WallDetail::Detailed
        } else if scale <= STANDARD_UP_TO {
            WallDetail::Standard
        } else {
            WallDetail::Schematic
        }
    }
}

/// The lines along a component's sides: its own colour, line weight and line type; absent fields the wall's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentEdge {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub color: Option<String>,
    /// Paper mm, 0 to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub line_weight: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub line_type: Option<crate::layer::LineType>,
}

/// A component's hatch: a pattern of the library or the project by its name (`SOLID` a solid fill), as large on paper
/// as at 1:1 times `scale` at every drawing scale, turned `angle` degrees along the wall's path, in its own colour.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ComponentHatch {
    pub pattern: String,
    /// Times the pattern's paper size, above 0.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub scale: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub angle: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub color: Option<String>,
}

/// One layer of a wall's body, from its left face towards its right (`CAD-ARCH-04`): plaster, brick, insulation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WallComponent {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub material: Option<String>,
    /// The project material it binds to (docs/adr/0785, `settings.arch.materials`), by its id: its `material`, `hatch`
    /// and `edge` are the material's and follow it. Absent: its own text material, as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub material_id: Option<String>,
    /// Its thickness, metres; absent: what the wall's width leaves of the others (one component at most).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub thickness: Option<f64>,
    /// The lines along its sides; absent: the wall's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub edge: Option<ComponentEdge>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub hatch: Option<ComponentHatch>,
    /// The least detail it is drawn at as its own (its lines and hatch); below, it is part of the body.
    #[serde(default)]
    pub detail: WallDetail,
    /// Its strength where walls meet (docs/adr/0340 §1), 1 to 9, the smaller the stronger: a joining wall's component
    /// passes the host's weaker ones and stops at the first as strong. Absent: 3 (between a core's 1 and a finish's 5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 9), extend("x-unit" = "1")))]
    pub priority: Option<u8>,
    /// Uçta döner (docs/adr/0771 §3): at the wall's free ends and at a door's or a window's jambs this layer turns
    /// across the end (a plaster's or an insulation's return, the end cap and the reveal one meaning), when it is one of
    /// the face's outermost turning layers; the layers inside stop short by its thickness. Absent: it stops square.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub wrap: bool,
}

/// A component's priority when it has none.
pub const DEFAULT_COMPONENT_PRIORITY: u8 = 3;

/// How one end of a wall joins another (docs/adr/0340 §1, `CAD-ARCH-07`): by the rule; not at all (its end line
/// drawn); at a corner mitred; butting the other (it stops at the other's face); running through it (the other butts).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WallJoin {
    #[default]
    Auto,
    None,
    Miter,
    Butt,
    Through,
}

impl WallJoin {
    pub const ALL: [WallJoin; 5] = [
        WallJoin::Auto,
        WallJoin::None,
        WallJoin::Miter,
        WallJoin::Butt,
        WallJoin::Through,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WallJoin::Auto => "Otomatik",
            WallJoin::None => "Yok",
            WallJoin::Miter => "Gönye",
            WallJoin::Butt => "Alın",
            WallJoin::Through => "Geçen",
        }
    }
}

/// A wall's start's and end's join.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WallJoins {
    #[serde(default, skip_serializing_if = "is_auto")]
    #[cfg_attr(feature = "ts", ts(as = "Option<WallJoin>", optional))]
    pub start: WallJoin,
    #[serde(default, skip_serializing_if = "is_auto")]
    #[cfg_attr(feature = "ts", ts(as = "Option<WallJoin>", optional))]
    pub end: WallJoin,
    /// Düğüm kararı (docs/adr/0771 §1): where this wall's start tees into another, how many of the host's components
    /// (from its near face) each of this wall's components passes, one number per component (a plain wall one); the
    /// user's decision kept on this wall's end, by its persistent id. Absent: by the components' priorities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub start_pass: Option<Vec<u8>>,
    /// The same at its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub end_pass: Option<Vec<u8>>,
}

/// The most host components a node decision passes (a wall has at most [`MAX_WALL_COMPONENTS`]).
pub const MAX_NODE_PASS: u8 = MAX_WALL_COMPONENTS as u8;

impl WallJoins {
    pub fn is_auto(&self) -> bool {
        *self == WallJoins::default()
    }

    /// Whether an end has the user's node decision (its join mode or its components' passes).
    pub fn decided(&self, end_is_start: bool) -> bool {
        if end_is_start {
            self.start != WallJoin::Auto || self.start_pass.is_some()
        } else {
            self.end != WallJoin::Auto || self.end_pass.is_some()
        }
    }
}

/// Which line of a wall stays where it is when its width or its style changes (docs/adr/0771 §2): its path (as
/// before), its body's centre, a finished face, or a core face (the boundary of its strongest component on that side;
/// a wall without components its face).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum WallReference {
    #[default]
    Path,
    Center,
    LeftFace,
    RightFace,
    CoreLeft,
    CoreRight,
}

impl WallReference {
    pub const ALL: [WallReference; 6] = [
        WallReference::Path,
        WallReference::Center,
        WallReference::LeftFace,
        WallReference::RightFace,
        WallReference::CoreLeft,
        WallReference::CoreRight,
    ];

    pub fn label(self) -> &'static str {
        match self {
            // Said as an architect says them (docs/adr/8003): the drawn line is the wall's taban çizgisi (as Duvar's
            // description), a finish face its kaplama yüzü; “Yol” and “bitmiş yüz” were Path and Finish Face word for word.
            WallReference::Path => "Taban çizgisi",
            WallReference::Center => "Eksen",
            WallReference::LeftFace => "Sol kaplama yüzü",
            WallReference::RightFace => "Sağ kaplama yüzü",
            WallReference::CoreLeft => "Sol çekirdek yüzü",
            WallReference::CoreRight => "Sağ çekirdek yüzü",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            WallReference::Path => "path",
            WallReference::Center => "center",
            WallReference::LeftFace => "leftFace",
            WallReference::RightFace => "rightFace",
            WallReference::CoreLeft => "coreLeft",
            WallReference::CoreRight => "coreRight",
        }
    }
}

/// The strongest component of a wall's components (the smallest priority, the first of equals): its core; none for a
/// wall without components.
pub fn core_component(components: &[WallComponent]) -> Option<usize> {
    (0..components.len()).min_by_key(|&k| {
        (
            components[k].priority.unwrap_or(DEFAULT_COMPONENT_PRIORITY),
            k,
        )
    })
}

impl WallFields {
    /// The distance of the line `r` to the left of the wall's path (positive: left), metres; none when its components do
    /// not fit its width.
    pub fn reference_at(&self, r: WallReference) -> Option<f64> {
        let left = self.justify.left_face(self.width) + self.offset;
        let right = left - self.width;
        Some(match r {
            WallReference::Path => 0.0,
            WallReference::Center => (left + right) / 2.0,
            WallReference::LeftFace => left,
            WallReference::RightFace => right,
            WallReference::CoreLeft | WallReference::CoreRight => {
                let Some(core) = core_component(&self.components) else {
                    return Some(if r == WallReference::CoreLeft {
                        left
                    } else {
                        right
                    });
                };
                let t = self.thicknesses()?;
                let before: f64 = t[..core].iter().sum();
                if r == WallReference::CoreLeft {
                    left - before
                } else {
                    left - before - t[core]
                }
            }
        })
    }
}

fn is_auto(j: &WallJoin) -> bool {
    *j == WallJoin::Auto
}

/// An architectural object's phase (renovation): what is there, what goes, what is new.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ArchPhase {
    Existing,
    Demolish,
    New,
    Temporary,
}

impl ArchPhase {
    pub const ALL: [ArchPhase; 4] = [
        ArchPhase::Existing,
        ArchPhase::Demolish,
        ArchPhase::New,
        ArchPhase::Temporary,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ArchPhase::Existing => "Mevcut",
            ArchPhase::Demolish => "İptal",
            ArchPhase::New => "İlave",
            ArchPhase::Temporary => "Geçici",
        }
    }
}

/// Which tadilat durumları the drawing shows and how (docs/adr/0346 §2): Tümü, Mevcut durum, Yıkım planı, Yeni durum;
/// Tadilat projesi (docs/adr/8039 §5) every state with Mimarlar Odası's three techniques.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PhaseView {
    #[default]
    All,
    Existing,
    Demolition,
    Proposed,
    /// Tadilat projesi (docs/adr/8039 §5): mevcut a plain outline, ilave hatched, iptal dashed, in one plan.
    Renovation,
}

/// How a phase view draws an object of a phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseLook {
    /// As it is.
    Shown,
    /// Not drawn, picked nor snapped to.
    Hidden,
    /// Its lines dashed.
    Dashed,
    /// 60 % transparent, its fills too.
    Faded,
}

/// The transparency a faded object is drawn at.
pub const PHASE_FADED: f64 = 0.6;

/// How the Tadilat projesi view marks an object (docs/adr/8039 §5; Mimarlar Odası: "Projede mevcut, iptal ve ilaveler
/// üç farklı teknikle ifade edilmelidir"): mevcut a plain outline, ilave hatched, iptal dashed. A door or window closed
/// up in a wall that stays is that wall's infill (ilave); a new one cut into a wall that stays shows the wall it removes
/// dashed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenovationMark {
    /// Mevcut, or no state: a plain outline.
    Plain,
    /// İlave: its body hatched.
    Added,
    /// İptal or geçici: dashed.
    Removed,
    /// A door or window closed up (iptal) in a wall that stays: the infill, hatched as ilave.
    Infill,
    /// A new (ilave) door or window cut into a wall that stays: itself, and the wall it removes dashed.
    CutIn,
}

impl PhaseView {
    pub const ALL: [PhaseView; 5] = [
        PhaseView::All,
        PhaseView::Existing,
        PhaseView::Demolition,
        PhaseView::Proposed,
        PhaseView::Renovation,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PhaseView::All => "Tümü",
            PhaseView::Existing => "Mevcut durum",
            PhaseView::Demolition => "Yıkım planı",
            PhaseView::Proposed => "Yeni durum",
            PhaseView::Renovation => "Tadilat projesi",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PhaseView::All => "all",
            PhaseView::Existing => "existing",
            PhaseView::Demolition => "demolition",
            PhaseView::Proposed => "proposed",
            PhaseView::Renovation => "renovation",
        }
    }

    /// How the view draws an object of `phase` (none: it has no phase, drawn as it is).
    pub fn look(self, phase: Option<ArchPhase>) -> PhaseLook {
        use ArchPhase as P;
        use PhaseLook as L;
        let Some(p) = phase else { return L::Shown };
        match (self, p) {
            (PhaseView::All, _) => L::Shown,
            (PhaseView::Existing, P::Existing | P::Demolish) => L::Shown,
            (PhaseView::Existing, P::New | P::Temporary) => L::Hidden,
            (PhaseView::Demolition, P::Existing) => L::Shown,
            (PhaseView::Demolition, P::Demolish) => L::Dashed,
            (PhaseView::Demolition, P::New | P::Temporary) => L::Hidden,
            (PhaseView::Proposed, P::Existing) => L::Faded,
            (PhaseView::Proposed, P::Demolish) => L::Hidden,
            (PhaseView::Proposed, P::New) => L::Shown,
            (PhaseView::Proposed, P::Temporary) => L::Dashed,
            // Mimarlar Odası's technique (docs/adr/8039 §5): the store hatches ilave and fills a closed opening.
            (PhaseView::Renovation, P::Existing | P::New) => L::Shown,
            (PhaseView::Renovation, P::Demolish | P::Temporary) => L::Dashed,
        }
    }
}

/// Where an architectural object is in its construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ArchStatus {
    Proposed,
    Approved,
    UnderConstruction,
    Built,
}

impl ArchStatus {
    pub const ALL: [ArchStatus; 4] = [
        ArchStatus::Proposed,
        ArchStatus::Approved,
        ArchStatus::UnderConstruction,
        ArchStatus::Built,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ArchStatus::Proposed => "Öneri",
            ArchStatus::Approved => "Onaylı",
            ArchStatus::UnderConstruction => "Yapımda",
            ArchStatus::Built => "Yapıldı",
        }
    }
}

/// The discipline an architectural object belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ArchDiscipline {
    Architecture,
    Structure,
    Mechanical,
    Electrical,
    Plumbing,
    Landscape,
    Interior,
}

impl ArchDiscipline {
    pub const ALL: [ArchDiscipline; 7] = [
        ArchDiscipline::Architecture,
        ArchDiscipline::Structure,
        ArchDiscipline::Mechanical,
        ArchDiscipline::Electrical,
        ArchDiscipline::Plumbing,
        ArchDiscipline::Landscape,
        ArchDiscipline::Interior,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ArchDiscipline::Architecture => "Mimari",
            ArchDiscipline::Structure => "Statik",
            ArchDiscipline::Mechanical => "Mekanik",
            ArchDiscipline::Electrical => "Elektrik",
            ArchDiscipline::Plumbing => "Sıhhi tesisat",
            ArchDiscipline::Landscape => "Peyzaj",
            ArchDiscipline::Interior => "İç mimari",
        }
    }
}

/// What every architectural object carries beside its geometry (`CAD-ARCH-03`): its level (by the project level's
/// id), phase, construction status and discipline; absent fields are not said.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub phase: Option<ArchPhase>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub status: Option<ArchStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub discipline: Option<ArchDiscipline>,
    /// Its own fire resistance class (docs/adr/8068, EK-6 `FireRating`), over its type's (a wall style's); absent: its
    /// type's, else none (missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub fire_rating: Option<crate::Declared>,
    /// A stair's emergency exit role (docs/adr/8068, EK-6 `FireExit`), or a roof's as an escape route (docs/adr/8090,
    /// BYKHY Ek-3/B 4-a); absent: unknown (missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub exit: Option<crate::DeclaredExit>,
    /// A wall's load-bearing role (docs/adr/8090, EK-6 `Pset_WallCommon.LoadBearing`, BYKHY Ek-3/B 2); absent: unknown
    /// (missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub load_bearing: Option<crate::DeclaredBearing>,
    /// A wall's or a slab's declared exterior role (docs/adr/8124, EK-6 `IsExternal`), over what the drawing says (a wall
    /// on its storey's outline, a balcony's or a terrace's slab); absent: the drawing's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub external: Option<crate::DeclaredExternal>,
    /// A lift shaft room's declared ventilation and smoke vent or pressurisation (docs/adr/8135, BYKHY 62/4), said for
    /// the whole shaft; absent: unknown (missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub shaft_vent: Option<crate::DeclaredShaftVent>,
    /// A shaft room's declared protected role (docs/adr/8136, BYKHY Ek-3/B 8), said for the whole shaft; absent: not
    /// declared (a shaft is protected only when said so).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub protected: Option<crate::DeclaredProtected>,
    /// A wall's or a slab's declared fire stop role (docs/adr/8136, BYKHY 4/pp, Ek-3/B 10); absent: not declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub fire_stop: Option<crate::DeclaredFireStop>,
    /// The project's element type it follows (docs/adr/8106; `.kcad` Mimari data 19): a column's, beam's, slab's,
    /// roof's, railing's or stair's, the version it took and the fields it keeps its own value of. Absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub element_type: Option<crate::TypeLink>,
}

// Empty on nearly every block reference and path (`Lean`, plan/render.md RM-19).
crate::lean_default!(ArchInfo);

impl ArchInfo {
    pub fn is_empty(&self) -> bool {
        self == &ArchInfo::default()
    }
}

/// A wall (`CAD-ARCH-01`, `02`): its path, the base line it was drawn along, with arcs as a polyline's bulges (one per
/// vertex, as the document keeps a polyline's: an open wall's last is 0); its width; where its body lies across the
/// justification line (the path moved `offset` to its left); the components it is built of, from its left face; its
/// ends; its height above its level; its architectural information. Its faces, ends, component lines and hatches are
/// drawn from these (`geom::wall` of the shared core), at the detail the drawing's scale asks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct WallEntity {
    #[serde(flatten)]
    #[cfg_attr(feature = "ts", ts(flatten))]
    pub base: EntityBase,
    #[serde(flatten)]
    #[cfg_attr(feature = "ts", ts(flatten))]
    pub wall: Box<WallFields>,
}

/// A wall's own fields: what a command writes and an edit's geometry carries (`EntityGeometry::Wall`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct WallFields {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub pts: Vec<Vec2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub bulges: Option<Vec<f64>>,
    /// Its path's last vertex joins its first: a ring of wall.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub closed: bool,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub width: f64,
    #[serde(default)]
    pub justify: WallJustify,
    /// The base line offset: the justification line is the path moved this far to its left (negative: right).
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "ts", ts(as = "Option<f64>", optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub offset: f64,
    /// The project's wall style it was made with, by its id; its components are the style's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub style: Option<String>,
    /// Its body's layers from its left face; none: one plain body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<WallComponent>>", optional))]
    pub components: Vec<WallComponent>,
    #[serde(default, skip_serializing_if = "is_closed_caps")]
    #[cfg_attr(feature = "ts", ts(as = "Option<WallCaps>", optional))]
    pub caps: WallCaps,
    /// The body's solid fill when drawn schematically (`#RRGGBB`); absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub fill: Option<String>,
    /// Its height above its level's floor, metres; absent: the level's height.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub height: Option<f64>,
    #[serde(default, skip_serializing_if = "ArchInfo::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<ArchInfo>", optional))]
    pub arch: ArchInfo,
    /// How its ends join (docs/adr/0340 §1); absent: both by the rule.
    #[serde(default, skip_serializing_if = "WallJoins::is_auto")]
    #[cfg_attr(feature = "ts", ts(as = "Option<WallJoins>", optional))]
    pub joins: WallJoins,
    /// Its components are cleaned up by their priorities where another wall tees into or crosses it; false: the
    /// walls meet at their faces only.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    #[cfg_attr(feature = "ts", ts(as = "Option<bool>", optional))]
    pub cleanup: bool,
    /// Giydirme cephe (docs/adr/8070 §7): its grid of frames and panels; absent: a wall of its components. A curtain
    /// wall has no components and no arcs; its width is its frames' depth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub curtain: Option<CurtainGrid>,
}

/// A curtain wall's grid (docs/adr/8070 §7): each straight stretch of its line divided into as many equal bays as leave
/// none wider than `spacing`, its height into as many equal rows as leave none taller than `rows` (a largest spacing, so
/// the panels of a stretch are equal); a frame on every line of the grid, its ends and its foot and top among them
/// (dikme along, kayıt across); a panel in each cell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurtainGrid {
    /// The largest distance between two mullions, metres.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub spacing: f64,
    /// The largest distance between two transoms, metres.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub rows: f64,
    /// A frame's face, metres (a mullion's width along the line, a transom's height); absent: [`CurtainGrid::FRAME`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub frame: Option<f64>,
    /// The panels' material (Cam); absent: not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub panel: Option<String>,
    /// The frames' material (Alüminyum); absent: not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub frames: Option<String>,
}

impl CurtainGrid {
    /// A frame's face when none is given, metres: KentOS's own common size (docs/adr/8070 §7).
    pub const FRAME: f64 = 0.05;
    /// The least and the largest spacing, metres.
    pub const LEAST: f64 = 0.3;
    pub const MOST: f64 = 10.0;

    /// Its frame's face.
    pub fn frame(&self) -> f64 {
        self.frame.unwrap_or(Self::FRAME)
    }

    /// What is wrong with it: the field and the words; none: it is a grid.
    pub fn problem(&self) -> Option<(String, String)> {
        for (field, v, what) in [
            ("spacing", self.spacing, "dikme aralığı"),
            ("rows", self.rows, "kayıt aralığı"),
        ] {
            if !(v.is_finite() && (Self::LEAST..=Self::MOST).contains(&v)) {
                return Some((
                    format!("curtain.{field}"),
                    format!(
                        "Giydirme cephenin {what} {v} m; {} ile {} m arasında olmalı.",
                        Self::LEAST,
                        Self::MOST
                    ),
                ));
            }
        }
        let f = self.frame();
        if !(f.is_finite() && f > 0.0 && 2.0 * f < self.spacing.min(self.rows)) {
            return Some((
                "curtain.frame".into(),
                format!(
                    "Giydirme cephenin çerçevesi {f} m; sıfırdan büyük, aralıkların yarısından küçük olmalı (bir panele yer kalır)."
                ),
            ));
        }
        for (field, v) in [("panel", &self.panel), ("frames", &self.frames)] {
            if v.as_deref().is_some_and(|t| t.trim().is_empty()) {
                return Some((
                    format!("curtain.{field}"),
                    "Boş malzeme adı yazılmaz; alanı kaldırın ya da bir ad yazın.".into(),
                ));
            }
        }
        None
    }
}

fn yes() -> bool {
    true
}

fn is_yes(v: &bool) -> bool {
    *v
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn is_closed_caps(c: &WallCaps) -> bool {
    *c == WallCaps::Closed
}

/// Each component's thickness for a wall `width` wide: the given ones, and the rest for the one without; none when
/// they do not fit (`wall_problem` says why).
pub fn component_thicknesses(width: f64, components: &[WallComponent]) -> Option<Vec<f64>> {
    let fixed: f64 = components
        .iter()
        .filter_map(|c| c.thickness)
        .fold(0.0, |a, b| a + b);
    let rest = components.iter().filter(|c| c.thickness.is_none()).count();
    match rest {
        0 if (fixed - width).abs() <= 1e-9 * width.max(1.0) => Some(
            components
                .iter()
                .map(|c| c.thickness.unwrap_or(0.0))
                .collect(),
        ),
        1 if fixed < width - 1e-9 * width.max(1.0) => Some(
            components
                .iter()
                .map(|c| c.thickness.unwrap_or(width - fixed))
                .collect(),
        ),
        _ => None,
    }
}

/// The width a wall of these components has when one of them takes the rest: none (any width above the others'), or
/// the components' sum when none does.
pub fn fixed_width(components: &[WallComponent]) -> Option<f64> {
    (!components.is_empty() && components.iter().all(|c| c.thickness.is_some())).then(|| {
        components
            .iter()
            .filter_map(|c| c.thickness)
            .fold(0.0, |a, b| a + b)
    })
}

fn colour_holds(c: &Option<String>) -> bool {
    c.as_deref().is_none_or(crate::hatch::is_hex_colour)
}

/// What is wrong with a wall's components for a width (`width` none: a style's, any width), said so a reader can fix
/// it: the field (relative to the components) and the words.
pub fn components_problem(
    components: &[WallComponent],
    width: Option<f64>,
) -> Option<(String, String)> {
    if components.len() > MAX_WALL_COMPONENTS {
        return Some((
            "components".into(),
            format!(
                "Bir duvarın en çok {MAX_WALL_COMPONENTS} bileşeni olur; {} verildi.",
                components.len()
            ),
        ));
    }
    let mut rest = None;
    for (i, c) in components.iter().enumerate() {
        let at = |f: &str| format!("components[{i}].{f}");
        if c.name.trim().is_empty() {
            return Some((at("name"), format!("{}. bileşenin adı boş.", i + 1)));
        }
        match c.thickness {
            Some(t) if !(t.is_finite() && t > 0.0 && t <= MAX_WALL_WIDTH) => {
                return Some((
                    at("thickness"),
                    format!(
                        "“{}” bileşeninin kalınlığı {t}; sıfırdan büyük, en çok {MAX_WALL_WIDTH} m olmalı.",
                        c.name
                    ),
                ));
            }
            None if rest.is_some() => {
                return Some((
                    at("thickness"),
                    format!(
                        "Kalınlığı verilmeyen ikinci bileşen “{}”: genişliğin kalanını yalnız bir bileşen alır.",
                        c.name
                    ),
                ));
            }
            None => rest = Some(i),
            Some(_) => {}
        }
        if let Some(words) = crate::material_ref_problem(&c.material_id) {
            return Some((at("materialId"), words));
        }
        if let Some(p) = c.priority
            && !(1..=9).contains(&p)
        {
            return Some((
                at("priority"),
                format!(
                    "“{}” bileşeninin önceliği {p}; 1 ile 9 arasında olmalı (küçük olan güçlü).",
                    c.name
                ),
            ));
        }
        if let Some(e) = &c.edge {
            if !colour_holds(&e.color) {
                return Some((
                    at("edge.color"),
                    format!("“{}” bileşeninin çizgi rengi #RRGGBB olmalı.", c.name),
                ));
            }
            if e.line_weight
                .is_some_and(|w| !(w.is_finite() && (0.0..=crate::MAX_LINE_WEIGHT).contains(&w)))
            {
                return Some((
                    at("edge.lineWeight"),
                    format!(
                        "“{}” bileşeninin çizgi kalınlığı 0 ile 100 mm arasında olmalı.",
                        c.name
                    ),
                ));
            }
        }
        if let Some(h) = &c.hatch {
            if h.pattern.trim().is_empty() {
                return Some((
                    at("hatch.pattern"),
                    format!("“{}” bileşeninin tarama deseni boş.", c.name),
                ));
            }
            if !(h.scale.is_finite() && h.scale > 0.0) {
                return Some((
                    at("hatch.scale"),
                    format!(
                        "“{}” bileşeninin tarama ölçeği sıfırdan büyük olmalı.",
                        c.name
                    ),
                ));
            }
            if !h.angle.is_finite() {
                return Some((
                    at("hatch.angle"),
                    format!("“{}” bileşeninin tarama açısı sonlu olmalı.", c.name),
                ));
            }
            if !colour_holds(&h.color) {
                return Some((
                    at("hatch.color"),
                    format!("“{}” bileşeninin tarama rengi #RRGGBB olmalı.", c.name),
                ));
            }
        }
    }
    if let Some(problem) = wrap_problem(components) {
        return Some(problem);
    }
    if let Some(w) = width
        && !components.is_empty()
        && component_thicknesses(w, components).is_none()
    {
        let fixed: f64 = components
            .iter()
            .filter_map(|c| c.thickness)
            .fold(0.0, |a, b| a + b);
        let words = match rest {
            Some(i) => format!(
                "Duvarın genişliği {w} m, “{}” dışındaki bileşenler {fixed} m; kalan bileşene yer kalmıyor. Duvarı genişletin ya da bileşenleri inceltin.",
                components[i].name
            ),
            None => format!(
                "Duvarın genişliği {w} m, bileşenlerin toplamı {fixed} m: kalınlığı verilmeyen bileşen olmadığından genişlik toplama eşit olmalı."
            ),
        };
        return Some(("width".into(), words));
    }
    None
}

/// What is wrong with the components' turning layers (docs/adr/0771 §3): they run unbroken from a face, and at least one
/// component between them does not turn.
fn wrap_problem(components: &[WallComponent]) -> Option<(String, String)> {
    let n = components.len();
    let from_left = components.iter().take_while(|c| c.wrap).count();
    let from_right = components.iter().rev().take_while(|c| c.wrap).count();
    if from_left + from_right >= n && components.iter().any(|c| c.wrap) {
        return Some((
            "components".into(),
            "Bütün bileşenler uçta dönemez: dönen katmanların arasında dönmeyen en az bir bileşen (çekirdek) kalmalı."
                .into(),
        ));
    }
    let i = (from_left..n - from_right).find(|&i| components[i].wrap)?;
    Some((
        format!("components[{i}].wrap"),
        format!(
            "“{}” bileşeni uçta dönemez: dönen katmanlar bir yüzden başlayıp kesintisiz sıralanır, aralarında dönmeyen bileşen olmaz.",
            components[i].name
        ),
    ))
}

impl WallJoins {
    /// What is wrong with the ends' node decisions for a wall of `count` components (a plain wall one) that is
    /// `closed`: the field and the words.
    pub fn problem(&self, count: usize, closed: bool) -> Option<(String, String)> {
        for (name, pass) in [("startPass", &self.start_pass), ("endPass", &self.end_pass)] {
            let Some(p) = pass else { continue };
            if closed {
                return Some((
                    format!("joins.{name}"),
                    "Kapalı duvarın ucu yok; düğüm kararı verilmez.".into(),
                ));
            }
            if p.len() != count.max(1) {
                return Some((
                    format!("joins.{name}"),
                    format!(
                        "Düğüm kararı duvarın her bileşeni için bir sayıdır: {} bileşen, {} sayı verildi.",
                        count.max(1),
                        p.len()
                    ),
                ));
            }
            if let Some(i) = p.iter().position(|&x| x > MAX_NODE_PASS) {
                return Some((
                    format!("joins.{name}[{i}]"),
                    format!(
                        "Bir bileşen konağın en çok {MAX_NODE_PASS} bileşeninden geçer; {} verildi.",
                        p[i]
                    ),
                ));
            }
        }
        None
    }
}

impl WallFields {
    /// What is wrong with the wall, said so a reader can fix it: the field and the words; none: it is a wall.
    pub fn problem(&self) -> Option<(String, String)> {
        let n = self.pts.len();
        if n < 2 {
            return Some((
                "pts".into(),
                format!("Duvarın yolu en az iki noktadır; {n} verildi."),
            ));
        }
        if n > MAX_WALL_POINTS {
            return Some((
                "pts".into(),
                format!("Duvarın yolu en çok {MAX_WALL_POINTS} noktadır; {n} verildi."),
            ));
        }
        if let Some(i) = self
            .pts
            .iter()
            .position(|p| !(p.x.is_finite() && p.y.is_finite()))
        {
            return Some((
                format!("pts[{i}]"),
                format!("{}. noktanın koordinatları sonlu olmalı.", i + 1),
            ));
        }
        if let Some(b) = &self.bulges {
            if b.len() != n {
                return Some((
                    "bulges".into(),
                    format!(
                        "Her noktanın bir bükümü olur: {n} nokta, {} büküm.",
                        b.len()
                    ),
                ));
            }
            if let Some(i) = b.iter().position(|x| !x.is_finite()) {
                return Some((
                    format!("bulges[{i}]"),
                    format!("{}. büküm sonlu olmalı.", i + 1),
                ));
            }
            if !self.closed && b[n - 1] != 0.0 {
                return Some((
                    format!("bulges[{}]", n - 1),
                    "Açık duvarın son noktasından kenar çıkmaz: son büküm 0 olmalı.".into(),
                ));
            }
        }
        if let Some(grid) = &self.curtain {
            if let Some(problem) = grid.problem() {
                return Some(problem);
            }
            if self
                .bulges
                .as_ref()
                .is_some_and(|b| b.iter().any(|x| *x != 0.0))
            {
                return Some((
                    "curtain".into(),
                    "Giydirme cephe düz parçalardan olur; yaylı kenarı olan duvar giydirme cephe olamaz.".into(),
                ));
            }
            if !self.components.is_empty() {
                return Some((
                    "curtain".into(),
                    "Giydirme cephenin bileşeni olmaz: çerçeveleri ve panelleri ızgarasından."
                        .into(),
                ));
            }
        }
        let edges = if self.closed { n } else { n - 1 };
        for i in 0..edges {
            let (a, b) = (self.pts[i], self.pts[(i + 1) % n]);
            if a.x == b.x && a.y == b.y {
                return Some((
                    format!("pts[{}]", (i + 1) % n),
                    format!(
                        "{}. ve {}. nokta aynı yerde: duvarın kenarı uzunluksuz olur. Yinelenen noktayı çıkarın.",
                        i + 1,
                        (i + 1) % n + 1
                    ),
                ));
            }
        }
        let curved = self
            .bulges
            .as_ref()
            .is_some_and(|b| b.iter().any(|x| *x != 0.0));
        if self.closed && n < 3 && !curved {
            return Some((
                "pts".into(),
                "Kapalı duvar düz kenarlarla en az üç noktadır.".into(),
            ));
        }
        if !(self.width.is_finite() && self.width > 0.0 && self.width <= MAX_WALL_WIDTH) {
            return Some((
                "width".into(),
                format!(
                    "Duvarın genişliği {}; sıfırdan büyük, en çok {MAX_WALL_WIDTH} m olmalı.",
                    self.width
                ),
            ));
        }
        if !(self.offset.is_finite() && self.offset.abs() <= 1000.0) {
            return Some((
                "offset".into(),
                "Duvarın ötelemesi sonlu olmalı, en çok 1000 m.".into(),
            ));
        }
        if let Some(problem) = components_problem(&self.components, Some(self.width)) {
            return Some(problem);
        }
        if let Some(problem) = self.joins.problem(self.components.len(), self.closed) {
            return Some(problem);
        }
        if !colour_holds(&self.fill) {
            return Some(("fill".into(), "Duvarın dolgu rengi #RRGGBB olmalı.".into()));
        }
        if let Some(h) = self.height
            && !(h.is_finite() && h > 0.0)
        {
            return Some((
                "height".into(),
                format!("Duvarın yüksekliği {h}; sıfırdan büyük olmalı."),
            ));
        }
        if self
            .arch
            .level
            .as_deref()
            .is_some_and(|l| l.trim().is_empty())
        {
            return Some((
                "arch.level".into(),
                "Duvarın katı boş olamaz; katı kaldırın ya da bir kat seçin.".into(),
            ));
        }
        None
    }

    /// Each component's thickness, the rest given to the one without; none for a wall without components.
    pub fn thicknesses(&self) -> Option<Vec<f64>> {
        if self.components.is_empty() {
            return None;
        }
        component_thicknesses(self.width, &self.components)
    }
}

/// A named wall style (`CAD-ARCH-04`): the components a wall is built of, its ends, its schematic fill and the width a
/// new wall takes when one component takes the rest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WallStyleDef {
    /// One of its kind among the project's wall styles; KentOS's own are named (`kentos-…`), the user's UUIDv7.
    pub id: String,
    pub name: String,
    pub components: Vec<WallComponent>,
    #[serde(default, skip_serializing_if = "is_closed_caps")]
    pub caps: WallCaps,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    /// A new wall's width, metres, when one component takes the rest; the components' sum when none does.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub width: Option<f64>,
    /// Its fire resistance class (docs/adr/8068, EK-6 Tablo 6.66 `FireRating`): every wall of the style carries it
    /// unless the wall has its own. Absent: none (missing).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fire_rating: Option<crate::Declared>,
    /// Its load-bearing role (docs/adr/8137; EK-6 Tablo 6.133 `Pset_WallCommon.LoadBearing`, BYKHY Ek-3/B 2): every wall
    /// of the style carries it unless the wall has its own. Absent: none (unknown).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_bearing: Option<crate::DeclaredBearing>,
}

impl WallStyleDef {
    /// The width a new wall of this style takes: its components' sum when none takes the rest, else its own, else the
    /// others' sum and 10 cm for the rest.
    pub fn new_width(&self) -> f64 {
        match fixed_width(&self.components) {
            Some(w) => w,
            None if self.components.is_empty() => self.width.unwrap_or(DEFAULT_WALL_WIDTH),
            None => self.width.unwrap_or_else(|| {
                self.components
                    .iter()
                    .filter_map(|c| c.thickness)
                    .fold(0.0, |a, b| a + b)
                    + 0.1
            }),
        }
    }

    /// What is wrong with it: the field and the words.
    pub fn problem(&self) -> Option<(String, String)> {
        let name = &self.name;
        if let Some((field, words)) = components_problem(&self.components, None) {
            return Some((field, format!("“{name}” duvar stili: {words}")));
        }
        if let Some(words) = self
            .fire_rating
            .as_ref()
            .and_then(|d| d.problem("yangın dayanım sınıfı"))
        {
            return Some((
                "fireRating".into(),
                format!("“{name}” duvar stili: {words}"),
            ));
        }
        if let Some(words) = self.load_bearing.as_ref().and_then(|b| b.basis.problem()) {
            return Some((
                "loadBearing".into(),
                format!("“{name}” duvar stilinin taşıyıcılık beyanı: {words}"),
            ));
        }
        if !colour_holds(&self.fill) {
            return Some((
                "fill".into(),
                format!("“{name}” duvar stilinin dolgu rengi #RRGGBB olmalı."),
            ));
        }
        if let Some(w) = self.width {
            if fixed_width(&self.components).is_some() {
                return Some((
                    "width".into(),
                    format!(
                        "“{name}” duvar stilinin bütün bileşenlerinin kalınlığı belli: genişliği bileşenlerinin toplamıdır, ayrıca verilmez."
                    ),
                ));
            }
            let floor: f64 = self
                .components
                .iter()
                .filter_map(|c| c.thickness)
                .fold(0.0, |a, b| a + b);
            if !(w.is_finite() && w > floor && w <= MAX_WALL_WIDTH) {
                return Some((
                    "width".into(),
                    format!(
                        "“{name}” duvar stilinin genişliği {w} m; bileşenlerinin toplamından ({floor} m) büyük, en çok {MAX_WALL_WIDTH} m olmalı."
                    ),
                ));
            }
        }
        None
    }
}

/// What is wrong with a project's wall styles: a name or id rule, or a style's (as the other tables say theirs,
/// without a closing full stop); none when they hold.
pub fn wall_styles_problem(styles: &[WallStyleDef]) -> Option<String> {
    crate::annotation::names_problem(
        "duvar stili",
        styles.iter().map(|s| (s.id.as_str(), s.name.as_str())),
    )
    .or_else(|| {
        styles.iter().find_map(|s| {
            s.problem()
                .map(|(_, words)| words.trim_end_matches('.').to_owned())
        })
    })
}

/// Kat görünümü (docs/adr/0715, 0720): which of the project's levels the plan shows. Bütün katlar draws them all;
/// Yalnız etkin kat the active level's objects and those on no level; Etkin kat ve alt kat the level under it faint.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum LevelView {
    /// Bütün katlar.
    #[default]
    All,
    /// Yalnız etkin kat.
    Active,
    /// Etkin kat ve alt kat: the level under the active one faint.
    Below,
}

impl LevelView {
    pub const ALL: [LevelView; 3] = [LevelView::All, LevelView::Active, LevelView::Below];

    /// Its wire name.
    pub fn name(self) -> &'static str {
        match self {
            LevelView::All => "all",
            LevelView::Active => "active",
            LevelView::Below => "below",
        }
    }

    /// Its name, as the menus say it.
    pub fn label(self) -> &'static str {
        match self {
            LevelView::All => "Bütün katlar",
            LevelView::Active => "Yalnız etkin kat",
            LevelView::Below => "Etkin kat ve alt kat",
        }
    }
}

/// A level (kat) of the project: its id, name, floor's elevation and storey height.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchLevel {
    pub id: String,
    pub name: String,
    /// The floor's elevation, metres.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub elevation: f64,
    /// Floor to floor, metres; absent: not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub height: Option<f64>,
}

/// A new Mimari project's level (docs/adr/8007): Zemin kat at ±0.00, 3.00 m floor to floor, the Mimari template's
/// first level (`catalog/v1/templates/mimari.json`). Within PAİY 28(1)'s 3.60 m for a dwelling's storey, and a slab with
/// its floor leaves more than 28(4)'s 2.60 m clear height. A project began with no level: the first wall had none.
pub fn ground_floor() -> ArchLevel {
    ArchLevel {
        id: "zemin".into(),
        name: "Zemin kat".into(),
        elevation: 0.0,
        height: Some(3.0),
    }
}

/// The most findings of Mimari denetim a project keeps as exceptions (docs/adr/0732 §3).
pub const AUDIT_EXCEPTIONS_MAX: usize = 10_000;

/// A finding of Mimari denetim left on purpose (docs/adr/0732 §3): its lasting key, its code and objects (persistent
/// ids, in the finding's order), the digest of the finding as it was marked (of its code, objects, words and place:
/// sixteen lowercase hexadecimal digits) and the user's note. A finding whose digest no longer matches is open again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchAuditException {
    pub key: String,
    pub code: String,
    pub uids: Vec<String>,
    pub digest: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What is wrong with a project's audit exceptions (docs/adr/0732 §3), its path and words; none when they hold: at most
/// [`AUDIT_EXCEPTIONS_MAX`], each key given once and not empty, a code, at least one object by its persistent id, a
/// digest of sixteen lowercase hexadecimal digits, a note of at most 1000 characters without control characters but
/// line breaks.
pub fn audit_exceptions_problem(list: &[ArchAuditException]) -> Option<(String, String)> {
    if list.len() > AUDIT_EXCEPTIONS_MAX {
        return Some((
            "auditExceptions".into(),
            format!("Denetimin en çok {AUDIT_EXCEPTIONS_MAX} istisnası olur."),
        ));
    }
    let mut keys = std::collections::BTreeSet::new();
    for (i, x) in list.iter().enumerate() {
        let path = |field: &str| format!("auditExceptions[{i}].{field}");
        if x.key.is_empty() || x.key.chars().count() > 4096 || !keys.insert(x.key.as_str()) {
            return Some((
                path("key"),
                "İstisnanın anahtarı boş, çok uzun ya da iki kez verilmiş.".into(),
            ));
        }
        if x.code.is_empty() || !x.code.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            return Some((
                path("code"),
                "İstisnanın kodu küçük harf ve alt çizgiden oluşmalı.".into(),
            ));
        }
        if x.uids.is_empty()
            || x.uids
                .iter()
                .any(|u| crate::identity::uuid_from_text(u).is_none())
        {
            return Some((
                path("uids"),
                "İstisnanın nesneleri kalıcı kimlikleriyle verilmeli.".into(),
            ));
        }
        if x.digest.len() != 16
            || !x
                .digest
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
        {
            return Some((
                path("digest"),
                "İstisnanın özeti on altı küçük onaltılık rakamdır.".into(),
            ));
        }
        if let Some(note) = &x.note
            && (note.chars().count() > 1000 || note.chars().any(|c| c.is_control() && c != '\n'))
        {
            return Some((path("note"), "İstisnanın notu en çok 1000 karakterdir, satır sonu dışında denetim karakteri olmaz.".into()));
        }
    }
    None
}

/// The project's architectural settings: its levels, low to high as made, and the detail walls are drawn at (absent:
/// by the drawing's scale, `WallDetail::at_scale`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ArchSettings {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<ArchLevel>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<WallDetail>,
    /// The plan's cut height above each level's floor, metres (docs/adr/8012, KCAD 217): what crosses it is cut, a
    /// window over it is seen from above, dashed; absent: [`crate::PLAN_CUT_HEIGHT`] (1.10). A new Mimari project
    /// writes 1.20 (İTÜ, Teknik Çizim İlkeleri: 1.20–1.50).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub cut_height: Option<f64>,
    /// How the plan's lines are weighted (docs/adr/8013, KCAD 218): `byScale` takes the line group of the scale the
    /// plan is drawn at (TS 88-23 / ISO 128-23 Tablo 2: 1:200 0.25, 1:100 0.35, 1:50 0.5, 1:20 0.7 mm for the wide
    /// line, the narrow one half), each object's pen read as its 1:50 width; `own` or absent draws every object at its
    /// own pen whatever the scale. A new Mimari project writes `byScale`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_groups: Option<LineGroups>,
    /// The method new spaces are measured by (docs/adr/0342 §1): the office's profile; absent: net.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub space_method: Option<crate::SpaceMethod>,
    /// The phases the drawing shows (docs/adr/0346 §2, schema 82); absent: all, as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phase_view: Option<PhaseView>,
    /// Suggested room names in project order. Free text and existing rooms remain unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub space_names: Vec<String>,
    /// Suggested room usages in project order, never a mandatory classification.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub space_usages: Vec<String>,
    /// Level id -> room number prefix. Applying `prefix + 001` is an explicit tool choice.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub space_number_prefixes: std::collections::BTreeMap<String, String>,
    /// Etkin kat when the drawing was saved (docs/adr/0720 §1): the level it opens on, by its id; null: Katsız (no
    /// level). Absent: its ground level (the one at elevation 0, else its first).
    #[serde(
        default,
        with = "crate::cad_properties::nullable",
        skip_serializing_if = "Option::is_none"
    )]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    pub active_level: Option<Option<String>>,
    /// Kat görünümü when the drawing was saved (docs/adr/0720 §1), the one it opens with; absent: Bütün katlar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level_view: Option<LevelView>,
    /// Mimari denetim's findings left on purpose (docs/adr/0732 §3, KCAD 130), in the order they were marked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub audit_exceptions: Vec<ArchAuditException>,
    /// The project's door and window types (docs/adr/0772, KCAD 137), in the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opening_types: Vec<crate::OpeningType>,
    /// The building's program (docs/adr/0773, KCAD 140): buildings, wings, units and the design brief.
    #[serde(default, skip_serializing_if = "crate::BuildingProgram::is_empty")]
    pub program: crate::BuildingProgram,
    /// The project's room modules and their instances (docs/adr/0775, KCAD 142).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modules: Vec<crate::ArchModule>,
    /// The project's building materials (docs/adr/0785, KCAD 150), in the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub materials: Vec<crate::ArchMaterial>,
    /// The project's design option sets (docs/adr/0788, KCAD 153): alternatives for a part of the plan, one primary.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options: Vec<crate::OptionSet>,
    /// The project's combinations of its sets' options (docs/adr/0808, KCAD 154): named proposals a view may show.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub option_combos: Vec<crate::OptionCombo>,
    /// İmar durumu (docs/adr/8030; `.kcad` schema 222): the parcel's area and the plan's coefficients the floor area
    /// ratio and the coverage are read against. Absent: none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zoning: Option<Zoning>,
    /// Vaziyet planı (docs/adr/8032; `.kcad` schema 224): the parcel's boundary, its edges' kinds and setbacks, the
    /// absolute elevation of ±0.00 and the setback line the document keeps. Absent: none given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub site: Option<SitePlan>,
    /// Yerel imar yönetmeliği (docs/adr/8034; `.kcad` schema 225): the municipality's regulation Mimari denetim's
    /// Mevzuat group reads over Planlı Alanlar İmar Yönetmeliği. Absent: the national regulation alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_rules: Option<LocalRules>,
    /// Yangın ve performans (docs/adr/8068; arch data 1): the building's declared fire protection class (EK-6 Tablo
    /// 6.7 `FireProtectionClass`). Absent: none declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub performance: Option<crate::BuildingPerformance>,
    /// Kontrol formunun cevapları (docs/adr/8077; arch data 1): the author's answers to the model quality control form's
    /// questions KentOS leaves to them (EK-9 Tablo 9.1: the file size, the development level, the area tables), each
    /// with its note, by question; the printed form and the BIM package read them. Empty: none given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub form_answers: Vec<crate::FormAnswer>,
    /// Yağmurlama sistemi (docs/adr/8035; `.kcad` schema 226): the building has an automatic sprinkler system, so the
    /// fire regulation's sprinklered escape distances are read (BYKHY Ek-5/B, 48/2). Absent: none.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sprinklers: bool,
    /// Plan notları (docs/adr/8084; `.kcad` Mimari data 11): the parcel's plan notes that give a value the regulation's
    /// rules read over the municipality's and the national one (PAİY 69/3), as the architect writes them from the
    /// plan, each with where it stands. Empty: none given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub plan_notes: Vec<PlanNote>,
    /// Bölge (docs/adr/8085; `.kcad` Mimari data 12): what the parcel's plan uses its area for, as PAİY 28/1 reads a
    /// storey's height by it (a, b, c, ç). Absent: not said; a dwelling's project is read in a dwelling area.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<Zone>,
    /// Yapı nizamı (docs/adr/8141; `.kcad` Mimari data 28): the building's layout the plan sets (PAİY 4/1-pppp), as
    /// PAİY 5/6 reads the TAKS and BYKHY 26/4 and 28/3 their scope by it. Absent: not said (where the plan sets none,
    /// ayrık applies, PAİY 8/5: the architect says so).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<BuildingLayout>,
    /// Taşıyıcı sistem (docs/adr/8094; `.kcad` Mimari data 15): the building's structural system as the project
    /// declares it and whether it holds traditional architectural elements; Planlı Alanlar İmar Yönetmeliği 22/1-m and
    /// 28/1-d read a traditional cut stone masonry building of up to three storeys. Absent: not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure: Option<BuildingStructure>,
    /// Teslim kaydı (docs/adr/8099; `.kcad` Mimari data 17): each package that went to an authority and what came back,
    /// in the order they went. Empty: none recorded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub deliveries: Vec<crate::Delivery>,
    /// Altlık modeller (docs/adr/8101; `.kcad` Mimari data 18): other disciplines' IFC models shown read-only under the
    /// drawing, by their files. Empty: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub underlays: Vec<crate::ModelUnderlay>,
    /// Eleman tipleri (docs/adr/8106; `.kcad` Mimari data 19): the project's column, beam, slab, roof, railing and
    /// stair types, in the order they were made. Empty: none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub element_types: Vec<crate::ElementType>,
    /// Mahal renk planı (docs/adr/8176; `.kcad` Mimari data 44): the plan's rooms filled by a scheme's colours. Absent:
    /// none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color_plan: Option<ColorPlan>,
}

#[cfg(test)]
#[path = "arch/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "arch/plan_cut_tests.rs"]
mod plan_cut_tests;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "arch/zoning.rs"]
mod zoning;
pub use zoning::*;
#[path = "arch/settings_defaults.rs"]
mod settings_defaults;
pub use settings_defaults::*;
