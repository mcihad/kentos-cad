//! A whole drawing as stored or sent: project settings, the layer tree, the
//! objects and the project's styles. `DocumentSnapshotV1` is the v1 `.kcad`
//! (JSON); `DocumentSnapshotV2` is what a binary `.kcad` v2 holds
//! (docs/specs/kcad-v2.md), with every object's persistent id.

use serde::{Deserialize, Serialize};

use crate::crs::{CrsDefinition, DatumTransform, choices_problem};
use crate::entity::{Entity, Vec2};
use crate::identity::{EntityId, ProjectId};
use crate::layer::{LayerNode, LayerState, sanitized_layer_states};

pub const DOCUMENT_FORMAT: &str = "kentos.document";
pub const DOCUMENT_VERSION: u32 = 1;
/// The document schema inside a `.kcad` v2 file (docs/specs/kcad-v2.md §6.1).
pub const DOCUMENT_VERSION_2: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum AreaUnit {
    M2,
    Donum,
    Ha,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum AngleUnit {
    Grad,
    Deg,
}

/// A project's type (`app/workspaces.ts`, docs/adr/0165): CAD or CBS, each
/// with its own scene, axes and ribbon; every command still runs in both.
/// `plan3d` and `disaster` are announced ("Yakında") and cannot be chosen yet;
/// a file naming them shows as CBS. There is no hybrid type any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum Workspace {
    Cad,
    Gis,
    Plan3d,
    Disaster,
    /// The former Hibrit mode, as files written before project types name it
    /// (docs/adr/0165 §1): read and kept as written, so such a file reads and
    /// its v1 objects' ids derive as before (docs/adr/0014). It means the
    /// project's type is not asked yet; nothing chooses it, and the apps hold
    /// it as none (`ProjectSettings::project_type`).
    #[serde(rename = "hybrid")]
    #[cfg_attr(feature = "schema", schemars(skip))]
    LegacyHybrid,
}

impl Workspace {
    /// The id the file and the commands write (`cad`, `gis` …; the former Hibrit's `hybrid`).
    pub const fn id(self) -> &'static str {
        match self {
            Workspace::Cad => "cad",
            Workspace::Gis => "gis",
            Workspace::Plan3d => "plan3d",
            Workspace::Disaster => "disaster",
            Workspace::LegacyHybrid => "hybrid",
        }
    }
}

/// What a CAD project is drawn for (docs/adr/0626 §1). It never changes what the data means, and every command still
/// runs. Only a CAD project has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum CadWork {
    /// Mimari proje: buildings, floor plans, sections and elevations.
    Architecture,
}

impl CadWork {
    /// Every work.
    pub const ALL: [CadWork; 1] = [CadWork::Architecture];

    /// The id the file and the commands write (`architecture`).
    pub const fn id(self) -> &'static str {
        match self {
            CadWork::Architecture => "architecture",
        }
    }

    /// The work by its id; none for one KentOS does not know.
    pub fn from_id(id: &str) -> Option<CadWork> {
        CadWork::ALL.into_iter().find(|w| w.id() == id)
    }

    /// Its name.
    pub const fn name(self) -> &'static str {
        match self {
            CadWork::Architecture => "Mimari proje",
        }
    }
}

// The drawing's typeface is `drawing_font.rs` (docs/adr/9313); its path stays here.
pub use crate::drawing_font::{DrawingFont, FontFamily, MAX_FONT_FAMILIES, MAX_FONT_FAMILY};

/// The unit a local project's lengths are typed and read in (docs/adr/0165 §2).
/// Geometry stays in metres: the unit is where the user meets the numbers
/// (typed and shown lengths, coordinates and areas, DXF's `$INSUNITS`). A
/// project with a coordinate system has the system's unit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum DrawingUnit {
    Mm,
    Cm,
    #[default]
    M,
    /// The inch, 0.0254 m exactly (docs/adr/0262 §1).
    In,
    /// The international foot, 0.3048 m exactly.
    Ft,
}

impl DrawingUnit {
    /// The unit in metres as a ratio of whole numbers, `(mul, div)`: a value
    /// in the unit × mul ÷ div is metres (an inch 254/10000, a foot 3048/10000).
    pub fn metres(self) -> (f64, f64) {
        match self {
            Self::Mm => (1.0, 1000.0),
            Self::Cm => (1.0, 100.0),
            Self::M => (1.0, 1.0),
            Self::In => (254.0, 10_000.0),
            Self::Ft => (3048.0, 10_000.0),
        }
    }

