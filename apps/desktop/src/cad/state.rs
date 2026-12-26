//! The CAD layer's part of the shell: the drawing's tools' windows and panels — blocks,
//! tables, text, styles, sheets, references, layers' windows — held in
//! `App::cad`; their messages under `Message::Cad`. A new CAD window or panel keeps its state here and its message
//! in [`Event`], not in `App` and `Message`.

use iced::Task;
use kentos_interaction::Level;

use crate::app::{App, Message};

/// The CAD layer's windows and panels.
pub struct CadState {
    /// The selection's roles in the project: what the contextual tabs' role panels ask.
    /// Süzgeç ▾'s properties over the layer tree (layer_tree.rs, docs/adr/0311 §4).
    pub(crate) layer_props: crate::layer_tree::LayerProps,
    /// How Katmanlar's table is shown and what is chosen in it (layer_table.rs, docs/adr/9507 §16).
    pub(crate) layer_table: crate::layer_table::LayerTable,
    /// The menu open over the drawing (drawing_menus.rs).
    pub(crate) drawing_menu: Option<crate::drawing_menus::Open>,
    /// The text field over the drawing (text_field.rs) and what it asks of the
    /// next task: the keyboard, its text chosen, the keyboard back.
    pub(crate) text_field: Option<crate::text_field::Open>,
    /// The paragraph editor over the drawing (paragraph_editor.rs) and whether it wants the keyboard.
    pub(crate) paragraph: Option<crate::paragraph_editor::Open>,
    /// The block windows (blocks.rs, docs/adr/0144).
    pub(crate) blocks: crate::blocks::Blocks,
    /// The Bloklar panel (blocks_panel.rs).
    pub(crate) blocks_panel: crate::blocks_panel::PanelState,
    /// The personal hatch patterns' file (docs/adr/9389), set when the program starts; none in a test.
    pub(crate) personal_patterns: Option<std::path::PathBuf>,
    /// Blok öznitelikleri's window, while it is open or away for a point (block_attributes.rs).
    pub(crate) block_attributes: Option<crate::block_attributes::Window>,
    /// Öznitelik düzenle on one insert (attribute_edit.rs).
    pub(crate) attribute_edit: Option<crate::attribute_edit::Window>,
    pub(crate) block_card: Option<crate::block_card::Window>,
    pub(crate) block_parameter_groups: Option<crate::block_parameter_groups::Window>,
    pub(crate) block_type_values: Option<crate::block_type_values::Window>,
    pub(crate) block_schedule: Option<crate::block_schedule::Window>,
    /// Bul ve değiştir's window, while it is open (find_replace.rs).
    pub(crate) find_replace: Option<crate::find_replace::Window>,
    /// Alan ekle, Numarala and Yazı denetimi (text_tools.rs, docs/adr/0325 §4).
    pub(crate) text_tools: crate::text_tools::TextTools,
    /// Kol ekle, Kol sil, Hizala and Kılavuz stilleri (leader_tools.rs, docs/adr/0326 §5).
    pub(crate) leader_tools: crate::leader_tools::LeaderTools,
    /// Öznitelikler for a selection of several objects, as last worked out (properties/).
    pub(crate) properties_cache: crate::properties::PanelCache,
    pub(crate) properties_scope: crate::properties::InspectScope,
    /// The bottom panel's Arama tab: its choices and rows, and the place it marked (search/, docs/adr/0178).
    pub(crate) search: crate::search::SearchPanel,
    pub(crate) cad_inspection: crate::cad_inspection::Panel,
    /// Köşe tablosu's rows selected and cell edited (vertices/, docs/adr/0172).
    pub vertices: crate::vertices::VertexPanel,
    /// The labels the view shows, as last asked of the geometry store (labels.rs).
    pub(crate) label_spots: crate::labels::Spots,
    /// Görünümü böl's other view (split_view.rs, docs/adr/0285 §3); none with one view.
    pub(crate) split: Option<crate::split_view::Split>,
    /// The commands' calls Komut geçmişi lists beside the log (history/, docs/adr/0284).
    pub(crate) history: crate::history::History,
    /// The style library and the styled drawing's pictures (style/, docs/adr/0090).
    pub styles: crate::style::Styles,
    pub(crate) scene_browse: Option<crate::scene_browse::Browse>,
    /// Tab's steps through the snap candidates where the pointer stands (docs/adr/0271).
    pub(crate) snap_cycle: Option<crate::snap_cycle::SnapCycle>,
    /// The crosshair's arms (`appearance.crosshair`, marks.rs).
    pub crosshair: crate::marks::CrosshairSize,
    /// The UCSs Önceki gives back (ucs.rs, docs/adr/0261 §1).
    pub(crate) ucs_history: crate::ucs::UcsHistory,
    /// Çizim standardı's window (drawing_standard.rs, docs/adr/0312 §7).
    pub(crate) drawing_standard: Option<crate::drawing_standard::Window>,
    /// Çizgi tipleri's window (line_types_window.rs, docs/adr/0313 §7).
    pub(crate) line_types_window: Option<crate::line_types_window::Window>,
    /// Parametreler's window (parameters_window.rs, docs/adr/0338 §1).
    pub(crate) parameters_window: Option<crate::parameters_window::Window>,
    /// The constraints' marks over the drawing (constraint_view.rs, docs/adr/0338 §1).
    pub(crate) constraint_view: crate::constraint_view::ConstraintView,
    /// Tarama desenleri's window (hatch_patterns_window.rs, docs/adr/0331 §1).
    pub(crate) hatch_patterns_window: Option<crate::hatch_patterns_window::Window>,
    /// Değişikliğin etkisi's window (style_impact.rs, docs/adr/0314 §4).
    pub(crate) style_impact: Option<crate::style_impact::Window>,
    /// Blok düzenleyici, while it is open (block_editor.rs, docs/adr/0316 §1).
    pub(crate) block_editor: Option<crate::block_editor::BlockEditor>,
    /// Kırp's frames shown on the screen (clip_frames.rs, docs/adr/0351 §1).
    pub(crate) clip_frames: crate::clip_frames::ClipFrames,
    /// The attachments' photos decoded for the shell, each once (photo_view.rs).
    pub(crate) photos: crate::photo_view::Photos,
    /// The object Metni düzenle (true) or Benzerini ekle was given, until the pass after the click (add_selected.rs).
    pub(crate) picked_for: Option<(bool, kentos_domain::Slot)>,
    /// What Sil took last (add_selected.rs, docs/adr/9508).
    pub(crate) erased: Option<crate::add_selected::Erased>,
    /// The drawing whose groups picking follows, with its generation (groups.rs, docs/adr/9508); none inside while off.
    pub(crate) groups_followed: Option<Option<(u64, u64)>>,
    /// Katman durumları's window (layer_states.rs, docs/adr/0177 §4).
    pub(crate) layer_states_window: Option<crate::layer_states::Window>,
    /// Görünümler's window (views.rs, docs/adr/0285 §1).
    pub(crate) views_window: Option<crate::views::Window>,
    /// Yazı stilleri or Ölçü stilleri (annotation_styles.rs, docs/adr/0183 §5).
    pub(crate) annotation_styles: Option<crate::annotation_styles::Window>,
    /// Tablo stilleri (table_style_window.rs, docs/adr/1127 §4).
    pub(crate) table_style_window: Option<crate::table_style_window::Window>,
    pub(crate) sheet_set: Option<crate::sheet_set::Window>,
    /// Dış başvurular and Dış başvuru ekle (xrefs_window.rs, docs/adr/0348 §5).
    pub(crate) xrefs: crate::xrefs_window::State,
    /// The loaded references' files followed, and the card of a changed one (xrefs_watch.rs, docs/adr/0349 §3).
    pub(crate) xref_watch: crate::xrefs_watch::Watch,
    /// Kullanılmayanları temizle's window (layer_purge.rs, docs/adr/0177 §5).
    pub(crate) layer_purge: Option<crate::layer_purge::Window>,
    /// Başka çizimden al's window (drawing_exchange.rs, docs/adr/0193 §2).
    pub(crate) take_from: Option<crate::drawing_exchange::Window>,
    /// Katman listesi's window (layer_list.rs, docs/adr/0177 §6).
    pub(crate) layer_list: Option<crate::layer_list::Window>,
    /// Katmanları gez's window (layer_walk.rs, docs/adr/9507 §13).
    pub(crate) layer_walk: Option<crate::layer_walk::Walk>,
    /// Tablo ekle's choices, kept while the app runs (tables/insert.rs, docs/adr/0184).
    pub(crate) table_insert: crate::tables::insert::Insert,
    /// Tabloyu düzenle's window (tables/editor.rs).
    pub(crate) table_editor: Option<crate::tables::editor::Editor>,
    /// Veri çıkarımı's recipe, kept while the program runs (docs/adr/1030 §8).
    pub(crate) extract: Option<crate::tables::extract::Extract>,
    /// Detay paftaları' window (docs/adr/1112).
    pub(crate) sheet_details: Option<crate::sheet_details_window::DetailSet>,
    /// Baskı stili tablosu's window (docs/adr/1130).
    pub(crate) plot_styles: Option<crate::plot_styles_window::PlotStyles>,
    /// Tabloyu güncelle waiting for its files (tables/update.rs).
    pub(crate) table_update: Option<crate::tables::update::Run>,
    /// The label spots the magnifier's window drew last (view.rs `lens_view`).
    pub(crate) lens_spots: crate::labels::Spots,
    pub(crate) sheet_viewports: crate::sheets::SheetViewports,
    /// The open project's book as the designer shows it (docs/adr/0251; sheets.rs `follow_sheets`).
    pub(crate) sheet_book: crate::sheet_book::BookLink,
    /// Blok ekle's Öznitelik değerleri, while it asks (attribute_values.rs).
    pub(crate) attribute_values: Option<crate::attribute_values::Window>,
    /// Katmanları birleştir's window (layer_merge.rs, docs/adr/0177 §3).
    pub(crate) layer_merge: Option<crate::layer_merge::Window>,
    /// Katmanları çevir's window (layer_translate.rs, docs/adr/0311 §5).
    pub(crate) layer_translate: Option<crate::layer_translate::Window>,
    /// The disciplines' own windows and panels (docs/adr/8054 §6): each module keeps its state in its
    /// `state.rs`, so a new window of one leaves this struct as it is.
    /// Şablonlar, every module's (template_work.rs, docs/adr/9199 §4.8).
    pub template_work: crate::template_work::TemplateWorkState,
}

