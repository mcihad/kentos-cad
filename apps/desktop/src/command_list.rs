//! What runs the program's commands (shell/command_rows.rs; plan/bakim.md BK-32): the features' rows, and the
//! families that answer by rule, in the order they are asked. The list stands at the crate's root, above the layers,
//! like the list of windows (dialog_list.rs): the shell's runner names no command.
//!
//! A feature with commands of its own keeps their rows in its file and adds one line here.

use iced::Task;
use kentos_interaction::Session;

use crate::command_rows::{CommandRow, Family};

pub(crate) static ROWS: &[&[CommandRow]] = &[
    // Yeni sekmede aç, Çizimi kapat, Sonraki çizim (doc_tabs.rs, docs/adr/0351 §3).
    &crate::doc_tabs::ROWS,
    crate::about::ROWS,
    // The sheet mode's own: Pafta seti, Modele dön, the fixed view's fits (sheets/commands.rs, docs/adr/0164).
    crate::sheets::MODE_ROWS,
    &crate::exchange::ROWS,
    &crate::project::ROWS,
    &crate::calc::ROWS,
    &crate::clipboard::ROWS,
    &crate::view_commands::ROWS,
    // Önceki and Sonraki görünüm, Kapsam denetimi (navigation.rs, docs/adr/0141).
    &crate::navigation::ROWS,
    // Görünümler and the view's twist (views.rs, docs/adr/0285).
    &crate::views::ROWS,
    // Formlar and Formla düzenle (forms/, docs/adr/0401).
    &crate::forms::ROWS,
    // Çizimler arası alışveriş (drawing_exchange.rs, docs/adr/0193).
    &crate::drawing_exchange::ROWS,
    crate::address::compare::ROWS,
    crate::address::data::ROWS,
    crate::address::ROWS,
    crate::address::providers::ROWS,
    crate::charts::ROWS,
    crate::data_compare::ROWS,
    crate::data_profile::ROWS,
    crate::dataset_window::ROWS,
    crate::event_links_window::ROWS,
    crate::features::ROWS,
    crate::features_reconcile_window::ROWS,
    crate::features_window::ROWS,
    crate::impact_window::ROWS,
    crate::layer_crs::ROWS,
    crate::layer_fields::ROWS,
    crate::layer_filters::ROWS,
    crate::layer_info::ROWS,
    crate::layer_merge::ROWS,
    crate::layer_translate::ROWS,
    crate::layer_types::ROWS,
    crate::pointclouds::add::ROWS,
    crate::pointclouds::look::ROWS,
    crate::pointclouds::vpc::ROWS,
    crate::rasters::add::ROWS,
    crate::rasters::look::ROWS,
    crate::rasters::mosaic::ROWS,
    crate::rasters::multidim::ROWS,
    crate::rasters::stac::ROWS,
    crate::sources::ROWS,
    crate::temporal::layer::ROWS,
    crate::temporal::ROWS,
    crate::temporal::scenario::ROWS,
    crate::temporal::sensors::ROWS,
    crate::topology::ROWS,
    crate::topology::rules::ROWS,
    crate::search::ROWS,
    crate::annotation_styles::ROWS,
    crate::annotative::ROWS,
    crate::block_attributes::ROWS,
    crate::block_editor::ROWS,
    crate::block_schedule::ROWS,
    crate::blocks_files::ROWS,
    crate::blocks_panel::arrays::ROWS,
    crate::blocks_panel::find::ROWS,
    crate::blocks_panel::ROWS,
    crate::bound::ROWS,
    crate::cad_inspection::ROWS,
    crate::constraint_relax::ROWS,
    crate::drainage_window::ROWS,
    crate::draw_order::ROWS,
    crate::drawing_standard::ROWS,
    crate::find_replace::ROWS,
    crate::font_report::ROWS,
    crate::grade_window::ROWS,
    crate::hatch_patterns_window::ROWS,
    crate::symbol_place::ROWS,
    crate::layer_commands::ROWS,
    crate::layer_list::ROWS,
    crate::layer_purge::ROWS,
    crate::layer_states::ROWS,
    crate::layering::ROWS,
    crate::line_types_window::ROWS,
    crate::map_crs::ROWS,
    crate::parameters_window::ROWS,
    crate::platform_window::ROWS,
    crate::plot_styles_window::ROWS,
    crate::properties::ROWS,
    crate::selection_commands::ROWS,
    crate::sheet_contours_window::ROWS,
    crate::sheet_details_window::ROWS,
    crate::sheet_set::ROWS,
    crate::sheets::mode::ROWS,
    crate::split_view::ROWS,
    crate::stockpile_window::ROWS,
    crate::style::layer_style::ROWS,
    crate::style::legend::ROWS,
    crate::style::manager::assign::ROWS,
    crate::style::manager::update::ROWS,
    crate::style::ROWS,
    crate::style::svgedit::update::ROWS,
    crate::style_impact::ROWS,
    crate::surface_analysis_window::ROWS,
    crate::table_style_window::ROWS,
    crate::tables::editor::ROWS,
    crate::tables::export::ROWS,
    crate::tables::insert::ROWS,
    crate::tables::ROWS,
    crate::tables::update::ROWS,
    crate::template_editor::ROWS,
    crate::templates_panel::ROWS,
    crate::terrain_cloud_window::ROWS,
    crate::terrain_window::ROWS,
    crate::ucs::ROWS,
    crate::xrefs_window::ROWS,
    crate::active_level::ROWS,
    crate::app::settings::ROWS,
    crate::attachments::ROWS,
    crate::bottom::ROWS,
    crate::exchange::permit_set::ROWS,
    crate::extensions::ROWS,
    crate::ifc_viewer::ROWS,
    crate::input::fields::ROWS,
    crate::input::ROWS,
    crate::navigation_cards::ROWS,
    crate::navigator::ROWS,
    crate::open_report_window::ROWS,
    crate::overlap_layers_window::ROWS,
    crate::propose_window::ROWS,
    crate::recover_file::ROWS,
    crate::review_window::ROWS,
    crate::ribbon_keys::ROWS,
    crate::scene3d_window::ROWS,
    crate::services::basemaps::ROWS,
    crate::services::connections::ROWS,
    crate::services::feed_window::ROWS,
    crate::services::info::ROWS,
    crate::services::window::ROWS,
    crate::settings_view::ROWS,
    crate::shortcuts::ROWS,
    crate::start::ROWS,
    crate::selecting::ROWS,
    crate::constraint_view::ROWS,
    crate::app::commands::ROWS,
    crate::scene_browse::ROWS,
    crate::navigation::ZOOM_ROWS,
    crate::labelling::ROWS,
];

