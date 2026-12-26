//! The layer tree and its simple look (`LayerNode`, `LayerStyle`).

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LineType {
    Continuous,
    Dashed,
    Dashdot,
    Dotted,
}

impl LineType {
    /// Every line type, in the contract's order.
    pub const ALL: [LineType; 4] = [
        LineType::Continuous,
        LineType::Dashed,
        LineType::Dashdot,
        LineType::Dotted,
    ];

    /// Its name in the contract and the file (`dashdot`).
    pub fn name(self) -> &'static str {
        match self {
            LineType::Continuous => "continuous",
            LineType::Dashed => "dashed",
            LineType::Dashdot => "dashdot",
            LineType::Dotted => "dotted",
        }
    }

    /// The line type of a name; none for any other.
    pub fn from_name(name: &str) -> Option<LineType> {
        Self::ALL.into_iter().find(|t| t.name() == name)
    }

    /// Its name as the interface says it.
    pub fn label(self) -> &'static str {
        match self {
            LineType::Continuous => "Sürekli",
            LineType::Dashed => "Kesikli",
            LineType::Dashdot => "Noktalı kesik",
            LineType::Dotted => "Noktalı",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum PointSymbol {
    Ring,
    Cross,
    Triangle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct PointStyle {
    pub symbol: PointSymbol,
    /// Diameter in CSS px.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "px")))]
    pub size: f64,
}

/// A layer's look: colour, line type, line weight, fill and point symbol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LayerStyle {
    /// Hex colour or a theme token (fg, fg-dim, ink, paper).
    pub color: String,
    /// Its built-in line type; with a `pattern`, the one nearest to it (what a reader without patterns draws).
    pub line_type: LineType,
    /// A project line type by its name (docs/adr/0313 §1; `pattern` is a hatch's); absent: `line_type`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line_pattern: Option<String>,
    /// Plot line weight in mm.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub line_weight: f64,
    /// Varsayılan (docs/adr/9507 §5): the weight is the drawing's default, not one of its own; `line_weight` is then
    /// `DEFAULT_LINE_WEIGHT`, what it is drawn with. Only `true` is written.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub line_weight_default: bool,
    /// How transparent the layer's objects are, above 0 to 0.9 (docs/adr/9507 §7); absent: not at all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 0.9)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub transparency: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fill: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point: Option<PointStyle>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick_interior: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LayerNodeType {
    Group,
    Layer,
}

/// What a layer holds (docs/adr/0622 §5): a layer of points, lines, areas or annotation; absent,
/// any kind (Karışık, a CAD layer). A typed layer takes only the objects of its kind: a write that would put another
/// kind on it is refused (`layer_geometry_mismatch`) and the tools that draw another kind are off while it is active.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LayerGeometry {
    Point,
    Line,
    Area,
    Annotation,
}

/// The layer every drawing has (docs/adr/9507 §14): its name, and its id in every drawing.
pub const LAYER_ZERO: &str = "0";
/// The layer dimensions' defining points lie on: never printed, never removed (docs/adr/9507 §14).
pub const DEFPOINTS_LAYER: &str = "Defpoints";

/// The longest description of a layer, letters.
pub const MAX_LAYER_DESCRIPTION: usize = 255;

/// What is wrong with a layer's description, when anything is: it is one trimmed line, not empty.
pub fn layer_description_problem(text: &str) -> Option<String> {
    if text.trim() != text || text.is_empty() {
        return Some("katmanın açıklaması boş olmaz; başında ve sonunda boşluk olmaz".to_owned());
    }
    if text.chars().any(char::is_control) {
        return Some("katmanın açıklaması tek satırdır".to_owned());
    }
    let long = text.chars().count();
    (long > MAX_LAYER_DESCRIPTION)
        .then(|| format!("katmanın açıklaması en çok {MAX_LAYER_DESCRIPTION} harf olur; bu {long}"))
}

