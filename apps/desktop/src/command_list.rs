//! What runs the program's commands (shell/command_rows.rs; plan/bakim.md BK-32): the features' rows, and the
//! families that answer by rule, in the order they are asked. The list stands at the crate's root, above the layers,
//! like the list of windows (dialog_list.rs): the shell's runner names no command.
//!
//! A feature with commands of its own keeps their rows in its file and adds one line here.

use iced::Task;
use kentos_interaction::Session;

use crate::command_rows::{Family, Row};

pub(crate) static ROWS: &[&[Row]] = &[
    // Yeni sekmede aç, Çizimi kapat, Sonraki çizim (doc_tabs.rs, docs/adr/0351 §3).
    &crate::doc_tabs::ROWS,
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
];

pub(crate) static FAMILIES: &[Family] = &[
    // Düzenleme: the data layers' edit session (edit_commands.rs, docs/adr/9301).
    Family {
        name: "edit session",
        run: |app, id| app.edit_command(id),
    },
    // A tool of the session by its name.
    Family {
        name: "tools",
        run: |app, id| {
            let tool = id.strip_prefix("tool.")?;
            Session::tools()
                .contains(&tool)
                .then(|| app.start_tool(tool))
        },
    },
    // A module's own commands (docs/adr/9199 §3.3): its parts run them.
    Family {
        name: "modules",
        run: |app, id| {
            crate::module_parts::all()
                .iter()
                .find_map(|parts| parts.command(app, id))
        },
    },
    // The sheet designer's work from Komut ara and the command line (sheets/commands.rs).
    Family {
        name: "sheet designer",
        run: |app, id| app.sheet_command(id),
    },
    Family {
        name: "cloud",
        run: |app, id| id.starts_with("cloud.").then(|| app.cloud_command(id)),
    },
    // A ready basemap (services/basemaps.rs, docs/adr/0208 §14).
    Family {
        name: "basemaps",
        run: |app, id| {
            (id.starts_with("basemap.") && id != "basemap.remove").then(|| app.basemap_command(id))
        },
    },
    Family {
        name: "processing",
        run: |app, id| crate::processing::answers(id).then(|| app.processing_command(id)),
    },
    // The snap kinds one by one and Çizilmekte olan nesneye (snap_menu.rs, docs/adr/0163 §6).
    Family {
        name: "snap settings",
        run: |app, id| app.toggle_snap_setting(id).then(Task::none),
    },
    // The commands still written as arms of the runner's match (app/commands.rs): each moves to its feature's rows.
    Family {
        name: "runner's arms",
        run: |app, id| app.run_arm(id),
    },
    // A window that is a `DialogWindow` names its own command (dialogs.rs).
    Family {
        name: "windows",
        run: |app, id| crate::dialogs::by_command(id).map(|window| window.open(app)),
    },
];
