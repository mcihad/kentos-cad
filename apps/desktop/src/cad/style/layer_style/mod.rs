//! Katman stili on the desktop (docs/STYLE.md §4, docs/adr/0091; the web's
//! `ui/style/LayerStyleDialog.ts` and `rulesEditor.ts`): how a layer's
//! objects are drawn. Basit is the layer's own
//! colour and line type; Tek sembol gives every object one symbol per
//! geometry; Kategorili picks by an expression's value, Aralıklı by a
//! number's class; Kurallar by conditions and scale ranges; the thematic
//! kinds (docs/adr/0213, [`thematic`]) colour, size, dot, chart, heat,
//! cluster, spread or invert. Classes are made from the data
//! (`kentos_native_style::classify`, held to the web's by
//! `fixtures/style/v1/classify.json`) and then edited; nothing reaches the
//! drawing until Uygula or Tamam, which write the layer's renderer with
//! `cad.layers.renderer` as one undo step “Katman stili”.
//!
//! Every kind keeps its own draft, so switching back and forth loses
//! nothing. The counts follow the drawing (`kentos_native_style::tally`):
//! what each category, class and rule will draw. The thematic kinds are a
//! GIS's analysis: KentOS Mimari and KentOS Harita list the classic ones, and
//! a layer drawn with a thematic one keeps it and shows it (docs/adr/0802).

mod compose;
mod panels;
mod rules;
pub(crate) mod source_values;
#[cfg(test)]
mod source_values_tests;
#[cfg(test)]
mod tests;
mod thematic;
#[cfg(test)]
mod unit_tests;
mod widgets;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::Task;
use kentos_commands::Entity;
use kentos_native_style::classify::{
    self, CLASS_COUNT_DEFAULT, DEFAULT_RAMP, Evaluated, ExprScope, Method, OTHER_COLOR, Present,
    categories_of, class_count, classes_present, graduated_of, js_number, new_category,
    numbers_per_object, plain_symbols, texts, unique_values, values_of,
};
use kentos_native_style::reading_unit;
use kentos_native_style::renderer::{
    Categorized, GeometryClass, Graduated, Renderer, Rule, Rules, Single, SymbolSet,
};
use kentos_native_style::simple::symbols_of_layer_style;
use kentos_native_style::tally::{RuleCount, drawable, rule_counts};
use serde_json::Value;

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};

/// The window as the shell knows it (dialogs.rs).
pub static LAYER_STYLE: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("layer_style", "LayerStyle", App::layer_style_view)
        .titled(|app| app.layer_style_title())
        .answered(App::layer_style_control)
        // With changes not applied, Katman stili asks first; the window stays.
        .closing(|app| {
            if !app.layer_style_may_close() {
                app.show(&LAYER_STYLE);
            }
        });

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("style.layerStyle", |app, _id| app
    .open_layer_style_counted(None))
.enabled(|app, _id| {
    let doc = app.document.as_ref().map(|doc| &doc.model);
    doc.is_some_and(|d| {
        d.layers()
            .get(d.layers().active())
            .is_some_and(|n| n.kind == kentos_commands::LayerNodeType::Layer)
    })
})];

/// The renderer kinds the window offers, as its list names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Simple,
    Single,
    Categorized,
    Graduated,
    Unclassed,
    Proportional,
    Bivariate,
    Rules,
    DotDensity,
    Chart,
    Heatmap,
    Cluster,
    Displacement,
    Inverted,
    /// A renderer this version cannot read: kept as it is until another kind is chosen.
    Unknown,
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Kind::Simple => "Basit",
            Kind::Single => "Tek sembol",
            Kind::Categorized => "Kategorili",
            Kind::Graduated => "Aralıklı",
            Kind::Unclassed => "Sürekli renk",
            Kind::Proportional => "Orantılı sembol",
            Kind::Bivariate => "İki değişkenli renk",
            Kind::Rules => "Kurallar",
            Kind::DotDensity => "Nokta yoğunluğu",
            Kind::Chart => "Grafik",
            Kind::Heatmap => "Isı haritası",
            Kind::Cluster => "Kümeleme",
            Kind::Displacement => "Yayma",
            Kind::Inverted => "Ters alan",
            Kind::Unknown => "Bilinmeyen",
        })
    }
}

impl Kind {
    /// Its icon.
    pub fn icon(self) -> &'static str {
        match self {
            Kind::Simple => "rendererSimple",
            Kind::Single => "rendererSingle",
            Kind::Categorized => "rendererCategorized",
            Kind::Graduated => "rendererGraduated",
            Kind::Unclassed => "rendererUnclassed",
            Kind::Proportional => "rendererProportional",
            Kind::Bivariate => "rendererBivariate",
            Kind::Rules => "rendererRules",
            Kind::DotDensity => "rendererDotDensity",
            Kind::Chart => "rendererChart",
            Kind::Heatmap => "rendererHeatmap",
            Kind::Cluster => "rendererCluster",
            Kind::Displacement => "rendererDisplacement",
            Kind::Inverted => "rendererInverted",
            Kind::Unknown => "warning",
        }
    }

    /// What it does, under its name in the list.
    pub fn detail(self) -> &'static str {
        match self {
            Kind::Simple => "Katmanın kendi rengi, çizgi tipi ve dolgusu.",
            Kind::Single => "Her nesne aynı sembolle.",
            Kind::Categorized => "Değere göre bir sembol.",
            Kind::Graduated => "Sayının sınıfına göre bir sembol.",
            Kind::Unclassed => "Sayı, rampada sürekli bir renk.",
            Kind::Proportional => "Sayı, sembolün boyu.",
            Kind::Bivariate => "İki sayının sınıfları, bir renk ızgarası.",
            Kind::Rules => "İfadeler ve ölçek aralıklarıyla.",
            Kind::DotDensity => "Alanın içinde değerle orantılı noktalar.",
            Kind::Chart => "Nesnenin üstünde pasta ya da çubuk.",
            Kind::Heatmap => "Noktaların yoğunluğu, renkli resim.",
            Kind::Cluster => "Yakın noktalar tek işaret ve sayısı.",
            Kind::Displacement => "Üst üste binen noktalar çevreye dağılır.",
            Kind::Inverted => "Alanların dışı boyanır.",
            Kind::Unknown => "KentOS'un bu sürümünün okuyamadığı stil.",
        }
    }

    /// The list's group it is in (docs/adr/0213 §4): none for Basit and Tek sembol. The list heads each group
    /// where its first kind shown starts it.
    pub fn group(self) -> Option<&'static str> {
        match self {
            Kind::Categorized
            | Kind::Graduated
            | Kind::Unclassed
            | Kind::Proportional
            | Kind::Bivariate => Some("Değere göre"),
            Kind::Rules => Some("Kurallar"),
            Kind::DotDensity | Kind::Chart | Kind::Heatmap => Some("Tematik"),
            Kind::Cluster | Kind::Displacement => Some("Noktalar"),
            Kind::Inverted => Some("Alanlar"),
            Kind::Simple | Kind::Single | Kind::Unknown => None,
        }
    }

    /// Whether it is a thematic renderer (docs/adr/0213): a GIS's analysis (docs/adr/0802).
    pub fn thematic(self) -> bool {
        !matches!(
            self,
            Kind::Simple
                | Kind::Single
                | Kind::Categorized
                | Kind::Graduated
                | Kind::Rules
                | Kind::Unknown
        )
    }
}

/// The kinds in the list's order.
pub const KINDS: [Kind; 14] = [
    Kind::Simple,
    Kind::Single,
    Kind::Categorized,
    Kind::Graduated,
    Kind::Unclassed,
    Kind::Proportional,
    Kind::Bivariate,
    Kind::Rules,
    Kind::DotDensity,
    Kind::Chart,
    Kind::Heatmap,
    Kind::Cluster,
    Kind::Displacement,
    Kind::Inverted,
];

/// Where a symbol set sits in the window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SetAt {
    Single,
    Category(usize),
    Other,
    Class(usize),
    Rule(Vec<usize>),
    Unclassed,
    UnclassedOther,
    Proportional,
    ProportionalOther,
    Bivariate,
    BivariateOther,
    /// Nokta yoğunluğu's and Grafik's ground: what the objects draw under the dots and charts.
    DotGround,
    ChartGround,
    Inverted,
    /// Kümeleme's mark and Yayma's centre: a marker each, not a set.
    ClusterMark,
    DisplacementCenter,
}

