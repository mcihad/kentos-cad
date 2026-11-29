//! Uygulama durumu ve güncelleme mantığı.

use std::path::PathBuf;
use std::time::Duration;

use iced::keyboard::Modifiers;
use iced::{Event, Point, Size, Subscription, Task, Theme, event, keyboard, window};

use kentos_ui::attribute::query::Edit;
use kentos_ui::attribute::{DateTime, Field, FieldKind, ObjectId, Query, Value, text};
use kentos_ui::spatial::model_space::{self, Backdrop, Options};
use kentos_ui::spatial::{
    Bounds, Draft, Feature, FeatureRef, Geometry, Layer, LonLat, Measurement, Selection,
    SelectionMode, Tool, Viewport, feature, format, query,
};
use kentos_ui::theme::typography::{self, Typography};
use kentos_ui::theme::{self, Accent, Mode};
use kentos_ui::widget::command_line::{self, Entry};
use kentos_ui::widget::docking::{self, Docks};
use kentos_ui::widget::floating::{self, Windows};
use kentos_ui::widget::tree_view::{self, Place};
use kentos_ui::widget::{Toast, Toasts, assets, inspector};

use crate::command::{self, Command};
use crate::gallery::{Demo, Gallery, Page};
use crate::import::{self, ImportWizard};
use crate::jobs::{JobKind, Jobs, Outcome};
use crate::layer_tree::{self, LayerTree, NodeId};
use crate::message::{
    AppCommand, Confirmation, CoordinateFormat, DockPanel, Keyword, Message, Pane, Pending,
    QueryPurpose, RECENT_DRAWINGS, RibbonTab, Setting, SizeStep,
};
use crate::properties::{self, LayerProperties};
use crate::sample;
use crate::settings::Settings;
use crate::sheets::Sheets;
use crate::table::{self, TableView};
use crate::view::library;

// The type's methods by topic (plan/bakim.md BK-40).
mod commands;
mod editing;
mod tables;
mod update;

/// Çizim araçlarının geometri eklediği katman; listenin en üstündedir.
pub const DRAWING_LAYER: usize = 0;

/// Yerel saat dilimi: Türkiye (UTC+3), dakika olarak.
pub const TIME_ZONE: i32 = 180;

/// Pencerenin açılış boyutu.
pub const WINDOW_SIZE: Size = Size::new(1440.0, 900.0);

/// Komut kutusunun giriş kimliği: odaklamak ve komut listesini açmak için.
pub const COMMAND_INPUT: &str = "komut-kutusu";

const INITIAL_CENTER: LonLat = LonLat::new(32.0, 39.0);
const INITIAL_ZOOM: f64 = 6.0;

/// Yakınlaştır/uzaklaştır düğmelerinin adımı.
const ZOOM_STEP: f64 = 0.8;

/// Odaklanırken kenarlarda bırakılan boşluk ve noktalardaki en az
/// yakınlaştırma.
const FOCUS_PADDING: f32 = 140.0;
const FOCUS_ZOOM: f64 = 12.0;

/// Komut geçmişinde tutulan en fazla satır.
const HISTORY_LIMIT: usize = 80;

/// ViewCube'un her karede döndüğü açı (radyan).
const CUBE_SPEED: f32 = 0.012;

/// Arka plandaki işlerin bir adımı.
const JOB_STEP: Duration = Duration::from_millis(100);

/// KentOS CAD: kentos-ui bileşenlerinin vitrin uygulaması.
pub struct Showcase {
    pub(crate) viewport: Viewport,
    pub(crate) layers: Vec<Layer>,
    /// Katmanların gruplar hâlindeki ağacı ve görünürlükleri.
    pub(crate) layer_tree: LayerTree,
    pub(crate) active_layer: usize,
    pub(crate) selection: Selection,
    pub(crate) hover: Option<FeatureRef>,
    /// İmleç model alanındayken altındaki koordinat.
    pub(crate) cursor: Option<LonLat>,
    /// İmlecin model alanındaki son konumu; imleç dışarıdayken durum
    /// çubuğunda soluk gösterilir.
    pub(crate) last_cursor: Option<LonLat>,
    pub(crate) coordinate_format: CoordinateFormat,
    /// Basılı değiştirici tuşlar; tabloda Shift ve Ctrl ile seçim için.
    modifiers: Modifiers,

    pub(crate) inspector: inspector::State,
    /// Haritadan varlık seçimi sürüyorsa ayrıntıları.
    pub(crate) picking: Option<Pick>,
    /// Katmanların tablo ayarları; katmanlarla aynı sırada.
    pub(crate) tables: Vec<TableView>,
    /// Açık "Öznitelikle seç" ya da "Tabloyu filtrele" penceresi.
    pub(crate) query: Option<QueryDialog>,

    pub(crate) tool: Tool,
    pub(crate) measurement: Measurement,
    pub(crate) draft: Draft,
    drawn_count: usize,

    pub(crate) options: Options,
    pub(crate) view_cube: bool,
    pub(crate) cube_rotation: f32,
    pub(crate) mode: Mode,
    /// Vurgu rengi ve harita zemini.
    pub(crate) accent: Accent,
    pub(crate) backdrop: Backdrop,
    /// Yazı ailesi ve boyutu; kütüphanenin genel yazı ayarıyla aynıdır.
    pub(crate) typography: Typography,
    /// Yuvadaki paneller: katmanlar, özellikler, öznitelik tablosu,
    /// görevler.
    pub(crate) docks: Docks<DockPanel>,
    /// Ayarların saklandığı dosya; yoksa ayarlar saklanmaz (testler, ekransız
    /// görüntü).
    settings_path: Option<PathBuf>,

