//! Inserts, block definitions, their elements, publications and attribute definitions (entity.rs re-exports it).

use super::*;

/// A block placed in the drawing (docs/adr/0144): its definition drawn
/// moved from the definition's base point to `p`, mirrored in the
/// definition's x axis when `mirror`, then scaled and turned about `p`. The
/// transform is a similarity, shapes keeping their kind, unless the insert
/// has a y factor of its own (docs/adr/0315 §3): then an affine, a circle
/// becoming the exact ellipse of its image. The insert's own attributes
/// carry the values of the definition's attribute definitions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct InsertEntity {
    #[serde(flatten)]
    pub base: EntityBase,
    /// The definition's id.
    pub block: crate::identity::BlockId,
    /// Where the definition's base point goes.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub p: Vec2,
    /// Positive and finite; 1 is the definition's size. With `yScale`, the factor along the definition's x axis.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub scale: f64,
    /// The factor along the definition's y axis when it is not `scale` (docs/adr/0315 §3), positive and finite;
    /// absent: `scale`. A negative factor of a DXF is a mirror and a turn here.
    #[serde(default, rename = "yScale", skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub y_scale: Option<f64>,
    /// Radians, counter-clockwise from east.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "rad")))]
    pub rotation: f64,
    /// Mirrored in the definition's x axis, before the turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mirror: bool,
    /// Its plane's Z (docs/adr/9407 decision 18): the level its points lie at; absent: an XY object.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "elevation")))]
    pub z: Option<f64>,
    /// Where this insert shows a movable attribute (docs/adr/0317 §1): its tag's text at this point of the
    /// definition's coordinates rather than the definition's. Only a movable attribute's tag; absent: every text where
    /// the definition puts it.
    #[serde(
        default,
        rename = "attributePlaces",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub attribute_places: BTreeMap<String, Vec2>,
    /// How this insert writes an attribute where that is not its definition's (docs/adr/9510), by tag; absent: every
    /// text as the definition writes it.
    #[serde(
        default,
        rename = "attributeLooks",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub attribute_looks: BTreeMap<String, AttributeLook>,
    /// Its dynamic block's parameter values that differ from their defaults (docs/adr/0318 §3), by parameter name;
    /// a lookup's is not kept (its row's values are).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub parameters: BTreeMap<String, crate::block_dynamic::ParamValue>,
    /// Its clipping boundary (docs/adr/0351 §1): only the part of its content inside (or outside) the boundary is
    /// drawn, picked and snapped to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clipping: Option<crate::InsertClip>,
    /// Its level and phase (docs/adr/0733 §1): a fixture's (furniture, a sanitary fixture, a kitchen module), as a
    /// level view, a sheet's map and a phase view read them; absent: on no level, shown on every one.
    #[serde(default, skip_serializing_if = "crate::ArchInfo::is_empty")]
    pub arch: crate::Lean<crate::ArchInfo>,
    /// Its scales (Ölçekli, docs/adr/9385): an insert sized on paper keeps its paper size at every scale it takes part
    /// in; when the drawing's scale changes its own size follows (`rebase_annotative`). Absent: one size at every scale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub annotative: Option<Box<crate::Annotative>>,
}

/// A block definition (docs/adr/0144): objects drawn once, placed many
/// times. Its objects' ids are local to it, once each and kept by every edit
/// of it, so a reference to a piece follows it (docs/adr/0315 §1). An object
/// on the block's layer (`""`, the DXF's layer 0) is drawn on its insert's
/// layer; one on a layer of its own shows only while that layer does
/// (docs/adr/0315 §2). A part of its look it has is its own, a `byLayer` part
/// its layer's (its insert's layer on the block's layer), any other part its
/// insert's (BYBLOCK).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct BlockDefinition {
    pub id: crate::identity::BlockId,
    /// Unique in the drawing, Turkish case folded.
    pub name: String,
    /// The point placed at an insert's `p`, in the definition's coordinates.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub base: Vec2,
    pub entities: Vec<Entity>,
    /// The texts an insert shows from its attributes (ATTDEF).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub attributes: Vec<AttributeDefinition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The unit it was drawn in (docs/adr/0315 §4): a unit, its geometry being metres as the drawing's (an insert
    /// keeps its size anywhere); `unitless`, its numbers being drawing units (an insert is scaled by the drawing's
    /// unit). Absent: a real-size block of an unknown unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<BlockUnits>,
    /// Its library card (docs/adr/0317 §4): category, tags and version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<BlockCard>,
    /// Its parameters and actions (docs/adr/0318): one definition at many sizes and looks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dynamic: Option<crate::block_dynamic::DynamicBlock>,
    /// An external reference's source (docs/adr/0348 §1): its objects are that drawing's as last loaded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xref: Option<crate::xref::XrefSource>,
}

