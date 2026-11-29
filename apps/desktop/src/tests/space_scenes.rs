//! The pictures of docs/adr/0342 (spaces and quantities): the room of docs/adr/0341 with its doors and windows, its
//! two rooms made spaces with the Mahal tool (Z-01 Salon, Z-02 Mutfak); CAD's Mimari tab with Mahal; Mahal under the
//! cursor (the command's plan, its area); Mahal by the walls' outer faces (Brüt); a space's Öznitelikler; Mahali böl
//! with its line; Metraj's spaces and walls; an outer wall deleted, the space left with its warning. `tools_screens`
//! takes them in both themes at 1440×900 and 1100×650:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=mahal-serit,mahal-oda,mahal-arac,mahal-brut,mahal-oznitelikler,mahal-bol,mahal-metraj,mahal-metraj-duvar,mahal-kayip cargo test -p kentos-desktop tools_screens -- --ignored --nocapture
//! ```
//!
//! And docs/adr/0708's shaft: walled in against the kitchen's outer wall with Bölme duvar 10; Mahal with Boşluk under
//! the cursor inside it (the cross); the shaft written beside the rooms; Metraj with its Boşluk column and the voids
//! summed apart; the shaft's Öznitelikler:
//!
//! ```text
//! KENTOS_SHOTS_ONLY=saft-arac,saft-yazildi,saft-metraj,saft-oznitelikler cargo test -p kentos-desktop tools_screens::screens -- --ignored --nocapture
//! ```
//!
//! Test code only.
// The core's test kit (`testing`, docs/adr/9199 §4.11): a module package's tests use its helpers; what only the
// core's tests use is left unused there.
#![cfg_attr(not(test), allow(dead_code, unused_imports))]

use kentos_domain::Slot;

use kentos_ui::widget::docking;

use crate::app::{App, Message};
use crate::tools_scenes::{click, hover, run, typed};
use crate::tools_screens::Scene;

/// The room's walls on a level, Zemin kat of 3 m: what gives the walls their faces and the spaces their volume.
fn on_level(app: &mut App) {
    let Some(doc) = app.document.as_mut() else {
        return;
    };
    let mut settings = doc.model.settings().clone();
    settings.arch.get_or_insert_with(Default::default).levels = vec![kentos_commands::ArchLevel {
        id: "zemin".into(),
        name: "Zemin kat".into(),
        elevation: 0.0,
        height: Some(3.0),
    }];
    doc.model.set_settings(settings);
    let walls: Vec<String> = doc
        .model
        .entities()
        .filter(|e| matches!(e, kentos_commands::Entity::Wall(_)))
        .filter_map(|e| doc.model.uid(Slot(e.base().id)))
        .map(|u| u.to_string())
        .collect();
    let _ = kentos_native_application::walls_edit::execute(
        &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
        kentos_commands::WallsEdit {
            uids: walls,
            operation: kentos_commands::WallsOperation::Set(kentos_commands::WallChange {
                level: Some(Some("zemin".into())),
                ..Default::default()
            }),
            expected_revision: None,
        },
    );
}

/// The room with its openings and its two spaces on Zemin kat: slots 12 (Z-01 Salon) and 13 (Z-02 Mutfak).
pub fn spaces(app: &mut App) {
    crate::opening_scenes::room(app, 50.0);
    on_level(app);
    run(app, "tool.space");
    typed(app, "N");
    typed(app, "Z-01");
    typed(app, "A");
    typed(app, "Salon");
    click(app, [2.0, 2.5]);
    typed(app, "A");
    typed(app, "Mutfak");
    click(app, [5.6, 2.5]);
    typed(app, "");
    if let Some(doc) = app.document.as_mut() {
        let uids = kentos_interaction::properties::uids_of(&doc.model, &[Slot(12), Slot(13)]);
        let _ = kentos_native_application::spaces_edit::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            kentos_commands::SpacesEdit {
                uids,
                operation: kentos_commands::SpacesOperation::Set(kentos_commands::SpaceChange {
                    level: Some(Some("zemin".into())),
                    ..Default::default()
                }),
                expected_revision: None,
            },
        );
    }
    hover(app, [9.0, -1.0]);
}