/// An expression field of the window.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    Categories,
    Classes,
    Rule(Vec<usize>),
    Unclassed,
    Proportional,
    BivariateX,
    BivariateY,
    /// Isı haritası's weight.
    Weight,
    /// A value of Nokta yoğunluğu's or Grafik's list.
    DotValue(usize),
    ChartValue(usize),
}

/// An edit of one rule.
#[derive(Clone, Debug)]
pub enum RuleEdit {
    Enabled(bool),
    Label(String),
    Else(bool),
    MinScale(String),
    MaxScale(String),
    Up,
    Down,
    AddChild,
    Remove,
}

/// What the window asks for.
#[derive(Clone, Debug)]
pub enum Event {
    /// Opens the window for a layer (Katmanlar's menu), or the active one.
    Open(Option<String>),
    /// The layer's path to the clipboard (the second round's T26).
    CopyPath,
    Kind(Kind),
    /// → or ← with no field holding the keyboard: the next or the previous kind.
    Step(bool),
    /// Vazgeç, Esc or the backdrop: closes, or asks first when changes were not applied.
    Close,
    Apply,
    /// Tamam, or the question's “Uygula ve kapat”: applied, then closed.
    Done,
    /// The question's “Uygulamadan kapat”: closed, the changes dropped.
    Discard,
    /// The question's Vazgeç: the window stays as it was.
    Stay,
    /// An expression field's text as typed.
    Expr(Field, String),
    /// Text put at the end of an expression field (a field, a variable, a function).
    Insert(Field, String),
    /// Oluşturucu…: the İfade oluşturucu on an expression field.
    OpenBuilder(Field),
    /// Değerlerden sınıfla.
    Classify,
    AddCategory,
    ClearCategories,
    CategoryEnabled(usize, bool),
    CategoryValue(usize, String),
    CategoryLabel(usize, String),
    RemoveCategory(usize),
    /// Diğer değerler drawn or not.
    Other(bool),
    Method(Method),
    /// The class count as typed.
    Count(String),
    Ramp(&'static str),
    /// Sınıfla.
    Graduate,
    /// A data layer's field values read from its source (docs/adr/9110 §1), and what to do with them.
    SourceValues(
        source_values::Then,
        Result<source_values::SourceValues, String>,
    ),
    /// Sayıları yenile: a data layer's counts read again from its source; the classes, their names and symbols stay
    /// (docs/adr/9361).
    Recount,
    /// Haritaya bak (true) or Pencereye dön (false): the window as a bar over the map, or whole again.
    Peek(bool),
    ClassMin(usize, String),
    ClassMax(usize, String),
    ClassLabel(usize, String),
    RemoveClass(usize),
    Rule(Vec<usize>, RuleEdit),
    AddRule,
    AddElse,
    /// A slot's symbol chosen: a set's class takes a symbol, or none (Basit görünüşe dön).
    Symbol(SetAt, GeometryClass, Option<Value>),
    /// A slot's “Kitaplıktan seç…”: Stil yöneticisi picks for it (its title, its library symbol).
    Pick(SetAt, GeometryClass, String, Option<String>),
    /// A slot's “Kitaplığıma kaydet”: its own symbol goes to Kitaplığım (its title, the symbol).
    Keep(SetAt, GeometryClass, String, Value),
    /// A slot's “Düzenle…” (“Kopyasını burada düzenle…” for a library symbol):
    /// Sembol tasarımcısı edits the symbol (its title, the symbol to start from)
    /// and Uygula writes it into the style.
    Design(SetAt, GeometryClass, String, Value),
    /// An edit of a thematic kind's panel (docs/adr/0213 §4).
    Thematic(thematic::Edit),
    /// An edit of Katman çizimi (docs/adr/0226 §3, §4).
    Compose(compose::Edit),
}

/// What each rule takes, by its path.
pub type Counts = Rc<HashMap<Vec<usize>, RuleCount>>;

/// The values the window read of the drawing, kept while it does not change.
#[derive(Default)]
struct Cache {
    generation: Option<u64>,
    /// How many times the extensions' answers had grown (docs/adr/8057 §8): a value or a count read before an
    /// answer came is read again after.
    answers: u64,
    values: HashMap<String, Rc<Evaluated<Option<String>>>>,
    numbers: HashMap<String, Rc<Evaluated<Option<f64>>>>,
    rules: Option<(String, Counts)>,
    drawn: Option<Rc<Vec<bool>>>,
}

/// What the window reads of the drawing.
pub struct Source<'a> {
    pub doc: &'a kentos_domain::Document,
    pub store: &'a kentos_processing::Store,
}

impl Source<'_> {
    /// Layer names from the tree, geometry values from the drawing's geometry
    /// store, in the project's drawing unit: what the window lists and counts
    /// is read as the layer's renderer reads it when it draws (docs/adr/0165
    /// §2, the 13 Ekim addendum).
    pub(crate) fn scope<T>(&self, f: impl FnOnce(&ExprScope) -> T) -> T {
        let layers = self.doc.layers();
        let name = |id: &str| {
            layers
                .get(id)
                .map_or_else(|| id.to_owned(), |n| n.name.clone())
        };
        let store = self.store;
        let measures = |list: &[&Entity]| {
            let ids: Vec<f64> = list.iter().map(|e| f64::from(e.base().id)).collect();
            store.measures(&ids)
        };
        f(&ExprScope {
            layer_name: &name,
            measures: &measures,
            unit: reading_unit(self.doc.settings()),
        })
    }
}

static NEXT_RULE: AtomicU64 = AtomicU64::new(0);

/// A new rule's id: time and a sequence in base 36, as the web's `newRuleId`.
fn new_rule_id() -> String {
    fn base36(mut n: u128) -> String {
        const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
        let mut out = Vec::new();
        loop {
            out.push(DIGITS[(n % 36) as usize]);
            n /= 36;
            if n == 0 {
                break;
            }
        }
        out.reverse();
        String::from_utf8(out).unwrap_or_default()
    }
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let seq = NEXT_RULE.fetch_add(1, Ordering::Relaxed);
    format!("r{}{}", base36(ms), base36(u128::from(seq)))
}

/// The layer style window of one layer.
pub struct LayerStyleWindow {
    pub layer: String,
    pub kind: Kind,
    /// The layer's objects by geometry class when the window opened.
    pub present: Present,
    /// The classes the slots offer: those the layer has, all three when none.
    pub classes: Vec<GeometryClass>,
    pub single: SymbolSet,
    pub categorized: Categorized,
    pub graduated: Graduated,
    pub rules: Vec<Rule>,
    /// The thematic kinds' drafts (docs/adr/0213).
    pub drafts: thematic::Drafts,
    /// İki değişkenli renk's Sınıfla: its method and its colours' scheme.
    pub bivariate_method: Method,
    pub bivariate_scheme: usize,
    /// What a cluster's or a displacement's single points draw with: another kind's draft.
    pub inner: Kind,
    /// The layer's simple look: what a class without a symbol falls back to.
    pub simple: SymbolSet,
    /// A renderer this version could not read, and why.
    pub unknown: Option<(Value, String)>,
    pub method: Method,
    /// The class count field as typed.
    pub count: String,
    pub ramp: &'static str,
    /// The renderer the layer has now (None: its simple look).
    applied: Option<Value>,
    /// Katman çizimi's draft (docs/adr/0226 §3, §4) and what the layer has.
    pub compose: Option<kentos_commands::LayerCompose>,
    applied_compose: Option<kentos_commands::LayerCompose>,
    /// Whether the program lists the thematic kinds (module_surfaces.rs): a GIS's.
    pub thematic: bool,
    /// Whether the layer's labels are spoken of (Katman çizimi's Maske › Etiketler): a CBS's, labels are none of a CAD
    /// drawing's (docs/adr/9316).
    pub labels: bool,
    /// The kind the layer was drawn with as the window opened: listed whatever it is.
    own: Kind,
    /// The layer's geometry, declared or its data table's (none: mixed or unknown): the kinds that fit it are listed
    /// first (docs/adr/9143).
    pub geometry: Option<kentos_commands::LayerGeometry>,
    /// The last thing the window said, and whether it warns.
    said: Option<(String, bool)>,
    /// Closing asked about the changes not applied.
    pub asking: bool,
    /// Fields whose typed text is kept apart from the value it gives (expressions, numbers).
    pub(super) typed: HashMap<String, String>,
    cache: RefCell<Cache>,
    /// A data layer's source (docs/adr/9110 §1): the drawing holds none of its rows, its values come from there.
    pub data: Option<kentos_commands::DataLayer>,
    /// What the source said of a field, and whether a read is under way.
    pub(super) source: Option<source_values::SourceValues>,
    pub(super) reading: bool,
    /// Why the last read of the source's values failed (docs/adr/9361): the counts are said not counted, not naught.
    pub(super) unread: Option<String>,
    /// Haritaya bak (docs/adr/9361): the window put aside to a bar so the map is seen after Haritaya uygula.
    pub(super) peek: bool,
    /// The layer's fields' value lists (field → code → label, the second round's T23): a category made from a code is
    /// named by its label.
    pub(super) value_labels:
        std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,
}