    /// How many of the unit make a metre (an inch's and a foot's the nearest
    /// double; turning values uses [`DrawingUnit::metres`]' ratio).
    pub fn per_metre(self) -> f64 {
        let (mul, div) = self.metres();
        div / mul
    }

    /// The unit's mark: `mm`, `cm`, `m`, `in`, `ft`.
    pub fn mark(self) -> &'static str {
        match self {
            Self::Mm => "mm",
            Self::Cm => "cm",
            Self::M => "m",
            Self::In => "in",
            Self::Ft => "ft",
        }
    }

    /// Inches or feet (docs/adr/0262).
    pub fn imperial(self) -> bool {
        matches!(self, Self::In | Self::Ft)
    }
}

/// How lengths are written (docs/adr/0262 §2); none (no setting) is decimal
/// in the drawing's unit. The three are an inch or foot drawing's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LengthStyle {
    /// Decimal in the drawing's unit: no setting, here for a command to say so.
    Decimal,
    /// `12'-6 1/2"`.
    Architectural,
    /// `12'-6.50"`.
    Engineering,
    /// `150 1/2"`.
    Fractional,
}

/// Project settings (`ProjectSettingsData`): saved with the drawing, the same for everyone who opens it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ProjectSettings {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub length_decimals: u32,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub area_decimals: u32,
    pub area_unit: AreaUnit,
    pub angle_unit: AngleUnit,
    /// Plot scale denominator (1:1000 → 1000).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub plot_scale: f64,
    /// The project's type; none while it is not asked (files written before
    /// types). The former Hibrit mode reads as written and means the same
    /// (see [`ProjectSettings::project_type`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<Workspace>,
    /// What a CAD project is drawn for: its KentOS program and its ribbon. Only a CAD project has
    /// one; none while it is not asked (CAD projects written before works).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cad_work: Option<CadWork>,
    /// Otomatik seçim (docs/adr/0622 §5): on, a click and a box select any shown layer's objects (with the list of
    /// the ones under the click); off, only the active layer's. Absent: on
    /// ([`ProjectSettings::auto_select`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_select: Option<bool>,
    /// Absent in files written before drawing typefaces (read as Barlow).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing_font: Option<DrawingFont>,
    /// The project's line types with patterns (docs/adr/0313 §1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub line_types: Vec<crate::LineTypeDef>,
    /// The project's own hatch patterns (docs/adr/0331 §1): a PAT file's or a user's, offered beside the library's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hatch_patterns: Vec<crate::HatchPatternDef>,
    /// The project's line type scale (the LTSCALE of DXF, docs/adr/0313 §3): every pattern's lengths times it, above 0;
    /// absent: 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub line_type_scale: Option<f64>,
    /// A local project's unit (docs/adr/0165 §2); absent: metres. Only a
    /// project without a coordinate system (SRID 0) has another.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing_unit: Option<DrawingUnit>,
    /// The project's second coordinate system (docs/adr/0167 §1): its
    /// coordinates are shown beside the project's own; absent: none. Never
    /// the project's own system, never a local project's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub second_srid: Option<u32>,
    /// The map's system: the view drawn in it, the objects staying in the project's; absent:
    /// the project's own. Changing it changes no coordinate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub map_srid: Option<u32>,
    /// The project's own coordinate system when it is a definition
    /// (docs/adr/0168 §1); `srid` is then 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_crs: Option<CrsDefinition>,
    /// The second system when it is a definition (instead of `second_srid`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_custom_crs: Option<CrsDefinition>,
    /// The project's datum choices (docs/adr/0168 §3); none: EPSG's ways.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datum_transforms: Vec<DatumTransform>,
    /// The project's named layer states (docs/adr/0177 §4), in the menu's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub layer_states: Vec<LayerState>,
    /// The project's named text styles (docs/adr/0183 §2), in the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_styles: Vec<crate::TextStyleDef>,
    /// The project's named dimension styles (docs/adr/0183 §3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimension_styles: Vec<crate::DimensionStyleDef>,
    /// The project's named leader styles (docs/adr/0326 §4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leader_styles: Vec<crate::LeaderStyleDef>,
    /// The project's named wall styles (docs/adr/0339 §2), in the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub wall_styles: Vec<crate::WallStyleDef>,
    /// The project's levels and the detail its walls are drawn at (docs/adr/0339 §3); absent: no level, by the scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<crate::ArchSettings>,
    /// The project's annotation heights on paper (docs/adr/0205 §1); absent:
    /// every kind's default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotation: Option<crate::AnnotationHeights>,
    /// The project's own `@` variables, in the settings window's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variables: Vec<crate::ProjectVariable>,
    /// The drawing's user coordinate system (docs/adr/0261 §1); none: the
    /// world. How points are typed and shown, never where they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ucs: Option<crate::Ucs>,
    /// The project's named UCSs, in the order they were kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_ucs: Vec<crate::NamedUcs>,
    /// The project's named views, in the order they were kept (docs/adr/0285 §1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_views: Vec<crate::NamedView>,
    /// The project's view templates, in the order they were kept (docs/adr/0783 §2).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub view_templates: Vec<crate::ViewTemplate>,
    /// How lengths are written (docs/adr/0262 §2): none, decimal; the others
    /// only in an inch or foot drawing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length_style: Option<LengthStyle>,
    /// The folders external references' sources are looked for in, in order (docs/adr/0349 §1): absolute, or relative
    /// to the project file's folder with `/` between their parts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub xref_paths: Vec<String>,
    /// Ordered portable drawing standards retained with the project. Earlier
    /// entries take precedence; choosing a standard does not apply it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standard_docs: Vec<crate::ProjectStandardDocument>,
    /// The sheet template revisions the bound office standards approved, as `cad.standards.install` recorded them
    /// (docs/adr/1100 §3): which revision new sheets are made from; existing sheets keep their own origin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub approved_sheet_templates: Vec<crate::ApprovedSheetTemplate>,
    /// The project's named table styles (docs/adr/1126 §2), in the order they were made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub table_styles: Vec<crate::TableStyleDef>,
    /// The standards findings the project accepts, each with its reason (docs/adr/1129): bound to
    /// the finding, the standard's source and revision and what the drawing had; a change of either lapses it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub standard_exceptions: Vec<crate::StandardException>,
    /// Review notes bound to objects, a sheet or a view, kept apart from the design (docs/adr/1000 §2): never drawn,
    /// plotted or measured. Numbered; their stamps say which state of an object each was written for.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review_notes: Vec<crate::ReviewNote>,
    /// What the drawing's elevations are (docs/adr/0519 §1): ellipsoidal or orthometric heights, the vertical system
    /// and the geoid model; absent: not said, and no command takes them for either.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub heights: Option<crate::HeightReference>,
    /// The coordinates' epoch (decimal year, docs/adr/0519 §1): when a dynamic system's coordinates hold; absent: not
    /// said. Only a project with a coordinate system has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "year")))]
    pub coordinate_epoch: Option<f64>,
    /// The project's working elevation (Çalışma kotu, docs/adr/9407 §4): the Z a vertex without one takes when a
    /// command joins it with vertices that have one and is told to (`mixedDimensions: work`); absent: 0. In the
    /// drawing's unit (the document's extension `kentos.working-elevation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub working_elevation: Option<f64>,
    /// The layer each annotation tool draws on (usage review UR-003); absent: the active layer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_layers: Vec<crate::ToolLayer>,
    /// The project's named pens (Kalem kalınlıkları, usage review G30-27, docs/adr/9369); absent: none (the document's
    /// extension `kentos.pens`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pens: Vec<crate::Pen>,
}

