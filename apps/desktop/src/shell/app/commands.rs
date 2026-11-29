//! Running commands: a web command id's desktop handler, undo and redo, a command's on or off state and
//! whether it can run, a name typed in the command line.

use super::*;

impl App {
    /// The commands the tools asked for, run after the update.
    pub(crate) fn command_tasks(&mut self) -> Task<Message> {
        let ids = self.asked.take(|ask| match ask {
            crate::asked::Ask::Command(id) => Ok(id),
            other => Err(other),
        });
        Task::batch(ids.into_iter().map(|id| self.run(id)).collect::<Vec<_>>())
    }

    /// Runs a command of the catalog: its row, or the first family that answers it (command_rows.rs; the program's
    /// list is command_list.rs). A command neither has is the program's fault, said aloud.
    pub fn run(&mut self, id: &'static str) -> Task<Message> {
        // Whatever runs a command closes the application menu.
        self.app_menu = None;
        let Some(command) = catalog().get(id) else {
            self.error(format!("Komut bulunamadı: {id}"));
            return Task::none();
        };
        // A module's program runs only its own commands, whatever asks (docs/adr/0802): a menu, a panel or a cell
        // left from another program's layout finds the same refusal as a typed name.
        if let Some(why) = self.not_offered(id, command.title) {
            self.error(why);
            return Task::none();
        }
        match command.standing {
            Standing::Runs => {}
            Standing::Pending => {
                let why = command.pending_note.unwrap_or("Geliştirme aşamasında");
                self.output(format!("“{}”: {why}.", command.title));
                return Task::none();
            }
        }

        // While Blok düzenleyici is open the drawing set aside waits: its file, cloud and sheet commands are refused
        // (block_editor.rs, docs/adr/0316 §1).
        if self.block_editor.is_some()
            && ["file.", "cloud.", "sheet.", "project."]
                .iter()
                .any(|p| id.starts_with(p))
        {
            self.warn(crate::block_editor::OPEN);
            return Task::none();
        }
        if let Some(row) = crate::command_rows::row(id) {
            return (row.run)(self, id);
        }
        for family in crate::command_rows::families() {
            if let Some(task) = (family.run)(self, id) {
                return task;
            }
        }
        self.no_handler(id);
        Task::none()
    }