/// The category of the rows without a value (the second round's T23).
pub(crate) const NO_VALUE: &str = "Değer yok";

impl LayerStyleWindow {
    /// The categories made from values named (the second round's T23): a code of the field's value list by its label
    /// (its code stays what matches); the rows without a value, when there are, in a category of their own, “Değer
    /// yok”, drawn rather than left to Diğer değerler.
    fn name_categories(&mut self, empty: u64) {
        let field = self.categorized.expr.trim().trim_matches('"').to_owned();
        if let Some(labels) = self.value_labels.get(&field) {
            for k in &mut self.categorized.categories {
                if k.label == k.value
                    && let Some(label) = labels.get(&k.value)
                {
                    k.label = label.clone();
                }
            }
        }
        // A field's rows without a value: an expression's empty results ($alan of a line) are not rows of a field.
        let bare = !field.is_empty() && field.chars().all(|c| c.is_alphanumeric() || c == '_');
        if bare
            && empty > 0
            && !self
                .categorized
                .categories
                .iter()
                .any(|k| k.value.is_empty())
        {
            let n = self.categorized.categories.len();
            let mut k = kentos_native_style::classify::new_category(n, &self.present);
            k.value = String::new();
            k.label = NO_VALUE.to_owned();
            self.categorized.categories.push(k);
        }
    }