/// What is wrong with a working elevation (docs/adr/9407 §4), or none: any finite number is one.
pub fn working_elevation_problem(z: f64) -> Option<&'static str> {
    (!z.is_finite()).then_some("çalışma kotu sonlu bir sayı olmalı")
}

impl ProjectSettings {
    /// The share of its own pen a plan at 1:`scale` draws an object with (docs/adr/8013): the project's Mimari line
    /// groups, else 1.
    pub fn pens_at(&self, scale: f64) -> f64 {
        self.arch.as_ref().map_or(1.0, |a| a.pens_at(scale))
    }

    /// The plan's cut height, metres (docs/adr/8012): the project's Mimari setting, else [`crate::PLAN_CUT_HEIGHT`].
    pub fn plan_cut(&self) -> f64 {
        self.arch
            .as_ref()
            .map_or(crate::PLAN_CUT_HEIGHT, crate::ArchSettings::plan_cut)
    }

    /// The project's type; none while it is not asked: no value, or the
    /// former Hibrit mode's (docs/adr/0165 §1).
    pub fn project_type(&self) -> Option<Workspace> {
        self.workspace.filter(|w| *w != Workspace::LegacyHybrid)
    }

    /// What a CAD project is drawn for; none for any other project and while it is not asked.
    pub fn cad_work(&self) -> Option<CadWork> {
        self.cad_work
            .filter(|_| self.project_type() == Some(Workspace::Cad))
    }