impl LayerStyle {
    /// Whether its weight is the drawing's default (docs/adr/9507 §5): the mark holds only at the default's value.
    pub fn default_weight(&self) -> bool {
        self.line_weight_default && self.line_weight == crate::line_weights::DEFAULT_LINE_WEIGHT
    }
}

/// What is wrong with a layer style's weight and transparency (docs/adr/9507 §5, §7), when anything is.
pub fn layer_style_problem(style: &LayerStyle) -> Option<String> {
    if style.line_weight_default && style.line_weight != crate::line_weights::DEFAULT_LINE_WEIGHT {
        return Some("varsayılan kalınlık 0,25 mm yazılır".to_owned());
    }
    style
        .transparency
        .filter(|t| !(*t > 0.0 && *t <= crate::MAX_TRANSPARENCY))
        .map(|t| format!("katmanın saydamlığı 0'dan büyük, en çok 0,9 olur; {t} yazılmış"))
}

/// The layer types in the order the menus list them.
pub const LAYER_GEOMETRIES: [LayerGeometry; 4] = [
    LayerGeometry::Point,
    LayerGeometry::Line,
    LayerGeometry::Area,
    LayerGeometry::Annotation,
];

impl LayerGeometry {
    /// Whether an object of `kind` (`Entity::kind`) may be on a layer of this type: a point layer's points; a
    /// line layer's lines, polylines, arcs, curves, circles and ellipses; an area layer's areas, circles and
    /// ellipses (closed curves are both); an annotation layer's texts, dimensions, leaders, tables, tags, hatches,
    /// block inserts, pictures and view marks.
    pub fn admits(self, kind: &str) -> bool {
        match self {
            LayerGeometry::Point => kind == "point",
            LayerGeometry::Line => matches!(
                kind,
                "line" | "polyline" | "arc" | "spline" | "nurbs" | "circle" | "ellipse"
            ),
            LayerGeometry::Area => matches!(kind, "polygon" | "circle" | "ellipse"),
            LayerGeometry::Annotation => matches!(
                kind,
                "text"
                    | "dimension"
                    | "leader"
                    | "table"
                    | "tag"
                    | "hatch"
                    | "insert"
                    | "image"
                    | "viewmark"
            ),
        }
    }

    /// Its name in the interface: Nokta, Çizgi, Alan, Açıklama.
    pub fn label(self) -> &'static str {
        match self {
            LayerGeometry::Point => "Nokta",
            LayerGeometry::Line => "Çizgi",
            LayerGeometry::Area => "Alan",
            LayerGeometry::Annotation => "Açıklama",
        }
    }

    /// Its name in a sentence: “nokta katmanı”.
    pub fn layer_words(self) -> &'static str {
        match self {
            LayerGeometry::Point => "nokta katmanı",
            LayerGeometry::Line => "çizgi katmanı",
            LayerGeometry::Area => "alan katmanı",
            LayerGeometry::Annotation => "açıklama katmanı",
        }
    }
}

/// An object kind as a sentence says it: “alan”, “çizgi”, “yazı”.
pub fn kind_words(kind: &str) -> &'static str {
    match kind {
        "point" => "nokta",
        "line" => "çizgi",
        "polyline" => "çoklu çizgi",
        "arc" => "yay",
        "spline" | "nurbs" => "eğri",
        "circle" => "daire",
        "ellipse" => "elips",
        "polygon" => "alan",
        "text" => "yazı",
        "dimension" => "ölçü",
        "leader" => "kılavuz",
        "table" => "tablo",
        "tag" => "etiket",
        "hatch" => "tarama",
        "insert" => "blok",
        "image" => "resim",
        "viewmark" => "görünüm işareti",
        _ => "nesne",
    }
}