    /// The window of layer `id`, with the style it has; a group has none.
    pub fn open(doc: &kentos_domain::Document, id: &str) -> Result<Self, &'static str> {
        let node = doc
            .layers()
            .get(id)
            .filter(|n| n.kind == kentos_commands::LayerNodeType::Layer)
            .ok_or("Katman stili yalnızca katmanlar için açılır; bir grup seçili.")?;
        let entities: Vec<&Entity> = doc.by_layer(id).collect();
        // A data layer's rows are its source's: its table's geometry says what they are drawn as (docs/adr/9177).
        let present = kentos_native_style::classify::data_layer_present(node)
            .unwrap_or_else(|| classes_present(&entities));
        let classes = present.classes();
        let current = node.style.renderer.clone();
        let compose = node.compose.clone();
        let simple = SymbolSet::from_value(&symbols_of_layer_style(
            &node.style,
            &node.style.color,
            node.style.line_weight,
            false,
        ))
        .only(&classes);
        let (read, unknown) = match current.as_ref().map(Renderer::from_value) {
            None => (None, None),
            Some(Ok(r)) => (Some(r), None),
            Some(Err(why)) => (None, current.clone().map(|v| (v, why))),
        };
        let kind = match (&read, &unknown) {
            (Some(r), _) => kind_of(r),
            (None, Some(_)) => Kind::Unknown,
            (None, None) => Kind::Simple,
        };
        let field = guess_field(&entities);
        let names: Vec<String> = field_names(&entities);
        let drafts = thematic::Drafts::start(&node.style.color, &simple, &field, &names);
        let mut window = LayerStyleWindow {
            layer: id.to_owned(),
            kind,
            present,
            classes,
            single: Single::default().symbols,
            categorized: Categorized {
                expr: guess_field(&entities),
                ..Categorized::default()
            },
            graduated: Graduated {
                expr: "$alan".into(),
                ..Graduated::default()
            },
            rules: vec![Rule {
                symbols: Some(simple.clone()),
                ..Rule::new("r1".into(), "Bütün nesneler", false)
            }],
            drafts,
            bivariate_method: Method::Count,
            bivariate_scheme: 0,
            inner: Kind::Simple,
            simple: simple.clone(),
            unknown,
            method: Method::Interval,
            count: CLASS_COUNT_DEFAULT.to_string(),
            ramp: DEFAULT_RAMP,
            applied: current,
            compose: compose.clone(),
            applied_compose: compose,
            thematic: true,
            labels: true,
            own: kind,
            geometry: node.geometry.or_else(|| {
                node.data
                    .as_ref()
                    .and_then(|d| d.geometry.as_ref())
                    .and_then(|g| {
                        kentos_native_application::geopackage::layer_geometry_of(&g.type_name)
                    })
            }),
            said: None,
            asking: false,
            typed: HashMap::new(),
            cache: RefCell::new(Cache::default()),
            data: node.data.clone(),
            source: None,
            reading: false,
            unread: None,
            peek: false,
            value_labels: node
                .fields
                .iter()
                .filter_map(|f| {
                    let list = f.values.as_ref().filter(|v| !v.is_empty())?;
                    Some((
                        f.name.clone(),
                        list.iter()
                            .map(|c| (c.code.clone(), c.label.clone()))
                            .collect(),
                    ))
                })
                .collect(),
        };
        // A data layer's classes are made by one of its table's fields: a text one for categories, a number one for
        // classes (its objects are not in the drawing to guess from).
        if node.data.is_some() {
            use kentos_commands::LayerFieldKind as K;
            let first = |number: bool| {
                node.fields
                    .iter()
                    .find(|f| matches!(f.kind, K::Integer | K::BigInt | K::Decimal) == number)
                    .map(|f| f.name.clone())
            };
            if let Some(f) = first(false) {
                window.categorized.expr = f;
            }
            if let Some(f) = first(true) {
                window.graduated.expr = f;
            }
        }
        window.single = simple;
        if let Some(r) = read {
            window.take(r);
        }
        Ok(window)
    }

    /// A renderer read into its kind's draft; a cluster's or a displacement's single points'
    /// into theirs (Tek noktalar).
    fn take(&mut self, r: Renderer) {
        match r {
            Renderer::Single(r) => self.single = r.symbols,
            Renderer::Categorized(r) => self.categorized = r,
            Renderer::Graduated(r) => self.graduated = r,
            Renderer::Rules(r) => self.rules = r.rules,
            Renderer::Unclassed(r) => self.drafts.unclassed = r,
            Renderer::Proportional(r) => self.drafts.proportional = r,
            Renderer::Bivariate(r) => self.drafts.bivariate = r,
            Renderer::DotDensity(r) => self.drafts.dot_density = r,
            Renderer::Chart(r) => self.drafts.chart = r,
            Renderer::Heatmap(r) => self.drafts.heatmap = r,
            Renderer::Cluster(mut r) => {
                self.take_inner(r.renderer.take());
                self.drafts.cluster = r;
            }
            Renderer::Displacement(mut r) => {
                self.take_inner(r.renderer.take());
                self.drafts.displacement = r;
            }
            Renderer::Inverted(r) => self.drafts.inverted = r,
        }
    }

    fn take_inner(&mut self, inner: Option<Value>) {
        if let Some(r) = inner.as_ref().and_then(|v| Renderer::from_value(v).ok()) {
            let kind = kind_of(&r);
            if thematic::INNER_KINDS.iter().any(|(k, _)| *k == kind) {
                self.inner = kind;
                self.take(r);
            }
        }
    }

    /// The renderer the window stands for now (None: the simple look).
    pub fn renderer(&self) -> Option<Value> {
        self.draft_of(self.kind)
    }

    /// The kinds the list offers, in its order: the classic ones everywhere, the thematic ones where the program
    /// has them, and the one the layer is drawn with whatever it is (docs/adr/0802).
    pub fn kinds(&self) -> Vec<Kind> {
        // Those that fit the layer's geometry first, in the list's order, then the others (docs/adr/9143).
        let offered: Vec<Kind> = KINDS
            .into_iter()
            .filter(|k| self.thematic || !k.thematic() || *k == self.own)
            .collect();
        let (fit, misfit): (Vec<Kind>, Vec<Kind>) =
            offered.into_iter().partition(|k| self.fits(*k));
        fit.into_iter().chain(misfit).collect()
    }

    /// Whether `kind` draws the layer's geometry (docs/adr/9143): a point's kinds (heat map, clusters, spreading) draw
    /// no line or area, an area's (dot density, inverted fill) no point or line; a line takes the value kinds, the rules
    /// and the simple ones. Every kind fits a layer of mixed or unknown geometry.
    pub fn fits(&self, kind: Kind) -> bool {
        use kentos_commands::LayerGeometry as G;
        !matches!(
            (self.geometry, kind),
            (
                Some(G::Line),
                Kind::DotDensity
                    | Kind::Chart
                    | Kind::Heatmap
                    | Kind::Cluster
                    | Kind::Displacement
                    | Kind::Inverted
            ) | (Some(G::Point), Kind::DotDensity | Kind::Inverted)
                | (
                    Some(G::Area),
                    Kind::Heatmap | Kind::Cluster | Kind::Displacement
                )
        )
    }

    /// A kind's draft as the renderer it writes.
    fn draft_of(&self, kind: Kind) -> Option<Value> {
        let trimmed = |s: &str| kentos_processing::text::trim_white(s).to_owned();
        let d = &self.drafts;
        match kind {
            Kind::Unclassed => Some(Renderer::Unclassed(d.unclassed.clone()).to_value()),
            Kind::Proportional => Some(Renderer::Proportional(d.proportional.clone()).to_value()),
            Kind::Bivariate => Some(Renderer::Bivariate(d.bivariate.clone()).to_value()),
            Kind::DotDensity => Some(Renderer::DotDensity(d.dot_density.clone()).to_value()),
            Kind::Chart => Some(Renderer::Chart(d.chart.clone()).to_value()),
            Kind::Heatmap => Some(Renderer::Heatmap(d.heatmap.clone()).to_value()),
            Kind::Inverted => Some(Renderer::Inverted(d.inverted.clone()).to_value()),
            Kind::Cluster => {
                let mut r = d.cluster.clone();
                r.renderer = self.draft_of(self.inner);
                Some(Renderer::Cluster(r).to_value())
            }
            Kind::Displacement => {
                let mut r = d.displacement.clone();
                r.renderer = self.draft_of(self.inner);
                Some(Renderer::Displacement(r).to_value())
            }
            Kind::Simple => None,
            Kind::Unknown => self.unknown.as_ref().map(|(v, _)| v.clone()),
            Kind::Single => Some(
                Renderer::Single(Single {
                    symbols: self.single.clone(),
                    ..Single::default()
                })
                .to_value(),
            ),
            Kind::Categorized => {
                let mut r = self.categorized.clone();
                r.expr = trimmed(&r.expr);
                Some(Renderer::Categorized(r).to_value())
            }
            Kind::Graduated => {
                let mut r = self.graduated.clone();
                r.expr = trimmed(&r.expr);
                Some(Renderer::Graduated(r).to_value())
            }
            Kind::Rules => Some(
                Renderer::Rules(Rules {
                    rules: self.rules.clone(),
                    ..Rules::default()
                })
                .to_value(),
            ),
        }
    }

    /// Whether the window holds changes Uygula has not written.
    pub fn unapplied(&self) -> bool {
        !same_renderer(&self.renderer(), &self.applied) || self.compose != self.applied_compose
    }

    /// What the footer says: that edits wait for Uygula, else the last word.
    pub fn status(&self) -> Option<(String, bool)> {
        if self.unapplied() {
            return Some((
                "Taslak haritaya uygulanmadı: Haritaya uygula ya da Tamam.".into(),
                true,
            ));
        }
        self.said.clone()
    }

    pub(crate) fn say(&mut self, text: impl Into<String>, warn: bool) {
        self.said = Some((text.into(), warn));
    }

    /// Writes the renderer into the layer's style with `cad.layers.renderer`, one undo step
    /// “Katman stili”. Returns false when the command refuses it (the layer gone, a value out
    /// of its range: the footer says which).
    pub fn apply(&mut self, doc: &mut kentos_domain::Document) -> bool {
        use kentos_commands::{CommandResult, LayersRenderer};
        use kentos_native_application::{ExecutionContext, layers_renderer};
        let r = self.renderer();
        // What the layer has (a renderer this version cannot read, kept): nothing to write.
        if same_renderer(&r, &self.applied) {
            return self.apply_compose(doc);
        }
        let input = LayersRenderer {
            layer: self.layer.clone(),
            renderer: r.clone(),
            expected_revision: None,
        };
        match layers_renderer::execute(&mut ExecutionContext::new(doc), input) {
            CommandResult::Completed { .. } => {
                self.say(
                    if r.is_some() {
                        "Stil haritaya uygulandı."
                    } else {
                        "Katman basit görünüşüne döndü."
                    },
                    false,
                );
                self.applied = r;
                self.apply_compose(doc)
            }
            CommandResult::Failed { error } => {
                self.say(format!("Uygulanmadı: {}", error.message), true);
                false
            }
            _ => {
                self.say("Uygulanmadı: çizim değişti.", true);
                false
            }
        }
    }

    /// Writes Katman çizimi with `cad.layers.compose` when it changed, one undo step of its own
    /// (docs/adr/0226 §3, §4).
    fn apply_compose(&mut self, doc: &mut kentos_domain::Document) -> bool {
        use kentos_commands::{CommandResult, LayersCompose};
        use kentos_native_application::{ExecutionContext, layers_compose};
        if self.compose == self.applied_compose {
            return true;
        }
        let c = self.compose.clone().unwrap_or_default();
        let input = LayersCompose {
            layer: self.layer.clone(),
            opacity: c.opacity,
            blend: c.blend,
            mask: c.mask,
            expected_revision: None,
        };
        match layers_compose::execute(&mut ExecutionContext::new(doc), input) {
            CommandResult::Completed { .. } => {
                self.applied_compose = self.compose.clone();
                if self.said.is_none() {
                    self.say("Katman çizimi uygulandı.", false);
                }
                true
            }
            CommandResult::Failed { error } => {
                self.say(
                    format!("Katman çizimi uygulanmadı: {}", error.message),
                    true,
                );
                false
            }
            _ => {
                self.say("Katman çizimi uygulanmadı: çizim değişti.", true);
                false
            }
        }
    }

    // ── What the drawing gives ─────────────────────────────────────────

    fn fresh(&self, doc: &kentos_domain::Document) {
        let mut c = self.cache.borrow_mut();
        let answers = kentos_native_style::externals::answers_generation();
        if c.generation != Some(doc.generation()) || c.answers != answers {
            *c = Cache {
                generation: Some(doc.generation()),
                answers,
                ..Cache::default()
            };
        }
    }

    fn entities<'a>(&self, doc: &'a kentos_domain::Document) -> Vec<&'a Entity> {
        doc.by_layer(&self.layer).collect()
    }

    /// The slot a class of the layer tree draws with (`kentos_scene_query::style_classes`' ids: `c3`, `other`, `g2`,
    /// `r0.1`) and its symbols there, for its double click (docs/adr/9110 §3).
    pub fn slot_of_class(&self, id: &str) -> Option<(SetAt, Option<&SymbolSet>)> {
        if id == "other" {
            return Some((SetAt::Other, self.categorized.other.as_ref()));
        }
        let (head, rest) = id.split_at(1);
        match head {
            "c" => {
                let i: usize = rest.parse().ok()?;
                Some((
                    SetAt::Category(i),
                    self.categorized.categories.get(i).map(|k| &k.symbols),
                ))
            }
            "g" => {
                let i: usize = rest.parse().ok()?;
                Some((
                    SetAt::Class(i),
                    self.graduated.classes.get(i).map(|k| &k.symbols),
                ))
            }
            "r" => {
                let path: Vec<usize> = rest
                    .split('.')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .ok()?;
                let mut level: &[Rule] = &self.rules;
                let mut rule = None;
                for &i in &path {
                    let r = level.get(i)?;
                    rule = Some(r);
                    level = r.children.as_deref().unwrap_or_default();
                }
                Some((SetAt::Rule(path), rule.and_then(|r| r.symbols.as_ref())))
            }
            _ => None,
        }
    }

    /// A data layer's categories counted from its source's groups (docs/adr/9110 §1); none: a drawing layer, counted
    /// from its objects. Before the values come (or for another field), nothing is counted.
    pub fn source_category_tally(&self) -> Option<(Vec<usize>, usize)> {
        self.data.as_ref()?;
        let c = &self.categorized;
        Some(
            match self.source.as_ref().filter(|s| s.field == c.expr.trim()) {
                Some(s) => {
                    let (counts, rest) = kentos_native_style::tally::category_tally_grouped(
                        &s.groups,
                        &c.categories,
                    );
                    (
                        counts.into_iter().map(|n| n as usize).collect(),
                        rest as usize,
                    )
                }
                None => (vec![0; c.categories.len()], 0),
            },
        )
    }

    /// What a data layer's Nesne column says while its source has not counted the field asked (docs/adr/9361): …
    /// while the read is under way, ? when it failed, — when nothing was asked (an expression, not a field); none when
    /// the numbers stand (a drawing layer, or the source's counts for this field).
    pub fn count_word(&self, field: &str) -> Option<&'static str> {
        self.data.as_ref()?;
        if self
            .source
            .as_ref()
            .is_some_and(|s| s.field == field.trim())
        {
            return None;
        }
        Some(if self.reading {
            "…"
        } else if self.unread.is_some() {
            "?"
        } else {
            "—"
        })
    }

    /// The line under a data layer's classes saying how its counts stand (docs/adr/9361); none for a drawing layer.
    pub fn count_note(&self, field: &str) -> Option<String> {
        let word = self.count_word(field);
        self.data.as_ref()?;
        Some(match (word, &self.unread) {
            (Some("…"), _) => "Nesne sayıları kaynaktan hesaplanıyor…".to_owned(),
            (Some("?"), Some(why)) => format!("Nesne sayıları kaynaktan sayılamadı: {why}"),
            (Some(_), _) => {
                "Nesne sayıları yalnız tablonun bir alanı için kaynaktan sayılır; Sayıları yenile ile yeniden deneyin."
                    .to_owned()
            }
            (None, _) => "Nesne sayıları kaynaktan sayıldı.".to_owned(),
        })
    }

    /// A data layer's classes counted from its source's numbers, as [`Self::source_category_tally`].
    pub fn source_class_tally(&self) -> Option<(Vec<usize>, usize)> {
        self.data.as_ref()?;
        let g = &self.graduated;
        Some(
            match self.source.as_ref().filter(|s| s.field == g.expr.trim()) {
                Some(s) => {
                    let (counts, rest) =
                        kentos_native_style::tally::class_tally_grouped(&s.numbers, &g.classes);
                    (
                        counts.into_iter().map(|n| n as usize).collect(),
                        rest as usize,
                    )
                }
                None => (vec![0; g.classes.len()], 0),
            },
        )
    }

    /// The categorized expression's text per object.
    pub fn values(&self, src: &Source<'_>) -> Rc<Evaluated<Option<String>>> {
        self.fresh(src.doc);
        let expr = kentos_processing::text::trim_white(&self.categorized.expr).to_owned();
        if let Some(hit) = self.cache.borrow().values.get(&expr) {
            return hit.clone();
        }
        let list = self.entities(src.doc);
        let made = Rc::new(if expr.is_empty() {
            Evaluated {
                values: Vec::new(),
                error: None,
                at: 0,
            }
        } else {
            src.scope(|scope| values_of(&list, &expr, scope))
        });
        self.cache.borrow_mut().values.insert(expr, made.clone());
        made
    }

    /// The graduated expression's number per object (None: none).
    pub fn numbers(&self, src: &Source<'_>) -> Rc<Evaluated<Option<f64>>> {
        self.numbers_for(src, &self.graduated.expr)
    }

    /// An expression's number per object (None: none), kept while the drawing does not change.
    pub fn numbers_for(&self, src: &Source<'_>, expr: &str) -> Rc<Evaluated<Option<f64>>> {
        self.fresh(src.doc);
        let expr = kentos_processing::text::trim_white(expr).to_owned();
        if let Some(hit) = self.cache.borrow().numbers.get(&expr) {
            return hit.clone();
        }
        let list = self.entities(src.doc);
        let made = Rc::new(if expr.is_empty() {
            Evaluated {
                values: Vec::new(),
                error: None,
                at: 0,
            }
        } else {
            src.scope(|scope| numbers_per_object(&list, &expr, scope))
        });
        self.cache.borrow_mut().numbers.insert(expr, made.clone());
        made
    }

    /// Whether the style engine draws each of the layer's objects (not texts and dimensions).
    pub fn drawn(&self, src: &Source<'_>) -> Rc<Vec<bool>> {
        self.fresh(src.doc);
        if let Some(hit) = &self.cache.borrow().drawn {
            return hit.clone();
        }
        let made = Rc::new(drawable(&self.entities(src.doc)));
        self.cache.borrow_mut().drawn = Some(made.clone());
        made
    }

    /// What each rule takes, by its path.
    pub fn rule_counts(&self, src: &Source<'_>) -> Counts {
        self.fresh(src.doc);
        let key = serde_json::to_string(&self.rules).unwrap_or_default();
        if let Some((k, hit)) = &self.cache.borrow().rules
            && *k == key
        {
            return hit.clone();
        }
        let list = self.entities(src.doc);
        let made = Rc::new(src.scope(|scope| rule_counts(&self.rules, &list, scope)));
        self.cache.borrow_mut().rules = Some((key, made.clone()));
        made
    }

    /// The layer's attribute names with how many objects have each, in Turkish order.
    pub fn fields(&self, doc: &kentos_domain::Document) -> Vec<(String, usize)> {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for e in doc.by_layer(&self.layer) {
            for k in e.base().attrs.keys() {
                *counts.entry(k.as_str()).or_default() += 1;
            }
        }
        let mut out: Vec<(String, usize)> =
            counts.into_iter().map(|(k, n)| (k.to_owned(), n)).collect();
        out.sort_by(|a, b| classify::compare_text(&a.0, &b.0));
        out
    }

    // ── Edits ──────────────────────────────────────────────────────────

    /// An edit of the form; the drawing is read for Değerlerden sınıfla and Sınıfla.
    pub fn edit(&mut self, e: Event, src: &Source<'_>) {
        match e {
            Event::Compose(c) => self.compose_edit(c),
            // Asked of the source by the app (open_layer_style_counted's read).
            Event::Recount => {}
            Event::Peek(on) => self.peek = on,
            // A kind the list does not offer here is not taken (docs/adr/0802).
            Event::Kind(k) => {
                if self.kinds().contains(&k) {
                    self.kind = k;
                }
            }
            Event::Step(next) => {
                let kinds = self.kinds();
                if let Some(i) = kinds.iter().position(|k| *k == self.kind) {
                    let j = if next {
                        (i + 1).min(kinds.len() - 1)
                    } else {
                        i.saturating_sub(1)
                    };
                    self.kind = kinds[j];
                }
            }
            Event::Expr(field, text) => self.set_expr(&field, text),
            Event::Insert(field, text) => {
                let before = self.expr_text(&field);
                let pad = if before.is_empty() || before.ends_with([' ', '(', ',']) {
                    ""
                } else {
                    " "
                };
                self.set_expr(&field, format!("{before}{pad}{text}"));
            }
            Event::SourceValues(then, read) => {
                self.reading = false;
                self.unread = read.as_ref().err().cloned();
                match read {
                    Ok(values) => {
                        let more = values.more;
                        let found = values.values();
                        let numbers = values.every_number();
                        self.source = Some(values);
                        match then {
                            source_values::Then::Show => {}
                            source_values::Then::Classify if found.is_empty() => {
                                self.say(texts::NO_VALUES, true)
                            }
                            source_values::Then::Classify => {
                                self.categorized.categories = categories_of(
                                    &found,
                                    &self.present,
                                    &self.categorized.categories,
                                );
                                let empty: u64 = self.source.as_ref().map_or(0, |s| {
                                    s.groups
                                        .iter()
                                        .filter(|(v, _)| v.as_deref().is_none_or(str::is_empty))
                                        .map(|(_, n)| n)
                                        .sum()
                                });
                                self.name_categories(empty);
                                self.typed.clear();
                                let words = texts::found(found.len());
                                self.say(
                                    if more {
                                        format!("{words} {}", source_values::MORE)
                                    } else {
                                        words
                                    },
                                    more,
                                );
                            }
                            source_values::Then::Graduate if numbers.is_empty() => {
                                self.say(texts::NO_VALUES, true)
                            }
                            source_values::Then::Graduate => {
                                let classes = graduated_of(
                                    &numbers,
                                    self.method,
                                    class_count(&self.count),
                                    self.ramp,
                                    &self.present,
                                );
                                let n = classes.len();
                                self.graduated.classes = classes;
                                self.typed.clear();
                                self.say(texts::classified(n, numbers.len()), false);
                            }
                        }
                    }
                    Err(why) => self.say(format!("{} {why}", source_values::UNREAD), true),
                }
            }
            Event::Classify => {
                let evaluated = self.values(src);
                let values = &evaluated.values;
                let found = unique_values(values);
                if found.is_empty() {
                    self.say(texts::NO_VALUES, true);
                } else {
                    self.categorized.categories =
                        categories_of(&found, &self.present, &self.categorized.categories);
                    let empty = values
                        .iter()
                        .filter(|v| v.as_deref().is_none_or(|v| v.trim().is_empty()))
                        .count() as u64;
                    self.name_categories(empty);
                    self.typed.clear();
                    self.say(texts::found(found.len()), false);
                }
            }
            Event::AddCategory => {
                let n = self.categorized.categories.len();
                self.categorized
                    .categories
                    .push(new_category(n, &self.present));
            }
            Event::ClearCategories => {
                self.categorized.categories.clear();
                self.typed.clear();
            }
            Event::CategoryEnabled(i, on) => {
                if let Some(k) = self.categorized.categories.get_mut(i) {
                    k.enabled = if on { None } else { Some(false) };
                }
            }
            Event::CategoryValue(i, text) => {
                if let Some(k) = self.categorized.categories.get_mut(i) {
                    k.value = text;
                }
            }
            Event::CategoryLabel(i, text) => {
                if let Some(k) = self.categorized.categories.get_mut(i) {
                    k.label = text;
                }
            }
            Event::RemoveCategory(i) => {
                if i < self.categorized.categories.len() {
                    self.categorized.categories.remove(i);
                    self.typed.clear();
                }
            }
            Event::Other(on) => {
                self.categorized.other = on.then(|| plain_symbols(OTHER_COLOR, &self.present));
            }
            Event::Method(m) => self.method = m,
            Event::Count(text) => self.count = text,
            Event::Ramp(r) => self.ramp = r,
            Event::Graduate => {
                let numbers: Vec<f64> =
                    self.numbers(src).values.iter().flatten().copied().collect();
                if numbers.is_empty() {
                    return;
                }
                let classes = graduated_of(
                    &numbers,
                    self.method,
                    class_count(&self.count),
                    self.ramp,
                    &self.present,
                );
                let n = classes.len();
                self.graduated.classes = classes;
                self.typed.clear();
                self.say(texts::classified(n, numbers.len()), false);
            }
            Event::ClassMin(i, text) => self.class_bound(i, text, true),
            Event::ClassMax(i, text) => self.class_bound(i, text, false),
            Event::ClassLabel(i, text) => {
                if let Some(c) = self.graduated.classes.get_mut(i) {
                    c.label = text;
                }
            }
            Event::RemoveClass(i) => {
                if i < self.graduated.classes.len() {
                    self.graduated.classes.remove(i);
                    self.typed.clear();
                }
            }
            Event::Rule(path, edit) => self.edit_rule(&path, edit),
            Event::AddRule => {
                self.rules
                    .push(Rule::new(new_rule_id(), "Yeni kural", false));
            }
            Event::AddElse => {
                self.rules.push(Rule::new(new_rule_id(), "Diğerleri", true));
            }
            Event::Symbol(at, class, symbol) => self.put_symbol(&at, class, symbol),
            Event::Thematic(e) => self.thematic(e, src),
            Event::Open(_)
            | Event::CopyPath
            | Event::OpenBuilder(_)
            | Event::Close
            | Event::Apply
            | Event::Done
            | Event::Discard
            | Event::Stay
            | Event::Pick(..)
            | Event::Keep(..)
            | Event::Design(..) => {}
        }
    }

    /// The typed text of an expression field.
    pub fn expr_text(&self, field: &Field) -> String {
        let d = &self.drafts;
        let value = |list: &[kentos_native_style::renderer::Field], i: usize| {
            list.get(i).map(|f| f.expr.clone()).unwrap_or_default()
        };
        match field {
            Field::Categories => self.categorized.expr.clone(),
            Field::Classes => self.graduated.expr.clone(),
            Field::Unclassed => d.unclassed.expr.clone(),
            Field::Proportional => d.proportional.expr.clone(),
            Field::BivariateX => d.bivariate.expr_x.clone(),
            Field::BivariateY => d.bivariate.expr_y.clone(),
            Field::Weight => d.heatmap.weight.clone().unwrap_or_default(),
            Field::DotValue(i) => value(&d.dot_density.fields, *i),
            Field::ChartValue(i) => value(&d.chart.fields, *i),
            Field::Rule(path) => self
                .typed
                .get(&filter_key(path))
                .cloned()
                .unwrap_or_else(|| {
                    rule_at(&self.rules, path)
                        .and_then(|r| r.filter.clone())
                        .unwrap_or_default()
                }),
        }
    }

    fn set_expr(&mut self, field: &Field, text: String) {
        let d = &mut self.drafts;
        match field {
            Field::Categories => self.categorized.expr = text,
            Field::Classes => self.graduated.expr = text,
            Field::Unclassed => d.unclassed.expr = text,
            Field::Proportional => d.proportional.expr = text,
            Field::BivariateX => d.bivariate.expr_x = text,
            Field::BivariateY => d.bivariate.expr_y = text,
            Field::Weight => {
                d.heatmap.weight =
                    (!kentos_processing::text::trim_white(&text).is_empty()).then_some(text);
            }
            Field::DotValue(i) => {
                if let Some(f) = d.dot_density.fields.get_mut(*i) {
                    f.expr = text;
                }
            }
            Field::ChartValue(i) => {
                if let Some(f) = d.chart.fields.get_mut(*i) {
                    f.expr = text;
                }
            }
            Field::Rule(path) => {
                let filter = kentos_processing::text::trim_white(&text).to_owned();
                if let Some(r) = rule_at_mut(&mut self.rules, path) {
                    r.filter = (!filter.is_empty()).then_some(filter);
                }
                self.typed.insert(filter_key(path), text);
            }
        }
    }

    /// A class bound as typed: taken when it reads as a number (a comma for the point).
    fn class_bound(&mut self, i: usize, text: String, min: bool) {
        let x = js_number(&text.replacen(',', ".", 1));
        if let Some(c) = self.graduated.classes.get_mut(i)
            && x.is_finite()
        {
            if min {
                c.min = x;
            } else {
                c.max = x;
            }
        }
        self.typed.insert(bound_key(i, min), text);
    }

    /// A slot's symbol: chosen in its menu, or from the symbol designer's Uygula.
    pub(crate) fn put_symbol(&mut self, at: &SetAt, class: GeometryClass, symbol: Option<Value>) {
        match at {
            SetAt::ClusterMark => self.drafts.cluster.symbol = symbol,
            SetAt::DisplacementCenter => self.drafts.displacement.center = symbol,
            _ => {
                if let Some(set) = self.set_mut(at) {
                    set.set(class, symbol);
                }
            }
        }
    }

    fn set_mut(&mut self, at: &SetAt) -> Option<&mut SymbolSet> {
        match at {
            SetAt::Single => Some(&mut self.single),
            SetAt::Category(i) => self
                .categorized
                .categories
                .get_mut(*i)
                .map(|k| &mut k.symbols),
            SetAt::Other => self.categorized.other.as_mut(),
            SetAt::Class(i) => self.graduated.classes.get_mut(*i).map(|c| &mut c.symbols),
            SetAt::Rule(path) => rule_at_mut(&mut self.rules, path)
                .map(|r| r.symbols.get_or_insert_with(SymbolSet::default)),
            SetAt::Unclassed => Some(&mut self.drafts.unclassed.symbols),
            SetAt::UnclassedOther => self.drafts.unclassed.other.as_mut(),
            SetAt::Proportional => Some(&mut self.drafts.proportional.symbols),
            SetAt::ProportionalOther => self.drafts.proportional.other.as_mut(),
            SetAt::Bivariate => Some(&mut self.drafts.bivariate.symbols),
            SetAt::BivariateOther => self.drafts.bivariate.other.as_mut(),
            SetAt::DotGround => Some(
                self.drafts
                    .dot_density
                    .symbols
                    .get_or_insert_with(SymbolSet::default),
            ),
            SetAt::ChartGround => Some(
                self.drafts
                    .chart
                    .symbols
                    .get_or_insert_with(SymbolSet::default),
            ),
            SetAt::Inverted => Some(&mut self.drafts.inverted.symbols),
            SetAt::ClusterMark | SetAt::DisplacementCenter => None,
        }
    }

    fn edit_rule(&mut self, path: &[usize], edit: RuleEdit) {
        let Some((&last, parent)) = path.split_last() else {
            return;
        };
        match edit {
            RuleEdit::Up | RuleEdit::Down | RuleEdit::Remove => {
                let Some(siblings) = siblings_mut(&mut self.rules, parent) else {
                    return;
                };
                match edit {
                    RuleEdit::Up if last > 0 && last < siblings.len() => {
                        siblings.swap(last, last - 1)
                    }
                    RuleEdit::Down if last + 1 < siblings.len() => siblings.swap(last, last + 1),
                    RuleEdit::Remove if last < siblings.len() => {
                        siblings.remove(last);
                    }
                    _ => return,
                }
                self.typed.clear();
            }
            RuleEdit::AddChild => {
                if let Some(r) = rule_at_mut(&mut self.rules, path) {
                    let child = Rule {
                        filter: None,
                        ..Rule::new(new_rule_id(), "Alt kural", false)
                    };
                    r.children.get_or_insert_with(Vec::new).push(child);
                }
            }
            RuleEdit::Enabled(on) => {
                if let Some(r) = rule_at_mut(&mut self.rules, path) {
                    r.enabled = if on { None } else { Some(false) };
                }
            }
            RuleEdit::Label(text) => {
                if let Some(r) = rule_at_mut(&mut self.rules, path) {
                    r.label = text;
                }
            }
            RuleEdit::Else(on) => {
                if let Some(r) = rule_at_mut(&mut self.rules, path) {
                    r.is_else = on.then_some(true);
                    if on {
                        r.filter = None;
                    }
                }
                self.typed.remove(&filter_key(path));
            }
            RuleEdit::MinScale(text) => self.rule_scale(path, text, true),
            RuleEdit::MaxScale(text) => self.rule_scale(path, text, false),
        }
    }

    /// A scale as typed, 1:N: dots and blanks between thousands are dropped,
    /// a comma is the point; empty (or not a positive number) is no bound.
    fn rule_scale(&mut self, path: &[usize], text: String, min: bool) {
        let cleaned: String = text
            .chars()
            .filter(|c| *c != '.' && !c.is_whitespace())
            .collect();
        let v = js_number(&cleaned.replacen(',', ".", 1));
        let value = (!text.trim().is_empty() && v.is_finite() && v > 0.0).then_some(v);
        if let Some(r) = rule_at_mut(&mut self.rules, path) {
            if min {
                r.min_scale = value;
            } else {
                r.max_scale = value;
            }
        }
        self.typed.insert(scale_key(path, min), text);
    }
}