    pub(crate) ribbon_tab: RibbonTab,
    /// Şerit daraltılmış: yalnızca sekmeler görünür.
    pub(crate) ribbon_collapsed: bool,
    /// Hızlı erişim düğmelerinin görünürlüğü (dışa aktar, geri al, tümünü
    /// gör, kısayollar).
    pub(crate) quick: [bool; 4],
    pub(crate) app_menu_open: bool,
    pub(crate) app_menu_hover: Option<AppCommand>,
    pub(crate) help_open: bool,

    pub(crate) command_input: String,
    pub(crate) history: Vec<Entry>,
    /// Komut geçmişi açık mı (F2).
    pub(crate) command_expanded: bool,
    /// Seçenek bekleyen komut (YAZITIPI, PUNTO).
    pub(crate) pending: Option<Pending>,

    pub(crate) gallery: Gallery,
    /// Model görüntüleyici sayfasının örneği: sayfa ilk açılınca okunur (model_demo.rs).
    pub(crate) model_demo: Option<Box<crate::model_demo::ModelDemo>>,
    pub(crate) python_studio: crate::python::Studio,
    pub(crate) ai_studio: crate::ai::Studio,

    /// Harita üstündeki kayan araç pencereleri.
    pub(crate) windows: Windows<Pane>,
    /// Koordinata git penceresinde yazılanlar.
    pub(crate) go_to: GoTo,

    /// Haritanın köşesindeki bildirimler.
    pub(crate) toasts: Toasts<Message>,
    /// Son silinen çizimler; bildirimdeki "Geri al" onları geri koyar.
    deleted: Vec<Feature>,
    /// Arka plandaki işler: dışa aktarma, dizin, içe aktarma.
    pub(crate) jobs: Jobs,
    /// Onay bekleyen iş; onay kutusu açıktır.
    pub(crate) confirm: Option<Confirmation>,
    /// Örnek verinin salt okunur olduğunu anlatan şerit görünür mü.
    pub(crate) read_only_notice: bool,
    /// Açık veri içe aktarma sihirbazı.
    pub(crate) import: Option<ImportWizard>,
    /// Açık katman özellikleri penceresi.
    pub(crate) properties: Option<LayerProperties>,
    /// Katmanların kaynağı, katmanlarla aynı sırada.
    pub(crate) sources: Vec<String>,
    /// Model alanı ve düzen (pafta) sekmeleri.
    pub(crate) sheets: Sheets,
    /// Yerinde yeniden adlandırılan düğüm ve yazılan ad.
    pub(crate) renaming: Option<(NodeId, String)>,
    /// Son tıklanan yer bir ağaç (katman ağacı ya da galerideki örnek): F2
    /// seçili düğümü yeniden adlandırır.
    tree_focused: bool,
    /// Dairesel araç menüsü açık mı (Boşluk).
    pub(crate) radial_open: bool,
    /// Düzende cetveller gösteriliyor mu (Ctrl+R).
    pub(crate) rulers: bool,
    /// Kitaplık paneli ve Nokta aracıyla yerleştirilecek blok.
    pub(crate) library: Library,
    pub(crate) pending_block: Option<usize>,
    /// Zemin karşılaştırması açık mı ve perdenin yeri (0 sol, 1 sağ).
    pub(crate) compare: bool,
    pub(crate) compare_split: f32,
}

/// Kitaplık panelinin durumu: seçili blok, arama, kategori ve görünüm.
#[derive(Debug, Clone, Default)]
pub(crate) struct Library {
    pub selected: Option<usize>,
    pub search: String,
    pub category: Option<String>,
    pub view: assets::View,
}

/// Koordinata git penceresinin alanları.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GoTo {
    pub latitude: String,
    pub longitude: String,
}

impl GoTo {
    /// Enlem: boşsa `Ok(None)`, hatalıysa nedeni.
    pub fn latitude(&self) -> Result<Option<f64>, String> {
        degrees(&self.latitude, "Enlem", 90.0)
    }

    pub fn longitude(&self) -> Result<Option<f64>, String> {
        degrees(&self.longitude, "Boylam", 180.0)
    }

    /// İki alan da doğru yazıldıysa konum.
    pub fn location(&self) -> Option<LonLat> {
        match (self.latitude(), self.longitude()) {
            (Ok(Some(lat)), Ok(Some(lon))) => Some(LonLat::new(lon, lat)),
            _ => None,
        }
    }
}

/// Ondalık derece; virgül de ondalık ayırıcı sayılır.
fn degrees(text: &str, name: &str, limit: f64) -> Result<Option<f64>, String> {
    let text = text.trim();

    if text.is_empty() {
        return Ok(None);
    }

    let value: f64 = text
        .replace(',', ".")
        .parse()
        .map_err(|_| format!("{name} ondalık derece olmalı (ör. 39.92)."))?;

    if !value.is_finite() || value.abs() > limit {
        return Err(format!("{name} −{limit} ile {limit} arasında olmalı."));
    }

    Ok(Some(value))
}

/// Haritadan varlık seçimi: nesne inceleyicideki bir başvuru alanının
/// değeri, model alanında hedef katmandan bir öğeye tıklanarak seçilir.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    /// Değeri değişecek öğe.
    pub subject: FeatureRef,
    /// Başvuru alanı.
    pub field: usize,
    /// Seçilecek öğenin katmanı.
    pub target: usize,
    /// İmlecin yanında gösterilen istem.
    pub prompt: String,
}

/// "Öznitelikle seç" ya da "Tabloyu filtrele" penceresi.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryDialog {
    pub purpose: QueryPurpose,
    /// Sorgulanan katman.
    pub layer: usize,
    pub query: Query,
    /// Bulunan öğelerin seçimle birleşme yöntemi; yalnızca seçimde.
    pub mode: SelectionMode,
}

