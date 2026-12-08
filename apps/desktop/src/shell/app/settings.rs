//! Settings put in use (docs/adr/0023): the theme, labels, graphics and device, the overlap and session
//! choices, and a drawing put on screen.

use super::*;
use crate::command_rows::{CommandRow, command_row};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    command_row!("view.theme.dark", |app, _id| app
        .choose_theme(kentos_ui::theme::Mode::Dark))
    .checked(|app, _id| app.mode == kentos_ui::theme::Mode::Dark),
    command_row!("view.theme.light", |app, _id| app
        .choose_theme(kentos_ui::theme::Mode::Light))
    .checked(|app, _id| app.mode == kentos_ui::theme::Mode::Light),
    command_row!("view.theme.toggle", |app, _id| app
        .choose_theme(app.mode.toggled())),
    command_row!("draft.ortho", |app, _id| app
        .toggle_session("drafting.ortho", "Orto"))
    .checked(|app, _id| app.draft.ortho),
    command_row!("draft.rightAngle", |app, _id| app
        .toggle_session("drafting.rightAngle", "Dik açı"))
    .checked(|app, _id| app.draft.right_angle),
    command_row!("draft.polar", |app, _id| app
        .toggle_session("drafting.polar", "Kutupsal izleme"))
    .checked(|app, _id| app.draft.polar.is_some()),
    command_row!("draft.tracking", |app, _id| app
        .toggle_session("drafting.tracking", "Nesne izleme"))
    .checked(|app, _id| app.draft.tracking),
    command_row!("draft.topology", |app, _id| app
        .toggle_session("drafting.topology", "Topolojik düzenleme"))
    .checked(|app, _id| app.draft.topology),
    command_row!("draft.topologyPoints", |app, _id| app.toggle_session(
        "drafting.topologyPoints",
        "Topolojik düzenlemede noktalar da",
    ))
    .checked(|app, _id| app.draft.topology_points),
    command_row!("draft.topologyStopOnLocked", |app, _id| app.toggle_session(
        "drafting.topologyStopOnLocked",
        "Topolojik düzenlemede kilitli komşuda durdur",
    ))
    .checked(|app, _id| app.draft.topology_stop_on_locked),
    command_row!("draft.overlap", |app, _id| app.toggle_overlap())
        .checked(|app, _id| app.draft.overlap != kentos_interaction::Overlap::Allow),
    command_row!("draft.overlap.allow", |app, _id| app
        .choose_overlap(kentos_interaction::Overlap::Allow))
    .checked(|app, _id| app.draft.overlap == kentos_interaction::Overlap::Allow),
    command_row!("draft.overlap.layer", |app, _id| app
        .choose_overlap(kentos_interaction::Overlap::Layer))
    .checked(|app, _id| app.draft.overlap == kentos_interaction::Overlap::Layer),
    command_row!("draft.snap", |app, _id| app
        .toggle_session("drafting.snap", "Kenetleme"))
    .checked(|app, _id| app.draft.snap),
    command_row!("draft.grid", |app, _id| app
        .toggle_session("drafting.grid", "Izgara"))
    .checked(|app, _id| app.settings.bool("drafting.grid")),
    // The styled drawing's view choices (style/, docs/adr/0090).
    command_row!("view.lineWeights", |app, _id| app
        .toggle_session("graphics.lineWeights", "Çizgi kalınlığı"))
    .checked(|app, _id| app.settings.bool("graphics.lineWeights")),
    command_row!("view.fills", |app, _id| app
        .toggle_session("graphics.fills", "Dolgular ve taramalar"))
    .checked(|app, _id| app.settings.bool("graphics.fills")),
    command_row!("view.areaEdges", |app, _id| app
        .toggle_session("graphics.areaEdges", "Alan sınırları"))
    .checked(|app, _id| app.settings.bool("graphics.areaEdges")),
    // Labels are a CBS's (docs/adr/9316): every point labelled with its name, and its code.
    command_row!("view.pointLabels", |app, _id| app
        .toggle_session("graphics.pointLabels", "Nokta etiketleri"))
    .checked(|app, _id| app.settings.bool("graphics.pointLabels")),
    command_row!("view.pointCodes", |app, _id| app
        .toggle_session("graphics.pointCodes", "Nokta kodları"))
    .checked(|app, _id| app.settings.bool("graphics.pointCodes")),
    command_row!("view.transparency", |app, _id| app
        .toggle_session("graphics.transparency", "Saydamlık"))
    .checked(|app, _id| app.settings.bool("graphics.transparency")),
    // Sabit ve yerleşmeyen etiketler (docs/adr/0212 §4): the user's view, the drawing unchanged.
    command_row!("view.pinnedLabels", |app, _id| {
        app.toggle_session("graphics.pinnedLabels", "Sabit etiketleri vurgula");
    })
    .checked(|app, _id| app.settings.bool("graphics.pinnedLabels")),
    command_row!("view.unplacedLabels", |app, _id| {
        app.toggle_session("graphics.unplacedLabels", "Yerleşmeyen etiketleri göster");
    })
    .checked(|app, _id| app.settings.bool("graphics.unplacedLabels")),
];