impl BlockDefinition {
    /// The effective value of a defined attribute on an insert. A constant always belongs to the
    /// definition; otherwise the insert's value takes precedence over the definition's default.
    /// `None` means this tag is not defined by the block (it may be an insert datum instead).
    pub fn attribute_value<'a>(&'a self, insert: &'a InsertEntity, tag: &str) -> Option<&'a str> {
        let definition = self
            .attributes
            .iter()
            .find(|attribute| attribute.tag == tag)?;
        if definition.options.constant {
            return Some(definition.value.as_deref().unwrap_or(""));
        }
        Some(
            insert
                .base
                .attrs
                .get(tag)
                .map(String::as_str)
                .or(definition.value.as_deref())
                .unwrap_or(""),
        )
    }
}

/// A block's library card (docs/adr/0317 §4): what the Bloklar panel's cards and search show beside its name, its
/// description, its size and its attributes.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct BlockCard {
    /// Stable library identity, independent of the drawing's local edit counter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publication: Option<BlockPublication>,
    /// A path of categories by `/` (`Mimari/Kapılar`); absent: none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Words it is found by, each once, Turkish case folded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// How many times its definition has changed since it was made: 1 when made; each change of its objects, base,
    /// attributes or unit adds one.
    #[cfg_attr(feature = "schema", schemars(range(min = 1)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "version")))]
    pub version: u32,
    /// What it is as a building element (docs/adr/8070 §5): its class, its type and its body. Absent: no building
    /// element (a mark, a title block, a symbol), which the building's model does not hold.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<BlockElement>,
}

/// A block as a building element (docs/adr/8070 §5; EK-5 Tablo 5.1, EK-6 Tablo 6.35, 6.53, 6.64): its class and type,
/// and its body: the block's drawn outline in plan from its underside, `elevation` over its floor, `height` up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockElement {
    pub class: BlockElementClass,
    /// Its type as IFC 4.3 spells it (`TABLE`, `WASHHANDBASIN`, `ELEVATOR`; [`BlockElementClass::types`]);
    /// `USERDEFINED` takes the block's name as its object type. Absent: none, which EK-6 counts as missing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub predefined: Option<String>,
    /// Its body's height, metres; absent: no body, its outline in plan only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub height: Option<f64>,
    /// Its underside over its floor, metres (a wall unit's, a wall-hung basin's); absent: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub elevation: Option<f64>,
}

/// A block's building element class (EK-5 Tablo 5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum BlockElementClass {
    /// Mobilya (`IfcFurniture`, MBL): a table, a chair, a bed, a wardrobe, a kitchen unit.
    Furniture,
    /// Sıhhi tesisat ucu (`IfcSanitaryTerminal`, STT): a basin, a toilet, a shower, a bath, a sink.
    SanitaryTerminal,
    /// Taşıma elemanı (`IfcTransportElement`, TSM): a lift.
    TransportElement,
    /// Elektrikli cihaz (IfcElectricAppliance, ECZ), EK-6 Tablo 6.29.
    ElectricAppliance,
}

impl BlockElementClass {
    pub const ALL: [BlockElementClass; 4] = [
        BlockElementClass::Furniture,
        BlockElementClass::SanitaryTerminal,
        BlockElementClass::TransportElement,
        BlockElementClass::ElectricAppliance,
    ];