    /// Whether any shown layer's objects are selected, or only the active layer's (docs/adr/0622 §5): the project's
    /// choice, else on.
    pub fn auto_select(&self) -> bool {
        self.auto_select.unwrap_or(true)
    }

    /// The Z a vertex without one takes when a command is told to give it the working elevation (docs/adr/9407 §4):
    /// the project's, else 0.
    pub fn working_elevation(&self) -> f64 {
        self.working_elevation.unwrap_or(0.0)
    }

    /// The project's annotation heights (docs/adr/0205 §1): its own, every
    /// kind not given at its default.
    pub fn annotation_heights(&self) -> crate::AnnotationHeights {
        self.annotation.clone().unwrap_or_default()
    }

    /// A kind of annotation's height on paper, mm (docs/adr/0205 §1).
    pub fn annotation_mm(&self, kind: crate::AnnotationKind) -> f64 {
        self.annotation
            .as_ref()
            .map_or_else(|| kind.default_mm(), |a| a.mm(kind))
    }

    /// A kind of annotation's height in the drawing at the plot scale, metres.
    pub fn annotation_height(&self, kind: crate::AnnotationKind) -> f64 {
        crate::paper_height(self.annotation_mm(kind), self.plot_scale)
    }

    /// The named views as sheets' maps draw them: each recipe following a template resolved by it (docs/adr/0783 §2).
    /// A recipe naming a combination of design options (docs/adr/0808) shows its choices for the sets it does not
    /// choose itself; the combination's id is left out.
    pub fn drawn_views(&self) -> Vec<crate::NamedView> {
        let mut views = crate::resolved_named_views(&self.named_views, &self.view_templates);
        let arch = self.arch.as_ref();
        for v in &mut views {
            let Some(r) = v.recipe.as_mut() else { continue };
            let Some(id) = r.combo.take() else { continue };
            let Some(combo) = arch.and_then(|a| a.option_combos.iter().find(|c| c.id == id)) else {
                continue;
            };
            for c in &combo.choices {
                if !r.options.iter().any(|o| o.set == c.set) {
                    r.options.push(c.clone());
                }
            }
        }
        views
    }

    /// Whether the project has a coordinate system: the registry's, or its
    /// own definition (docs/adr/0168 §1).
    pub fn has_system(&self) -> bool {
        self.srid != 0 || self.custom_crs.is_some()
    }

    /// The unit lengths are typed and read in: a project without a
    /// coordinate system has its own, any other metres (docs/adr/0165 §2).
    pub fn unit(&self) -> DrawingUnit {
        if self.has_system() {
            DrawingUnit::M
        } else {
            self.drawing_unit.unwrap_or_default()
        }
    }

    /// The second coordinate system's SRID, when the project may have one: a
    /// system other than its own, and the project has one (docs/adr/0167 §1).
    pub fn second(&self) -> Option<u32> {
        self.second_srid
            .filter(|s| *s != 0 && *s != self.srid && self.has_system())
    }