impl App {
    /// Puts the settings in use (docs/adr/0023): the tool session's drafting
    /// aids and value field, the theme; the drawing area reads `graphics()`
    /// each frame. Called after every change.
    pub fn apply_settings(&mut self) {
        let s = &self.settings;
        self.draft = Draft {
            ortho: s.bool("drafting.ortho"),
            right_angle: s.bool("drafting.rightAngle"),
            polar: s
                .bool("drafting.polar")
                .then(|| s.number("drafting.polarIncrement")),
            snap_aperture: s.number("drafting.snapAperture"),
            snap: s.bool("drafting.snap"),
            snap_kinds: snap_kinds(|key| s.bool(key)),
            snap_grid: [s.number("snap.gridEast"), s.number("snap.gridNorth")],
            snap_self: s.bool("snap.self"),
            snap_scale: [s.number("snap.scaleMin"), s.number("snap.scaleMax")],
            pick_aperture: s.number("drafting.pickAperture"),
            tracking: s.bool("drafting.tracking"),
            topology: s.bool("drafting.topology"),
            topology_points: s.bool("drafting.topologyPoints"),
            topology_stop_on_locked: s.bool("drafting.topologyStopOnLocked"),
            overlap: kentos_interaction::Overlap::parse(&s.text("drafting.overlap")),
            // The session's, not settings: kept through a settings change.
            color: self.draft.color,
            line_weight: self.draft.line_weight,
            line_type: self.draft.line_type,
            ucs: self.draft.ucs,
            geographic: kentos_interaction::second::Notation::parse(&s.text("display.geographic")),
            // Seçim süzgeci's kinds are the session's (docs/adr/0187 §5).
            select_kinds: s.bool("drafting.selectFilter").then_some(self.select_kinds),
            unplaced_labels: s.bool("graphics.unplacedLabels"),
            // The active module's, not a setting: a module leaves out what is not its work (docs/adr/0802, 9195 §2).
            offers: crate::module_surfaces::tool_offers_in(self.active_module()),
        };
        // Z ile çiz is the person's, kept between runs (docs/adr/9407 decision 49); the tools turn it over in their
        // memory and input.rs writes it back.
        self.memory.draw_z = s.bool("drafting.drawZ");
        self.cursor_input = s.bool("drafting.cursorInput");
        self.command_bar = s.bool("drafting.commandBar");
        self.hover_info = s.bool("drafting.hoverInfo");
        self.cad.crosshair = crate::marks::CrosshairSize::parse(&s.text("appearance.crosshair"));
        self.viewport.grid_shown = s.bool("drafting.grid");
        self.viewport.axes_shown = s.bool("graphics.originAxes");
        // Nokta etiketleri and Nokta kodları: the label engine's texts of points (docs/adr/1540, 9316).
        let (labels, codes) = (
            s.bool("graphics.pointLabels"),
            s.bool("graphics.pointCodes"),
        );
        self.spatial
            .set_point_texts(self.document.as_ref().map(|d| &d.model), labels, codes);
        // The user's keys and names at once, no restart (keymap.rs, docs/adr/9308).
        self.apply_keymap();
        self.apply_appearance();
    }