/// The CAD layer's windows that wait for an answer in the middle of the window: `Dialog::Cad`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CadDialogKind {
    /// Şablonlar, every module's (template_work.rs, docs/adr/9199 §4.8).
    TemplateWork(crate::template_work::TemplateDialogKind),
    /// Blok ekle's Öznitelik değerleri (attribute_values.rs).
    AttributeValues,
    /// Katmanları birleştir (layer_merge.rs, docs/adr/0177 §3).
    LayerMerge,
    /// Katmanları çevir (layer_translate.rs, docs/adr/0311 §5).
    LayerTranslate,
}

/// The CAD layer's messages, each its window's or panel's own.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum Event {
    AttributeValues(crate::attribute_values::Event),
    LayerMerge(crate::layer_merge::Event),
    LayerTranslate(crate::layer_translate::Event),
    /// A table written as a file (docs/adr/0223 §2): what was written, or why not.
    TableWritten(crate::table_write::Outcome),
    /// The Arama tab (search/, docs/adr/0178).
    Search(crate::search::Event),
    /// A call's buttons in Komut geçmişi (history/, docs/adr/0284).
    History(crate::history::Event),
    CadInspection(crate::cad_inspection::Event),
    /// Köşe tablosu in the Koordinat listesi tab (vertices/, docs/adr/0172).
    Vertices(crate::vertices::Event),
    /// The layer tree's rows and their menu (layering.rs).
    Layer(crate::layering::Event),
    /// The right button's menus over the drawing and the one-shot snap (drawing_menus.rs).
    DrawingMenu(crate::drawing_menus::Event),
    /// The text field over the drawing (text_field.rs).
    TextField(crate::text_field::Event),
    /// The paragraph editor over the drawing (paragraph_editor.rs, docs/adr/0182 §4).
    Paragraph(crate::paragraph_editor::Event),
    /// Öznitelikler: an edit or a section toggled (properties/).
    Properties(crate::properties::Event),
    /// Blok oluştur's window (blocks.rs).
    Blocks(crate::blocks::Event),
    /// Bloklar panel (blocks_panel.rs).
    BlocksPanel(crate::blocks_panel::Event),
    BlockCard(crate::block_card::Event),
    BlockParameterGroups(crate::block_parameter_groups::Event),
    BlockTypeValues(crate::block_type_values::Event),
    BlockSchedule(crate::block_schedule::Event),
    /// Parametreler's window (parameters_window.rs, docs/adr/0338 §1).
    Parameters(crate::parameters_window::Event),
    /// Blok düzenleyici (block_editor.rs, docs/adr/0316 §1).
    BlockEditor(crate::block_editor::Event),
    /// Bilgi's card over the drawing (info_card.rs, docs/adr/0225 §5).
    InfoCard(crate::info_card::Event),
    /// Ölçü kutusu: Kopyala and × (measure_box.rs, docs/adr/9328).
    MeasureBox(crate::measure_box::Event),
    AnnotationStyles(crate::annotation_styles::Event),
    TableStyleDefs(crate::table_style_window::Event),
    Xrefs(crate::xrefs_window::Event),
    XrefWatch(crate::xrefs_watch::Event),
    /// Seçilenleri dosyaya kaydet, Başka çizimden al and Dosyadan blok ekle (drawing_exchange.rs).
    DrawingExchange(crate::drawing_exchange::Event),
    /// Tabloyu güncelle's files (tables/update.rs).
    TableUpdate(crate::tables::update::Event),
    /// Selected CAD table to CSV, XLSX or ODS.
    TableExport(crate::tables::export::Event),
    /// Süzgeç ▾ over the layer tree: a property turned over (docs/adr/0311 §4).
    LayerProps(crate::layer_tree::Prop),
    LayerTable(crate::layer_table::Event),
    /// A split area's own controls: a view's theme, the comparison's divider (split_view.rs, docs/adr/0523).
    Split(crate::split_view::Event),
    /// The Kenet cell's menu: a Karelaj spacing, the settings (snap_menu.rs, docs/adr/0163 §6).
    Snap(crate::snap_menu::Event),
    /// Şablonlar, every module's (template_work.rs, docs/adr/9199 §4.8).
    TemplateWork(crate::template_work::Event),
}