impl Showcase {
    pub fn new() -> Self {
        let mut layers = vec![sample::drawing_layer()];
        layers.extend(sample::layers());

        let feature_count: usize = layers.iter().map(|layer| layer.features.len()).sum();
        let sources = (0..layers.len())
            .map(|index| {
                if index == DRAWING_LAYER {
                    "Bu oturumda çizildi; bellekte".to_owned()
                } else {
                    "Türkiye örnek verisi; bellekte".to_owned()
                }
            })
            .collect();

        let history = vec![
            Entry::Output(format!(
                "KentOS CAD hazır: {} katman, {feature_count} öğe yüklendi.",
                layers.len()
            )),
            Entry::Output(
                "Komut için yazmaya başlayın. Komut kutusunda ↓ bütün komutları, ↑ öncekileri getirir."
                    .to_owned(),
            ),
        ];

        let mut layer_tree = sample::layer_tree();
        layer_tree.selected = Some(NodeId::Layer(DRAWING_LAYER + 1));

        let viewport = Viewport::new(INITIAL_CENTER, INITIAL_ZOOM, Size::new(900.0, 640.0));

        Self {
            viewport,
            layer_tree,
            active_layer: DRAWING_LAYER + 1,
            selection: Selection::new(),
            hover: None,
            cursor: None,
            last_cursor: None,
            coordinate_format: CoordinateFormat::default(),
            modifiers: Modifiers::default(),
            inspector: inspector::State::new(),
            picking: None,
            tables: vec![TableView::default(); layers.len()],
            query: None,
            layers,
            tool: Tool::Select,
            measurement: Measurement::new(),
            draft: Draft::new(),
            drawn_count: 0,
            options: Options::default(),
            view_cube: true,
            cube_rotation: 0.6,
            mode: Mode::Dark,
            accent: Accent::default(),
            backdrop: Backdrop::default(),
            typography: typography::current(),
            docks: DockPanel::layout(),
            settings_path: None,
            ribbon_tab: RibbonTab::Home,
            ribbon_collapsed: false,
            quick: [true; 4],
            app_menu_open: false,
            app_menu_hover: None,
            help_open: false,
            command_input: String::new(),
            history,
            command_expanded: false,
            pending: None,
            gallery: Gallery::default(),
            model_demo: None,
            python_studio: crate::python::Studio::default(),
            ai_studio: crate::ai::Studio::default(),
            windows: Windows::new(),
            go_to: GoTo::default(),
            toasts: Toasts::new(),
            deleted: Vec::new(),
            jobs: Jobs::default(),
            confirm: None,
            read_only_notice: false,
            import: None,
            properties: None,
            sources,
            sheets: Sheets::new(viewport),
            renaming: None,
            tree_focused: false,
            radial_open: false,
            rulers: true,
            library: Library::default(),
            pending_block: None,
            compare: false,
            compare_split: 0.5,
        }
    }

    /// Saklanan ayarlarla açılış: tema ve yazı ayarı dosyadan gelir,
    /// değişiklikler aynı dosyaya yazılır. Yazı ayarı pencere açılmadan
    /// verilmiş olmalıdır.
    pub fn boot(settings: Settings, path: Option<PathBuf>) -> Self {
        Self {
            mode: settings.mode,
            accent: settings.accent,
            backdrop: settings.backdrop,
            typography: typography::current(),
            docks: settings.docks,
            settings_path: path,
            ..Self::new()
        }
    }

    pub fn theme(&self) -> Theme {
        theme::theme(self.mode, self.accent)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![event::listen_with(keyboard_event)];
        if self.ribbon_tab == RibbonTab::Gallery
            && self.gallery.page == Page::Ai
            && self.ai_studio.playing()
        {
            subscriptions.push(
                iced::time::every(Duration::from_millis(30))
                    .map(|now| Message::AiStudio(crate::ai::Event::Tick(now))),
            );
        }
        if self.ribbon_tab == RibbonTab::Gallery
            && self.gallery.page == Page::Python
            && self.python_studio.wants_completion()
        {
            subscriptions.push(
                iced::time::every(Duration::from_millis(90))
                    .map(|_| Message::PythonStudio(crate::python::Event::CompletionTick)),
            );
        }

        if self.view_cube {
            subscriptions.push(iced::time::every(Duration::from_millis(33)).map(|_| Message::Tick));
        }

        // Galerideki zaman çizelgeleri yalnızca oynatılırken ilerletilir.
        if self.ribbon_tab == RibbonTab::Gallery && self.gallery.is_playing() {
            subscriptions.push(
                iced::time::every(Duration::from_millis(16))
                    .map(|now| Message::Gallery(Demo::Tick(now))),
            );
        }

        // Arka plandaki işler yalnızca sürerken ilerletilir.
        if self.jobs.is_busy() {
            subscriptions.push(iced::time::every(JOB_STEP).map(|_| Message::JobTick));
        }

        Subscription::batch(subscriptions)
    }

    // --- Model alanı -----------------------------------------------------

    // --- Kayan pencereler -----------------------------------------------

    // --- İçe aktarma ve katman özellikleri -----------------------------

    // --- Arka plandaki işler -------------------------------------------

    // --- Seçim -----------------------------------------------------------

    // --- Öznitelikler ----------------------------------------------------

    // --- Öznitelik tablosu ve sorgular -----------------------------------

    // --- Katman ağacı ----------------------------------------------------

    // --- Görünüm ---------------------------------------------------------

    // --- Ayarlar ---------------------------------------------------------

    // --- Komutlar --------------------------------------------------------
}

/// Değiştirici tuşlara göre seçim yöntemi: Shift ekler, Ctrl çıkarır.
fn selection_mode(modifiers: Modifiers) -> SelectionMode {
    if modifiers.shift() {
        SelectionMode::Add
    } else if modifiers.command() {
        SelectionMode::Remove
    } else {
        SelectionMode::New
    }
}

/// Nesne inceleyicinin öğe anahtarı: katman sırası ve öğe numarası.
fn inspector_key(reference: FeatureRef) -> u64 {
    ((reference.layer as u64) << 48) | reference.id.0
}