    /// What the drawing area draws with: the effective sample count and pixel ratio.
    /// Görünüm kipleri's colour mode (`graphics.colorMode`, docs/adr/0195 §1).
    pub fn color_mode(&self) -> kentos_native_style::color::ColorMode {
        kentos_native_style::color::ColorMode::from_key(&self.settings.text("graphics.colorMode"))
    }

    pub(crate) fn map_cad_project(&self) -> bool {
        self.document
            .as_ref()
            .is_some_and(|doc| doc.settings().cad_work() == Some(kentos_commands::CadWork::Map))
    }

    /// What the label engine is asked besides the labels (docs/adr/0212 §4):
    /// Yerleşmeyen etiketleri göster, Etiketi gizle's Göster, Sabit etiketleri
    /// vurgula; the drawing area's labels are kept for the tools' hit test.
    pub fn label_engine(&self) -> crate::labels::Engine {
        crate::labels::Engine {
            options: kentos_geometry_core::store::placing::PlaceOptions {
                unplaced: self.settings.bool("graphics.unplacedLabels"),
                hidden: self.session.shows_hidden_labels(),
                fixed_survey_names: self.map_cad_project(),
            },
            pinned: self.settings.bool("graphics.pinnedLabels"),
            keep: true,
            moving: self.viewport.moving(),
            gpu: false,
            ghost_axes: self.settings.bool("graphics.originAxes"),
        }
    }

    /// How the drawing's text is sized on the screen (docs/adr/0205 §5, 0626 §6): the
    /// preference, at the open project's plot scale; Türe göre a CAD project's true sizes.
    pub fn label_size(&self) -> kentos_interaction::spatial::LabelSize {
        let plot = self
            .document
            .as_ref()
            .map_or(1000.0, |d| d.settings().plot_scale);
        kentos_interaction::spatial::LabelSize::for_project(
            &self.settings.text("graphics.annotationSize"),
            plot,
            self.work_mode() == kentos_commands::Workspace::Cad,
        )
    }

    /// The quality the 3D views are drawn at (Uygulama ayarları › Grafik › 3B görünüm kalitesi, docs/adr/8120): 3B
    /// görünüm's building and road, and IFC modeli.
    pub fn scene3d_quality(&self) -> kentos_model_view_ui::scene::Quality {
        use kentos_model_view_ui::scene::Quality;
        match self.settings.text("graphics.scene3dQuality").as_str() {
            "fast" => Quality::Fast,
            "balanced" => Quality::Balanced,
            _ => Quality::High,
        }
    }

    pub fn graphics(&self) -> Graphics {
        Graphics {
            samples: self.settings.number("graphics.msaa").max(1.0) as u32,
            hi_dpi: self.settings.bool("graphics.hiDpi"),
            zoom_scaled: self.settings.bool("graphics.wheelZoomScaled"),
            highlight_width: self
                .settings
                .number("graphics.highlightWidth")
                .clamp(1.0, 5.0) as u32,
        }
    }

    /// Feeds the drawing area's device into the settings (TODOS.md AA-01,
    /// SET-03): the sample counts it takes, or the count it could not make
    /// targets for (AA-02); the effective value follows, the requested one stays.
    pub(crate) fn sync_device(&mut self) {
        let status = self.viewport.status();
        if status.supported.is_empty() {
            return;
        }
        let values = |counts: &mut dyn Iterator<Item = u32>| counts.map(Value::from).collect();
        let listed: Vec<String> = status.supported.iter().map(|&n| samples_label(n)).collect();
        let constraint = match &status.failure {
            Some(f) => SettingConstraint {
                allowed: values(
                    &mut status
                        .supported
                        .iter()
                        .copied()
                        .filter(|&c| c < f.requested),
                ),
                reason: ResolveReason::DeviceFailed,
                detail: format!("{}× hedefi kurulamadı ({}).", f.requested, f.error),
            },
            None => SettingConstraint {
                allowed: values(&mut status.supported.iter().copied()),
                reason: ResolveReason::DeviceUnsupported,
                detail: format!("Desteklenenler: {}.", listed.join(", ")),
            },
        };
        self.settings
            .set_constraint("graphics.msaa", Some(constraint));
        if let Some(f) = &status.failure
            && self.reported_failure != Some((f.requested, f.working))
        {
            self.reported_failure = Some((f.requested, f.working));
            self.warn(format!(
                "Kenar yumuşatma {}× bu aygıtta kurulamadı; son çalışan ayara ({}) dönüldü. Neden: {}",
                f.requested,
                samples_label(f.working),
                f.error
            ));
        }
    }