/// A node of the layer tree: a group or a layer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LayerNode {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: LayerNodeType,
    pub visible: bool,
    pub locked: bool,
    pub expanded: bool,
    pub style: LayerStyle,
    pub children: Vec<LayerNode>,
    /// A layer's own snapping (docs/adr/0163 §4): off, or only some kinds;
    /// absent, the general kinds. Only a layer has it, never a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snap: Option<LayerSnap>,
    /// A layer's fields: the schema of its objects'
    /// attributes, in the order the table and the form show them; empty, no
    /// schema (and nothing written). Only a layer has them, never a group.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<crate::fields::LayerField>,
    /// What the layer holds (docs/adr/0622 §5): points, lines, areas or annotation; absent, any kind. Only a layer
    /// has it, never a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<LayerGeometry>,
    /// Yazdır: absent, it is printed; `false`, it is drawn on screen but not
    /// on a sheet, its PDF or a print (DXF's 290;
    /// docs/adr/0260 §4). A group's covers what it holds. Only `false` is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot: Option<bool>,
    /// Dondur (DXF's 70 bit 1; docs/adr/0311 §1): absent,
    /// thawed; `true`, frozen: neither drawn, picked, snapped to nor counted
    /// in the drawing's extent, and Hepsini göster leaves it frozen; the
    /// active layer is never frozen. A group's covers what it holds. Only
    /// `true` is written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen: Option<bool>,
    /// Yeni görünüm pencerelerinde dondur (DXF's 70 bit 2; docs/adr/9507 §7): `true`, a viewport added to a sheet
    /// starts with the node frozen in it. Only `true` is written.
    #[serde(
        default,
        rename = "viewportFrozen",
        skip_serializing_if = "Option::is_none"
    )]
    pub viewport_frozen: Option<bool>,
    /// What the user writes about it (docs/adr/9507 §7): one line, 1 to 255 letters; absent: nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What a processing tool made the layer from. Only a layer has it, never a group.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derivation: Option<crate::derivation::LayerDerivation>,
}

/// The snap kinds a layer can keep to (the settings' `snap.<kind>` and the
/// Kenet menu's kinds; Uç nokta brings Çeyrek with it, as the settings do).
pub const LAYER_SNAP_KINDS: [&str; 12] = [
    "endpoint",
    "midpoint",
    "center",
    "node",
    "intersection",
    "perpendicular",
    "tangent",
    "nearest",
    "centroid",
    "extension",
    "parallel",
    "grid",
];

/// A layer's own snapping (docs/adr/0163 §4): `{ "off": true }`, no
/// snapping to its objects; or `{ "kinds": [...] }`, only these kinds (as
/// far as the general kinds take them). Exactly one of the two, and a list
/// that is not empty: the readers refuse anything else ([`LayerSnap::problem`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LayerSnap {
    /// No snapping to the layer's objects; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// Only these kinds ([`LAYER_SNAP_KINDS`]' names).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kinds: Option<Vec<String>>,
}

impl LayerSnap {
    /// What is wrong with it, when anything is: both or neither of `off`
    /// and `kinds`; an empty list, a repeated or an unknown kind.
    pub fn problem(&self) -> Option<String> {
        let kinds = match (self.off, &self.kinds) {
            (true, None) => return None,
            (true, Some(_)) => {
                return Some("katmanın keneti ya kapalıdır (off) ya da türleri vardır (kinds), ikisi birden değil".to_owned());
            }
            (false, None) => {
                return Some(
                    "katmanın keneti off: true ya da kinds ister; ikisi de yoksa alan yazılmaz"
                        .to_owned(),
                );
            }
            (false, Some(kinds)) => kinds,
        };
        if kinds.is_empty() {
            return Some("kenet türleri boş olamaz; hiçbiri için off yazılır".to_owned());
        }
        for (i, k) in kinds.iter().enumerate() {
            if !LAYER_SNAP_KINDS.contains(&k.as_str()) {
                return Some(format!("bilinmeyen kenet türü: {k}"));
            }
            if kinds[..i].contains(k) {
                return Some(format!("kenet türü iki kez yazılmış: {k}"));
            }
        }
        None
    }
}