pub(crate) static FAMILIES: &[Family] = &[
    // Düzenleme: the data layers' edit session (edit_commands.rs, docs/adr/9301).
    Family::new("edit session", |app, id| app.edit_command(id))
    .checked(|app, id| app.edit_checked(id))
    .enabled(|app, id| app.edit_available(id))
    .why(|app, id| {
        crate::edit_commands::COMMANDS
            .contains(&id)
            .then(|| app.edit_why(id))
            .flatten()
    }),
    // A tool of the session by its name.
    Family::new("tools", |app, id| {
        let tool = id.strip_prefix("tool.")?;
        Session::tools()
            .contains(&tool)
            .then(|| app.start_tool(tool))
    }),
    // A module's own commands (docs/adr/9199 §3.3): its parts run them.
    Family::new("modules", |app, id| {
        crate::module_parts::all()
            .iter()
            .find_map(|parts| parts.command(app, id))
    })
    .checked(|app, id| {
        crate::module_parts::all()
            .iter()
            .find_map(|parts| parts.checked(app, id))
    })
    .enabled(|app, id| {
        crate::module_parts::all()
            .iter()
            .find_map(|parts| parts.enabled(app, id))
    }),
    // The sheet designer's work from Komut ara and the command line (sheets/commands.rs).
    Family::new("sheet designer", |app, id| app.sheet_command(id))
    .checked(|app, id| app.sheet_checked(id))
    .enabled(|app, id| app.sheet_available(id))
    .why(|app, id| {
        crate::sheets::COMMANDS
            .contains(&id)
            .then(|| app.sheet_why(id))
            .flatten()
    }),
    Family::new("cloud", |app, id| {
        id.starts_with("cloud.").then(|| app.cloud_command(id))
    })
    .enabled(|app, id| id.starts_with("cloud.").then(|| app.cloud_available(id)))
    .why(|app, id| id.starts_with("cloud.").then(|| app.cloud_why(id)).flatten()),
    // A ready basemap (services/basemaps.rs, docs/adr/0208 §14).
    Family::new("basemaps", |app, id| {
        (id.starts_with("basemap.") && id != "basemap.remove").then(|| app.basemap_command(id))
    }),
    Family::new("processing", |app, id| {
        crate::processing::answers(id).then(|| app.processing_command(id))
    }),
    // The snap kinds one by one and Çizilmekte olan nesneye (snap_menu.rs, docs/adr/0163 §6).
    Family::new("snap settings", |app, id| {
        app.toggle_snap_setting(id).then(Task::none)
    })
    .checked(|app, id| crate::snap_menu::setting(id).map(|key| app.settings.bool(key))),
    // The project's kind (modes.rs): the kinds are the catalog's.
    Family::new("work modes", |app, id| {
        id.starts_with("workspace.").then(|| {
            app.choose_mode(id);
            Task::none()
        })
    })
    .checked(|app, id| {
        id.starts_with("workspace.")
            .then(|| crate::catalog::mode_command(app.work_mode()) == id)
    })
    // A project keeps its type (docs/adr/0622 §1): only one not asked its type yet takes one.
    .enabled(|app, id| {
        id.starts_with("workspace.").then(|| {
            app.document
                .as_ref()
                .is_some_and(|d| d.model.settings().project_type().is_none())
        })
    })
    .why(|app, id| {
        (id.starts_with("workspace.") && !app.available(id)).then(|| {
            "Proje türü projeyle başlar ve değişmez; CAD ile CBS arasında geçiş ileride dönüştürmeyle olacak."
                .to_owned()
        })
    }),
    // Seçim filtresi's kinds, one command each (selection_commands.rs).
    Family::new("selection kinds", |app, id| {
        let kind = id.strip_prefix("edit.selectFilter.")?;
        app.toggle_select_kind(kind);
        Some(Task::none())
    })
    .checked(|app, id| {
        id.strip_prefix("edit.selectFilter.")
            .map(|kind| app.select_kind_checked(kind))
    }),
    // Grafik's kinds, one command each (charts/).
    Family::new("charts", |app, id| {
        id.starts_with("chart.").then(|| {
            if let Some(kind) = crate::charts::KINDS.iter().find(|k| k.command == id) {
                app.open_chart(None, Some(kind.kind), None);
            }
            Task::none()
        })
    }),
    // Alanlar and the text commands (text_tools.rs, docs/adr/0325 §4).
    Family::new("text tools", |app, id| {
        app.text_tools_run(id).then(Task::none)
    }),
    // Çok kollu kılavuz (leader_tools.rs, docs/adr/0326 §5).
    Family::new("leader tools", |app, id| {
        app.leader_tools_run(id).then(Task::none)
    }),
    // A typed layer (layer_types.rs, docs/adr/0622 §5).
    Family::new("typed layers", |app, id| {
        app.typed_layer_command(id).then(Task::none)
    })
    .enabled(|app, id| {
        crate::layer_types::NEW_TYPED
            .iter()
            .any(|(command, _)| *command == id)
            .then(|| app.tree_locked().is_none())
    })
    .why(|app, id| {
        crate::layer_types::NEW_TYPED
            .iter()
            .any(|(command, _)| *command == id)
            .then(|| app.tree_locked().map(str::to_owned))
            .flatten()
    }),
    // A window that is a `DialogWindow` names its own command (dialogs.rs).
    Family::new("windows", |app, id| {
        crate::dialogs::by_command(id).map(|window| window.open(app))
    }),
];