    /// What opening the settings did, in the command line: the one migration, a recovery.
    pub(super) fn report_settings_open(&mut self) {
        let report = self.settings.report.clone();
        if let Some(m) = &report.migrated {
            self.output(format!(
                "Ayarlar {} dosyasından alındı ({} değer); o dosya olduğu gibi duruyor.",
                m.from, m.moved
            ));
        }
        if let Some(r) = &report.recovered {
            self.warn(format!(
                "Ayar dosyası okunamadı ya da geçersiz değer içeriyordu; eski metni {} olarak saklandı.",
                r.backup.display()
            ));
        }
    }

    /// A drafting aid of this session turned over (F8, F10): said as the classic CAD programs say it.
    /// Çakışma's cell: between Serbest and the last mode that avoided overlap (docs/adr/0162 §1).
    pub(super) fn toggle_overlap(&mut self) {
        use kentos_interaction::Overlap;
        let next = if self.draft.overlap == Overlap::Allow {
            self.overlap_last
        } else {
            Overlap::Allow
        };
        self.choose_overlap(next);
        self.output(match next {
            Overlap::Allow => "Çakışma serbest.".to_owned(),
            Overlap::Layer => "Çakışma önleniyor: kendi katmanında.".to_owned(),
            Overlap::Layers => "Çakışma önleniyor: seçili katmanlarda.".to_owned(),
        });
    }

    /// One of the overlap control's modes: the session's setting; a mode that avoids is the cell's next.
    pub(crate) fn choose_overlap(&mut self, mode: kentos_interaction::Overlap) {
        let _ = self
            .settings
            .choose(&[("drafting.overlap", Value::String(mode.key().to_owned()))]);
        if mode != kentos_interaction::Overlap::Allow {
            self.overlap_last = mode;
        }
        self.apply_settings();
    }

    /// A layer ticked on the Çakışma cell's menu joins Seçili katmanlarda önle's
    /// layers (unticked, it leaves them), and that mode is put on (docs/adr/0162 §1).
    pub(super) fn toggle_overlap_layer(&mut self, id: String) {
        match self.overlap_layers.iter().position(|l| *l == id) {
            Some(i) => {
                self.overlap_layers.remove(i);
            }
            None => self.overlap_layers.push(id),
        }
        self.choose_overlap(kentos_interaction::Overlap::Layers);
    }

    pub(crate) fn toggle_session(&mut self, key: &'static str, name: &str) {
        let on = !self.settings.bool(key);
        let _ = self.settings.choose(&[(key, Value::Bool(on))]);
        self.apply_settings();
        self.output(format!("{name} {}", if on { "açık" } else { "kapalı" }));
        // The running command keeps its points, options and locks; its preview takes the aid at once
        // (docs/adr/0268 §3).
        if self.session.takes_points() {
            self.repoint();
        }
    }

    /// The theme chosen from a command: a preference, kept.
    pub(super) fn choose_theme(&mut self, mode: Mode) {
        self.set_theme(mode);
    }

    /// The drawing's view kept for its place (last_views.rs): when it is left and when it is saved.
    pub(crate) fn remember_view(&mut self) {
        let Some(place) = self.document.as_ref().and_then(crate::last_views::place_of) else {
            return;
        };
        let v = self.viewport.model_view();
        self.last_views.keep(crate::last_views::Kept {
            place,
            x: v.center.x,
            y: v.center.y,
            width: v.width,
            height: v.height,
            twist: v.twist,
        });
    }