/// Where a filter's typed text is kept.
fn filter_key(path: &[usize]) -> String {
    format!("filter/{path:?}")
}

/// Where a class bound's typed text is kept.
pub(super) fn bound_key(i: usize, min: bool) -> String {
    format!("{}/{i}", if min { "min" } else { "max" })
}

/// Where a rule's scale's typed text is kept.
pub(super) fn scale_key(path: &[usize], min: bool) -> String {
    format!("{}/{path:?}", if min { "minScale" } else { "maxScale" })
}

pub(super) fn rule_at<'a>(rules: &'a [Rule], path: &[usize]) -> Option<&'a Rule> {
    let (first, rest) = path.split_first()?;
    let r = rules.get(*first)?;
    if rest.is_empty() {
        Some(r)
    } else {
        rule_at(r.children(), rest)
    }
}

fn rule_at_mut<'a>(rules: &'a mut [Rule], path: &[usize]) -> Option<&'a mut Rule> {
    let (first, rest) = path.split_first()?;
    let r = rules.get_mut(*first)?;
    if rest.is_empty() {
        Some(r)
    } else {
        rule_at_mut(r.children.as_deref_mut()?, rest)
    }
}

/// The list a rule at `parent` + [i] sits in.
fn siblings_mut<'a>(rules: &'a mut Vec<Rule>, parent: &[usize]) -> Option<&'a mut Vec<Rule>> {
    match parent.split_first() {
        None => Some(rules),
        Some((first, rest)) => {
            let r = rules.get_mut(*first)?;
            siblings_mut(r.children.get_or_insert_with(Vec::new), rest)
        }
    }
}

