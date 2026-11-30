//! The style engine on the desktop (docs/STYLE.md, docs/adr/0090): the
//! style library the drawing and the style windows read, the drawing's
//! styled layers for the drawing area (`scene.rs`), the pictures the GPU
//! atlas draws its images from (`images.rs`, `svg.rs`), symbol pictures for
//! the windows (`thumbs.rs`), the Katman stili window (`layer_style/`,
//! docs/adr/0091), Stil yöneticisi (`manager/`, docs/adr/0092), Lejant
//! (`legend/`, docs/adr/0093), Sembol tasarımcısı (`designer/`, its form
//! controls in `fields.rs`, docs/adr/0094) and SVG çizim düzenleyicisi
//! (`svgedit/`, docs/adr/0095).
//!
//! The library holds the system symbols that ship with KentOS, the user's
//! own (Kitaplığım, kept in a .kstil file of the user's data folder,
//! `user_library.rs`) and the open project's (`ProjectStyles` in the
//! drawing, so everyone who opens the project sees them). The web keeps the
//! same three sources (`style/library.ts`).

pub mod asset_picker;
#[cfg(test)]
mod bohhbuy_screens;
pub mod designer;
pub mod fields;
#[cfg(test)]
mod general_screens;
pub mod images;
pub mod layer_style;
pub mod legend;
pub mod manager;
#[cfg(test)]
mod perf;
pub mod scene;
#[cfg(test)]
mod scene_tests;
#[cfg(test)]
mod screens;
pub mod strip;
pub mod svg;
pub mod svgedit;
pub mod thumbs;
pub mod user_library;

use std::path::Path;
use std::sync::Arc;