impl App {
    /// A CAD window's title, as a usage trace names it.
    pub(crate) fn cad_dialog_title(&self, kind: CadDialogKind) -> String {
        match kind {
            CadDialogKind::AttributeValues => crate::attribute_values::VALUES_TITLE.to_owned(),
            CadDialogKind::LayerMerge => crate::layer_merge::MERGE_TITLE.to_owned(),
            CadDialogKind::LayerTranslate => crate::layer_translate::TRANSLATE_TITLE.to_owned(),
            CadDialogKind::TemplateWork(kind) => format!("TemplateWork({kind:?})"),
        }
    }

    /// The message a control of a CAD window sends, for a usage trace.
    pub(crate) fn cad_dialog_control(
        &self,
        kind: CadDialogKind,
        control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        match kind {
            CadDialogKind::AttributeValues => self.attribute_values_control(control),
            CadDialogKind::LayerMerge => self.layer_merge_control(control),
            CadDialogKind::LayerTranslate => self.layer_translate_control(control),
            CadDialogKind::TemplateWork(kind) => Err(format!(
                "TemplateWork({kind:?}) penceresi izden yanıtlanamıyor"
            )),
        }
    }

    /// A CAD window, drawn.
    pub(crate) fn cad_dialog_view(&self, kind: CadDialogKind) -> iced::Element<'_, Message> {
        match kind {
            CadDialogKind::AttributeValues => self.attribute_values_view(),
            CadDialogKind::LayerMerge => self.layer_merge_view(),
            CadDialogKind::LayerTranslate => self.layer_translate_view(),
            CadDialogKind::TemplateWork(kind) => self.template_work_dialog_view(kind),
        }
    }

    /// A CAD window closed without its answer.
    pub(crate) fn cad_dialog_closed(&mut self, kind: CadDialogKind) {
        match kind {
            CadDialogKind::TemplateWork(kind) => self.template_dialog_closed(kind),
            CadDialogKind::AttributeValues => self.attribute_values_closed(),
            CadDialogKind::LayerMerge => self.cad.layer_merge = None,
            CadDialogKind::LayerTranslate => self.cad.layer_translate = None,
        }
    }

    /// A CAD window's question answered yes.
    pub(crate) fn cad_dialog_confirmed(&mut self, kind: CadDialogKind) {
        if let CadDialogKind::TemplateWork(kind) = kind {
            self.template_dialog_confirmed(kind);
        }
    }
}