    /// Its name in Turkish.
    pub fn label(self) -> &'static str {
        match self {
            BlockElementClass::Furniture => "Mobilya",
            BlockElementClass::SanitaryTerminal => "Sıhhi tesisat ucu",
            BlockElementClass::TransportElement => "Taşıma elemanı",
            BlockElementClass::ElectricAppliance => "Elektrikli cihaz",
        }
    }

    /// Its wire name.
    pub fn name(self) -> &'static str {
        match self {
            BlockElementClass::Furniture => "furniture",
            BlockElementClass::SanitaryTerminal => "sanitaryTerminal",
            BlockElementClass::TransportElement => "transportElement",
            BlockElementClass::ElectricAppliance => "electricAppliance",
        }
    }

    /// Its class's IFC 4.3 types (IFC4X3_ADD2; EK-6's lists, spelt as the schema spells them), `USERDEFINED` last;
    /// `NOTDEFINED` is no type.
    pub fn types(self) -> &'static [&'static str] {
        match self {
            BlockElementClass::Furniture => &[
                "BED",
                "CHAIR",
                "DESK",
                "FILECABINET",
                "SHELF",
                "SOFA",
                "TABLE",
                "TECHNICALCABINET",
                "USERDEFINED",
            ],
            BlockElementClass::SanitaryTerminal => &[
                "BATH",
                "BIDET",
                "CISTERN",
                "SANITARYFOUNTAIN",
                "SHOWER",
                "SINK",
                "TOILETPAN",
                "URINAL",
                "WASHHANDBASIN",
                "WCSEAT",
                "USERDEFINED",
            ],
            BlockElementClass::ElectricAppliance => &[
                "DISHWASHER",
                "ELECTRICCOOKER",
                "FREESTANDINGELECTRICHEATER",
                "FREESTANDINGFAN",
                "FREESTANDINGWATERCOOLER",
                "FREESTANDINGWATERHEATER",
                "FREEZER",
                "FRIDGE_FREEZER",
                "HANDDRYER",
                "KITCHENMACHINE",
                "MICROWAVE",
                "PHOTOCOPIER",
                "REFRIGERATOR",
                "TUMBLEDRYER",
                "VENDINGMACHINE",
                "WASHINGMACHINE",
                "USERDEFINED",
            ],
            BlockElementClass::TransportElement => &[
                "CRANEWAY",
                "ELEVATOR",
                "ESCALATOR",
                "HAULINGGEAR",
                "LIFTINGGEAR",
                "MOVINGWALKWAY",
                "USERDEFINED",
            ],
        }
    }
}

impl BlockElement {
    /// The largest height or elevation, metres.
    pub const MAX: f64 = 20.0;

    /// What is wrong with it, or none: its type one of its class's, its height above 0, its elevation not below 0,
    /// each at most [`BlockElement::MAX`].
    pub fn problem(&self) -> Option<String> {
        if let Some(t) = &self.predefined
            && !self.class.types().contains(&t.as_str())
        {
            return Some(format!(
                "“{t}” {} tiplerinden biri değil ({}).",
                self.class.label().to_lowercase(),
                self.class.types().join(", ")
            ));
        }
        if let Some(h) = self.height
            && !(h.is_finite() && h > 0.0 && h <= Self::MAX)
        {
            return Some(format!(
                "gövdenin yüksekliği {h}; sıfırdan büyük, en çok {} m olmalı.",
                Self::MAX
            ));
        }
        if let Some(z) = self.elevation
            && !(z.is_finite() && (0.0..=Self::MAX).contains(&z))
        {
            return Some(format!(
                "gövdenin alt kotu {z}; 0 ile {} m arasında olmalı.",
                Self::MAX
            ));
        }
        None
    }
}

/// The publisher-assigned identity of a 2D component type and its release.
/// This is metadata, not a signature or permission to update a drawing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlockPublication {
    pub family_id: crate::BlockId,
    /// Stable across release and display-name changes, independent of the drawing's block id.
    pub type_id: crate::BlockId,
    #[cfg_attr(feature = "schema", schemars(length(min = 1, max = 128)))]
    pub type_name: String,
    #[cfg_attr(feature = "schema", schemars(range(min = 1)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "version")))]
    pub release: u32,
}

/// The unit a block was drawn in (docs/adr/0315 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum BlockUnits {
    Mm,
    Cm,
    M,
    In,
    Ft,
    /// Its numbers are the drawing's units: a 1 is a millimetre in a millimetre drawing, a metre in a metre one.
    Unitless,
}

impl BlockUnits {
    /// The drawing unit it is; none when unitless.
    pub fn unit(self) -> Option<crate::DrawingUnit> {
        use crate::DrawingUnit as U;
        match self {
            Self::Mm => Some(U::Mm),
            Self::Cm => Some(U::Cm),
            Self::M => Some(U::M),
            Self::In => Some(U::In),
            Self::Ft => Some(U::Ft),
            Self::Unitless => None,
        }
    }

    /// A drawing unit as a block's.
    pub fn of(u: crate::DrawingUnit) -> Self {
        use crate::DrawingUnit as U;
        match u {
            U::Mm => Self::Mm,
            U::Cm => Self::Cm,
            U::M => Self::M,
            U::In => Self::In,
            U::Ft => Self::Ft,
        }
    }

    /// Its Turkish word: `mm`, `cm`, `m`, `in`, `ft` or `birimsiz`.
    pub fn word(self) -> &'static str {
        self.unit().map_or("birimsiz", |u| u.mark())
    }
}