fn ribbon(app: &mut App) {
    spaces(app);
    app.tab = "arch";
}

fn written(app: &mut App) {
    spaces(app);
}

/// Mahal with the cursor in the right room: the space the command would write, its area.
fn tool(app: &mut App) {
    crate::opening_scenes::room(app, 50.0);
    app.command_expanded = true;
    run(app, "tool.space");
    typed(app, "N");
    typed(app, "Z-02");
    hover(app, [5.6, 2.5]);
}

/// Mahal by the walls' outer faces: the left room to the outside of the outer walls and the inner wall's far face.
fn gross(app: &mut App) {
    crate::opening_scenes::room(app, 50.0);
    app.command_expanded = true;
    run(app, "tool.space");
    typed(app, "Y");
    typed(app, "Y");
    typed(app, "Y");
    hover(app, [2.0, 2.5]);
}

/// Z-01 Salon selected: Öznitelikler's space rows.
fn props(app: &mut App) {
    spaces(app);
    app.selection.set([Slot(12)]);
    let upper = docking::Slot::Docked(docking::Side::Right, 0);
    let _ = app.update(Message::Dock(docking::Event::Collapsed(upper, true)));
}

/// Mahali böl: the salon picked, the line across it at 2 m.
fn split(app: &mut App) {
    spaces(app);
    app.command_expanded = true;
    run(app, "tool.spaceSplit");
    click(app, [2.0, 2.5]);
    click(app, [2.0, -0.5]);
    hover(app, [2.0, 5.5]);
}



/// The bottom outer wall deleted: the salon and the kitchen keep their last boundary, each said with a warning.
fn lost(app: &mut App) {
    spaces(app);
    run(app, "tool.erase");
    click(app, [3.0, 0.0]);
    typed(app, "");
    hover(app, [9.0, -1.0]);
}

/// The room with a shaft walled in against the kitchen's outer wall (0.65 × 1.10 m inside).
fn with_shaft(app: &mut App) {
    crate::opening_scenes::room(app, 50.0);
    for (a, b) in [([7.0, 1.8], [6.2, 1.8]), ([6.2, 1.8], [6.2, 3.0]), ([6.2, 3.0], [7.0, 3.0])] {
        crate::wall_scenes::wall_between(app, "Bölme duvar 10", a, b);
    }
    on_level(app);
}

/// Mahal with Boşluk, the cursor inside the shaft: the void it would write, crossed.
fn shaft_tool(app: &mut App) {
    with_shaft(app);
    app.command_expanded = true;
    run(app, "tool.space");
    typed(app, "A");
    typed(app, "Şaft");
    typed(app, "V");
    hover(app, [6.55, 2.4]);
}

/// The rooms and the shaft written: Z-01 Salon, Z-02 Mutfak round the shaft, S-01 Şaft crossed.
pub fn shaft_written(app: &mut App) {
    with_shaft(app);
    run(app, "tool.space");
    typed(app, "N");
    typed(app, "Z-01");
    typed(app, "A");
    typed(app, "Salon");
    click(app, [2.0, 2.5]);
    typed(app, "A");
    typed(app, "Mutfak");
    click(app, [5.2, 2.5]);
    typed(app, "N");
    typed(app, "S-01");
    typed(app, "A");
    typed(app, "Şaft");
    typed(app, "V");
    click(app, [6.55, 2.4]);
    typed(app, "");
    hover(app, [9.0, -1.0]);
}


/// The shaft selected: its Boşluk row.
fn shaft_props(app: &mut App) {
    shaft_written(app);
    let shaft = app.document.as_ref().and_then(|d| {
        d.model.entities().find_map(|e| match e {
            kentos_commands::Entity::Space(s) if s.space.void => Some(Slot(e.base().id)),
            _ => None,
        })
    });
    if let Some(slot) = shaft {
        app.selection.set([slot]);
    }
    let upper = docking::Slot::Docked(docking::Side::Right, 0);
    let _ = app.update(Message::Dock(docking::Event::Collapsed(upper, true)));
}

