//! Starting the shell: its state from the settings and the last session, the drawing opened first.

use super::*;

impl App {
    /// The shell with settings in memory, opening `path` at once when given:
    /// what tests, snapshots and the trace player start from, never touching
    /// the user's files. `main` opens the real settings ([`App::start`]).
    pub fn boot(path: Option<PathBuf>) -> (Self, Task<Message>) {
        Self::start(path, Settings::memory())
    }

    /// The shell with these settings, opening `path` at once when given (`kentos-cad cizim.kcad`).
    pub fn start(path: Option<PathBuf>, settings: Settings) -> (Self, Task<Message>) {
        Self::start_with(path, settings, Recovery::off())
    }

    /// `start`, keeping recovery copies in `recovery`: work a crash left is offered first.
    pub fn start_with(
        path: Option<PathBuf>,
        settings: Settings,
        recovery: Recovery,
    ) -> (Self, Task<Message>) {
        Self::start_in(None, path, settings, recovery)
    }

    /// `start_with` as `program`'s module (docs/adr/0801); none: kentos-cad, every module at once.
    pub fn start_in(
        program: Option<kentos_launch::Module>,
        path: Option<PathBuf>,
        settings: Settings,
        recovery: Recovery,
    ) -> (Self, Task<Message>) {
        // The drawing's typefaces before the first frame (docs/adr/0055).
        crate::drawing_fonts::load();
        let mut app = Self {
            #[cfg(target_os = "macos")]
            accessibility: Default::default(),
            document: None,
            tab: catalog()
                .tabs()
                .nth(1)
                .or(catalog().tabs().next())
                .map_or("home", |tab| tab.id),
            ribbon_context: false,
            selection_tab_cache: std::cell::Cell::new(None),
            ribbon_follows: None,
            ribbon_collapsed: false,
            mode: Mode::Dark,
            accent: Accent::default(),
            docks: Panel::layout(program),
            selected_layer: None,
            selection_layers: Vec::new(),
            layers_follow: false,
            followed_selection: 0,
            renaming: None,
            last_layer_press: None,
            layer_query: String::new(),
            ribbon_search: String::new(),
            ribbon_flash: None,
            recent_runs: Vec::new(),
            layers_keyboard: false,
            layer_reveal: None,
            snap_once: None,
            text_field_focus: false,
            paragraph_focus: false,
            navigator: crate::navigator::PanelState::default(),
            office_palettes: Default::default(),
            asked: Default::default(),
            text_field_select: false,
            text_field_release: false,
            props_closed: std::collections::HashSet::new(),
            props_groups_closed: std::collections::HashSet::new(),
            gpu_layers: Default::default(),
            last_click: None,
            log: {
                let mut log = crate::log_plan::Log::default();
                // A module's program says its own name (docs/adr/0801).
                log.push(
                    Level::Info,
                    format!(
                        "{} hazır.",
                        program.map_or("KentOS CAD", kentos_launch::Module::title)
                    ),
                    crate::local_time::now_ms(),
                );
                log
            },
            typed: Vec::new(),
            follow: crate::message_log::Follow::default(),
            layout: crate::layout::Keeper::memory(),
            dialog_sizes: crate::dialog_sizes::Keeper::default(),
            windows: crate::windows::Windows::default(),
            window_size: iced::Size::new(1440.0, 900.0),
            command_input: String::new(),
            command_expanded: false,
            bottom_tab: crate::bottom::BottomTab::default(),
            python: crate::python::Console::default(),
            assistant: crate::assistant::Assistant::default(),
            extensions: crate::extensions::Extensions::default(),
            python_setup: crate::python_setup::PythonSetup::default(),
            bottom_log: None,
            dialog: None,
            dialog_under: None,
            shortcuts_query: String::new(),
            viewport: Viewport::new(),
            sheets: kentos_sheet_ui::Designer::default(),
            sheet_tab: false,
            sheet_store: None,
            sheet_session: None,
            sheet_generation: None,
            sheet_attributes: std::cell::Cell::new(false),
            sheet_extent: std::cell::Cell::new(None),
            sheet_level_extent: std::cell::Cell::new(None),
            sheet_drawing_variables: std::cell::RefCell::new((None, Vec::new())),
            sheet_data_key: None,
            toasts: kentos_ui::widget::Toasts::new(),
            program,
            hand_over: crate::program::start_program,
            session: Session::new(),
            spatial: Spatial::new(),
            memory: Memory::default(),
            selection: Selection::new(),
            clipboard: Clipboard::new(),
            snap: None,
            cursor_point: None,
            followed: None,
            field: None,
            draft: Draft::default(),
            cursor_input: true,
            command_bar: false,
            hover_info: true,
            panning: false,
            view_history: kentos_interaction::ViewHistory::new(),
            pan_recorded: false,
            scale_field: None,
            view_clock: None,
            hover_card: None,
            hover_seen: 0,
            tracking: kentos_interaction::object_tracking::ObjectTracking::new(),
            overlap_layers: Vec::new(),
            bonds_refused: None,
            mixed: Default::default(),
            measured: None,
            select_kinds: kentos_interaction::selectable::ALL,
            locks: kentos_interaction::LockState::default(),
            level_view: Default::default(),
            last_template: None,
            template_names: std::collections::HashMap::new(),
            review_window: None,
            standard_install: None,
            doc_tabs: Default::default(),
            info_card: None,
            info_hits: Vec::new(),
            photo_viewer: None,
            photo_editor: None,
            attachment_form: None,
            scene3d_window: None,
            ifc_viewer: None,
            space_merging: None,
            open_after_leave: None,
            open_reports: Default::default(),
            exchange_check: Default::default(),
            plot_scale_field: None,
            window_pick: None,
            navigation: Default::default(),
            overlap_last: kentos_interaction::Overlap::Layer,
            tracking_tool: "",
            tracking_waited: 0,
            dwell_on_time: true,
            key_tips: None,
            alt_armed: false,
            ribbon_peek: false,
            weight_ask: None,
            removing_layer: None,
            bound_pending: None,
            settings,
            settings_draft: None,
            reported_failure: None,
            line_focused: false,
            modifiers: keyboard::Modifiers::default(),
            last_level: None,
            picker: Picker::Dialog,
            opening: None,
            importing: None,
            saving: None,
            save_then: None,
            save_faults: saving::Faults::NONE,
            recovery,
            exchange: None,
            exchange_runs: Default::default(),
            project: None,
            app_menu: None,
            recent: crate::recent::RecentFiles::memory(),
            last_views: crate::last_views::LastViews::memory(),
            opening_recent: None,
            backdrop: crate::appearance::Backdrop::default(),
            typography: kentos_ui::theme::typography::current(),
            shape: kentos_ui::theme::shape::current(),
            fullscreen: false,
            hidden_docks: None,
            surface_closed: Vec::new(),
            surfaces_of: None,
            active_level: Default::default(),
            grids: crate::grids::Grids::default(),
            modules: crate::module_parts::ModuleStates::start(),
            dialogs: crate::dialogs::DialogStates::start(),
            cad: crate::cad::CadState {
                selection_roles: crate::selection_roles::RolesCache::default(),
                layer_props: Default::default(),
                drawing_menu: None,
                text_field: None,
                paragraph: None,
                blocks: crate::blocks::Blocks::default(),
                blocks_panel: crate::blocks_panel::PanelState::default(),
                block_attributes: None,
                block_card: None,
                block_parameter_groups: None,
                block_type_values: None,
                block_schedule: None,
                find_replace: None,
                text_tools: Default::default(),
                leader_tools: Default::default(),
                properties_cache: Default::default(),
                properties_scope: Default::default(),
                search: Default::default(),
                cad_inspection: Default::default(),
                vertices: Default::default(),
                label_spots: Default::default(),
                split: None,
                history: Default::default(),
                sheet_maps: crate::sheets::SheetMaps::default(),
                sheet_book: crate::sheet_book::BookLink::default(),
                styles: crate::style::Styles::new(),
                scene_browse: None,
                snap_cycle: None,
                crosshair: crate::marks::CrosshairSize::default(),
                ucs_history: crate::ucs::UcsHistory::default(),
                drawing_standard: None,
                line_types_window: None,
                parameters_window: None,
                constraint_view: Default::default(),
                hatch_patterns_window: None,
                style_impact: None,
                block_editor: None,
                clip_frames: Default::default(),
                photos: crate::photo_view::Photos::default(),
                layer_states_window: None,
                views_window: None,
                annotation_styles: None,
                table_style_window: None,
                sheet_set: None,
                xrefs: Default::default(),
                xref_watch: Default::default(),
                layer_purge: None,
                take_from: None,
                layer_list: None,
                table_insert: Default::default(),
                table_editor: None,
                extract: None,
                sheet_details: None,
                plot_styles: None,
                table_update: None,
                lens_spots: Default::default(),
                template_work: Default::default(),
                attribute_values: None,
                layer_merge: None,
                layer_translate: None,
                personal_patterns: None,
            },
        };
        // The modules' start: KentOS Mimari's wall tools on a hatched style (docs/adr/8007).
        app.modules_started();
        // A module's program offers its own module's copies and those of no module (docs/adr/0802).
        app.recovery.offer_only(program);
        if !app.recovery.offers.is_empty() {
            app.dialog = Some(Dialog::Own(crate::dialogs::Shown(
                &crate::recovery::RECOVERY,
            )));
        }
        if let Some(why) = app.recovery.why_unavailable().map(str::to_owned) {
            app.warn(format!(
                "Kaydedilmemiş çalışmanın kurtarma kopyaları tutulamıyor ({why}); KentOS çökerse kaydedilmemiş değişiklikler kaybolur. Veri klasörünün yazılabilir olduğunu denetleyin, o zamana dek sık kaydedin."
            ));
        }
        // The organisation's policy: no server sends one yet; a local file may stand in (docs/adr/0023).
        match Settings::policy_from_env() {
            Some(Ok(policy)) => {
                app.settings.set_policy(policy);
                app.output("Kurum politikası KENTOS_SETTINGS_POLICY dosyasından okundu (yerel deneme).");
            }
            Some(Err(error)) => app.warn(format!(
                "Kurum politikası okunamadı: {error}. Dosyayı denetleyin ya da KENTOS_SETTINGS_POLICY'yi kaldırın."
            )),
            None => {}
        }
        app.apply_settings();
        app.report_settings_open();
        // The layout's defaults until the kept one is read (main.rs, layout.rs).
        app.apply_layout();
        // The dock and the tabs as the active module shows them from the start: kentos-cad with nothing open the
        // common ones (docs/adr/9195 §2); the others come back with a project whose module shows them.
        app.keep_own_surfaces();
        let task = match path {
            Some(path) => app.start_opening(path, Purpose::File),
            None => Task::none(),
        };
        (app, task)
    }
}