    /// The commands still written as arms of one match (plan/bakim.md BK-32): each moves to its feature's rows
    /// (command_rows.rs). None when no arm answers.
    pub(crate) fn run_arm(&mut self, id: &'static str) -> Option<Task<Message>> {
        match id {
            // The drawing on screen is left first: its unsent cloud work to its draft, or the question.
            // The file chosen first; the drawing on screen asked about only once there is one to open in its place
            // (the second round's T10, docs/adr/9347).
            "file.open" => {
                // A file chosen for an earlier Aç whose leaving was not answered is not opened by this one.
                self.open_after_leave = None;
                return Some(self.open());
            }
            "file.recover" => return Some(self.recover_file()),
            "file.start" => self.open_start(),
            // A cloud project saves to the server (cloud/file.rs); Farklı kaydet writes a local file.
            "file.save"
                if self
                    .document
                    .as_ref()
                    .is_some_and(|d| d.cloud_source().is_some()) =>
            {
                return Some(self.save_cloud());
            }
            "file.save" => return Some(self.save(false)),
            "file.saveAs" => return Some(self.save(true)),
            "view.theme.dark" => self.choose_theme(Mode::Dark),
            "view.theme.light" => self.choose_theme(Mode::Light),
            "view.theme.toggle" => self.choose_theme(self.mode.toggled()),
            id if id.starts_with("workspace.") => self.choose_mode(id),
            "tools.options" => self.open_settings(),
            // Eklentiler (docs/adr/8057 §3): the manager, and a package straight to its review.
            "extensions.manage" => self.open_extensions(),
            "extensions.install" => return Some(self.install_extension()),
            // Koordinat oku: a tool that reads the clicked point into the log (docs/adr/0140).
            "crs.query" => return Some(self.start_tool(kentos_interaction::coordinate::ID)),
            "draft.ortho" => self.toggle_session("drafting.ortho", "Orto"),
            "draft.rightAngle" => self.toggle_session("drafting.rightAngle", "Dik açı"),
            "draft.polar" => self.toggle_session("drafting.polar", "Kutupsal izleme"),
            "draft.tracking" => self.toggle_session("drafting.tracking", "Nesne izleme"),
            "draft.topology" => self.toggle_session("drafting.topology", "Topolojik düzenleme"),
            "draft.topologyPoints" => self.toggle_session(
                "drafting.topologyPoints",
                "Topolojik düzenlemede noktalar da",
            ),
            "draft.topologyStopOnLocked" => self.toggle_session(
                "drafting.topologyStopOnLocked",
                "Topolojik düzenlemede kilitli komşuda durdur",
            ),
            "draft.overlap" => self.toggle_overlap(),
            // The digitizing locks (docs/adr/0166 §6), on the running command.
            "draft.lock.length" => self.ask_lock(kentos_interaction::LockAsk::Length),
            "draft.lock.angle" => self.ask_lock(kentos_interaction::LockAsk::Angle),
            "draft.lock.deflection" => self.ask_lock(kentos_interaction::LockAsk::Deflection),
            "draft.lock.east" => self.ask_lock(kentos_interaction::LockAsk::East),
            "draft.lock.north" => self.ask_lock(kentos_interaction::LockAsk::North),
            "draft.lock.parallel" => {
                self.with_tool(|s, cx| {
                    s.pick_lock_edge(kentos_interaction::LockPick::Parallel, cx)
                });
            }
            "draft.lock.perpendicular" => {
                self.with_tool(|s, cx| {
                    s.pick_lock_edge(kentos_interaction::LockPick::Perpendicular, cx)
                });
            }
            "draft.lock.reference" => {
                self.with_tool(|s, cx| s.ask_reference(cx));
            }
            // Geçici izleme noktası (docs/adr/0270 §3).
            "draft.trackPoint" => {
                self.with_tool(|s, cx| s.ask_track_point(cx));
            }
            "draft.lock.construction" => {
                let on = !self.session.construction();
                self.with_tool(|s, cx| s.set_construction(on, cx));
            }
            "draft.lock.keep" => {
                let keep = !self.locks.keep;
                self.with_tool(|s, cx| s.keep_locks(keep, cx));
            }
            "draft.lock.clear" => {
                self.with_tool(|s, cx| s.clear_locks(cx));
            }
            "draft.overlap.allow" => self.choose_overlap(kentos_interaction::Overlap::Allow),
            "draft.overlap.layer" => self.choose_overlap(kentos_interaction::Overlap::Layer),
            // GIS-050: the layers asked at once when none is chosen.
            "draft.overlap.layers" => self.choose_overlap_layers(),
            "draft.snap" => self.toggle_session("drafting.snap", "Kenetleme"),
            "draft.grid" => self.toggle_session("drafting.grid", "Izgara"),
            // The styled drawing's view choices (style/, docs/adr/0090).
            "view.lineWeights" => self.toggle_session("graphics.lineWeights", "Çizgi kalınlığı"),
            "view.fills" => self.toggle_session("graphics.fills", "Dolgular ve taramalar"),
            "view.areaEdges" => self.toggle_session("graphics.areaEdges", "Alan sınırları"),
            // Labels are a CBS's (docs/adr/9316): every point labelled with its name, and its code.
            "view.pointLabels" => self.toggle_session("graphics.pointLabels", "Nokta etiketleri"),
            "view.pointCodes" => self.toggle_session("graphics.pointCodes", "Nokta kodları"),
            "view.transparency" => self.toggle_session("graphics.transparency", "Saydamlık"),
            // Sabit ve yerleşmeyen etiketler (docs/adr/0212 §4): the user's view, the drawing unchanged.
            "view.pinnedLabels" => {
                self.toggle_session("graphics.pinnedLabels", "Sabit etiketleri vurgula");
            }
            "view.unplacedLabels" => {
                self.toggle_session("graphics.unplacedLabels", "Yerleşmeyen etiketleri göster");
            }
            "arch.navigator" => return Some(self.show_navigator()),
            // Üst kat, Alt kat (docs/adr/0720 §5).
            "view.levels.up" => self.step_level(true),
            "view.levels.down" => self.step_level(false),
            // Kat görünümü (docs/adr/0715).
            id if id.starts_with("view.levels.") => {
                if let Some(view) =
                    crate::active_level::level_view_named(&id["view.levels.".len()..])
                {
                    self.choose_level_view(view);
                }
            }
            // Ruhsat takımı (docs/adr/8037): the particulars, the set and its publication.
            "arch.permitSet" => return Some(self.permit_set_open()),
            // Selecting (docs/adr/0029): the pointer selects while no command runs.
            "tool.select" => self.leave_tool(),
            // A data layer's rows chosen in its table go too (docs/adr/9170): Seçimi kaldır clears every selection.
            "edit.deselect" => {
                self.selection.clear();
                self.gis.features.data.clear_selection();
            }
            "edit.selectAll" => self.select_all(),
            crate::scene_browse::COMMAND => return Some(self.toggle_scene_browse()),
            "edit.invertSelection" => self.invert_selection(),
            id if id.starts_with("edit.selectFilter.") => {
                self.toggle_select_kind(&id["edit.selectFilter.".len()..]);
            }
            "view.ribbonCollapse" => {
                self.ribbon_collapsed = !self.ribbon_collapsed;
                self.ribbon_peek = false;
            }
            // Şerit harf ipuçları (F6; Alt tapped alone too, ribbon_keys.rs).
            "view.keyTips" => return Some(self.toggle_key_tips()),
            // The bottom panel (bottom.rs): F2, and the coordinate list.
            "view.bottomPanel" => self.toggle_bottom(),
            "view.coords" => self.show_bottom(crate::bottom::BottomTab::Coords),
            // Nokta editörü: the bottom panel's Noktalar tab (points/, docs/adr/0153).
            "point.editor" => self.show_bottom(crate::bottom::BottomTab::Points),
            id if id.starts_with("chart.") => {
                if let Some(k) = crate::charts::KINDS.iter().find(|k| k.command == id) {
                    self.open_chart(None, Some(k.kind), None);
                }
            }
            "file.openReport" => self.show_open_report(),
            "address.reverse" => {
                return Some(self.start_tool(kentos_interaction::address_reverse::ID));
            }
            "constraint.show" => self.constraint_view.toggle(),
            crate::catalog::PYTHON_CONSOLE => self.toggle_python(),
            // The navigation commands keep the view they leave (navigation.rs, docs/adr/0141).
            "view.zoomIn" => self.navigating(Self::zoom_in),
            "view.zoomOut" => self.navigating(Self::zoom_out),
            "view.zoomExtents" => self.navigating(Self::zoom_extents),
            "view.zoomSelection" => self.navigating(Self::zoom_selection),
            "commandline.focus" => return Some(operation::focus(COMMAND_INPUT)),
            "help.about" => self.dialog = Some(Dialog::About),
            "help.shortcuts" => return Some(self.open_shortcuts()),
            // Alanlar and the text commands (text_tools.rs, docs/adr/0325 §4).
            id if self.text_tools_run(id) => {}
            // Çok kollu kılavuz (leader_tools.rs, docs/adr/0326 §5).
            id if self.leader_tools_run(id) => {}
            "attachment.add" | "attachment.addLink" => return Some(self.attachment_command(id)),
            // Etiketler (labelling/, docs/adr/0212 §4): the active layer's; Katmanlar's menu names its layer.
            "layer.labels" => return Some(self.open_labelling(None)),
            // Harita servisleri (services/, docs/adr/0208 §14).
            "basemap.remove" => self.remove_basemap(),
            "service.connections" => self.open_connections(None),
            "service.add" => self.open_service_window(None),
            "service.feed" => self.open_feed_window(),
            "service.info" => self.start_service_info(),
            "pointcloud.query" => {
                return Some(self.start_tool(kentos_interaction::cloud_query::ID));
            }
            // Genel bakış and Büyüteç over the drawing (docs/adr/0181).
            "view.overview" => self.toggle_overview(),
            "view.magnifier" => self.toggle_magnifier(),
            "layer.unisolate" => match &mut self.document {
                Some(doc) => {
                    let (level, text) = kentos_interaction::layer_tools::unisolate(&mut doc.model);
                    self.say(level, text);
                }
                None => self.output("Açık çizim yok."),
            },
            "review.notes" => self.open_review_notes(),
            "profile.propose" => self.open_propose(),
            "scene3d.view" => return Some(self.open_scene3d()),
            "ifc.view" => return Some(self.pick_ifc_model()),
            // A typed layer (layer_types.rs, docs/adr/0622 §5).
            id if crate::layer_types::NEW_TYPED.iter().any(|(c, _)| *c == id) => {
                if let Some((_, g)) = crate::layer_types::NEW_TYPED.iter().find(|(c, _)| *c == id) {
                    // In a CBS project a point, line or area layer is a new table of a data source (docs/adr/9107
                    // §7): its objects never go into the project file. An annotation layer stays the drawing's.
                    let gis = self.document.as_ref().is_some_and(|d| {
                        d.model.settings().project_type() == Some(kentos_commands::Workspace::Gis)
                    });
                    if gis && *g != kentos_commands::LayerGeometry::Annotation {
                        self.open_layer_create(*g);
                    } else {
                        self.new_typed_layer(*g);
                    }
                }
            }
            "edit.undo" => self.undo(),
            "edit.redo" => self.step_history(false),
            "tool.confirm" => return Some(self.confirm()),
            // Esc with nothing to cancel leaves full screen (view_commands.rs).
            "tool.cancel" if self.fullscreen && !self.cancellable() => {
                return Some(self.toggle_fullscreen());
            }
            "tool.cancel" => self.cancel(),
            "tool.repeat" => return Some(self.repeat_last()),
            _ => return None,
        }
        Some(Task::none())
    }