impl Event {
    /// Whether the message edits the drawing (a layer's change, a property, a text field, the menu over the
    /// drawing): code writing the drawing (the Python console, an extension) holds it and says so once.
    pub(crate) fn edits_drawing(&self) -> bool {
        matches!(
            self,
            Event::Layer(_) | Event::Properties(_) | Event::TextField(_) | Event::DrawingMenu(_)
        )
    }
}

impl App {
    /// A CAD layer's message, handed to its window or panel.
    pub(crate) fn cad_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::AttributeValues(event) => self.attribute_values_event(event),
            Event::LayerMerge(event) => return self.layer_merge_event(event),
            Event::LayerTranslate(event) => return self.layer_translate_event(event),
            Event::TableWritten(outcome) => match outcome {
                crate::table_write::Outcome::Written { file, rows, notes } => {
                    self.say(Level::Success, format!("“{file}” yazıldı: {rows} satır."));
                    for n in notes {
                        self.say(Level::Info, format!("“{file}”: {n}"));
                    }
                }
                crate::table_write::Outcome::Failed(why) => self.warn(why),
            },
            Event::Search(event) => return self.data_event(event),
            Event::History(event) => return self.calls_event(event),
            Event::CadInspection(event) => return self.cad_inspection_event(event),
            Event::Vertices(event) => return self.vertices_event(event),
            Event::Layer(event) => return self.layer_event(event),
            Event::DrawingMenu(event) => return self.drawing_menu_event(event),
            Event::TextField(event) => self.text_field_event(event),
            Event::Paragraph(event) => self.paragraph_event(event),
            Event::Properties(event) => self.properties_event(event),
            Event::Blocks(event) => self.blocks_event(event),
            Event::BlocksPanel(event) => return self.blocks_panel_event(event),
            Event::BlockCard(event) => return self.block_card_event(event),
            Event::BlockParameterGroups(event) => {
                return self.block_parameter_groups_event(event);
            }
            Event::BlockTypeValues(event) => return self.block_type_values_event(event),
            Event::BlockSchedule(event) => return self.block_schedule_event(event),
            Event::Parameters(event) => return self.parameters_event(event),
            Event::BlockEditor(event) => return self.block_editor_event(event),
            Event::InfoCard(event) => return self.info_card_event(event),
            Event::MeasureBox(event) => return self.measure_box_event(event),
            Event::AnnotationStyles(event) => return self.annotation_styles_event(event),
            Event::TableStyleDefs(event) => return self.table_style_window_event(event),
            Event::Xrefs(event) => return self.xrefs_event(event),
            Event::XrefWatch(event) => return self.xref_watch_event(event),
            Event::DrawingExchange(event) => return self.drawing_exchange_event(event),
            Event::TableUpdate(event) => return self.table_update_event(event),
            Event::TableExport(event) => return self.table_export_event(event),
            Event::LayerProps(prop) => self.layer_props(prop),
            Event::LayerTable(event) => return self.layer_table_event(event),
            Event::Split(event) => return self.split_event(event),
            Event::Snap(event) => self.snap_event(event),
            Event::TemplateWork(inner) => return self.template_work_event(inner),
        }
        Task::none()
    }
}