/// Öğelerin tamamını kapsayan kutu.
fn bounds_of(layers: &[Layer], references: impl IntoIterator<Item = FeatureRef>) -> Option<Bounds> {
    references
        .into_iter()
        .filter_map(|reference| reference.resolve(layers))
        .filter_map(|(_, feature)| feature.bounds())
        .reduce(Bounds::union)
}

/// Tek, boş koşullu sorgu; pencere boş açılmasın.
fn starter_query(schema: &[Field]) -> Query {
    let mut query = Query::default();
    query.apply(Edit::Add, schema);
    query
}

/// Yerinde adlandırma kutusunu odaklar ve adı seçer.
fn focus_rename() -> Task<Message> {
    Task::batch([
        iced::widget::operation::focus(tree_view::RENAME),
        iced::widget::operation::select_all(tree_view::RENAME),
    ])
}

/// Klavye: değiştirici tuşlar her zaman izlenir; kısayollar yalnızca olayı
/// bir bileşen (ör. metin girişi) kullanmadıysa çalışır.
fn keyboard_event(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let Event::Keyboard(event) = event else {
        return None;
    };

    match event {
        keyboard::Event::ModifiersChanged(modifiers) => Some(Message::ModifiersChanged(modifiers)),
        keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(keyboard::key::Named::Space),
            repeat,
            modifiers,
            ..
        } if status == event::Status::Ignored => {
            (!repeat && modifiers.is_empty()).then_some(Message::RadialOpened)
        }
        keyboard::Event::KeyPressed {
            key,
            modifiers,
            text,
            ..
        } if status == event::Status::Ignored => {
            shortcut(key.as_ref(), modifiers).or_else(|| typed(text.as_deref(), modifiers))
        }
        _ => None,
    }
}

/// CAD'deki gibi komut kutusu odakta değilken de yazılanlar komut kutusuna
/// gider: "l" yazıp Enter'a basmak çizgi aracını seçer.
fn typed(text: Option<&str>, modifiers: Modifiers) -> Option<Message> {
    let text = text?;

    let printable = !text.is_empty()
        && text
            .chars()
            .all(|character| !character.is_control() && !character.is_whitespace());

    (printable && !modifiers.command() && !modifiers.alt() && !modifiers.logo())
        .then(|| Message::CommandTyped(text.to_owned()))
}