/// Renk planı lejandı with the two rooms coloured by their use: the pointer east of the plan, the command's plan in
/// its tag (docs/adr/8176 §3.3).
fn colour_legend_tool(app: &mut App) {
    spaces(app);
    // An architecture project whose colour plan is by use.
    if let Some(doc) = app.document.as_mut() {
        let mut settings = doc.settings().clone();
        settings.cad_work = Some(kentos_commands::CadWork::Architecture);
        if let Some(arch) = settings.arch.as_mut() {
            arch.color_plan = Some(kentos_commands::ColorPlan {
                scheme: kentos_commands::ColorScheme::Usage,
            });
        }
        doc.model.set_settings(settings);
    }
    app.tab = "arch";
    run(app, "tool.colorLegend");
    hover(app, [8.6, 5.2]);
}

/// The legend placed by the command: its title, each use's swatch and words, the total.
fn colour_legend(app: &mut App) {
    colour_legend_tool(app);
    click(app, [8.6, 5.2]);
    app.cancel();
    app.selection.clear();
    // Close on the legend, so its words read.
    use crate::tools_scenes::{E, N};
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds { min_x: E + 8.2, min_y: N + 3.6, max_x: E + 11.4, max_y: N + 5.5 },
        24.0,
    );
    hover(app, [11.0, 3.8]);
}

#[cfg(test)]
/// Kaçış yolları on the tall dwelling building's ground storey (docs/adr/8035 §2): each walk drawn by `cad.arch.escapes`,
/// red over its limit, green within.
fn escape_routes(app: &mut App) {
    *app = crate::fire_escape_tests::tall_dwelling();
    let _ = app.update(Message::ActiveLevel(Some("zemin".into())));
    run(app, "tool.escapeRoutes");
    run(app, "view.zoomExtents");
}

#[cfg(test)]
/// Gölge on the tall dwelling building (docs/adr/8177 §3): Sivas's latitude and longitude typed, 21 Aralık at noon;
/// the preview is `cad.arch.shadows`'s plan.
fn shadow_tool(app: &mut App) {
    *app = crate::fire_escape_tests::tall_dwelling();
    run(app, "view.zoomExtents");
    run(app, "tool.sunShadow");
    for (key, value) in [("E", "39.75"), ("B", "37.02")] {
        let _ = app.tool_setting(crate::tool_settings::Commit {
            tool: "sunShadow",
            key,
            value: value.to_owned(),
        });
    }
    hover(app, [6.0, -6.0]);
}

#[cfg(test)]
/// The shadow written by the command: its hatch, its outline and its time.
fn shadow_drawn(app: &mut App) {
    shadow_tool(app);
    click(app, [6.0, -6.0]);
    hover(app, [6.0, -8.0]);
}

pub(crate) fn scenes() -> Vec<Scene> {
    // The scenes on the core's own test drawings (the fire rules' tall dwelling building): the core's tests alone.
    #[cfg(test)]
    let core: Vec<Scene> = vec![
        ("kacis-yollari", escape_routes),
        ("golge-arac", shadow_tool),
        ("golge", shadow_drawn),
    ];
    #[cfg(not(test))]
    let core: Vec<Scene> = Vec::new();
    let mut scenes: Vec<Scene> = vec![
        ("renk-lejant-arac", colour_legend_tool),
        ("renk-lejant", colour_legend),
        ("saft-arac", shaft_tool),
        ("saft-yazildi", shaft_written),
        ("saft-oznitelikler", shaft_props),
        ("mahal-serit", ribbon),
        ("mahal-oda", written),
        ("mahal-arac", tool),
        ("mahal-brut", gross),
        ("mahal-oznitelikler", props),
        ("mahal-bol", split),
        ("mahal-kayip", lost),
    ];
    scenes.extend(core);
    scenes
}