    /// The settings as a project keeps them (docs/adr/0167 §1, 0168 §1–§3):
    /// its own definition only without an EPSG code and where its rules
    /// hold, a second system only where it may be (an EPSG code before a
    /// definition), a unit only without a system, the datum choices only
    /// when they all hold, the layer states that hold (docs/adr/0177 §4), the
    /// annotation heights that hold and are not their kind's default
    /// (docs/adr/0205 §1), a work only in a CAD project.
    pub fn sanitized(mut self) -> Self {
        // A work is a CAD project's.
        self.cad_work = self.cad_work();
        if self.srid != 0
            || self
                .custom_crs
                .as_ref()
                .is_some_and(|d| d.problem().is_some())
        {
            self.custom_crs = None;
        }
        self.second_srid = self.second();
        if self.second_srid.is_some()
            || !self.has_system()
            || self
                .second_custom_crs
                .as_ref()
                .is_some_and(|d| d.problem().is_some())
        {
            self.second_custom_crs = None;
        }
        if self.custom_crs.is_some() {
            self.drawing_unit = None;
        }
        if choices_problem(&self.datum_transforms).is_some() {
            self.datum_transforms.clear();
        }
        self.layer_states = sanitized_layer_states(std::mem::take(&mut self.layer_states));
        self.text_styles = crate::sanitized_text_styles(std::mem::take(&mut self.text_styles));
        self.dimension_styles =
            crate::sanitized_dimension_styles(std::mem::take(&mut self.dimension_styles));
        self.annotation = self
            .annotation
            .and_then(crate::AnnotationHeights::sanitized);
        self.variables = crate::sanitized_variables(std::mem::take(&mut self.variables));
        // A UCS the readers would refuse is the world's; named ones that do not hold are left out (docs/adr/0261 §1).
        if self
            .ucs
            .as_ref()
            .is_some_and(|u| crate::ucs_problem(Some(u), &[]).is_some())
        {
            self.ucs = None;
        }
        self.named_ucs = crate::sanitized_named_ucs(std::mem::take(&mut self.named_ucs));
        self.named_views = crate::sanitized_named_views(std::mem::take(&mut self.named_views));
        self.view_templates =
            crate::sanitized_view_templates(std::mem::take(&mut self.view_templates));
        // A view following a template the project does not keep draws on its own (docs/adr/0783 §2).
        for v in &mut self.named_views {
            if let Some(r) = v.recipe.as_mut()
                && r.template
                    .as_ref()
                    .is_some_and(|id| !self.view_templates.iter().any(|t| &t.id == id))
            {
                r.template = None;
                if r.is_empty() {
                    v.recipe = None;
                }
            }
        }
        self.xref_paths = crate::sanitized_xref_paths(std::mem::take(&mut self.xref_paths));
        // Heights and an epoch that hold; ellipsoidal heights and an epoch only with a system (docs/adr/0519 §1).
        if self.heights.as_ref().is_some_and(|h| {
            h.problem().is_some()
                || h.kind == crate::HeightKind::Unknown
                || (h.kind == crate::HeightKind::Ellipsoidal && !self.has_system())
        }) {
            self.heights = None;
        }
        if self
            .coordinate_epoch
            .is_some_and(|e| crate::epoch_problem(e).is_some() || !self.has_system())
        {
            self.coordinate_epoch = None;
        }
        // A feet-and-inches style is an inch or foot drawing's; decimal is no setting (docs/adr/0262 §2).
        if self.length_style == Some(LengthStyle::Decimal) || !self.unit().imperial() {
            self.length_style = None;
        }
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Bounds {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// The project's own style library (opaque items in v1, see `style`).
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ProjectStyles {
    pub items: Vec<serde_json::Value>,
    pub categories: Vec<serde_json::Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DocumentSnapshotV1 {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub settings: ProjectSettings,
    /// Local anchor near the data (the GPU works relative to it).
    pub origin: Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_view: Option<Bounds>,
    pub layers: Vec<LayerNode>,
    pub active_layer: String,
    pub entities: Vec<Entity>,
    pub styles: ProjectStyles,
    /// Block definitions (docs/adr/0144); none in a drawing without blocks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<crate::entity::BlockDefinition>,
}

/// Where a drawing kept as v2 was migrated from: the v1 file it was opened
/// from (docs/adr/0014). A v2 file keeps it in
/// every later save; it says where the objects' derived ids came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct MigrationSource {
    /// `kentos.document`.
    pub format: String,
    /// 1: the only migration there is.
    pub version: u32,
    /// sha256 of the v1 file's canonical text, 64 lowercase hexadecimal
    /// digits: the namespace of the derived ids comes from it (`V1Identities`).
    pub source_sha256: String,
}

impl MigrationSource {
    /// A v1 `.kcad` whose canonical text has this sha256 (64 lowercase hexadecimal digits).
    pub fn v1(source_sha256: String) -> Self {
        Self {
            format: DOCUMENT_FORMAT.to_owned(),
            version: DOCUMENT_VERSION,
            source_sha256,
        }
    }
}

/// A whole drawing as a binary `.kcad` v2 holds it (docs/specs/kcad-v2.md):
/// what v1 holds, every object's persistent id, the project's id and, for a
/// drawing migrated from v1, where it came from. This is its JSON form; the file itself is
/// written and read by `kentos-kcad`.
///
/// The objects' `id`s are the open document's slots: a v2 file does not write
/// them, and a reader numbers the objects 1, 2, 3 … in file order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DocumentSnapshotV2 {
    pub format: String,
    pub version: u32,
    pub name: String,
    pub settings: ProjectSettings,
    /// Local anchor near the data (the GPU works relative to it).
    pub origin: Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home_view: Option<Bounds>,
    pub layers: Vec<LayerNode>,
    pub active_layer: String,
    /// The objects in document order (drawing order).
    pub entities: Vec<Entity>,
    /// Each object's persistent id, in the order of `entities`.
    pub uids: Vec<EntityId>,
    pub styles: ProjectStyles,
    /// Block definitions (docs/adr/0144); none in a drawing without blocks.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<crate::entity::BlockDefinition>,
    /// The project's persistent id, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<ProjectId>,
    /// The v1 file a migrated drawing came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrated_from: Option<MigrationSource>,
    /// The project's sheet book and its pictures (docs/adr/0251); none in a
    /// project without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheets: Option<crate::sheets::ProjectSheets>,
    /// The associative arrays (docs/adr/0300), in the order they were made; none when the drawing has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arrays: Vec<crate::assoc_array::AssocArray>,
    /// Persistent architectural dimension recipes and their ordinary member identities.
    /// Absent/empty keeps the previous document encoding unchanged.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimension_sets: Vec<crate::dimension_set::DimensionSet>,
    /// The kitchen runs (docs/adr/0727 §5), in the order they were made; none when the drawing has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub casework: Vec<crate::casework::CaseworkRecord>,
    /// The geometric and dimensional constraints and the parameter table (docs/adr/0334); none when the drawing
    /// has none.
    #[serde(
        default,
        skip_serializing_if = "crate::constraints::ConstraintSet::is_empty"
    )]
    pub constraints: crate::constraints::ConstraintSet,
    /// The requests the drawing executed (docs/adr/0253 §6), oldest first,
    /// the last `REQUEST_LEDGER`; none when it executed none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requests: Vec<crate::command_call::RequestRecord>,
}