/// One attribute an insert shows as text (docs/adr/0144 §7): the insert's
/// attribute `tag`, else `value`, written at `p` in the definition's
/// coordinates, moved with the insert.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttributeDefinition {
    pub tag: String,
    /// What Blok ekle asks for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// The default value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub p: Vec2,
    /// Metres, in the definition's size.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub height: f64,
    /// Degrees, counter-clockwise from east, as a text's.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub rotation: f64,
    /// Where `p` is on the text, as a text's (docs/adr/0145).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<TextAlign>,
    /// The letters' width times this, as a text's (docs/adr/0145).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 100.0)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub width_factor: Option<f64>,
    /// Its options (docs/adr/0317 §1), each absent when off.
    #[serde(flatten)]
    pub options: AttributeOptions,
}

/// An attribute definition's options (docs/adr/0317 §1).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AttributeOptions {
    /// Not drawn: its value is kept, listed and scheduled (DXF 70 bit 1).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub invisible: bool,
    /// Its value is the definition's `value` in every insert; an insert holds none of its own (bit 2).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub constant: bool,
    /// Blok ekle asks for it twice, the two the same (bit 4).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub verify: bool,
    /// Blok ekle takes its default without asking (bit 8).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub preset: bool,
    /// An insert may move its text (`attributePlaces`); off: locked where the definition puts it (bit 16 set).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub movable: bool,
    /// Its value may hold line breaks, each a line; wrapped to `boxWidth` when given (an MTEXT attribute).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multiline: bool,
    /// A multiline attribute's box width, metres in the definition's size.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub box_width: Option<f64>,
    /// A field (docs/adr/0317 §1): a template whose `{ifade}` parts are filled for each insert (its attributes, its
    /// place, the project's `@` values); the commands that place, sync and update fields write it as the value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

/// How one insert writes one of its attributes where that is not the definition's (docs/adr/9510): each part absent
/// where it is the definition's, never all of them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttributeLook {
    /// Its text options, all of them together.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<AttributeText>,
    /// Its colour (`#rrggbb`, or `ink`: black on paper, white on a dark screen); absent: the insert's, then its layer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Its line weight; absent: the insert's, then its layer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 2.11)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub line_weight: Option<f64>,
}

/// An attribute's text options in its definition's coordinates and size, as an [`AttributeDefinition`]'s.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttributeText {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub height: f64,
    /// Degrees, counter-clockwise from east.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub rotation: f64,
    /// Which point of the text its place is, as a text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub align: Option<TextAlign>,
    /// The letters' width times this, as a text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 100.0)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub width_factor: Option<f64>,
}

impl AttributeText {
    /// The text options the definition gives.
    pub fn of(a: &AttributeDefinition) -> Self {
        Self {
            height: a.height,
            rotation: a.rotation,
            align: a.align,
            width_factor: a.width_factor,
        }
    }
}

impl AttributeLook {
    /// Whether it says nothing of its own: such a look is not kept.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// What is wrong with it: the field and the words; none when it can be kept.
    pub fn problem(&self) -> Option<(&'static str, String)> {
        if let Some(t) = &self.text {
            if !(t.height.is_finite() && t.height > 0.0) {
                return Some((
                    "text.height",
                    "Özniteliğin yazı yüksekliği sıfırdan büyük olmalı.".to_owned(),
                ));
            }
            if !t.rotation.is_finite() {
                return Some((
                    "text.rotation",
                    "Özniteliğin yazı açısı sonlu bir sayı olmalı.".to_owned(),
                ));
            }
            if t.width_factor
                .is_some_and(|w| !(w.is_finite() && w > 0.0 && w <= 100.0))
            {
                return Some((
                    "text.widthFactor",
                    "Özniteliğin genişlik çarpanı 0 ile 100 arasında olmalı.".to_owned(),
                ));
            }
        }
        if let Some(c) = &self.color
            && c != "ink"
            && !(c.len() == 7
                && c.starts_with('#')
                && c.bytes().skip(1).all(|b| b.is_ascii_hexdigit()))
        {
            return Some((
                "color",
                format!(
                    "Renk “{c}” okunamadı; #rrggbb biçiminde ya da ana mürekkep için ink verin."
                ),
            ));
        }
        if self
            .line_weight
            .is_some_and(|w| !(w.is_finite() && (0.0..=2.11).contains(&w)))
        {
            return Some((
                "lineWeight",
                "Çizgi kalınlığı 0 ile 2,11 mm arasında olmalı.".to_owned(),
            ));
        }
        None
    }
}

/// The deepest nesting of blocks: a definition holding inserts of
/// definitions holding inserts, and so on (docs/adr/0144).
pub const MAX_BLOCK_DEPTH: usize = 16;