    /// Puts a drawing on screen: the one there before is left (its cloud
    /// project's copy written whole and let go), and so are the tool's draft,
    /// the selection and the geometry store, which belong to the drawing they
    /// were made on.
    pub fn show_document(&mut self, doc: Document) {
        self.close_cloud_project();
        self.leave_document_interaction();
        // A point template's names go on in the drawing they were drawn in:
        // another drawing starts them again (docs/adr/0176 §3b).
        self.release_template();
        self.template_names.clear();
        // The annotation tools' heights typed in the last drawing: the new one's annotations take
        // its own project's (docs/adr/0205 §2).
        self.memory.forget_heights();
        // So are Nokta's name series, code and height (UR2-060); a tab brought in front gets its own back (doc_tabs.rs).
        let _ = self.memory.take_point();
        self.selected_layer = None;
        // A linked photo's key is its path from the drawing's folder (attachments.rs); Bilgi's card was
        // on an object of the drawing left.
        self.cad.photos.clear();
        self.info_card = None;
        self.gis.data_info = Default::default();
        // What the modules kept of the drawing left goes: CBS's networks built from it (networks/mod.rs).
        for parts in crate::module_parts::all() {
            parts.drawing_shown(self);
        }
        self.address_reset();
        // Topoloji's last check, its chosen rows and the reason typed are the drawing's left (GIS-032).
        self.gis.topology = Default::default();
        // Hesap's tables, solutions and the names they are kept under are the drawing's (UR2-049: a levelling's
        // rows and name wrote another project's N2): another drawing starts them empty, its window closed; a tab
        // brought in front gets its own back (doc_tabs.rs).
        self.calc_reset();
        self.spatial.reload(&doc.model);
        // Without a view of its own, a drawing opens on Tümünü göster's box (docs/adr/9203): a drawing of data layers
        // on their tables (docs/adr/9101 §5), never a dot because of an object fallen to zero.
        let (first, _) = crate::selecting::extents_box(&doc, &mut self.spatial);
        self.viewport.opened(&doc, first);
        // Opened again on this device: back on the view it was left on (last_views.rs).
        if let Some(k) = crate::last_views::place_of(&doc).and_then(|p| self.last_views.of(&p)) {
            self.viewport.open_on(kentos_commands::NamedView {
                id: String::new(),
                name: String::new(),
                center: kentos_commands::Vec2 { x: k.x, y: k.y },
                width: k.width,
                height: k.height,
                twist: k.twist,
                recipe: None,
            });
        }
        // The views left belong to the drawing they were left on (docs/adr/0141).
        self.view_history.clear();
        self.cad.styles.follow_project(Some(doc.model.styles()));
        self.selection = Selection::new();
        // İstatistik and Grafik start again on another drawing (docs/adr/0227 §8).
        self.gis.charts = Default::default();
        // The table's form and its record are the drawing's left (GIS-022): another drawing never shows them; an
        // unsaved entry is said, not carried. The table starts on the new drawing's layer, its widths and hidden
        // columns kept for the session.
        self.leave_forms_of_document();
        // Servis bilgisi's point and answers are the last drawing's (GIS-044).
        self.leave_service_info();
        self.followed = Some((doc.session, doc.model.generation()));
        self.cad.xrefs = Default::default();
        self.document = Some(doc);
        // The time slider is the drawing's (UR2-042: the last project's range and position went on in a drawing with
        // no time): measured again on this one, closed when it has none.
        self.time_for_document();
        // The level and view it opens with are the file's (docs/adr/0720 §1); a tab brought in front gives its own.
        self.take_level_state();
        // A linked file that changed or went is said, never loaded silently (docs/adr/0348 §5, 0349 §2).
        self.xrefs_check_opened();
        // What its open freed (its reading's thread, the drawing left) given back to the system (plan/render.md RM-19).
        crate::give_back::soon();
    }
}