/// A named layer state (docs/adr/0177 §4): the tree's nodes as they were
/// when it was saved, their visibility and, when it was saved with them,
/// their locks and the layers' styles. The project keeps them
/// (`ProjectSettings::layer_states`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LayerState {
    /// One of its kind among the project's states.
    pub id: String,
    /// Its name as the menu lists it: not empty, one of its kind (as written,
    /// spaces at its ends aside).
    pub name: String,
    /// The nodes, in the tree's order when it was saved.
    pub nodes: Vec<LayerStateNode>,
}

/// A node of a layer state: a layer's or a group's id and what was kept of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LayerStateNode {
    /// The node's id; a node the tree no longer has is passed over.
    pub node: String,
    pub visible: bool,
    /// Its own lock, when the state keeps locks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<bool>,
    /// A layer's style, when the state keeps styles; a group has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<LayerStyle>,
    /// Its own freeze and printing (docs/adr/0311 §3): every state saved
    /// since schema 55 keeps both; absent in an older state, applying it
    /// leaves them as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frozen: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plot: Option<bool>,
    /// The node's names from the top of the tree (“Kadastro / Parsel”), only
    /// in a file of exported states (docs/adr/0311 §3): importing finds the
    /// node by it in another drawing. A project's own states never keep it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// What is wrong with a project's layer states, in the words the project
/// file and the settings say it: an empty or a repeated id or name; in a
/// state, an empty or a repeated node.
pub fn layer_states_problem(states: &[LayerState]) -> Option<String> {
    for (i, s) in states.iter().enumerate() {
        if s.id.is_empty() {
            return Some("katman durumunun kimliği boş".to_owned());
        }
        if states[..i].iter().any(|t| t.id == s.id) {
            return Some(format!("“{}” kimlikli katman durumu iki kez var", s.id));
        }
        let name = s.name.trim();
        if name.is_empty() {
            return Some("katman durumunun adı boş".to_owned());
        }
        if states[..i].iter().any(|t| t.name.trim() == name) {
            return Some(format!("“{name}” adlı katman durumu iki kez var"));
        }
        for (j, n) in s.nodes.iter().enumerate() {
            if n.node.is_empty() {
                return Some(format!("“{name}” durumunda düğüm kimliği boş"));
            }
            if n.path.is_some() {
                return Some(format!(
                    "“{name}” durumunda “{}” düğümünün yolu var; yol yalnız dışa aktarılan dosyada olur",
                    n.node
                ));
            }
            if s.nodes[..j].iter().any(|m| m.node == n.node) {
                return Some(format!(
                    "“{name}” durumunda “{}” düğümü iki kez var",
                    n.node
                ));
            }
        }
    }
    None
}

/// The layer states as a project keeps them: of those with the same id or
/// name the first, none with an empty one; in each, of the same node the
/// first, none with an empty id.
pub fn sanitized_layer_states(states: Vec<LayerState>) -> Vec<LayerState> {
    let mut out: Vec<LayerState> = Vec::with_capacity(states.len());
    for mut s in states {
        let name = s.name.trim().to_owned();
        if s.id.is_empty()
            || name.is_empty()
            || out.iter().any(|t| t.id == s.id || t.name.trim() == name)
        {
            continue;
        }
        let mut nodes: Vec<LayerStateNode> = Vec::with_capacity(s.nodes.len());
        for mut n in s.nodes {
            if !n.node.is_empty() && !nodes.iter().any(|m| m.node == n.node) {
                n.path = None;
                nodes.push(n);
            }
        }
        s.nodes = nodes;
        out.push(s);
    }
    out
}

/// A name folded for comparing: lower case as Turkish writes it (I ı, İ i).
pub fn fold_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            'I' => out.push('ı'),
            'İ' => out.push('i'),
            _ => out.extend(c.to_lowercase()),
        }
    }
    out
}
