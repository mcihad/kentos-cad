//! The CAD layer's part of the shell (plan/bakim.md BK-31): the drawing's tools' windows and panels — blocks,
//! tables, text, styles, sheets, references, layers' windows — held in `App::cad`, as the GIS layer's are in
//! `App::gis`. A new CAD window or panel keeps its state here, not in `App`.

/// The CAD layer's windows and panels.
pub struct CadState {
    /// The selection's roles in the project (docs/adr/2480): what the contextual tabs' role panels ask.
    pub(crate) selection_roles: crate::selection_roles::RolesCache,
    /// Süzgeç ▾'s properties over the layer tree (layer_tree.rs, docs/adr/0311 §4).
    pub(crate) layer_props: crate::layer_tree::LayerProps,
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
    /// Blok öznitelikleri's window, while it is open or away for a point (block_attributes.rs).
    pub(crate) block_attributes: Option<crate::block_attributes::Window>,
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
    pub(crate) sheet_maps: crate::sheets::SheetMaps,
    /// The open project's book as the designer shows it (docs/adr/0251; sheets.rs `follow_sheets`).
    pub(crate) sheet_book: crate::sheet_book::BookLink,
    /// The sheet templates' cloud library (sheet_library.rs, docs/sheet/design.md §13).
    pub(crate) sheet_library: crate::sheet_library::SheetLibrary,
    /// The disciplines' own windows and panels (docs/adr/8054 §6): each module keeps its state in its
    /// `state.rs`, so a new window of one leaves this struct as it is.
    /// The terrain work Harita and Yol share (terrain_work.rs, docs/adr/9199 §4.4).
    pub terrain_work: crate::terrain_work::TerrainWorkState,
    /// Şablonlar, every module's (template_work.rs, docs/adr/9199 §4.8).
    pub template_work: crate::template_work::TemplateWorkState,
}