    /// A command the catalog says runs (catalog/v1/desktop.json) reached a dispatcher that has no arm for it: the
    /// program's fault, said aloud. A feature's dispatcher ends with this, so a command listed without its arm does
    /// not pass as done (the programs' test runs every command and looks for these words).
    pub(crate) fn no_handler(&mut self, id: &str) {
        self.error(format!("{id}: masaüstü işleyicisi eksik"));
    }

    /// Undoes or redoes the drawing's last step, saying which (the web's
    /// “Geri alındı: Ekle”); with nothing to undo or redo, says that.
    pub(crate) fn step_history(&mut self, undo: bool) {
        if let Some(problem) = self
            .document
            .as_ref()
            .and_then(|d| d.model.sheet_history_problem(!undo))
        {
            self.warn(problem);
            return;
        }
        let Some(doc) = &mut self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        // A step already written to a bound layer's source: the undo is the drawing's until the next write
        // (docs/adr/0598 §4).
        let written = if undo && !doc.model.settings().sources.is_empty() {
            doc.model
                .undo_report()
                .map(|r| kentos_native_application::sources::undoing_written(&doc.model, &r))
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let step = if undo {
            doc.model.undo()
        } else {
            doc.model.redo()
        };
        if step.is_some() {
            self.echo_history(undo);
        }
        self.output(match (step, undo) {
            (Some(label), true) if !written.is_empty() => format!(
                "Geri alındı: {label}. Bu adım {} kaynağına yazılmıştı; kaynakta hâlâ duruyor. Kaynağa yaz geri almayı \
                 kaynağa da yazar; o arada kaynakta değişen satır varsa yazma reddedilir.",
                written.iter().map(|n| format!("“{n}”")).collect::<Vec<_>>().join(", ")
            ),
            (Some(label), true) => format!("Geri alındı: {label}"),
            (Some(label), false) => format!("Yinelendi: {label}"),
            (None, true) => "Geri alınacak değişiklik yok.".to_owned(),
            (None, false) => "Yinelenecek değişiklik yok.".to_owned(),
        });
    }

    /// Whether a ported command can run now: undo with a step to take, in
    /// the drawing or in the running command's draft, redo with one to take
    /// (web: `isEnabled`, `watch: [doc.canUndo, tools.prompt]`). Buttons of
    /// commands that cannot run are drawn dimmed.
    /// A command's on or off state where it has one (the ribbon and its menus show it).
    pub fn checked(&self, id: &str) -> Option<bool> {
        // A module's own toggles (Tadilat görünümü's phases, docs/adr/9199 §4.9).
        for parts in crate::module_parts::all() {
            if let Some(on) = parts.checked(self, id) {
                return Some(on);
            }
        }
        // Düzenlemeyi başlat lit while the active layer is being edited (edit_commands.rs, docs/adr/9301).
        if let Some(on) = self.edit_checked(id) {
            return Some(on);
        }
        // The paper's Seç and El (sheets/commands.rs).
        if let Some(on) = self.sheet_checked(id) {
            return Some(on);
        }
        Some(match id {
            "draft.ortho" => self.draft.ortho,
            "view.split" => self.split.is_some(),
            "view.splitLink" => self
                .split
                .as_ref()
                .is_some_and(|s| s.link != kentos_geometry_core::tools::view_link::Link::Off),
            "view.swipe" => self.split.as_ref().is_some_and(|s| s.swipe.is_some()),
            "draft.rightAngle" => self.draft.right_angle,
            "draft.polar" => self.draft.polar.is_some(),
            "draft.snap" => self.draft.snap,
            id if crate::snap_menu::setting(id).is_some() => {
                crate::snap_menu::setting(id).is_some_and(|key| self.settings.bool(key))
            }
            "draft.tracking" => self.draft.tracking,
            "draft.topology" => self.draft.topology,
            "draft.topologyPoints" => self.draft.topology_points,
            "draft.topologyStopOnLocked" => self.draft.topology_stop_on_locked,
            "draft.overlap" => self.draft.overlap != kentos_interaction::Overlap::Allow,
            "edit.selectFilter" => self.draft.select_kinds.is_some(),
            "edit.autoSelect" => self.auto_select_on(),
            id if id.starts_with("edit.selectFilter.") => {
                self.select_kind_checked(&id["edit.selectFilter.".len()..])
            }
            // Üst kat and Alt kat move, they are not checked (docs/adr/0720 §5).
            "view.levels.up" | "view.levels.down" => return None,
            id if id.starts_with("view.levels.") => {
                crate::active_level::level_view_named(&id["view.levels.".len()..])
                    == Some(self.level_view)
            }
            "draft.lock.keep" => self.locks.keep,
            "draft.lock.construction" => self.session.construction(),
            "draft.overlap.allow" => self.draft.overlap == kentos_interaction::Overlap::Allow,
            "draft.overlap.layer" => self.draft.overlap == kentos_interaction::Overlap::Layer,
            "draft.overlap.layers" => self.draft.overlap == kentos_interaction::Overlap::Layers,
            "draft.grid" => self.settings.bool("drafting.grid"),
            "view.lineWeights" => self.settings.bool("graphics.lineWeights"),
            "view.colorMode.color" => self.settings.text("graphics.colorMode") == "color",
            "view.colorMode.mono" => self.settings.text("graphics.colorMode") == "mono",
            "view.colorMode.gray" => self.settings.text("graphics.colorMode") == "gray",
            // The rule the drawing is drawn by: Türe göre's too (docs/adr/0626 §6).
            "view.annotationSize.legible" => {
                matches!(
                    self.label_size(),
                    kentos_interaction::spatial::LabelSize::Legible
                )
            }
            "view.annotationSize.true" => {
                matches!(
                    self.label_size(),
                    kentos_interaction::spatial::LabelSize::Print
                )
            }
            "view.annotationSize.screen" => matches!(
                self.label_size(),
                kentos_interaction::spatial::LabelSize::Screen { .. }
            ),
            "view.fills" => self.settings.bool("graphics.fills"),
            "view.areaEdges" => self.settings.bool("graphics.areaEdges"),
            "view.pointLabels" => self.settings.bool("graphics.pointLabels"),
            "view.pointCodes" => self.settings.bool("graphics.pointCodes"),
            "view.pinnedLabels" => self.settings.bool("graphics.pinnedLabels"),
            "view.unplacedLabels" => self.settings.bool("graphics.unplacedLabels"),
            "view.transparency" => self.settings.bool("graphics.transparency"),
            "view.symbols.plot" => self.settings.text("graphics.symbolSize") != "screen",
            "view.symbols.screen" => self.settings.text("graphics.symbolSize") == "screen",
            "view.theme.dark" => self.mode == Mode::Dark,
            "view.theme.light" => self.mode == Mode::Light,
            "view.bottomPanel" => self.command_expanded,
            crate::catalog::PYTHON_CONSOLE => {
                self.command_expanded && self.bottom_tab == crate::bottom::BottomTab::Python
            }
            "view.rightPanel" => self.right_panel_shown(),
            "view.overview" => self.overview_shown(),
            "view.magnifier" => self.magnifier_shown(),
            "view.fullscreen" => self.fullscreen,
            // Zaman sürgüsü and Mevcut durum (docs/adr/0210 §10).
            "time.slider" => self.gis.time.slider.open,
            "scenario.base" => {
                self.has_scenarios()
                    && self.document.as_ref().is_some_and(|d| {
                        crate::temporal::shown_scenario(d.model.layers())
                            == crate::temporal::Shown::Base
                    })
            }
            id if id.starts_with("workspace.") => {
                crate::catalog::mode_command(self.work_mode()) == id
            }
            _ => return None,
        })
    }

    pub fn available(&self, id: &str) -> bool {
        // A command a module's program does not offer is off wherever it shows (docs/adr/0802).
        if !self.offers(id) {
            return false;
        }
        // A module's own commands (docs/adr/9199 §3.3).
        for parts in crate::module_parts::all() {
            if let Some(on) = parts.enabled(self, id) {
                return on;
            }
        }
        // Düzenleme's (edit_commands.rs, docs/adr/9301).
        if let Some(on) = self.edit_available(id) {
            return on;
        }
        // The sheet designer's: a sheet in front and the chosen items each needs (sheets/commands.rs).
        if let Some(on) = self.sheet_available(id) {
            return on;
        }
        let doc = self.document.as_ref().map(|doc| &doc.model);
        match id {
            "edit.undo" => {
                doc.is_some_and(kentos_domain::Document::can_undo)
                    || (self.session.is_running() && self.session.point_count() > 0)
            }
            "edit.redo" => doc.is_some_and(kentos_domain::Document::can_redo),
            // The locks work while a point is expected after another (docs/adr/0166 §6).
            "draft.lock.length"
            | "draft.lock.angle"
            | "draft.lock.east"
            | "draft.lock.north"
            | "draft.lock.parallel"
            | "draft.lock.perpendicular"
            | "draft.lock.keep" => self.session.lock_reference().is_some(),
            "draft.lock.reference" | "draft.lock.construction" | "draft.trackPoint" => {
                self.session.takes_points()
            }
            "draft.lock.deflection" => {
                self.session.lock_reference().is_some() && self.session.travel().is_some()
            }
            "draft.lock.clear" => self.session.lock_reference().is_some() && self.locks.any(),
            // Kaydırmalı karşılaştır takes two views (CBS review, docs/adr/9337): off with three or four; with one it
            // splits the area in two first.
            "view.swipe" => self.split.as_ref().is_none_or(|s| s.others.len() <= 1),
            "view.isolateObjects" => {
                doc.is_some() && !self.selection.is_empty() && !self.session.is_running()
            }
            "view.endObjectIsolation" => {
                doc.is_some_and(kentos_domain::Document::objects_isolated)
                    && !self.session.is_running()
            }
            "edit.deselect" => {
                !self.selection.is_empty() || !self.gis.features.data.selected.is_empty()
            }
            // A data layer's selected rows are framed too (docs/adr/9133).
            "view.zoomSelection" => !self.selection.is_empty() || self.data_rows_outlined(),
            "view.zoomLayer" => self.zoom_layer_target().is_some(),
            // An attachment goes on one object (attachments.rs, docs/adr/0225 §2), as the web's.
            "attachment.add" | "attachment.addLink" => doc.is_some() && self.selection.len() == 1,
            "edit.previousSelection" => !self.previous_selection_ids().is_empty(),
            "edit.cycleSelection" => self.selection.cycle().is_some(),
            crate::scene_browse::COMMAND => self.can_browse_scene(),
            // Only while a place is marked (search/, docs/adr/0178 §6).
            "data.unmark" => {
                self.data_mark().is_some()
                    || self.extent_mark().is_some()
                    || self.impact_reach_marks().is_some()
                    || !self.module_marks().is_empty()
            }
            // Only where there is a view to go to (docs/adr/0141).
            "view.previous" => self.view_history.can_back(),
            "view.next" => self.view_history.can_forward(),
            "view.extentCheck" => doc.is_some(),
            // Only while a ready basemap is at the bottom (docs/adr/0208 §14).
            "basemap.remove" => doc.is_some_and(|d| {
                crate::services::basemaps::bottom_basemap(d.layers().nodes()).is_some()
            }),
            "service.connections" | "service.add" | "service.feed" | "service.info" => {
                doc.is_some()
            }
            // The scenarios' commands while the project has one (docs/adr/0210 §10).
            "scenario.show" | "scenario.base" | "scenario.compare" | "scenario.apply" => {
                self.has_scenarios()
            }
            id if crate::clipboard::COMMANDS.contains(&id) => self.clipboard_available(id),
            "server.check" => !self.server_checking,
            id if id.starts_with("cloud.") => self.cloud_available(id),
            "layer.new" | "layer.newGroup" => self.tree_locked().is_none(),
            id if crate::layer_types::NEW_TYPED.iter().any(|(c, _)| *c == id) => {
                self.tree_locked().is_none()
            }
            "edit.autoSelect" => doc.is_some(),
            "file.openReport" => self.open_report().is_some(),
            // Seçilenleri kaydet writes the selection: off without one, its tip saying why (docs/adr/9342).
            // A data layer's rows chosen in its table are a selection too (docs/adr/9344).
            "file.saveSelection" => {
                !self.selection.is_empty() || self.gis.features.data.selected_layer().is_some()
            }
            // A drawing tool that writes another kind than the typed active layer holds (docs/adr/0622 §5).
            id if self.layer_misfit(id).is_some() => false,
            // A selection tool that takes none of the selected kinds (UR-007).
            id if self.selection_misfit(id).is_some() => false,
            "block.purge" | "block.export" => doc.is_some_and(|d| !d.blocks().is_empty()),
            "block.find" | "array.find" => doc.is_some() && !self.session.is_running(),
            "block.import" | "layer.impact" => doc.is_some(),
            "block.attributes" => doc.is_some_and(|d| {
                kentos_interaction::blocks::selected_block(d, &self.selection).is_some()
            }),
            // Katman stili opens for the active layer: not for a group.
            "style.layerStyle" => doc.is_some_and(|d| {
                d.layers()
                    .get(d.layers().active())
                    .is_some_and(|n| n.kind == kentos_commands::LayerNodeType::Layer)
            }),
            // Symbols for the selected objects; taking them away when one has its own.
            "style.assign" => doc.is_some() && !self.selection.is_empty(),
            "template.fromSelection" => doc.is_some() && !self.selection.is_empty(),
            "style.legend" => doc.is_some(),
            "style.clearSymbol" => doc.is_some_and(|d| {
                self.selection
                    .ids()
                    .iter()
                    .any(|&s| d.get(s).is_some_and(|e| e.base().symbol.is_some()))
            }),
            // A project keeps its type (docs/adr/0622 §1): only one not asked its type yet takes one.
            id if id.starts_with("workspace.") => {
                doc.is_some_and(|d| d.settings().project_type().is_none())
            }
            _ => true,
        }
    }

    /// Why a command is off, when it says (the web's `whyDisabled`): its tip
    /// shows it.
    pub fn why_disabled(&self, id: &str) -> Option<String> {
        // Another module's command says which program has it (docs/adr/0802).
        let title = catalog().get(id).map_or(id, |c| c.title);
        if let Some(why) = self.not_offered(id, title) {
            return Some(why);
        }
        if crate::edit_commands::COMMANDS.contains(&id) {
            return self.edit_why(id);
        }
        if crate::sheets::COMMANDS.contains(&id) {
            return self.sheet_why(id);
        }
        match id {
            "layer.new" | "layer.newGroup" => self.tree_locked().map(str::to_owned),
            id if crate::layer_types::NEW_TYPED.iter().any(|(c, _)| *c == id) => {
                self.tree_locked().map(str::to_owned)
            }
            id if id.starts_with("workspace.") && !self.available(id) => Some(
                "Proje türü projeyle başlar ve değişmez; CAD ile CBS arasında geçiş ileride dönüştürmeyle olacak."
                    .to_owned(),
            ),
            "view.zoomLayer" if self.zoom_layer_target().is_none() => Some(
                "Katmanlar'da nesnesi olan bir katman seçin ya da onu etkin yapın; boş katman sığdırılmaz.".to_owned(),
            ),
            "file.saveSelection" if !self.available("file.saveSelection") => Some(
                "Önce kaydedilecek nesneleri seçin: çizimde nesneler ya da bir veri katmanının tablosunda satırlar. Seçilenler yeni bir projeye yazılır."
                    .to_owned(),
            ),
            "file.openReport" if self.open_report().is_none() => Some(
                "Açılış raporu yalnız DWG, DXF ya da NCZ'den açılan çizimde vardır; bu çizim öyle açılmadı.".to_owned(),
            ),
            id if id.starts_with("cloud.") && self.cloud_why(id).is_some() => self.cloud_why(id),
            "view.swipe" if !self.available("view.swipe") => Some(
                "Kaydırmalı karşılaştırma için iki görünüm kullanın: fazla görünümleri üstlerindeki × ile kapatın."
                    .to_owned(),
            ),
            "scenario.show" | "scenario.base" | "scenario.compare" | "scenario.apply"
                if !self.has_scenarios() =>
            {
                Some("Projede senaryo yok; önce Senaryo oluştur ile bir senaryo yapın.".to_owned())
            }
            // The typed active layer does not hold what the tool draws (docs/adr/0622 §5); a selection tool
            // that takes none of the selected kinds (UR-007).
            id => self.layer_misfit(id).or_else(|| self.selection_misfit(id)),
        }
    }

    /// A name typed in the command line: an alias, the command's name or its
    /// title. A tool started from there gets the keyboard for the drawing.
    pub(crate) fn run_typed(&mut self, text: &str) -> Task<Message> {
        if text.is_empty() {
            return Task::none();
        }
        // The program's own names first (module_names.rs, docs/adr/8002): in KentOS Mimari, PENCERE is the window.
        if let Some(task) = self.run_module_name(text) {
            return task;
        }
        // Klasik CAD komut adları, when the preference is on (alias_profile.rs, docs/adr/0282):
        // the profile holds no name of KentOS's, which keep their meaning.
        if let Some(task) = self.run_profile_name(text) {
            return task;
        }
        // A tool's method by its own name (DOR: Ölçülendirme as Koordinat; docs/adr/0147 §7),
        // as the ribbon's menu starts it: the tool, then its option.
        if let Some(method) = catalog().method_by_alias(text)
            && let Some(option) = method.option
        {
            // A module's program runs only its own commands and methods (docs/adr/0802).
            if let Some(why) = self.method_not_offered(method.id, option, method.label) {
                self.error(why);
                return Task::none();
            }
            self.remember(text);
            let task = self.run_method(method.id, option, method.label);
            if self.session.is_running() {
                self.line_focused = false;
                return Task::batch([task, release_keyboard()]);
            }
            return task;
        }
        let folded = fold(text);
        // A full name first: an alias, a title (docs/adr/0281).
        let named = crate::typed_names::named(text, self.sheet_tab);
        let found = match &named {
            crate::typed_names::Named::One(command, false) => Some(*command),
            _ => None,
        };
        // A model of the user's, by its name (“Parsel ölçüleri”, “Parsel ölçüleri…”).
        let model = found.is_none().then(|| {
            self.user_models()
                .find(|m| {
                    fold(&m.label) == folded
                        || fold(&format!("{}…", m.label)) == folded
                        || text == format!("processing.model.{}", m.id)
                })
                .map(|m| m.id.clone())
        });
        if let Some(Some(id)) = model {
            self.remember(text);
            return self.processing_command(&format!("processing.model.{id}"));
        }
        // The start of one command's name runs it, said; a name or start several share is said with them.
        let found = match named {
            crate::typed_names::Named::One(command, true) => {
                self.output(format!("“{text}”: {}.", command.title));
                Some(command)
            }
            crate::typed_names::Named::Several(commands) => {
                self.error(format!(
                    "“{text}” birden çok komutu anlatıyor: {}. Komutun adını tam yazın.",
                    crate::typed_names::candidates(&commands)
                ));
                return Task::none();
            }
            _ => found,
        };
        match found {
            Some(command) => {
                // A module's program runs only its own commands (docs/adr/0802).
                if let Some(why) = self.not_offered(command.id, command.title) {
                    self.error(why);
                    return Task::none();
                }
                // As on the web (`CommandLine.run`): the line's ↑ brings it back; the
                // typed name is not said, a tool says its own as it starts.
                self.remember(text);
                let task = self.run(command.id);
                if command.id.starts_with("tool.") && self.session.is_running() {
                    self.line_focused = false;
                    return Task::batch([task, release_keyboard()]);
                }
                task
            }
            None => {
                self.error(format!(
                    "“{text}” adında bir komut yok. Tüm komutlar ve kısayollar için F1’e basın."
                ));
                Task::none()
            }
        }
    }
}