/// Whether two renderers' JSON are the same, numbers by their value: a draft writes its
/// numbers as floats, a file may hold whole ones (4000 and 4000.0 alike).
fn same_json(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same_json(p, q))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, v)| y.get(k).is_some_and(|w| same_json(v, w)))
        }
        _ => a == b,
    }
}

fn same_renderer(a: &Option<Value>, b: &Option<Value>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => same_json(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// The kind of a renderer read.
fn kind_of(r: &Renderer) -> Kind {
    match r {
        Renderer::Single(_) => Kind::Single,
        Renderer::Categorized(_) => Kind::Categorized,
        Renderer::Graduated(_) => Kind::Graduated,
        Renderer::Rules(_) => Kind::Rules,
        Renderer::Unclassed(_) => Kind::Unclassed,
        Renderer::Proportional(_) => Kind::Proportional,
        Renderer::Bivariate(_) => Kind::Bivariate,
        Renderer::DotDensity(_) => Kind::DotDensity,
        Renderer::Chart(_) => Kind::Chart,
        Renderer::Heatmap(_) => Kind::Heatmap,
        Renderer::Cluster(_) => Kind::Cluster,
        Renderer::Displacement(_) => Kind::Displacement,
        Renderer::Inverted(_) => Kind::Inverted,
    }
}

/// The objects' attribute names in Turkish order (the web's `fields()`).
fn field_names(entities: &[&Entity]) -> Vec<String> {
    let mut names: Vec<String> = entities
        .iter()
        .flat_map(|e| e.base().attrs.keys().cloned())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect();
    names.sort_by(|a, b| classify::compare_text(a, b));
    names
}

/// The attribute most objects have: a good first guess for categories (`guessField`).
fn guess_field(entities: &[&Entity]) -> String {
    let mut order: Vec<(&str, usize)> = Vec::new();
    for e in entities {
        for k in e.base().attrs.keys() {
            match order.iter_mut().find(|(n, _)| *n == k.as_str()) {
                Some((_, c)) => *c += 1,
                None => order.push((k, 1)),
            }
        }
    }
    order.sort_by_key(|o| std::cmp::Reverse(o.1));
    order
        .first()
        .map(|(k, _)| (*k).to_owned())
        .unwrap_or_default()
}

impl App {
    /// Katman stili for layer `id` (the Katmanlar menu's), or the active layer (`style.layerStyle`).
    /// After a write of values (a form's Kaydet): the objects of `uids` their layer's categorized or graduated style
    /// no longer draws (a value no enabled category or class takes, Diğer değerler off), said with the way back, or
    /// none. An object that vanishes from the map is not taken for deleted.
    pub(crate) fn unstyled_note(&self, uids: &[String]) -> Option<String> {
        let doc = self.document.as_ref()?;
        let src = Source {
            doc: &doc.model,
            store: self.spatial.store(),
        };
        let mut missed: Vec<(String, String)> = Vec::new();
        for uid in uids {
            let Some(e) = kentos_domain::Uuid::parse_str(uid)
                .ok()
                .and_then(|u| doc.model.slot_of(u))
                .and_then(|s| doc.model.get(s))
            else {
                continue;
            };
            if !drawable(&[e])[0] {
                continue;
            }
            let layers = doc.model.layers();
            let Some(node) = layers.get(&e.base().layer_id) else {
                continue;
            };
            let Some(renderer) = node
                .style
                .renderer
                .as_ref()
                .and_then(|v| Renderer::from_value(v).ok())
            else {
                continue;
            };
            let value = match &renderer {
                Renderer::Categorized(c) if c.other.is_none() && !c.expr.trim().is_empty() => {
                    let v = src
                        .scope(|scope| values_of(&[e], c.expr.trim(), scope))
                        .values
                        .into_iter()
                        .next()
                        .flatten()
                        .unwrap_or_default();
                    let drawn = c
                        .categories
                        .iter()
                        .find(|k| k.value == v)
                        .is_some_and(|k| k.enabled != Some(false));
                    (!drawn).then_some(v)
                }
                Renderer::Graduated(g) if !g.expr.trim().is_empty() => {
                    let n = src
                        .scope(|scope| classify::numbers_of(&[e], g.expr.trim(), scope))
                        .values
                        .into_iter()
                        .next();
                    let last = g.classes.len().wrapping_sub(1);
                    let taken = n.is_some_and(|n| {
                        g.classes
                            .iter()
                            .enumerate()
                            .any(|(i, k)| n >= k.min && (n < k.max || (i == last && n <= k.max)))
                    });
                    (!taken).then(|| n.map_or_else(String::new, |n| n.to_string()))
                }
                _ => None,
            };
            if let Some(v) = value {
                missed.push((node.name.clone(), v));
            }
        }
        let (layer, value) = missed.first()?;
        let shown = if value.is_empty() {
            "boş değer".to_owned()
        } else {
            format!("“{value}”")
        };
        Some(format!(
            "{} nesne haritada görünmüyor: “{layer}” katmanının stili {shown} için sembol tanımlamıyor (Diğer değerler kapalı). \
             Katman stili'nde değerleri yeniden sınıflandırın ya da Diğer değerler'i açın.",
            missed.len()
        ))
    }

    pub(crate) fn open_layer_style(&mut self, id: Option<String>) {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        let id = id.unwrap_or_else(|| doc.model.layers().active().to_owned());
        match LayerStyleWindow::open(&doc.model, &id) {
            Ok(mut window) => {
                // The program's own kinds (module_surfaces.rs), and labels where the layer menu has them
                // (docs/adr/9316).
                window.thematic = self.shows_thematic_renderers();
                window.labels = self.shows_layer_entry(crate::layer_entries::LayerEntry::Labels);
                self.cad.styles.layer_style = Some(window);
                self.show(&LAYER_STYLE);
            }
            Err(why) => self.warn(why),
        }
    }

    /// Whether the window may close now (Esc, Vazgeç, the backdrop): with
    /// changes not applied it asks first; asked, Esc answers “stay”.
    pub(crate) fn layer_style_may_close(&mut self) -> bool {
        let Some(window) = &mut self.cad.styles.layer_style else {
            return true;
        };
        if window.asking {
            window.asking = false;
            return false;
        }
        if window.unapplied() {
            window.asking = true;
            return false;
        }
        self.cad.styles.layer_style = None;
        true
    }

    /// Whether the style window is a data layer's: its classes' values come from its source (docs/adr/9110 §1).
    /// Katman stili opened by any way (the menu, Katman özellikleri, the command) with a data layer's counts asked of
    /// its source at once (docs/adr/9361): opening without the read left the Nesne column at naught.
    pub(crate) fn open_layer_style_counted(&mut self, id: Option<String>) -> Task<Message> {
        self.open_layer_style(id);
        self.read_layer_style_values(source_values::Then::Show)
    }

    fn layer_style_reads_source(&self) -> bool {
        self.cad
            .styles
            .layer_style
            .as_ref()
            .is_some_and(|w| w.data.is_some())
    }

    /// A data layer's field values read off the interface's thread (docs/adr/9110 §1): the categories' field for
    /// Değerlerden sınıfla, the classes' for Sınıfla; on opening, the style's own for the Nesne column. Only a field of
    /// the table: an expression is the language's, asked of rows the source does not hand over whole.
    fn read_layer_style_values(&mut self, then: source_values::Then) -> Task<Message> {
        use source_values::Then;
        let Some(w) = self.cad.styles.layer_style.as_mut() else {
            return Task::none();
        };
        let Some(data) = w.data.clone() else {
            return Task::none();
        };
        let field = match (then, w.kind) {
            (Then::Classify, _) | (Then::Show, Kind::Categorized) => {
                w.categorized.expr.trim().to_owned()
            }
            (Then::Graduate, _) | (Then::Show, Kind::Graduated) => {
                w.graduated.expr.trim().to_owned()
            }
            (Then::Show, _) => return Task::none(),
        };
        let is_field = self
            .document
            .as_ref()
            .and_then(|d| d.model.layers().get(&w.layer))
            .is_some_and(|n| n.fields.iter().any(|f| f.name == field));
        if !is_field {
            if then != Then::Show {
                w.say(source_values::FIELD_ONLY, true);
            }
            return Task::none();
        }
        w.reading = true;
        if then != Then::Show {
            w.say(source_values::READING, false);
        }
        crate::db_connections::off_thread(
            move || source_values::read(&data, &field, then),
            move |read| {
                Message::Cad(crate::cad::Event::LayerStyle(Event::SourceValues(
                    then, read,
                )))
            },
        )
    }

    pub(crate) fn layer_style_event(&mut self, event: Event) -> Task<Message> {
        let event = match event {
            Event::OpenBuilder(field) => return self.open_builder_for_layer_style(field),
            Event::Open(id) => return self.open_layer_style_counted(id),
            Event::Recount => return self.read_layer_style_values(source_values::Then::Show),
            // A data layer's classes are made from its source's values (docs/adr/9110 §1).
            Event::Classify if self.layer_style_reads_source() => {
                return self.read_layer_style_values(source_values::Then::Classify);
            }
            Event::Graduate if self.layer_style_reads_source() => {
                return self.read_layer_style_values(source_values::Then::Graduate);
            }
            // The library's windows (style/manager/).
            Event::Pick(at, class, title, current) => {
                return self.pick_for_slot(at, class, &title, current);
            }
            Event::Keep(at, class, title, symbol) => {
                self.keep_slot_symbol(at, class, &title, symbol);
                return Task::none();
            }
            // Sembol tasarımcısı over the window (style/designer/).
            Event::Design(at, class, title, symbol) => {
                self.open_slot_designer(at, class, title, symbol);
                return Task::none();
            }
            other => other,
        };
        let (Some(window), Some(doc)) = (&mut self.cad.styles.layer_style, &mut self.document)
        else {
            return Task::none();
        };
        match event {
            Event::Close => self.close_dialog(),
            Event::Discard => {
                self.cad.styles.layer_style = None;
                self.dialog = None;
            }
            Event::Stay => window.asking = false,
            // The kinds do not change under the question.
            Event::Step(_) if window.asking => {}
            Event::Apply => {
                window.apply(&mut doc.model);
            }
            // Tamam writes the style and closes the window; the notice names the layer by its path (T26).
            Event::Done => {
                window.asking = false;
                let path = doc.model.layers().path(&window.layer);
                if window.apply(&mut doc.model) {
                    self.cad.styles.layer_style = None;
                    self.dialog = None;
                    self.toast_saved(
                        "Katman stili uygulandı",
                        format!("“{path}” katmanına; Ctrl+Z geri alır."),
                    );
                }
            }
            Event::CopyPath => {
                let path = doc.model.layers().path(&window.layer);
                self.say(
                    kentos_interaction::Level::Success,
                    format!("Katmanın yolu panoya kopyalandı: {path}"),
                );
                return iced::clipboard::write(path);
            }
            e => {
                let src = Source {
                    doc: &doc.model,
                    store: self.spatial.store(),
                };
                window.edit(e, &src);
            }
        }
        Task::none()
    }
}