use crate::command_rows::{CommandRow, command_row};
use kentos_commands::ProjectStyles;
use kentos_native_style::library::{Source, StyleLibrary};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Görünüm kipleri (docs/adr/0195).
    command_row!("view.colorMode.color", |app, id| {
        app.choose_color_mode(id);
    })
    .checked(|app, _id| app.settings.text("graphics.colorMode") == "color"),
    command_row!("view.colorMode.mono", |app, id| {
        app.choose_color_mode(id);
    })
    .checked(|app, _id| app.settings.text("graphics.colorMode") == "mono"),
    command_row!("view.colorMode.gray", |app, id| {
        app.choose_color_mode(id);
    })
    .checked(|app, _id| app.settings.text("graphics.colorMode") == "gray"),
    // Yazıların boyu (docs/adr/0205 §5): the setting's four values, as Uygulama ayarları lists them (docs/adr/9368).
    command_row!("view.annotationSize.type", |app, id| app
        .choose_annotation_size(id))
    .checked(|app, _id| app.settings.text("graphics.annotationSize") == "type"),
    command_row!("view.annotationSize.legible", |app, id| app
        .choose_annotation_size(id))
    .checked(|app, _id| app.settings.text("graphics.annotationSize") == "legible"),
    command_row!("view.annotationSize.true", |app, id| app
        .choose_annotation_size(id))
    .checked(|app, _id| app.settings.text("graphics.annotationSize") == "true"),
    command_row!("view.annotationSize.screen", |app, id| app
        .choose_annotation_size(id))
    .checked(|app, _id| app.settings.text("graphics.annotationSize") == "screen"),
    // Çizgi kalınlığının boyu (docs/adr/9367).
    command_row!("view.lineWeightSize.paper", |app, id| app
        .choose_weight_size(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightSize") == "paper"),
    command_row!("view.lineWeightSize.true", |app, id| app
        .choose_weight_size(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightSize") == "true"),
    command_row!("view.lineWeightSize.screen", |app, id| app
        .choose_weight_size(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightSize") == "screen"),
    command_row!("view.lineWeightScale.half", |app, id| app
        .choose_weight_scale(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightScale") == "0.5"),
    command_row!("view.lineWeightScale.one", |app, id| app
        .choose_weight_scale(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightScale") == "1"),
    command_row!("view.lineWeightScale.oneHalf", |app, id| app
        .choose_weight_scale(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightScale") == "1.5"),
    command_row!("view.lineWeightScale.two", |app, id| app
        .choose_weight_scale(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightScale") == "2"),
    command_row!("view.lineWeightScale.three", |app, id| app
        .choose_weight_scale(id))
    .checked(|app, _id| app.settings.text("graphics.lineWeightScale") == "3"),
    command_row!("view.symbols.plot", |app, id| app.choose_symbol_size(id))
        .checked(|app, _id| app.settings.text("graphics.symbolSize") != "screen"),
    command_row!("view.symbols.screen", |app, id| app.choose_symbol_size(id))
        .checked(|app, _id| app.settings.text("graphics.symbolSize") == "screen"),
];

/// The style library and what drawing with it needs.
pub struct Styles {
    pub library: StyleLibrary,
    /// The atlas's pictures, shared with the drawing area's frames.
    pub images: Arc<images::Images>,
    /// The symbol pictures of the style windows.
    pub thumbs: thumbs::Thumbs,
    /// The open Katman stili window.
    pub layer_style: Option<layer_style::LayerStyleWindow>,
    /// The open Stil yöneticisi window.
    pub manager: Option<manager::Manager>,
    /// The open Lejant window.
    pub legend: Option<legend::LegendWindow>,
    /// The open Sembol tasarımcısı.
    pub designer: Option<designer::Designer>,
    /// The open SVG çizim düzenleyicisi.
    pub svg_editor: Option<svgedit::SvgEditor>,
    /// Where Kitaplığım is kept (nowhere until the program names its folder, and in tests).
    user_file: user_library::UserLibrary,
    /// The project styles last loaded, so an unchanged drawing is not read again.
    project: Option<ProjectStyles>,
    /// The drawing area's shortcuts (docs/adr/1063): blocks' inserts drawn instanced, curves with coarser levels far
    /// away. Both draw what the plain build draws; off only to measure or compare them (`perf::large`,
    /// `perf::stability`).
    pub(crate) instancing: bool,
    pub(crate) curve_lod: bool,
    /// Long strokes with simplified far levels (docs/adr/1064 §2); like the curves' levels, it changes only what is
    /// smaller than the tolerance far away.
    pub(crate) line_lod: bool,
    /// Instanced blocks' far proxy (docs/adr/1065 §2): an insert shown at most a few pixels draws the box round its
    /// definition's strokes.
    pub(crate) block_proxy: bool,
}

impl std::fmt::Debug for Styles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Styles")
            .field("version", &self.library.version())
            .finish_non_exhaustive()
    }
}

impl Default for Styles {
    fn default() -> Self {
        Self::new()
    }
}

impl Styles {
    /// The system library, and no user or project items yet.
    pub fn new() -> Styles {
        Styles {
            library: kentos_native_style::system::library(),
            images: Arc::new(images::Images::new()),
            thumbs: thumbs::Thumbs::default(),
            layer_style: None,
            manager: None,
            legend: None,
            designer: None,
            svg_editor: None,
            user_file: user_library::UserLibrary::default(),
            project: None,
            instancing: true,
            curve_lod: true,
            line_lod: true,
            block_proxy: true,
        }
    }

    /// Kitaplığım from its file in `folder`; what to say when the file could not be read.
    pub fn open_user_library(&mut self, folder: &Path) -> Option<String> {
        let (file, opened) = user_library::UserLibrary::open(folder);
        self.user_file = file;
        self.library
            .load(Source::User, &opened.items, &opened.categories);
        opened.problem
    }

    /// After an edit of `source` in the library: Kitaplığım is written to its
    /// file, the project's part into the drawing (an edit, not an undo step:
    /// the library keeps no undo, as on the web). What to say when it could
    /// not be kept.
    pub fn changed(
        &mut self,
        source: Source,
        doc: Option<&mut kentos_domain::Document>,
    ) -> Option<String> {
        match source {
            Source::System => None,
            Source::User => self.user_file.save(&self.library).err().map(|e| {
                format!("Kitaplığım kaydedilemedi ({e}); değişiklik yalnız bu oturumda duruyor. Klasörün yazılabilir olduğunu denetleyin.")
            }),
            Source::Project => {
                let Some(doc) = doc else {
                    return Some("Açık çizim yok: projenin kitaplığı kaydedilemedi.".into());
                };
                // Through the command, as Python and the agent write it (plan/bakim.md BK-19): the items checked by
                // the file's rules, an item still in use kept, the write recorded under the command's name.
                let (items, categories) = self.library.dump(Source::Project);
                let input = kentos_commands::LibraryEdit {
                    operation: kentos_commands::LibraryOperation::Replace,
                    item: None,
                    items: Some(items),
                    categories: Some(categories),
                    id: None,
                    patch: None,
                    new_id: None,
                    name: None,
                    path: None,
                    kstil: None,
                    conflict: kentos_commands::LibraryConflict::Skip,
                    ids: None,
                    uids: None,
                    layer: None,
                    expected_revision: None,
                };
                let result = kentos_native_application::library_edit::execute(
                    &mut kentos_native_application::ExecutionContext::new(doc),
                    input,
                );
                let refused = match result {
                    kentos_commands::CommandResult::Failed { error }
                    | kentos_commands::CommandResult::Conflict { error }
                    | kentos_commands::CommandResult::NeedsInput { error } => Some(error.message),
                    _ => None,
                };
                // The library is what the drawing holds now: the edit, or what was there when it was refused.
                let styles: ProjectStyles = doc.styles().clone();
                if refused.is_some() {
                    self.library
                        .load(Source::Project, &styles.items, &styles.categories);
                }
                self.project = Some(styles);
                refused.map(|why| format!("Projenin kitaplığına yazılamadı: {why}"))
            }
        }
    }

    /// What the drawing area draws the styled layers with: the typed settings'
    /// `graphics.symbolSize` and `graphics.lineWeights`.
    pub fn styling<'a>(
        &'a self,
        spatial: &'a kentos_interaction::Spatial,
        settings: &crate::settings::Settings,
    ) -> crate::viewport::Styling<'a> {
        crate::viewport::Styling {
            spatial,
            styles: self,
            glyphs: &[],
            screen_symbols: settings.text("graphics.symbolSize") == "screen",
            line_weights: settings.bool("graphics.lineWeights"),
            weight_size: crate::viewport::WeightSize::of(&settings.text("graphics.lineWeightSize")),
            weight_scale: settings
                .text("graphics.lineWeightScale")
                .parse()
                .unwrap_or(1.0),
            view_build: kentos_native_style::View {
                position_low: true,
                plot_precision: false,
                fills: settings.bool("graphics.fills"),
                area_edges: settings.bool("graphics.areaEdges"),
                // The drawing area puts its map's system in (docs/adr/0583 §3).
                map: None,
                // A view of a split area puts its own walls in (docs/adr/0696's 29 October addendum).
                walls: None,
                instancing: self.instancing,
                curve_lod: self.curve_lod,
                line_lod: self.line_lod,
                block_proxy: self.block_proxy,
                // CAD line types along the source curve, as the sheet and the PDF (docs/adr/1122).
                cad_phase: true,
                // The drawing as it is; the deep view's scene sets its own box (plan/render.md RM-24).
                deep: None,
                // The viewport gives its own, from its unit (plan/render.md RM-09).
                curve_tolerance: None,
            },
            view_colors: kentos_native_style::color::ViewColors {
                mode: kentos_native_style::color::ColorMode::from_key(
                    &settings.text("graphics.colorMode"),
                ),
                opaque: !settings.bool("graphics.transparency"),
            },
            labels: None,
        }
    }

    /// Follows the open drawing's own symbols (its `ProjectStyles`); cheap when they did not change.
    /// Called only when the drawing changed (the app's `follow_document`).
    pub fn follow_project(&mut self, styles: Option<&ProjectStyles>) {
        if self.project.as_ref() == styles {
            return;
        }
        let empty = ProjectStyles::default();
        let s = styles.unwrap_or(&empty);
        self.library.load(Source::Project, &s.items, &s.categories);
        self.project = styles.cloned();
    }
}

impl crate::app::App {
    /// Sembol boyutu: symbols at the plot scale or at a fixed size on the screen (`view.symbols.*`).
    pub(crate) fn choose_symbol_size(&mut self, id: &str) {
        let screen = id == "view.symbols.screen";
        let value = if screen { "screen" } else { "plot" };
        let _ = self
            .settings
            .choose(&[("graphics.symbolSize", serde_json::Value::from(value))]);
        self.apply_settings();
        self.output(if screen {
            "Semboller: ekranda sabit"
        } else {
            "Semboller: çizim ölçeğinde"
        });
    }

    /// Renk kipi from its command (Görünüm kipleri, docs/adr/0195 §3).
    pub(crate) fn choose_color_mode(&mut self, id: &str) {
        let (value, words) = match id {
            "view.colorMode.mono" => ("mono", "Tek renk"),
            "view.colorMode.gray" => ("gray", "Gri"),
            _ => ("color", "Renkli"),
        };
        let _ = self
            .settings
            .choose(&[("graphics.colorMode", serde_json::Value::from(value))]);
        self.apply_settings();
        self.output(format!("Renk kipi: {words}"));
    }

    /// Çizgi kalınlığının boyu (docs/adr/9367): how a line's paper width is drawn on the screen, a preference kept.
    /// Ekrandaki kalınlık çarpanı from the ribbon (docs/adr/9369): the setting's value, said in the command line.
    pub(crate) fn choose_weight_scale(&mut self, id: &str) {
        let value = match id {
            "view.lineWeightScale.half" => "0.5",
            "view.lineWeightScale.oneHalf" => "1.5",
            "view.lineWeightScale.two" => "2",
            "view.lineWeightScale.three" => "3",
            _ => "1",
        };
        let _ = self
            .settings
            .choose(&[("graphics.lineWeightScale", serde_json::Value::from(value))]);
        self.apply_settings();
        self.output(format!("Ekrandaki kalınlık çarpanı: ×{value}"));
    }

    pub(crate) fn choose_weight_size(&mut self, id: &str) {
        let (value, words) = match id {
            "view.lineWeightSize.true" => ("true", "Gerçek boy"),
            "view.lineWeightSize.screen" => ("screen", "Ekranda sabit"),
            _ => ("paper", "Kâğıt kalınlığı"),
        };
        let _ = self
            .settings
            .choose(&[("graphics.lineWeightSize", serde_json::Value::from(value))]);
        self.apply_settings();
        self.output(format!("Çizgi kalınlığının boyu: {words}"));
    }

    /// Yazıların boyu (docs/adr/0205 §5): how the drawing's text is sized on
    /// the screen, a preference kept.
    pub(crate) fn choose_annotation_size(&mut self, id: &str) {
        let (value, words) = match id {
            "view.annotationSize.type" => ("type", "Türe göre"),
            "view.annotationSize.true" => ("true", "Gerçek boy"),
            "view.annotationSize.screen" => ("screen", "Ekranda sabit"),
            _ => ("legible", "Kaybolmasın"),
        };
        let _ = self
            .settings
            .choose(&[("graphics.annotationSize", serde_json::Value::from(value))]);
        self.apply_settings();
        self.output(format!("Yazıların boyu: {words}"));
    }
}