/// CAD kısayolları: Esc, Delete, Ctrl+A (tümünü seç), F1 (yardım), Ctrl+F1
/// (şeridi daralt), F2 (komut geçmişi; ağaçta seçili düğümü adlandırır), F3
/// (yakalama), F7 (ızgara); Ctrl +, Ctrl − ve Ctrl 0 yazı boyutunu
/// değiştirir; Ctrl+R düzenin cetvellerini açıp kapatır. Boşluk dairesel
/// araç menüsünü açar (`keyboard_event`).
fn shortcut(key: keyboard::Key<&str>, modifiers: Modifiers) -> Option<Message> {
    use keyboard::Key;
    use keyboard::key::Named;

    match key {
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Enter) => Some(Message::EnterPressed),
        Key::Named(Named::Delete) => Some(Message::DeleteSelection),
        Key::Named(Named::F1) if modifiers.command() => Some(Message::RibbonCollapsed),
        Key::Character("r" | "R") if modifiers.command() => Some(Message::RulersToggled),
        Key::Named(Named::F1) => Some(Message::HelpToggled),
        Key::Named(Named::F2) => Some(Message::F2Pressed),
        Key::Named(Named::F3) => Some(Message::Toggle(Setting::Snap)),
        Key::Named(Named::F7) => Some(Message::Toggle(Setting::Grid)),
        Key::Character("a" | "A") if modifiers.command() => Some(Message::SelectAll),
        Key::Character("+" | "=") if modifiers.command() => {
            Some(Message::TextSize(SizeStep::Larger))
        }
        Key::Character("-") if modifiers.command() => Some(Message::TextSize(SizeStep::Smaller)),
        Key::Character("0") if modifiers.command() => Some(Message::TextSize(SizeStep::Default)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submit(app: &mut Showcase, input: &str) {
        let _ = app.update(Message::CommandInput(input.to_owned()));
        let _ = app.update(Message::CommandSubmitted);
    }

    fn picked(app: &mut Showcase, lon: f64, lat: f64) {
        let _ = app.update(Message::ModelSpace(model_space::Event::PointPicked(
            LonLat::new(lon, lat),
        )));
    }

    #[test]
    fn typed_keywords_answer_the_prompt() {
        let mut app = Showcase::new();

        submit(&mut app, "pl");
        assert_eq!(app.tool, Tool::Polyline);

        picked(&mut app, 32.85, 39.93);
        picked(&mut app, 35.48, 38.72);
        submit(&mut app, "g");
        assert_eq!(app.draft.points().len(), 1);

        // Boş Enter çizimi bitirir; tek noktalı çoklu çizgi atılır.
        submit(&mut app, "");
        assert!(app.draft.is_empty());

        // Esc etkin komuttan çıkar.
        let _ = app.update(Message::Escape);
        assert_eq!(app.tool, Tool::Select);
    }

    #[test]
    fn coordinates_add_points_or_center_the_view() {
        let mut app = Showcase::new();

        submit(&mut app, "39.92, 32.85");
        assert_eq!(app.viewport.center, LonLat::new(32.85, 39.92));

        submit(&mut app, "nokta");
        submit(&mut app, "41,01 28,98");

        let drawings = &app.layers[DRAWING_LAYER].features;
        assert_eq!(drawings.len(), 1);
    }

    #[test]
    fn typeface_command_waits_for_an_option() {
        let mut app = Showcase::new();

        submit(&mut app, "yazitipi");
        assert_eq!(app.pending, Some(Pending::Typeface));
        assert!(
            app.prompt()
                .is_some_and(|prompt| prompt.find("inter").is_some())
        );

        // Esc bekleyen komutu bırakır; yazı ayarı değişmez.
        let _ = app.update(Message::Escape);
        assert_eq!(app.pending, None);

        submit(&mut app, "punto");
        assert_eq!(app.pending, Some(Pending::TextSize));
    }

    #[test]
    fn tree_nodes_are_renamed_moved_locked_and_made_unselectable() {
        let mut app = Showcase::new();
        let key = |entry: layer_tree::Entry| entry.key();

        // Menüden yeniden adlandırma; boş ad eski adı bırakır.
        let _ = app.update(Message::RenameStarted(NodeId::Layer(DRAWING_LAYER)));
        let _ = app.update(Message::RenameInput("  Taslaklar ".to_owned()));
        let _ = app.update(Message::RenameSubmitted);
        assert_eq!(app.layers[DRAWING_LAYER].name, "Taslaklar");

        let _ = app.update(Message::RenameStarted(NodeId::Group(0)));
        let _ = app.update(Message::RenameInput(String::new()));
        let _ = app.update(Message::RenameSubmitted);
        assert_eq!(app.layer_tree.groups[0].name, "Yerleşim");

        // F2: ağaçta seçili düğüm varsa adlandırır, yoksa geçmişi açar; Esc
        // vazgeçer.
        let _ = app.update(Message::F2Pressed);
        assert!(app.command_expanded);
        let _ = app.update(Message::TreeSelected(NodeId::Group(1)));
        let _ = app.update(Message::F2Pressed);
        assert!(matches!(app.renaming, Some((NodeId::Group(1), _))));
        let _ = app.update(Message::Escape);
        assert!(app.renaming.is_none());

        // Karayolları, Yerleşim grubunun içine; grup kendi altına gidemez.
        let roads = key(layer_tree::Entry::Layer(3));
        let settlement = key(layer_tree::Entry::Group(0));
        let _ = app.update(Message::TreeMoved(roads, settlement, Place::Into));
        assert_eq!(app.layer_tree.parent(layer_tree::Entry::Layer(3)), Some(0));

        let country = key(layer_tree::Entry::Group(5));
        let _ = app.update(Message::TreeMoved(country, settlement, Place::Into));
        assert_eq!(app.layer_tree.parent(layer_tree::Entry::Group(5)), None);

        // Kilitli çizim katmanına nokta eklenmez.
        let _ = app.update(Message::LayerLocked(DRAWING_LAYER));
        submit(&mut app, "nokta");
        picked(&mut app, 32.85, 39.93);
        assert!(app.layers[DRAWING_LAYER].features.is_empty());

        let _ = app.update(Message::LayerLocked(DRAWING_LAYER));
        picked(&mut app, 32.85, 39.93);
        assert_eq!(app.layers[DRAWING_LAYER].features.len(), 1);

        // Seçilemeyen katmanın öğesine tıklamak seçmez.
        let _ = app.update(Message::LayerSelectable(DRAWING_LAYER));
        let _ = app.update(Message::ToolSelected(Tool::Select));
        app.selection.clear();
        let point = app.viewport.project(LonLat::new(32.85, 39.93));
        let hit = app.hit(point);
        assert!(hit.is_none_or(|hit| hit.layer != DRAWING_LAYER));
    }

    #[test]
    fn the_radial_menu_opens_only_on_the_drawing_and_closes() {
        let mut app = Showcase::new();

        let _ = app.update(Message::RadialOpened);
        assert!(app.radial_open);
        let _ = app.update(Message::ToolSelected(Tool::Line));
        let _ = app.update(Message::RadialClosed);
        assert!(!app.radial_open);
        assert_eq!(app.tool, Tool::Line);

        // Komut yazılırken Boşluk menüyü açmaz.
        let _ = app.update(Message::CommandInput("koordinat".to_owned()));
        let _ = app.update(Message::RadialOpened);
        assert!(!app.radial_open);

        let _ = app.update(Message::CommandInput(String::new()));
        let _ = app.update(Message::RibbonTabSelected(RibbonTab::Gallery));
        let _ = app.update(Message::RadialOpened);
        assert!(!app.radial_open);
    }

    #[test]
    fn the_mini_toolbar_follows_the_selection_in_the_select_tool() {
        let mut app = Showcase::new();

        assert!(app.selection_anchor().is_none());

        let road = FeatureRef::new(3, ObjectId(2));
        let _ = app.update(Message::LayerActivated(3));
        let _ = app.update(Message::TableRowPressed(road));
        let anchor = app.selection_anchor().expect("seçim var");
        assert!(anchor.width > 0.0 && anchor.height > 0.0);

        // Örnek veri silinemez; araç değişince çubuk gizlenir.
        assert!(!app.can_delete_selection());
        let _ = app.update(Message::ToolSelected(Tool::Measure));
        assert!(app.selection_anchor().is_none());
    }

    #[test]
    fn layout_sheets_keep_their_own_guides() {
        use kentos_ui::widget::rulers::{Event, Guide};

        let mut app = Showcase::new();

        // Model alanında kılavuz yok.
        let _ = app.update(Message::SheetGuide(Event::Added(Guide::vertical(20.0))));
        assert!(app.sheets.iter().all(|sheet| sheet.guides.is_empty()));

        let _ = app.update(Message::SheetSelected(1));
        let _ = app.update(Message::SheetGuide(Event::Added(Guide::vertical(20.0))));
        let _ = app.update(Message::SheetGuide(Event::Added(Guide::horizontal(15.0))));
        let _ = app.update(Message::SheetGuide(Event::Moved(0, 25.0)));
        let guides = &app.sheets.sheet().expect("düzen açık").guides;
        assert_eq!(
            guides.as_slice(),
            [Guide::vertical(25.0), Guide::horizontal(15.0)]
        );

        // Öbür düzenin kılavuzları ayrıdır.
        let _ = app.update(Message::SheetSelected(2));
        assert!(app.sheets.sheet().expect("düzen açık").guides.is_empty());

        let _ = app.update(Message::SheetSelected(1));
        let _ = app.update(Message::GuidesCleared);
        assert!(app.sheets.sheet().expect("düzen açık").guides.is_empty());

        assert!(app.rulers);
        let _ = app.update(Message::RulersToggled);
        assert!(!app.rulers);
    }

    #[test]
    fn gallery_timelines_play_with_the_ticks() {
        use kentos_ui::widget::timeline::Event;

        let mut app = Showcase::new();
        let start = iced::time::Instant::now();

        let _ = app.update(Message::Gallery(Demo::Animation(Event::Play(true))));
        assert!(app.gallery.is_playing());

        // İlk tur yalnızca anı kaydeder; yarım saniye 24 kare/saniyede 12
        // karedir.
        let _ = app.update(Message::Gallery(Demo::Tick(start)));
        let _ = app.update(Message::Gallery(Demo::Tick(
            start + Duration::from_millis(500),
        )));
        assert!((app.gallery.animation.current - 12.0).abs() < 1e-6);

        let _ = app.update(Message::Gallery(Demo::Animation(Event::Play(false))));
        assert!(!app.gallery.is_playing());
    }

    #[test]
    fn library_blocks_name_the_points_placed_after_them() {
        let mut app = Showcase::new();

        let _ = app.update(Message::BlockInserted(0));
        assert_eq!(app.tool, Tool::Point);
        assert_eq!(app.pending_block, Some(0));

        picked(&mut app, 32.85, 39.93);
        let feature = app.layers[DRAWING_LAYER]
            .features
            .last()
            .expect("nokta eklendi");
        assert_eq!(feature.values.first(), Some(&Value::from("Ağaç 1")));

        // Başka araca geçmek yerleştirmeyi bitirir.
        let _ = app.update(Message::ToolSelected(Tool::Select));
        assert_eq!(app.pending_block, None);

        let _ = app.update(Message::PaneToggled(Pane::Legend));
        assert!(app.windows.is_open(Pane::Legend));
    }

    #[test]
    fn backdrops_are_compared_side_by_side() {
        let mut app = Showcase::new();

        let _ = app.update(Message::CompareToggled);
        assert!(app.compare);
        assert_eq!(app.compared_backdrop(), Backdrop::Paper);

        let _ = app.update(Message::CompareMoved(0.3));
        assert_eq!(app.compare_split, 0.3);

        // Zemin zaten kâğıtsa karşısı arduvazdır.
        let _ = app.update(Message::BackdropChanged(Backdrop::Paper));
        assert_eq!(app.compared_backdrop(), Backdrop::Slate);

        let _ = app.update(Message::CompareToggled);
        assert!(!app.compare);
    }

    #[test]
    fn f2_renames_the_gallery_tree_row_on_the_data_page() {
        let mut app = Showcase::new();

        let _ = app.update(Message::RibbonTabSelected(RibbonTab::Gallery));
        let _ = app.update(Message::GalleryPageSelected(Page::Data));
        let _ = app.update(Message::Gallery(Demo::OutlineSelected(2)));
        let _ = app.update(Message::F2Pressed);
        assert_eq!(
            app.gallery.outline_renaming,
            Some((2, "Kapılar".to_owned()))
        );
        assert!(!app.command_expanded);

        let _ = app.update(Message::Gallery(Demo::OutlineInput(
            "Kapı doğramaları ".to_owned(),
        )));
        let _ = app.update(Message::Gallery(Demo::OutlineRenamed));
        assert_eq!(app.gallery.outline[2].name, "Kapı doğramaları");

        // Esc adlandırmadan vazgeçer; ad değişmez.
        let _ = app.update(Message::F2Pressed);
        let _ = app.update(Message::Gallery(Demo::OutlineInput("Başka".to_owned())));
        let _ = app.update(Message::Escape);
        assert!(app.gallery.outline_renaming.is_none());
        assert_eq!(app.gallery.outline[2].name, "Kapı doğramaları");

        // Başka bir yere yazmaya başlamak F2'yi komut geçmişine döndürür.
        let _ = app.update(Message::CommandTyped("l".to_owned()));
        let _ = app.update(Message::F2Pressed);
        assert!(app.gallery.outline_renaming.is_none());
        assert!(app.command_expanded);
    }

    #[test]
    fn the_ribbon_collapses_and_quick_buttons_hide() {
        let mut app = Showcase::new();

        // Ctrl+F1, ⌘F1 on macOS: the platform's command key the shortcuts read.
        assert!(matches!(
            shortcut(
                keyboard::Key::Named(keyboard::key::Named::F1),
                Modifiers::COMMAND
            ),
            Some(Message::RibbonCollapsed)
        ));

        let _ = app.update(Message::RibbonCollapsed);
        assert!(app.ribbon_collapsed);

        // Sekme seçmek şeridi açar.
        let _ = app.update(Message::RibbonTabSelected(RibbonTab::View));
        assert!(!app.ribbon_collapsed);

        let _ = app.update(Message::QuickToggled(1));
        assert_eq!(app.quick, [true, false, true, true]);
        assert!(!app.can_undo());
    }

    #[test]
    fn dock_layout_changes_with_messages() {
        let mut app = Showcase::new();
        assert!(app.docks.is_shown(DockPanel::Table));
        assert!(!app.docks.is_shown(DockPanel::Tasks));

        let _ = app.update(Message::Dock(docking::Event::Resized(
            docking::Side::Right,
            420.0,
        )));
        let _ = app.update(Message::Dock(docking::Event::Settled));
        assert_eq!(app.docks.size(docking::Side::Right), 420.0);

        // Panel kapanır, yeniden açılınca aynı kenara döner.
        let _ = app.update(Message::PanelToggled(DockPanel::Layers));
        assert!(!app.docks.contains(DockPanel::Layers));
        let _ = app.update(Message::PanelToggled(DockPanel::Layers));
        assert_eq!(
            app.docks.slot(DockPanel::Layers),
            Some(docking::Slot::Docked(docking::Side::Right, 1))
        );

        // Görevler arkadaki sekmesinden öne gelir. Tablo komutu arkadaki
        // tabloyu öne getirir, öndeyse kapatır.
        let _ = app.update(Message::PanelShown(DockPanel::Tasks));
        assert!(app.docks.is_shown(DockPanel::Tasks));

        submit(&mut app, "tablo");
        assert!(app.docks.is_shown(DockPanel::Table));
        submit(&mut app, "tablo");
        assert!(!app.docks.contains(DockPanel::Table));
        let _ = app.update(Message::OpenTable(2));
        assert!(app.docks.is_shown(DockPanel::Table));
    }

    #[test]
    fn the_measure_window_follows_the_measure_tool() {
        let mut app = Showcase::new();

        submit(&mut app, "olc");
        assert!(app.windows.is_open(Pane::Measure));

        picked(&mut app, 32.85, 39.93);
        picked(&mut app, 35.48, 38.72);
        assert_eq!(app.measurement.segment_count(), 1);

        // Pencereyi kapatmak araçtan çıkar ve ölçümü temizler.
        let _ = app.update(Message::Window(floating::Event::Closed(Pane::Measure)));
        assert_eq!(app.tool, Tool::Select);
        assert!(app.measurement.is_empty());

        // Başka araca geçmek de pencereyi kapatır.
        let _ = app.update(Message::PaneToggled(Pane::Measure));
        assert_eq!(app.tool, Tool::Measure);
        let _ = app.update(Message::ToolSelected(Tool::Line));
        assert!(!app.windows.is_open(Pane::Measure));
    }

    #[test]
    fn go_to_validates_and_centers_or_adds_points() {
        let mut app = Showcase::new();

        // Açılınca görünümün merkeziyle dolar.
        submit(&mut app, "git");
        assert!(app.windows.is_open(Pane::GoTo));
        assert_eq!(app.go_to.latitude, "39.00000");

        let _ = app.update(Message::GoToLatitude("95".to_owned()));
        assert!(app.go_to.latitude().is_err());
        assert_eq!(app.go_to.location(), None);

        let _ = app.update(Message::GoToLatitude("41,01".to_owned()));
        let _ = app.update(Message::GoToLongitude("28.98".to_owned()));
        let _ = app.update(Message::GoToCentered);
        assert_eq!(app.viewport.center, LonLat::new(28.98, 41.01));

        // Çizim aracı yokken nokta eklenmez; nokta aracında eklenir.
        let _ = app.update(Message::GoToPlaced);
        assert!(app.layers[DRAWING_LAYER].features.is_empty());

        let _ = app.update(Message::ToolSelected(Tool::Point));
        let _ = app.update(Message::GoToPlaced);
        assert_eq!(app.layers[DRAWING_LAYER].features.len(), 1);
    }

    #[test]
    fn the_style_window_edits_the_active_layer() {
        let mut app = Showcase::new();

        let _ = app.update(Message::StyleOpened(3));
        assert!(app.windows.is_open(Pane::Style));
        assert_eq!(app.active_layer, 3);

        let red = iced::Color::from_rgb(1.0, 0.0, 0.0);
        let _ = app.update(Message::LayerColor(3, red));
        let _ = app.update(Message::LayerStroke(3, 3.0));
        assert_eq!(app.layers[3].color, red);
        assert_eq!(app.layers[3].stroke_width, 3.0);

        // Ribbondaki düğme açık pencereyi kapatır; komut yalnızca açar.
        let _ = app.update(Message::PaneToggled(Pane::Style));
        assert!(!app.windows.is_open(Pane::Style));
        submit(&mut app, "stil");
        submit(&mut app, "stil");
        assert!(app.windows.is_open(Pane::Style));
    }

    #[test]
    fn deleting_drawings_can_be_undone_from_the_notification() {
        let mut app = Showcase::new();

        submit(&mut app, "nokta");
        picked(&mut app, 32.85, 39.93);
        picked(&mut app, 35.48, 38.72);
        let _ = app.update(Message::SelectNode(NodeId::Layer(DRAWING_LAYER)));
        let _ = app.update(Message::DeleteSelection);

        assert!(app.layers[DRAWING_LAYER].features.is_empty());
        let (_, toast, _) = app.toasts.iter().last().expect("bildirim yok");
        assert_eq!(toast.title(), "2 çizim silindi");

        // "Geri al" çizimleri numaralarıyla geri koyar ve seçer.
        let _ = app.update(Message::UndoDelete);
        let ids: Vec<ObjectId> = app.layers[DRAWING_LAYER]
            .features
            .iter()
            .map(|feature| feature.id)
            .collect();
        assert_eq!(ids, [ObjectId(1), ObjectId(2)]);
        assert_eq!(app.selection.len(), 2);

        // Örnek veri silinmez; haritanın üstünde salt okunur şeridi açılır.
        let _ = app.update(Message::SelectFeature(
            FeatureRef::new(1, ObjectId(1)),
            SelectionMode::New,
        ));
        let _ = app.update(Message::DeleteSelection);
        assert!(app.read_only_notice);

        let _ = app.update(Message::BannerDismissed);
        assert!(!app.read_only_notice);
    }

    #[test]
    fn clearing_drawings_and_quitting_ask_for_confirmation() {
        let mut app = Showcase::new();

        // Çizim yokken sorulacak bir şey yok.
        let _ = app.update(Message::ClearDrawings);
        assert_eq!(app.confirm, None);

        submit(&mut app, "nokta");
        picked(&mut app, 32.85, 39.93);

        let _ = app.update(Message::ClearDrawings);
        assert_eq!(app.confirm, Some(Confirmation::ClearDrawings));

        // Esc vazgeçer; çizim yerinde kalır.
        let _ = app.update(Message::Escape);
        assert_eq!(app.confirm, None);
        assert_eq!(app.layers[DRAWING_LAYER].features.len(), 1);

        // Enter onaylar.
        let _ = app.update(Message::ClearDrawings);
        let _ = app.update(Message::EnterPressed);
        assert_eq!(app.confirm, None);
        assert!(app.layers[DRAWING_LAYER].features.is_empty());

        // Kaydedilmemiş çizim varken çıkış onay ister.
        picked(&mut app, 35.48, 38.72);
        let _ = app.update(Message::Quit);
        assert_eq!(app.confirm, Some(Confirmation::Quit));
    }

    #[test]
    fn the_import_wizard_adds_a_layer_through_a_background_job() {
        let mut app = Showcase::new();
        let layers = app.layers.len();

        submit(&mut app, "iceaktar");
        assert!(app.import.is_some());

        // Dosya seçilmeden ilerlenmez; bozuk dosyada da.
        let _ = app.update(Message::ImportNext);
        assert_eq!(app.import.as_ref().map(|wizard| wizard.step), Some(0));

        let _ = app.update(Message::ImportSource(import::Source::Broken));
        let _ = app.update(Message::ImportNext);
        assert_eq!(app.import.as_ref().map(|wizard| wizard.step), Some(0));

        let _ = app.update(Message::ImportSource(import::Source::Stations));

        for _ in 0..4 {
            let _ = app.update(Message::EnterPressed);
        }

        // Son adım işi başlatır; sihirbaz kapanır.
        assert!(app.import.is_none());
        assert!(app.jobs.is_busy());

        for _ in 0..30 {
            let _ = app.update(Message::JobTick);
        }

        assert_eq!(app.layers.len(), layers + 1);
        assert_eq!(app.layers[layers].name, "Meteoroloji istasyonları");
        assert_eq!(app.layers[layers].features.len(), 24);
        assert!(app.layers[layers].visible);
        assert_eq!(app.tables.len(), app.layers.len());
        assert_eq!(
            app.layer_tree.roots[1],
            crate::layer_tree::Entry::Layer(layers)
        );
    }

    #[test]
    fn layer_properties_apply_only_valid_drafts() {
        let mut app = Showcase::new();

        let _ = app.update(Message::PropertiesOpened(1));
        let _ = app.update(Message::PropertiesEdited(properties::Edit::Name(
            "Karayolları".to_owned(),
        )));

        // Başka katmanın adı verilemez.
        let _ = app.update(Message::PropertiesAccepted);
        assert!(app.properties.is_some());
        assert_eq!(app.layers[1].name, "Şehirler");

        let _ = app.update(Message::PropertiesEdited(properties::Edit::Name(
            "İller".to_owned(),
        )));
        let _ = app.update(Message::PropertiesEdited(properties::Edit::Visible(false)));
        let _ = app.update(Message::PropertiesApplied);
        assert_eq!(app.layers[1].name, "İller");
        assert!(!app.layers[1].visible);
        assert!(app.properties.as_ref().is_some_and(|open| !open.is_dirty()));

        // İptal taslağı atar.
        let _ = app.update(Message::PropertiesEdited(properties::Edit::Opacity(0.3)));
        let _ = app.update(Message::PropertiesClosed);
        assert_eq!(app.layers[1].opacity, 1.0);
    }

    #[test]
    fn accent_and_backdrop_commands_offer_presets_and_hex_codes() {
        let mut app = Showcase::new();

        submit(&mut app, "vurgu");
        assert_eq!(app.pending, Some(Pending::Accent));

        // Hazır renk adıyla ya da baş harfleriyle seçilir.
        submit(&mut app, "pet");
        assert_eq!(app.accent, Accent::Teal);
        assert_eq!(app.pending, None);

        // #RRGGBB de yazılabilir; yanlış yazım hata verir, komut sürer.
        submit(&mut app, "renk");
        submit(&mut app, "#zz0000");
        assert!(matches!(app.history.last(), Some(Entry::Error(_))));
        assert_eq!(app.pending, Some(Pending::Accent));

        submit(&mut app, "#e8618c");
        assert_eq!(app.accent, Accent::Custom(0xe8618c));
        assert_eq!(
            kentos_ui::theme::Tokens::of(&app.theme()).accent,
            Accent::Custom(0xe8618c).color(Mode::Dark)
        );

        submit(&mut app, "zemin");
        assert_eq!(app.pending, Some(Pending::Backdrop));
        submit(&mut app, "siyah");
        assert_eq!(app.backdrop, Backdrop::Black);
    }

    #[test]
    fn themes_are_chosen_from_commands_and_messages() {
        let mut app = Showcase::new();

        submit(&mut app, "gece");
        assert_eq!(app.mode, Mode::Night);

        submit(&mut app, "karsitlik");
        assert_eq!(app.mode, Mode::HighContrast);
        assert_eq!(
            kentos_ui::theme::Tokens::of(&app.theme()).mode,
            Mode::HighContrast
        );

        // TEMA koyu ile aydınlık arasında geçer.
        submit(&mut app, "tema");
        assert_eq!(app.mode, Mode::Light);

        let _ = app.update(Message::ThemeSelected(Mode::Night));
        assert_eq!(app.mode, Mode::Night);
    }

    #[test]
    fn unknown_commands_are_errors_and_enter_repeats_the_last_command() {
        let mut app = Showcase::new();

        submit(&mut app, "merhaba");
        assert!(matches!(app.history.last(), Some(Entry::Error(_))));

        let grid = app.options.grid;
        submit(&mut app, "izgara");
        submit(&mut app, "");
        assert_eq!(app.options.grid, grid);
        assert!(matches!(
            &app.history[app.history.len() - 2],
            Entry::Input(input) if input == "IZGARA"
        ));
    }
}