/// The two fields a reader checks before the rest; every other field is skipped unread.
#[derive(Default, Deserialize)]
struct Head {
    #[serde(default)]
    format: Option<serde_json::Value>,
    #[serde(default)]
    version: Option<serde_json::Value>,
}

impl DocumentSnapshotV1 {
    /// Reads a snapshot, refusing other formats and versions instead of guessing.
    /// A leading byte order mark is skipped, as a browser skips it when it
    /// decodes the file. The format and version are read first without building
    /// the rest; the drawing is then read once, straight into the typed
    /// contract (a large file never becomes a `serde_json::Value` tree).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let head = match serde_json::from_str::<Head>(text) {
            Ok(head) => head,
            Err(e) if e.is_syntax() || e.is_eof() => return Err(format!("JSON değil: {e}")),
            // Not an object, or its format or version is not plain JSON: the checks below say so.
            Err(_) => Head::default(),
        };
        if head.format.as_ref().and_then(|f| f.as_str()) != Some(DOCUMENT_FORMAT) {
            return Err("KentOS çizim dosyası değil (format ≠ kentos.document).".into());
        }
        match head.version.as_ref().and_then(|v| v.as_u64()) {
            Some(v) if v == u64::from(DOCUMENT_VERSION) => {}
            Some(v) => {
                return Err(format!(
                    "Çizim dosyası sürümü {v} bu uygulamada okunamıyor (desteklenen: {DOCUMENT_VERSION})."
                ));
            }
            None => return Err("Çizim dosyasında sürüm yok.".into()),
        }
        serde_json::from_str(text).map_err(|e| format!("Çizim dosyası bozuk: {e}"))
    }
}
