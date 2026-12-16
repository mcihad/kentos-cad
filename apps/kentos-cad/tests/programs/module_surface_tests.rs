//! What each KentOS program shows of its window (module_surfaces.rs, docs/adr/0802 §5): the bottom panel's tabs,
//! the dock's panels, the status bar's cells, Proje ayarları' and Uygulama ayarları' sections, the layer menu's
//! entries, the application menu's formats, Kaynaklar's sections, the hover card, the sheet's and the cloud's types
//! and the files dropped on the window. A tab or panel another program left in the shared layout is not opened
//! here, an opener of what a program has not falls back to Komut geçmişi and says where it is. kentos-cad shows the
//! open project's module's surfaces as that module's program does, the common ones with nothing open, and switches
//! with its tabs (docs/adr/9195 §2). Test code only; no program is started.

use crate::gis;
use std::path::{Path, PathBuf};

use iced::Color;
use kentos_commands::{CadWork, ProjectType, Workspace};
use kentos_launch::Module;
use kentos_ui::widget::Menu;
use kentos_ui::widget::docking::{Side, Slot};
use serde_json::json;

use crate::app::{App, Message, Panel};
use crate::bottom::BottomTab;
use crate::files_testing::{app_with_drawing, drawing, drive, last_said, scratch};
use crate::layout::{FILE_NAME, Keeper};
use crate::module_surfaces::{AppSetting, Cell, PropertyRows, SourceSection};
use crate::project::settings::Section as ProjectSection;
use crate::recovery::Recovery;
use crate::settings::Settings;
use crate::settings_sections::Section as SettingsSection;

const MIMARI: Option<Module> = Some(Module::Architecture);
const HARITA: Option<Module> = Some(Module::Map);
const GIS: Option<Module> = Some(Module::Gis);
/// kentos-cad, then the three modules' programs.
const PROGRAMS: [Option<Module>; 4] = [None, MIMARI, HARITA, GIS];

/// A program as main.rs starts it (none: kentos-cad), its settings and connections in memory, starting no other.
fn started(module: Option<Module>) -> App {
    kentos_postgis::connections::keep_in_memory();
    let (mut app, _) = App::start_in(module, None, Settings::memory(), Recovery::off());
    app.db_store = Box::leak(Box::new(
        kentos_postgis::connections::ConnectionStore::open(None),
    ));
    app.hand_over = |m, _| Ok(m.program().to_owned());
    app
}

/// The sample drawing (a CAD drawing for a CAD module, so its ribbon is its own) in `module`'s program, its
/// surfaces kept as after any message.
fn drawn(module: Option<Module>) -> App {
    let mut app = app_with_drawing();
    app.program = module;
    app.hand_over = |m, _| Ok(m.program().to_owned());
    if let Some(m) = module {
        let doc = app.document.as_mut().expect("a drawing");
        let mut s = doc.model.settings().clone();
        s.workspace = Some(crate::program::type_of(m));
        s.cad_work = crate::program::works_of(m).first().copied();
        doc.model.set_settings(s);
    }
    // A message, its tasks run: the surfaces are kept and the drawing settles as after any.
    let task = app.update(Message::Swallowed);
    drive(&mut app, task);
    app
}

/// `look` over `make(program)`'s app in a frame of its own: an app is large, and a test that keeps several in its
/// own frame (a build without optimisations gives each one its place) overflows a test thread's stack.
#[inline(never)]
fn with<T>(
    make: fn(Option<Module>) -> App,
    program: Option<Module>,
    look: impl FnOnce(&mut App) -> T,
) -> T {
    let mut app = make(program);
    look(&mut app)
}

/// `module`'s program with the layout kept in `dir`, as main.rs opens it.
fn opened_with(module: Option<Module>, dir: &Path) -> App {
    let mut app = started(module);
    app.layout = Keeper::open(dir);
    app.apply_layout();
    app
}

/// A layout kept with `fields`, in a folder of its own.
fn kept(name: &str, fields: serde_json::Value) -> PathBuf {
    let dir = scratch(&format!("yuzey-{name}"));
    std::fs::write(dir.join(FILE_NAME), fields.to_string()).expect("a kept layout");
    dir
}

/// The panel in front of Katmanlar' slot.
fn in_front(app: &App) -> Option<Panel> {
    let Some(Slot::Docked(side, i)) = app.docks.slot(Panel::Layers) else {
        return None;
    };
    app.docks.stacks(side).get(i).and_then(|s| s.active())
}

/// A menu's labels as its debug text writes them.
fn menu_text(menu: &Menu<Message>) -> String {
    format!("{menu:?}")
}

/// Whether a menu's labels hold one starting with `label` (“Alanlar… (3)” for `Alanlar…`).
fn has(menu: &str, label: &str) -> bool {
    menu.contains(&format!("label: \"{label}"))
}

/// `module`'s project (its type and first work) on screen in kentos-cad, its surfaces kept as after any message.
fn in_cad(module: Module) -> App {
    let mut app = app_with_drawing();
    app.hand_over = |m, _| Ok(m.program().to_owned());
    let doc = app.document.as_mut().expect("a drawing");
    let mut s = doc.model.settings().clone();
    s.workspace = Some(crate::program::type_of(module));
    s.cad_work = crate::program::works_of(module).first().copied();
    doc.model.set_settings(s);
    let task = app.update(Message::Swallowed);
    drive(&mut app, task);
    app
}

/// Everything a module shows, as a comparable list of words.
fn surfaces_of(app: &App) -> Vec<String> {
    let mut out = vec![
        format!("{:?}", app.bottom_tabs()),
        format!("{:?}", app.project_sections()),
    ];
    out.extend(
        Panel::ALL
            .into_iter()
            .map(|p| format!("{p:?} {}", app.shows_panel(p))),
    );
    for cell in [
        Cell::MapCrs,
        Cell::SecondCrs,
        Cell::Topology,
        Cell::Overlap,
        Cell::Scenario,
        Cell::Level,
        Cell::LineWeights,
    ] {
        out.push(format!("{cell:?} {}", app.shows_cell(cell)));
    }
    for row in [
        AppSetting::Geographic,
        AppSetting::FormOnCreate,
        AppSetting::NewProjects,
        AppSetting::NewProjectType,
        AppSetting::NewProjectUnit,
        AppSetting::NewProjectStart,
        AppSetting::DrawZ,
    ] {
        out.push(format!("{row:?} {}", app.shows_setting(row)));
    }
    for entry in crate::layer_entries::LayerEntry::ALL {
        out.push(format!("{entry:?} {}", app.shows_layer_entry(entry)));
    }
    for section in [SourceSection::Databases, SourceSection::Services] {
        out.push(format!("{section:?} {}", app.shows_source_section(section)));
    }
    for rows in [
        PropertyRows::Crs,
        PropertyRows::Services,
        PropertyRows::Mask,
        PropertyRows::Separators,
        PropertyRows::MapWork,
        PropertyRows::Survey,
        PropertyRows::Topology,
    ] {
        out.push(format!("{rows:?} {}", app.shows_property_rows(rows)));
    }
    for id in [
        "file.import.gpkg",
        "file.export.gpkg",
        "file.import.dwg",
        "file.export.pdf",
    ] {
        out.push(format!("{id} {}", app.shows_format(id)));
    }
    out.push(format!(
        "parcels {} thematic {} hidden {:?} blocks {:?} sheet {:?} cloud {:?} upload {:?} calc {:?}",
        app.shows_parcel_rows(),
        app.shows_thematic_renderers(),
        app.library_hidden(),
        app.block_libraries(),
        app.sheet_project_type(),
        app.cloud_kind(),
        app.upload_kind(),
        app.hidden_point_calcs()
    ));
    out
}

/// Whether `app` offers each of the catalog's commands, in the catalog's order.
fn offered(app: &App) -> Vec<bool> {
    crate::catalog::catalog()
        .commands()
        .iter()
        .map(|c| app.offers(c.id))
        .collect()
}

/// `module`'s project in kentos-cad: what it shows and offers (an app in a frame of its own, see `with`).
#[inline(never)]
fn in_cad_view(module: Module) -> (Vec<String>, Vec<bool>) {
    let app = in_cad(module);
    assert_eq!(app.active_module(), Some(module));
    (surfaces_of(&app), offered(&app))
}

/// `module`'s project in the module's program: what it shows and offers.
#[inline(never)]
fn own_view(module: Module) -> (Vec<String>, Vec<bool>) {
    let app = drawn(Some(module));
    (surfaces_of(&app), offered(&app))
}

/// The matrix (docs/adr/9195 §2): in kentos-cad a module's project shows every surface as the module's program shows
/// it, and offers its commands alone; kentos-cad keeps its own (the project type's switch) besides.
#[test]
fn kentos_cad_shows_the_open_projects_module_as_its_program_does() {
    for module in Module::ALL {
        let cad = in_cad_view(module);
        let own = own_view(module);
        assert_eq!(cad.0, own.0, "{module:?}");
        for (i, c) in crate::catalog::catalog().commands().iter().enumerate() {
            let kentos_cads = Module::ALL
                .into_iter()
                .all(|m| !crate::catalog::catalog().module_has(m, c.id));
            assert_eq!(cad.1[i], own.1[i] || kentos_cads, "{module:?} {}", c.id);
        }
    }
}

/// kentos-cad's tabs hold every module's projects: the screen follows the one on screen, the panels another module
/// closed come back where they were and the kept tab in front with them; the user's own closing is kept.
#[test]
fn kentos_cad_switches_its_surfaces_with_the_project_on_screen() {
    let dir = kept(
        "sekme",
        json!({ "bottomExpanded": true, "bottomTab": "table", "dockTab": "sources" }),
    );
    let mut app = opened_with(None, &dir);
    // Nothing open: the common surfaces alone, the kept ones waiting.
    assert_eq!(app.active_module(), None);
    assert_eq!(app.bottom_tab, BottomTab::History);
    assert!(!app.docks.contains(Panel::Sources) && !app.docks.contains(Panel::Blocks));
    assert_eq!(in_front(&app), Some(Panel::Layers));
    // A CBS project opens: its panels come back and the kept tabs with them.
    let mut gis = drawing(0);
    let mut s = gis.settings().clone();
    s.workspace = Some(Workspace::Gis);
    gis.model.set_settings(s);
    let _ = app.update(Message::Opened(Some(Ok(Box::new(gis)))));
    assert_eq!(app.active_module(), Some(Module::Gis));
    assert!(app.docks.contains(Panel::Processing) && app.docks.contains(Panel::Sources));
    assert!(!app.docks.contains(Panel::Blocks) && !app.shows_bottom_tab(BottomTab::CadInspection));
    assert_eq!(in_front(&app), Some(Panel::Sources));
    assert_eq!(app.bottom_tab, BottomTab::Table);
    // The user closes İşlemler: that stays theirs.
    app.docks.close(Panel::Processing);
    // A building's project on screen: its panels, no CBS ones, CAD denetimi.
    let doc = app.document.as_mut().expect("a drawing");
    let mut s = doc.model.settings().clone();
    s.workspace = Some(Workspace::Cad);
    s.cad_work = Some(CadWork::Architecture);
    doc.model.set_settings(s);
    let _ = app.update(Message::Swallowed);
    assert_eq!(app.active_module(), Some(Module::Architecture));
    assert!(app.docks.contains(Panel::Blocks) && app.docks.contains(Panel::Navigator));
    assert!(!app.docks.contains(Panel::Sources));
    assert!(
        app.shows_bottom_tab(BottomTab::CadInspection) && !app.shows_bottom_tab(BottomTab::Table)
    );
    assert_eq!(app.bottom_tab, BottomTab::History);
    // Back to CBS: Kaynaklar back in front, İşlemler still closed as the user left it.
    let doc = app.document.as_mut().expect("a drawing");
    let mut s = doc.model.settings().clone();
    s.workspace = Some(Workspace::Gis);
    s.cad_work = None;
    doc.model.set_settings(s);
    let _ = app.update(Message::Swallowed);
    assert!(app.docks.contains(Panel::Sources) && !app.docks.contains(Panel::Blocks));
    assert!(
        !app.docks.contains(Panel::Processing),
        "the user's closing is kept"
    );
    assert_eq!(in_front(&app), Some(Panel::Sources));
    assert_eq!(app.bottom_tab, BottomTab::Table);
}

#[test]
fn each_program_has_its_own_bottom_tabs() {
    use BottomTab::*;
    // kentos-cad with nothing open: the common tabs alone (docs/adr/9195 §2).
    assert_eq!(
        started(None).bottom_tabs(),
        [History, Works, Messages, Python]
    );
    // Eklenti denetimi shows only while an extension offers the module an audit rule (docs/adr/9195 §5): none here.
    assert_eq!(
        started(MIMARI).bottom_tabs(),
        [
            History,
            Coords,
            Search,
            Audit,
            CadInspection,
            Works,
            Messages,
            Python
        ]
    );
    assert_eq!(
        started(HARITA).bottom_tabs(),
        [
            History,
            Coords,
            Points,
            Table,
            Statistics,
            Search,
            Address,
            Topology,
            CadInspection,
            ServiceInfo,
            Works,
            Messages,
            Python
        ]
    );
    // CAD denetimi (the hatch boundary diagnosis, 183defaa6) is the CAD programs', KentOS Yol's too, not a GIS's.
    assert_eq!(
        started(Some(Module::Road)).bottom_tabs(),
        [
            History,
            Coords,
            Points,
            Table,
            Search,
            CadInspection,
            Works,
            Messages,
            Python
        ]
    );
    let gis = started(GIS).bottom_tabs();
    assert_eq!(gis.len(), BottomTab::ALL.len() - 3);
    assert!(!gis.contains(&Audit) && !gis.contains(&CadInspection) && !gis.contains(&ExtAudit));
    assert!(gis.contains(&Chart));
    // Komut geçmişi, Koordinat listesi, Çalışan işler, Uyarılar and Python are every module's.
    for program in [MIMARI, HARITA, GIS] {
        let app = started(program);
        for tab in [History, Coords, Works, Messages, Python] {
            assert!(app.shows_bottom_tab(tab), "{program:?} {tab:?}");
        }
    }
}

#[test]
fn a_tab_a_program_has_not_never_shows() {
    let mut app = drawn(MIMARI);
    // Clicked (as a trace would), F2 on it, opened directly: Komut geçmişi.
    let _ = app.update(Message::BottomTab(BottomTab::Table));
    assert_eq!(app.bottom_tab, BottomTab::History);
    assert!(app.command_expanded);
    app.command_expanded = false;
    app.bottom_tab = BottomTab::Chart;
    app.toggle_bottom();
    assert_eq!(app.bottom_tab, BottomTab::History);
    app.show_bottom(BottomTab::Audit);
    assert_eq!(app.bottom_tab, BottomTab::Audit, "Mimari's own");
    // A tab set from outside is put right after the next message.
    app.bottom_tab = BottomTab::Address;
    let _ = app.update(Message::Swallowed);
    assert_eq!(app.bottom_tab, BottomTab::History);
    // KentOS GIS has no Denetim.
    let mut gis = drawn(GIS);
    gis.show_bottom(BottomTab::Audit);
    assert_eq!(gis.bottom_tab, BottomTab::History);
    gis.show_bottom(BottomTab::Chart);
    assert_eq!(gis.bottom_tab, BottomTab::Chart);
}

#[test]
fn an_opener_of_a_tab_a_program_has_not_says_where_it_is() {
    let mut app = drawn(MIMARI);
    app.open_feature_table();
    assert_eq!(app.bottom_tab, BottomTab::History);
    assert!(app.command_expanded);
    assert_eq!(
        last_said(&app),
        "“Tablo” KentOS Mimari'de yok; KentOS Harita'da, KentOS GIS'te ve KentOS Yol'da var."
    );
    app.open_statistics(None);
    assert_eq!(app.bottom_tab, BottomTab::History);
    // Veride ara is a building's too: the room names, the doors' numbers.
    let _ = app.open_data_search();
    assert_eq!(app.bottom_tab, BottomTab::Search);
    let _ = app.open_address_search();
    assert!(last_said(&app).starts_with("“Adres” KentOS Mimari'de yok"));
    let _ = app.open_topology_check();
    assert!(last_said(&app).starts_with("“Topoloji” KentOS Mimari'de yok"));
    app.start_service_info();
    assert!(last_said(&app).starts_with("“Servis bilgisi” KentOS Mimari'de yok"));
    assert!(!app.service_info.picking, "no point is asked for");
    assert_eq!(app.bottom_tab, BottomTab::History);
    // Grafik is KentOS GIS's alone; İstatistik is Harita's too.
    let mut harita = drawn(HARITA);
    harita.open_chart(None, None, None);
    assert_eq!(harita.bottom_tab, BottomTab::History);
    assert_eq!(
        last_said(&harita),
        "“Grafik” KentOS Harita'da yok; KentOS GIS'te var."
    );
    harita.open_statistics(None);
    assert_eq!(harita.bottom_tab, BottomTab::Statistics);
    // kentos-cad opens every one.
    let mut all = drawn(None);
    all.open_chart(None, None, None);
    assert_eq!(all.bottom_tab, BottomTab::Chart);
    all.open_feature_table();
    assert_eq!(all.bottom_tab, BottomTab::Table);
}

#[test]
fn a_tab_another_program_left_is_komut_gecmisi_here_and_stays_kept_for_it() {
    let dir = kept(
        "alt",
        json!({ "bottomExpanded": true, "bottomTab": "chart", "dockTab": "blocks" }),
    );
    let gis = opened_with(GIS, &dir);
    assert_eq!(gis.bottom_tab, BottomTab::Chart);
    // KentOS GIS has no Bloklar: Katmanlar in front.
    assert_eq!(in_front(&gis), Some(Panel::Layers));
    let mut harita = opened_with(HARITA, &dir);
    assert_eq!(harita.bottom_tab, BottomTab::History);
    assert!(harita.command_expanded);
    assert_eq!(in_front(&harita), Some(Panel::Blocks));
    // Its own fallback is not written over the other program's tab.
    let _ = harita.update(Message::Swallowed);
    assert_eq!(harita.layout.kept()["bottomTab"], "chart");
    // A tab of its own chosen is kept for every program.
    let _ = harita.update(Message::BottomTab(BottomTab::Coords));
    assert_eq!(harita.layout.kept()["bottomTab"], "coords");
    let mut gis = opened_with(GIS, &dir);
    let _ = gis.update(Message::Swallowed);
    assert_eq!(
        gis.layout.kept()["dockTab"],
        "blocks",
        "Bloklar stays kept for the others"
    );
    // KentOS Mimari has neither Tablo nor Kaynaklar; kentos-cad has neither with nothing open, both with a CBS
    // project (kentos_cad_switches_its_surfaces_with_the_project_on_screen).
    let both = json!({ "bottomExpanded": true, "bottomTab": "table", "dockTab": "sources" });
    let mimari = opened_with(MIMARI, &kept("mimari", both.clone()));
    assert_eq!(mimari.bottom_tab, BottomTab::History);
    assert_eq!(in_front(&mimari), Some(Panel::Layers));
    let cad = opened_with(None, &kept("cad", both));
    assert_eq!(cad.bottom_tab, BottomTab::History);
    assert_eq!(in_front(&cad), Some(Panel::Layers));
}

#[test]
fn each_program_docks_its_own_panels() {
    use Panel::*;
    let expected: [(Option<Module>, &[Panel]); 4] = [
        // kentos-cad with nothing open: the common panels (docs/adr/9195 §2).
        (None, &[Layers, Assistant, Properties]),
        (
            MIMARI,
            &[Layers, Blocks, Templates, Navigator, Assistant, Properties],
        ),
        // Harita's project tree (docs/adr/1720): its surfaces, pads and what was drawn from them; Plan analizi, the
        // zoning plan's analysis (docs/adr/9255 §15).
        (
            HARITA,
            &[
                Layers,
                Processing,
                Blocks,
                Templates,
                Sources,
                MapWork,
                MapSurvey,
                PlanAnalysis,
                RoadProject,
                Assistant,
                Properties,
            ],
        ),
        (
            GIS,
            &[
                Layers, Processing, Templates, Sources, Assistant, Properties,
            ],
        ),
    ];
    for (program, panels) in expected {
        let app = started(program);
        for panel in Panel::ALL {
            assert_eq!(
                app.docks.contains(panel),
                panels.contains(&panel) && panel != Panel::Extension,
                "{program:?} {panel:?}"
            );
            // Eklenti is every program's, docked when an extension's panel opens (docs/adr/8057 §24): no empty tab at
            // start.
            assert_eq!(
                app.shows_panel(panel),
                panels.contains(&panel) || panel == Panel::Extension,
                "{program:?} {panel:?}"
            );
        }
        assert_eq!(in_front(&app), Some(Layers), "{program:?}");
        assert!(app.right_panel_shown());
    }
}

#[test]
fn f4_and_the_openers_keep_to_the_programs_panels() {
    let mut gis = drawn(GIS);
    assert!(
        !gis.docks.contains(Panel::Blocks),
        "closed when the program is set"
    );
    // F4 hides every panel, Kaynaklar too, and shows them again; Bloklar never.
    gis.toggle_right_panel();
    assert!(!gis.right_panel_shown());
    assert!(!gis.docks.is_shown(Panel::Sources));
    gis.toggle_right_panel();
    assert!(gis.right_panel_shown());
    assert!(!gis.docks.contains(Panel::Blocks));
    // With the panels closed one by one, F4 opens the program's own, Katmanlar in front.
    gis.hidden_docks = None;
    for panel in Panel::ALL {
        gis.docks.close(panel);
    }
    gis.toggle_right_panel();
    assert!(gis.docks.is_shown(Panel::Properties));
    assert!(!gis.docks.contains(Panel::Blocks));
    assert_eq!(in_front(&gis), Some(Panel::Layers));
    // Bloklar asked for in KentOS GIS: said, not docked.
    gis.show_blocks_panel();
    assert!(!gis.docks.contains(Panel::Blocks));
    assert_eq!(
        last_said(&gis),
        "“Bloklar” KentOS GIS'te yok; KentOS Mimari'de, KentOS Harita'da ve KentOS Yol'da var."
    );
    // Kaynaklar in KentOS Mimari: the same.
    let mut mimari = drawn(MIMARI);
    mimari.show_sources();
    assert!(!mimari.docks.contains(Panel::Sources));
    assert!(last_said(&mimari).starts_with("“Kaynaklar” KentOS Mimari'de yok"));
    // A panel docked by another way (a command whose file this does not know) goes after the next message.
    mimari.docks.show(Panel::Processing, Side::Right);
    let _ = mimari.update(Message::Swallowed);
    assert!(!mimari.docks.contains(Panel::Processing));
    // KentOS Harita's own.
    let mut harita = drawn(HARITA);
    harita.show_blocks_panel();
    assert_eq!(in_front(&harita), Some(Panel::Blocks));
    harita.show_sources();
    assert_eq!(in_front(&harita), Some(Panel::Sources));
}

#[test]
fn each_program_has_its_own_status_cells() {
    use Cell::*;
    let expected: [(Option<Module>, &[Cell]); 4] = [
        // kentos-cad with nothing open: no project's cells (docs/adr/9195 §2).
        (None, &[]),
        (MIMARI, &[Level, LineWeights]),
        (HARITA, &[MapCrs, SecondCrs, Topology, Overlap, LineWeights]),
        (GIS, &[MapCrs, SecondCrs, Topology, Overlap, Scenario]),
    ];
    for (program, cells) in expected {
        let app = started(program);
        for cell in [
            MapCrs,
            SecondCrs,
            Topology,
            Overlap,
            Scenario,
            Level,
            LineWeights,
        ] {
            assert_eq!(
                app.shows_cell(cell),
                cells.contains(&cell),
                "{program:?} {cell:?}"
            );
        }
        // The lamps follow: every other drafting aid is every program's but Kalınlık, whose lamp a CBS project has not
        // (docs/adr/9185: the profile's cell).
        for (id, _) in crate::view::STATUS_AIDS {
            let own = match id {
                "draft.topology" => cells.contains(&Topology),
                "draft.overlap" => cells.contains(&Overlap),
                "view.lineWeights" => cells.contains(&LineWeights),
                _ => true,
            };
            assert_eq!(app.shows_aid(id), own, "{program:?} {id}");
        }
    }
}

#[test]
fn the_cells_with_values_follow_the_program() {
    // A second system: its cell in a map's programs, none in KentOS Mimari, nor its width.
    let mut harita = drawn(HARITA);
    let _ = harita.update(Message::Gis(gis::Event::SecondCrs(
        crate::second_crs::Event::Choose(Some(2322)),
    )));
    assert!(harita.second_cell(None).is_some());
    assert!(harita.second_width() > 0.0);
    let menu = menu_text(&harita.crs_cell_menu());
    assert!(has(&menu, "İkinci sistem") && has(&menu, "Harita sistemi"));
    let mut mimari = drawn(MIMARI);
    let _ = mimari.update(Message::Gis(gis::Event::SecondCrs(
        crate::second_crs::Event::Choose(Some(2322)),
    )));
    assert!(mimari.second_cell(None).is_none());
    assert_eq!(mimari.second_width(), 0.0);
    let menu = menu_text(&mimari.crs_cell_menu());
    assert!(!has(&menu, "İkinci sistem") && !has(&menu, "Harita sistemi"));
    // Levels: the Kat cell and the tools' Kat row in KentOS Mimari alone.
    for (program, shown) in [(MIMARI, true), (HARITA, false), (GIS, false), (None, true)] {
        let mut app = drawn(program);
        let doc = app.document.as_mut().expect("a drawing");
        let mut s = doc.model.settings().clone();
        s.arch.get_or_insert_with(Default::default).levels = vec![kentos_commands::ArchLevel {
            id: "zemin".into(),
            name: "Zemin kat".into(),
            elevation: 0.0,
            height: None,
        }];
        doc.model.set_settings(s);
        assert_eq!(app.level_words().is_some(), shown, "{program:?}");
        assert_eq!(app.level_setting("wall").is_some(), shown, "{program:?}");
    }
}

#[test]
fn each_program_has_its_own_settings_sections() {
    use ProjectSection::*;
    // kentos-cad with nothing open has no project to set (docs/adr/9195 §2).
    assert!(started(None).project_sections().is_empty());
    assert_eq!(
        started(MIMARI).project_sections(),
        [General, Units, Crs, Variables, Arch]
    );
    for program in [HARITA, GIS] {
        assert_eq!(
            started(program).project_sections(),
            [General, Units, Crs, Heights, Survey, Variables],
            "{program:?}"
        );
    }
    // Uygulama ayarları: Yeni projeler is not KentOS Mimari's; the type is kentos-cad's alone, and so is the unit
    // (a map's works are in metres). Kısayollar is every program's: the user's keys are the person's (docs/adr/9308).
    // A new CBS project's start is the CBS program's and kentos-cad's (docs/adr/0886 §4). Z ile çiz is a map's and a
    // road's, where the drawing tools offer it (docs/adr/9407 decision 49).
    let rows = [
        AppSetting::Geographic,
        AppSetting::FormOnCreate,
        AppSetting::NewProjects,
        AppSetting::NewProjectType,
        AppSetting::NewProjectUnit,
        AppSetting::Shortcuts,
        AppSetting::NewProjectStart,
        AppSetting::DrawZ,
    ];
    let shortcuts = &rows[5..6];
    let harita = [&rows[..3], shortcuts, &rows[7..]].concat();
    let gis = [&rows[..3], &rows[5..7]].concat();
    let yol = [
        AppSetting::Geographic,
        AppSetting::NewProjects,
        AppSetting::Shortcuts,
        AppSetting::DrawZ,
    ];
    for (program, shown) in [
        (None, &rows[..]),
        (MIMARI, shortcuts),
        (HARITA, &harita[..]),
        (GIS, &gis[..]),
        (Some(Module::Road), &yol[..]),
    ] {
        let app = started(program);
        for row in rows {
            assert_eq!(
                app.shows_setting(row),
                shown.contains(&row),
                "{program:?} {row:?}"
            );
        }
        for section in SettingsSection::ALL {
            let own = section != SettingsSection::NewProjects || program != MIMARI;
            assert_eq!(
                app.shows_settings_section(section),
                own,
                "{program:?} {section:?}"
            );
        }
    }
}

#[test]
fn a_settings_window_opens_on_a_section_the_program_has() {
    let open_app = || {
        Message::Project(Box::new(crate::project::Event::Settings(
            crate::project::settings::Event::OpenApp,
        )))
    };
    let mut mimari = drawn(MIMARI);
    // Proje ayarları' Uygulama ayarlarını aç: Görünüm in KentOS Mimari, Yeni projeler elsewhere.
    let _ = mimari.project_command("file.settings");
    let _ = mimari.update(open_app());
    assert_eq!(
        mimari.settings_draft.as_ref().map(|d| d.section),
        Some(SettingsSection::Appearance)
    );
    let mut gis = drawn(GIS);
    let _ = gis.project_command("file.settings");
    let _ = gis.update(open_app());
    assert_eq!(
        gis.settings_draft.as_ref().map(|d| d.section),
        Some(SettingsSection::NewProjects)
    );
}

// The layer menu by module and by layer kind: layer_menu_tests.rs (docs/adr/9195 §5).

#[test]
fn each_program_lists_its_own_file_formats() {
    let drawings = [
        "file.import.dwg",
        "file.import.dxf",
        "file.import.ncz",
        "file.import.pdf",
        "file.export.dwg",
        "file.export.dxf",
        "file.export.pdf",
    ];
    let gis_files = [
        "file.import.ncn",
        "file.import.shp",
        "file.import.geojson",
        "file.import.kml",
        "file.import.gnss",
        "file.export.ncn",
        "file.export.geojson",
        "file.export.kml",
        "file.export.gpx",
    ];
    for program in PROGRAMS {
        let app = started(program);
        let (imports, exports) = (app.listed_formats(false), app.listed_formats(true));
        for id in drawings {
            assert!(
                imports.contains(&id) || exports.contains(&id),
                "{program:?} {id}"
            );
        }
        for id in gis_files {
            let listed = imports.contains(&id) || exports.contains(&id);
            assert_eq!(listed, program != MIMARI, "{program:?} {id}");
        }
        // PDF right after NCZ, in every program.
        let ncz = imports.iter().position(|id| *id == "file.import.ncz");
        let pdf = imports.iter().position(|id| *id == "file.import.pdf");
        assert_eq!(pdf, ncz.map(|i| i + 1), "{program:?} {imports:?}");
    }
    assert_eq!(
        started(MIMARI).listed_formats(false),
        [
            "file.import.dwg",
            "file.import.dxf",
            "file.import.ncz",
            "file.import.pdf"
        ]
    );
    assert_eq!(
        started(MIMARI).listed_formats(true),
        ["file.export.dwg", "file.export.dxf", "file.export.pdf"]
    );
}

#[test]
fn the_program_names_itself() {
    for (program, title) in [
        (None, "KentOS CAD"),
        (MIMARI, "KentOS Mimari"),
        (HARITA, "KentOS Harita"),
        (GIS, "KentOS GIS"),
    ] {
        assert_eq!(started(program).program_title(), title);
    }
}

#[test]
fn kaynaklar_and_the_properties_follow_the_program() {
    for (program, own) in [(None, true), (MIMARI, false), (HARITA, true), (GIS, true)] {
        let app = drawn(program);
        for section in [SourceSection::Databases, SourceSection::Services] {
            assert_eq!(app.shows_source_section(section), own, "{program:?}");
        }
        for rows in [PropertyRows::Crs, PropertyRows::Services] {
            assert_eq!(app.shows_property_rows(rows), own, "{program:?}");
        }
        // Çizim's coordinate system with nothing selected.
        let doc = app.document.as_ref().expect("a drawing");
        let panel = app.properties_panel(doc);
        let rows: Vec<&str> = panel.sections[0]
            .rows
            .iter()
            .map(|r| r.label.as_ref())
            .collect();
        assert_eq!(
            rows.contains(&"Koordinat sistemi"),
            own,
            "{program:?} {rows:?}"
        );
        assert_eq!(rows.contains(&"SRID"), own);
        assert!(rows.contains(&"Çizim ölçeği"));
        // The hover card's parcel rows (the sample's parcel 4: Ada 101, Parsel 7).
        let parcel = doc.model.get(kentos_domain::Slot(4)).expect("the parcel");
        let card = crate::hover_card::card_with(
            parcel,
            &doc.model,
            &kentos_interaction::Format::of(doc.settings()),
            |_| Color::BLACK,
            app.shows_parcel_rows(),
        );
        assert_eq!(card.title == "Parsel 7", own, "{program:?} {}", card.title);
        assert_eq!(card.rows.iter().any(|r| r.0 == "Ada"), own);
    }
}

#[test]
fn the_sheet_and_the_cloud_start_with_the_programs_type() {
    for (program, sheet, cloud, upload) in [
        (None, None, None, ProjectType::Cad),
        (
            MIMARI,
            Some(ProjectType::Architecture),
            Some(ProjectType::Architecture),
            ProjectType::Architecture,
        ),
        (
            HARITA,
            Some(ProjectType::ZoningPlan),
            None,
            ProjectType::Cad,
        ),
        (
            GIS,
            Some(ProjectType::Gis),
            Some(ProjectType::Gis),
            ProjectType::Gis,
        ),
    ] {
        let mut app = drawn(program);
        assert_eq!(app.sheet_context().project_type, sheet, "{program:?}");
        assert_eq!(app.cloud_kind(), cloud);
        assert_eq!(app.upload_kind(), upload);
        let _ = app.open_catalog();
        assert_eq!(
            app.cloud.catalog.as_ref().and_then(|c| c.kind),
            cloud,
            "{program:?}"
        );
    }
}

/// The sample drawing as a project of this type and work, saved in `dir` as `name`.
fn saved_as(dir: &Path, name: &str, kind: Workspace, work: Option<CadWork>) -> PathBuf {
    let mut doc = drawing(0);
    let mut s = doc.settings().clone();
    s.workspace = Some(kind);
    s.cad_work = work;
    doc.model.set_settings(s);
    let path = dir.join(name);
    crate::document::write(&doc.model.to_snapshot_v2(), &path).expect("writes");
    path
}

#[test]
fn kentos_mimari_takes_drawings_dropped_on_it_and_names_the_programs_for_the_rest() {
    let dir = scratch("yuzey-birak");
    let mut app = drawn(MIMARI);
    let before = app.document.as_ref().map(|d| d.name().to_owned());
    // A building drawing opens in a tab of its own; the one on screen waits behind it.
    let plan = saved_as(
        &dir,
        "plan.kcad",
        Workspace::Cad,
        Some(CadWork::Architecture),
    );
    let task = app.sources_event(crate::sources::Event::Dropped(plan.clone()));
    drive(&mut app, task);
    let path = app.document.as_ref().and_then(|d| d.path.clone());
    assert_eq!(path.as_ref(), Some(&plan), "{}", last_said(&app));
    assert_eq!(app.doc_tabs.parked.len(), 1, "{before:?} kept in its tab");
    // A GIS file: refused, the programs that take it named.
    let shp = dir.join("parsel.shp");
    let _ = app.sources_event(crate::sources::Event::Dropped(shp));
    assert_eq!(
        last_said(&app),
        "“parsel.shp” KentOS Mimari'de açılmaz: KentOS Mimari çizimleri (KCAD, DWG, DXF, NCZ) açar, PDF'i içe aktarır. \
         Shapefile KentOS Harita'da, KentOS GIS'te ve KentOS Yol'da açılır."
    );
    let _ = app.sources_event(crate::sources::Event::Dropped(dir.join("not.docx")));
    assert_eq!(
        last_said(&app),
        "“not.docx” KentOS Mimari'de açılmaz: KentOS Mimari çizimleri (KCAD, DWG, DXF, NCZ) açar, PDF'i içe aktarır."
    );
    // A PDF: PDF içe aktar with it.
    let pdf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/pdf/v1/ascii.pdf");
    let task = app.sources_event(crate::sources::Event::Dropped(pdf));
    drive(&mut app, task);
    assert!(
        matches!(app.exchange, Some(crate::exchange::Window::PdfImport(_))),
        "PDF içe aktar opens"
    );
    // KentOS Harita's drop goes to Kaynaklar, as kentos-cad's.
    let mut harita = started(HARITA);
    let _ = harita.sources_event(crate::sources::Event::Dropped(dir.join("parsel.shp")));
    assert_eq!(
        last_said(&harita),
        crate::keys::shown("Açık çizim yok. Önce bir çizim açın (Ctrl+O).")
    );
}

// ── Pictures for the owner ───────────────────────────────────────────────

/// Whether a picture is wanted: `KENTOS_SHOTS_ONLY` (comma separated) keeps the names with one of its words.
fn wanted(name: &str) -> bool {
    match std::env::var("KENTOS_SHOTS_ONLY") {
        Ok(only) if !only.trim().is_empty() => only
            .split(',')
            .map(str::trim)
            .any(|word| !word.is_empty() && name.contains(word)),
        _ => true,
    }
}

/// `.run/shots/<name>.png`, the window as `app` shows it at `size`.
fn shoot(app: &mut App, size: iced::Size, name: &str) {
    if !wanted(name) {
        return;
    }
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
    snapshot.settle(app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    let file = out.join(format!("{name}.png"));
    snapshot
        .render(app.view(), &app.theme())
        .save(&file)
        .expect("writes the picture");
    println!("{}", file.display());
}

/// A message the scene is set up with, its tasks run to their end.
fn update(app: &mut App, message: Message) {
    let task = app.update(message);
    drive(app, task);
}

/// Each program's window with the bottom panel and the dock open (its tabs, panels and status cells), its
/// application menu's İçe aktar and Dışa aktar, Proje ayarları' sections and Uygulama ayarları' Yeni projeler:
/// `.run/shots/ayrim-<program>-*`, 1440×900, dark and light (`-acik`). Not a correctness test (the tests above
/// are).
///
/// ```text
/// KENTOS_SHOTS_ONLY=mimari cargo test -p kentos-desktop --lib module_surface_tests::pictures -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn pictures() {
    use crate::app_menu::{Event as MenuEvent, Pane};
    let dir = scratch("yuzey-resim");
    let size = iced::Size::new(1440.0, 900.0);
    for (program, word, kind, work) in [
        (None, "cad", Workspace::Cad, Some(CadWork::Map)),
        (
            MIMARI,
            "mimari",
            Workspace::Cad,
            Some(CadWork::Architecture),
        ),
        (HARITA, "harita", Workspace::Cad, Some(CadWork::Map)),
        (GIS, "gis", Workspace::Gis, None),
    ] {
        let path = saved_as(&dir, &format!("{word}.kcad"), kind, work);
        for (theme, suffix) in [("dark", ""), ("light", "-acik")] {
            let mut app = started(program);
            let _ = app.settings.choose(&[
                ("appearance.theme", json!(theme)),
                ("appearance.textSize", json!(13)),
            ]);
            app.apply_settings();
            app.window_size = size;
            let task = app.start_opening(path.clone(), crate::opening::Purpose::File);
            drive(&mut app, task);
            assert!(
                app.document.is_some(),
                "{word}: the drawing opens in its own program"
            );
            app.show_bottom(BottomTab::History);
            shoot(&mut app, size, &format!("ayrim-{word}-pencere{suffix}"));
            update(&mut app, Message::AppMenu(MenuEvent::Toggle));
            update(&mut app, Message::AppMenu(MenuEvent::Show(Pane::Import)));
            shoot(&mut app, size, &format!("ayrim-{word}-ice-aktar{suffix}"));
            update(&mut app, Message::AppMenu(MenuEvent::Show(Pane::Export)));
            shoot(&mut app, size, &format!("ayrim-{word}-disa-aktar{suffix}"));
            update(&mut app, Message::AppMenu(MenuEvent::Dismiss));
            let task = app.project_command("file.settings");
            drive(&mut app, task);
            shoot(
                &mut app,
                size,
                &format!("ayrim-{word}-proje-ayarlari{suffix}"),
            );
            // Its Koordinat sistemi page: the second system is a map's programs'.
            update(
                &mut app,
                Message::Project(Box::new(crate::project::Event::Settings(
                    crate::project::settings::Event::Section(ProjectSection::Crs),
                ))),
            );
            shoot(
                &mut app,
                size,
                &format!("ayrim-{word}-koordinat-sistemi{suffix}"),
            );
            update(&mut app, Message::DialogClosed);
            // Kaynaklar in front where the program has it: Veritabanları and Servisler too.
            if app.shows_panel(Panel::Sources) {
                app.show_sources();
                shoot(&mut app, size, &format!("ayrim-{word}-kaynaklar{suffix}"));
            }
            app.open_settings_at(SettingsSection::NewProjects);
            shoot(
                &mut app,
                size,
                &format!("ayrim-{word}-uygulama-ayarlari{suffix}"),
            );
            update(&mut app, Message::DialogClosed);
        }
    }
}

/// The commands that open a tab or a panel are not offered where the tab or the panel is not shown: a ribbon button
/// would open nothing (catalog.rs's command sets and this file's profile agree).
#[test]
fn a_program_offers_no_opener_of_what_it_does_not_show() {
    let tabs = [
        ("point.editor", BottomTab::Points),
        ("data.featureTable", BottomTab::Table),
        ("data.statistics", BottomTab::Statistics),
        ("data.chart", BottomTab::Chart),
        ("data.search", BottomTab::Search),
        ("address.search", BottomTab::Address),
        ("topology.check", BottomTab::Topology),
        ("arch.audit", BottomTab::Audit),
        ("service.info", BottomTab::ServiceInfo),
    ];
    let panels = [
        ("processing.toolbox", Panel::Processing),
        ("processing.history", Panel::Processing),
        ("block.panel", Panel::Blocks),
        ("data.sources", Panel::Sources),
        ("template.panel", Panel::Templates),
        ("arch.navigator", Panel::Navigator),
    ];
    let mut wrong = Vec::new();
    for program in [MIMARI, HARITA, GIS] {
        let app = started(program);
        for (id, tab) in tabs {
            if !app.shows_bottom_tab(tab) && app.offers(id) {
                wrong.push(format!("{program:?} {id}"));
            }
        }
        for (id, panel) in panels {
            if !app.shows_panel(panel) && app.offers(id) {
                wrong.push(format!("{program:?} {id}"));
            }
        }
    }
    assert!(wrong.is_empty(), "offered without its surface: {wrong:?}");
}

/// Nokta hesapla in KentOS Mimari has no survey constructions (a route's km, a named point): not in its menus,
/// and its alias or a menu row elsewhere says where they are; a map's program and kentos-cad have every one.
#[test]
fn kentos_mimari_s_point_calculator_has_no_survey_constructions() {
    use kentos_interaction::point_calc::CalcKind;
    let mut app = drawn(MIMARI);
    let _ = app.update(Message::Run("tool.line"));
    assert!(app.session.can_calc_point());
    let menu = format!(
        "{:?}",
        crate::point_calc::calc_menu_without(app.hidden_point_calcs())
    );
    assert!(
        !has(&menu, "Km ve sapma") && !has(&menu, "Nokta adından"),
        "{menu}"
    );
    assert!(
        has(&menu, "İki nokta ortası") && has(&menu, "Açıortay"),
        "{menu}"
    );
    let _ = app.update(Message::PointCalc(CalcKind::Km));
    assert!(!app.session.nested(), "no km is asked for");
    assert_eq!(
        last_said(&app),
        "“Km ve sapma” KentOS Mimari'de yok; KentOS Harita'da, KentOS GIS'te ve KentOS Yol'da var."
    );
    let _ = app.update(Message::PointCalc(CalcKind::Mid));
    assert!(app.session.nested(), "a construction it has runs");
    for module in [None, HARITA, GIS] {
        let mut other = drawn(module);
        let _ = other.update(Message::Run("tool.line"));
        let _ = other.update(Message::PointCalc(CalcKind::Km));
        assert!(other.session.nested(), "{module:?}");
    }
}

/// The status bar at 1440×900 shows every program's drafting aids as lamps: KentOS Harita folded them into
/// Yardımcılar where they fit, its lamps' estimate guessing the names from their letters (some 40 px too wide at
/// 13 px). The estimate is never narrower than the lamps drawn, nor much wider.
#[test]
fn the_status_bar_shows_the_lamps_at_1440() {
    let dir = scratch("yuzey-durum");
    let size = iced::Size::new(1440.0, 900.0);
    for (program, word, kind, work) in [
        (None, "cad", Workspace::Cad, Some(CadWork::Map)),
        (
            MIMARI,
            "mimari",
            Workspace::Cad,
            Some(CadWork::Architecture),
        ),
        (HARITA, "harita", Workspace::Cad, Some(CadWork::Map)),
        (GIS, "gis", Workspace::Gis, None),
    ] {
        let path = saved_as(&dir, &format!("{word}.kcad"), kind, work);
        // The lamps' widths are measured (and cached) before the first snapshot loads the fonts: load them first.
        kentos_ui::theme::typography::load();
        let mut app = started(program);
        let _ = app.settings.choose(&[("appearance.textSize", json!(13))]);
        app.apply_settings();
        app.window_size = size;
        let task = app.start_opening(path, crate::opening::Purpose::File);
        drive(&mut app, task);
        assert!(app.document.is_some(), "{word}");
        // The cursor over the drawing: its coordinates as wide as they get.
        app.viewport.cursor = Some(kentos_render_wgpu::Vec2::new(487_009.0, 4_419_999.0));
        let (fit, _) = app.status_fit(size.width);
        assert!(fit < 8, "{word}: the lamps folded at step {fit}");
        let mut shot = kentos_ui::snapshot::Snapshot::software(size).expect("a renderer");
        shot.settle(&mut app, App::view, &mut |app: &mut App, message| {
            let _ = app.update(message);
        });
        let in_bar = |shot: &mut kentos_ui::snapshot::Snapshot, app: &App, name: &str| {
            crate::files_testing::find_texts(shot, app, name)
                .into_iter()
                .find(|r| r.y > 860.0)
                .unwrap_or_else(|| panic!("{word}: {name}'s lamp"))
        };
        assert!(
            crate::files_testing::find_texts(&mut shot, &app, "Yardımcılar").is_empty(),
            "{word}"
        );
        let first = in_bar(&mut shot, &app, "Kenet");
        // A CBS project's last lamp is Oto. seçim: it has no Kalınlık (docs/adr/9185).
        let last = in_bar(
            &mut shot,
            &app,
            if kind == Workspace::Gis {
                "Oto. seçim"
            } else {
                "Kalınlık"
            },
        );
        // From the first lamp's left (its padding, lamp and gap before the name) to the last's padding and the
        // row's spacing (kentos-ui's `Toggle`).
        let compact = fit >= 7;
        let (pad, gap) = if compact { (6.0, 4.0) } else { (9.0, 6.0) };
        let drawn = (last.x + last.width + pad + 2.0) - (first.x - gap - 6.0 - pad);
        let estimate = app.status_aids_width(compact);
        assert!(
            estimate >= drawn && estimate <= drawn + 30.0,
            "{word}: {estimate} px estimated for {drawn} px drawn"
        );
    }
}

// ── The tools' options and the windows' choices (docs/adr/0802, 2. kısım) ─────────

/// The tools' options each program offers: KentOS Mimari none of a survey's, KentOS GIS no blocks' nor a polyline's
/// widths, neither Z ile çiz (docs/adr/9407 decision 35), kentos-cad, KentOS Harita and KentOS Yol every one; the
/// drafting aids carry them to the tools, a program set after the settings were applied followed after the next
/// message.
#[test]
fn each_program_offers_its_own_tool_options() {
    use kentos_interaction::{Offers, ToolOption::*};
    for (program, left_out) in [
        (None, &[][..]),
        (MIMARI, &[Bearing, PointNames, Recorded, DrawZ][..]),
        (HARITA, &[][..]),
        (Some(Module::Road), &[][..]),
        (GIS, &[Blocks, Widths, DrawZ][..]),
    ] {
        with(started, program, |app| {
            assert_eq!(app.draft.offers, Offers::without(left_out), "{program:?}");
            for option in kentos_interaction::ToolOption::ALL {
                assert_eq!(
                    app.offers_tool_option(option),
                    !left_out.contains(&option),
                    "{program:?} {option:?}"
                );
            }
        });
        with(drawn, program, |app| {
            assert_eq!(app.draft.offers, Offers::without(left_out), "{program:?}");
            // The settings applied again keep them.
            app.apply_settings();
            assert_eq!(app.draft.offers, Offers::without(left_out), "{program:?}");
        });
    }
}

/// A tool started in the program takes its options: KentOS Mimari's Ölçülendirme lists no Semt, its Nokta neither Ad
/// nor Kod; KentOS GIS's Böl no Blok, its Çoklu çizgi no Genişlik; kentos-cad and KentOS Harita every one.
#[test]
fn the_tools_started_in_a_program_offer_its_options() {
    let keys = |app: &App| app.session.prompt().keys();
    for program in PROGRAMS {
        with(drawn, program, |app| {
            let offers = app.draft.offers;
            let _ = app.update(Message::Run("tool.dimension"));
            if app.session.tool_id() == "dimension" {
                assert_eq!(
                    keys(app).contains(&"T"),
                    offers.has(kentos_interaction::ToolOption::Bearing),
                    "{program:?}"
                );
            }
            let _ = app.update(Message::Run("tool.point"));
            if app.session.tool_id() == "point" {
                assert_eq!(
                    keys(app).contains(&"A"),
                    offers.has(kentos_interaction::ToolOption::PointNames),
                    "{program:?}"
                );
            }
            let _ = app.update(Message::Run("tool.divide"));
            if app.session.tool_id() == "divide" {
                assert_eq!(
                    keys(app).contains(&"B"),
                    offers.has(kentos_interaction::ToolOption::Blocks),
                    "{program:?}"
                );
            }
            let _ = app.update(Message::Run("tool.polyline"));
            if app.session.tool_id() == "polyline" {
                assert_eq!(
                    keys(app).contains(&"E"),
                    offers.has(kentos_interaction::ToolOption::Widths),
                    "{program:?}"
                );
                assert_eq!(
                    keys(app).contains(&"Z"),
                    offers.has(kentos_interaction::ToolOption::DrawZ),
                    "{program:?}"
                );
            }
            let _ = app.update(Message::Run("tool.line"));
            if app.session.tool_id() == "line" {
                assert_eq!(
                    keys(app).contains(&"Z"),
                    offers.has(kentos_interaction::ToolOption::DrawZ),
                    "{program:?}"
                );
            }
        });
    }
    // The commands the programs offer: each tool is somewhere it was asked about above.
    assert!(with(drawn, MIMARI, |app| app.offers("tool.dimension")
        && app.offers("tool.point")
        && app.offers("tool.line")));
    assert!(with(drawn, HARITA, |app| app.offers("tool.line")
        && app.offers("tool.polyline")));
    assert!(with(drawn, GIS, |app| app.offers("tool.divide")
        && app.offers("tool.polyline")));
}

/// Öznitelikler of a polyline and of an area: Genişlik and Maske where the program has a polyline's widths and
/// masks, none in KentOS GIS.
#[test]
fn a_polyline_s_width_and_an_area_s_mask_are_a_drawing_s() {
    let rows_of = |app: &App| -> Vec<String> {
        let doc = app.document.as_ref().expect("a drawing");
        app.properties_panel(doc)
            .sections
            .iter()
            .flat_map(|s| s.rows.iter().map(|r| r.label.to_string()))
            .collect()
    };
    for (program, own) in [(None, true), (MIMARI, true), (HARITA, true), (GIS, false)] {
        let mut app = drawn(program);
        let doc = app.document.as_mut().expect("a drawing");
        let line: kentos_commands::Entity = serde_json::from_value(json!({
            "kind": "polyline", "id": 0, "layerId": doc.model.layers().active(), "attrs": {},
            "pts": [{ "x": 487000.0, "y": 4420000.0 }, { "x": 487010.0, "y": 4420000.0 }, { "x": 487010.0, "y": 4420010.0 }]
        }))
        .expect("a polyline");
        let slot = doc.model.add(line).expect("added");
        app.selection.set([slot]);
        let rows = rows_of(&app);
        assert_eq!(
            rows.iter().any(|r| r == "Genişlik"),
            own,
            "{program:?} {rows:?}"
        );
        assert!(rows.iter().any(|r| r == "Kapalı"), "{program:?} {rows:?}");
        // The sample's parcel 4, an area.
        app.selection.set([kentos_domain::Slot(4)]);
        let rows = rows_of(&app);
        assert_eq!(
            rows.iter().any(|r| r == "Maske"),
            own,
            "{program:?} {rows:?}"
        );
        assert!(
            rows.iter().any(|r| r == "Saydamlık"),
            "{program:?} {rows:?}"
        );
        assert_eq!(
            app.shows_property_rows(PropertyRows::Mask),
            own,
            "{program:?}"
        );
    }
}

/// Şablon düzenleyici's Araç: Blok ekle where the program has blocks; a block template keeps its tool listed.
#[test]
fn the_template_editor_lists_blok_ekle_where_blocks_are() {
    use crate::template_editor::tool_choices;
    for (program, blocks) in [(None, true), (MIMARI, true), (HARITA, true), (GIS, false)] {
        let app = started(program);
        let own = app.offers_tool_option(kentos_interaction::ToolOption::Blocks);
        assert_eq!(own, blocks, "{program:?}");
        let tools: Vec<&str> = tool_choices(own, "point").iter().map(|t| t.0).collect();
        assert_eq!(
            tools.contains(&"blockInsert"),
            blocks,
            "{program:?} {tools:?}"
        );
        assert!(tools.contains(&"point") && tools.contains(&"text"));
        let kept: Vec<&str> = tool_choices(own, "blockInsert")
            .iter()
            .map(|t| t.0)
            .collect();
        assert!(kept.contains(&"blockInsert"), "{program:?}");
    }
}

/// Yeni projeler' Çizim birimi is kentos-cad's; Karelaj's spacings are titled by the program's axes, X east in a
/// CAD, Y east in a CBS, the settings' keys the same.
#[test]
fn the_settings_name_karelaj_by_the_program_s_axes() {
    let cad = ["Karelaj aralığı X (doğu)", "Karelaj aralığı Y (kuzey)"];
    let gis = ["Karelaj aralığı Y (doğu)", "Karelaj aralığı X (kuzey)"];
    for (program, titles) in [(MIMARI, cad), (HARITA, cad), (GIS, gis)] {
        // Without a drawing and with its own.
        for make in [started, drawn] {
            with(make, program, |app| {
                let [east, north] = app.grid_titles();
                assert_eq!([east.0, north.0], titles, "{program:?}");
                assert!(east.1.contains("doğu") && north.1.contains("kuzey"));
            });
        }
    }
    // kentos-cad by its drawing: a CAD drawing's X east, else a CBS's.
    with(drawn, None, |app| {
        let [east, _] = app.grid_titles();
        assert_eq!(east.0, gis[0]);
        crate::files_testing::make_cad(app);
        let [east, north] = app.grid_titles();
        assert_eq!([east.0, north.0], cad);
    });
    // The unit row: kentos-cad's alone.
    for (program, unit) in [(None, true), (HARITA, false), (GIS, false)] {
        let shown = with(started, program, |app| {
            app.shows_setting(AppSetting::NewProjectUnit)
        });
        assert_eq!(shown, unit, "{program:?}");
    }
}

/// Katman stili lists the thematic renderers in KentOS GIS, KentOS Harita (the owner, 24 November 2026: the symbology
/// engine is a map-cad's too) and kentos-cad; KentOS Mimari lists the classic ones, and a layer drawn with a thematic
/// one keeps it and shows it there.
#[test]
fn katman_stili_lists_the_thematic_renderers_in_a_gis() {
    use crate::style::layer_style::{Event as Ls, KINDS, Kind};
    let classic = [
        Kind::Simple,
        Kind::Single,
        Kind::Categorized,
        Kind::Graduated,
        Kind::Rules,
    ];
    let open = |app: &mut App| {
        let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(Ls::Open(Some(
            "parsel".into(),
        )))));
        app.cad
            .styles
            .layer_style
            .as_ref()
            .expect("the window")
            .kinds()
    };
    for (program, thematic) in [(None, true), (MIMARI, false), (HARITA, true), (GIS, true)] {
        with(drawn, program, |app| {
            assert_eq!(app.shows_thematic_renderers(), thematic, "{program:?}");
            let kinds = open(app);
            if thematic {
                assert_eq!(kinds, KINDS, "{program:?}");
            } else {
                assert_eq!(kinds, classic, "{program:?}");
                // A thematic kind is not taken here.
                let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(Ls::Kind(
                    Kind::Heatmap,
                ))));
                assert_eq!(
                    app.cad.styles.layer_style.as_ref().map(|w| w.kind),
                    Some(Kind::Simple)
                );
                // Arrows step through the listed ones: Kurallar is the last.
                for _ in 0..8 {
                    let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(Ls::Step(true))));
                }
                assert_eq!(
                    app.cad.styles.layer_style.as_ref().map(|w| w.kind),
                    Some(Kind::Rules)
                );
            }
        });
    }
    // A layer drawn with Ters alan in kentos-cad keeps it in KentOS Mimari, listed after the classic ones.
    with(drawn, None, |app| {
        let _ = open(app);
        let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(Ls::Kind(
            Kind::Inverted,
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(Ls::Done)));
        assert!(app.cad.styles.layer_style.is_none(), "{}", last_said(app));
        app.program = MIMARI;
        let _ = app.update(Message::Swallowed);
        let kinds = open(app);
        assert_eq!(
            app.cad.styles.layer_style.as_ref().map(|w| w.kind),
            Some(Kind::Inverted)
        );
        let mut expected = classic.to_vec();
        expected.push(Kind::Inverted);
        assert_eq!(kinds, expected);
    });
}

/// Kitaplık lists the block libraries KentOS gives by the module (usage review G30-39, docs/adr/9386): Mimari the
/// furniture and fixtures, Harita and Yol the map signs, CBS none (no Kitaplık), kentos-cad with no project both;
/// block.library opens the first.
#[test]
fn kitaplik_lists_the_module_s_block_libraries() {
    for (program, libraries) in [
        (None, &["kentos-temel", "kentos-harita"][..]),
        (MIMARI, &["kentos-temel"][..]),
        (HARITA, &["kentos-harita"][..]),
        (Some(Module::Road), &["kentos-harita"][..]),
        (GIS, &[][..]),
    ] {
        let mut app = drawn(program);
        assert_eq!(app.block_libraries(), libraries, "{program:?}");
        let _ = app.update(Message::Run("block.library"));
        assert_eq!(
            app.shown_block_library(),
            libraries.first().copied(),
            "{program:?}"
        );
    }
}

/// Stil yöneticisi in KentOS Mimari has no MPYY (a zoning plan's legends): not in the tree, the list or a search;
/// the others have it.
#[test]
fn kentos_mimari_s_style_library_has_no_zoning_legends() {
    use kentos_native_style::library::Source;
    for (program, mpyy) in [(None, true), (MIMARI, false), (HARITA, true), (GIS, true)] {
        let mut app = drawn(program);
        let _ = app.open_style_manager(None, None);
        let lib = &app.cad.styles.library;
        let manager = app.cad.styles.manager.as_mut().expect("the window");
        let trees = manager.trees(lib);
        let system: Vec<&str> = trees
            .iter()
            .find(|(s, _)| *s == Source::System)
            .map(|(_, t)| t.iter().map(|c| c.name.as_str()).collect())
            .unwrap_or_default();
        assert_eq!(system.contains(&"MPYY"), mpyy, "{program:?} {system:?}");
        assert!(system.contains(&"Temel"), "{program:?}");
        // A search finds the zoning plan's symbols where MPYY is.
        manager.query = "imar planı".into();
        let found = manager.listed(lib);
        let zoning = found.iter().any(|(id, source)| {
            *source == Source::System
                && lib
                    .get(id)
                    .is_some_and(|(item, _)| item.path().first() == Some(&"MPYY"))
        });
        assert_eq!(zoning, mpyy, "{program:?}");
        // The whole system source.
        manager.query.clear();
        manager.at = (Source::System, Vec::new());
        let all = manager.listed(lib);
        assert!(!all.is_empty(), "{program:?}");
        assert_eq!(
            all.iter().any(|(id, _)| lib
                .get(id)
                .is_some_and(|(item, _)| item.path().first() == Some(&"MPYY"))),
            mpyy,
            "{program:?}"
        );
        assert_eq!(app.library_hidden().is_empty(), mpyy, "{program:?}");
    }
}

/// Noktalar' Cihaza gönder where the program offers `field.send`: its window opens there alone.
#[test]
fn cihaza_gonder_is_where_the_program_offers_it() {
    let mut offered = Vec::new();
    for program in [None, HARITA, GIS] {
        let mut app = drawn(program);
        let doc = app.document.as_mut().expect("a drawing");
        let point: kentos_commands::Entity = serde_json::from_value(json!({
            "kind": "point", "id": 0, "layerId": doc.model.layers().active(), "attrs": {}, "label": "101",
            "p": { "x": 487000.0, "y": 4420000.0 }
        }))
        .expect("a point");
        doc.model.add(point).expect("added");
        let own = app.offers("field.send");
        offered.push(own);
        let task = app.update(Message::Gis(gis::Event::Points(crate::points::Event::Send)));
        drive(&mut app, task);
        assert_eq!(
            matches!(app.exchange, Some(crate::exchange::Window::FieldSend(_))),
            own,
            "{program:?}"
        );
    }
    assert!(offered[0], "kentos-cad offers it");
}

/// A program's window on a road (a polyline), a parcel and two points, its drawing of the program's own type
/// (KentOS Mimari's on its own coordinates, the others' in TUREF / TM36), 1440×900, `theme`.
fn ground(program: Option<Module>, theme: &str) -> App {
    use crate::scenes::{E, N, Objects, open_edited};
    let mut app = started(program);
    let _ = app.settings.choose(&[
        ("appearance.theme", json!(theme)),
        ("appearance.textSize", json!(13)),
    ]);
    app.apply_settings();
    app.window_size = iced::Size::new(1440.0, 900.0);
    let mut o = Objects::new();
    o.path("yol", &[[0.0, 0.0], [20.0, 0.0], [30.0, 8.0]], false);
    o.path(
        "parsel",
        &[[0.0, 4.0], [14.0, 4.0], [14.0, 14.0], [0.0, 14.0]],
        true,
    );
    let first = o.point("cizim", [22.0, 12.0], Some(101.25));
    o.data(first, &[("Kod", "SN")], Some("101"));
    let second = o.point("cizim", [26.0, 14.0], Some(101.5));
    o.data(second, &[("Kod", "SN")], Some("102"));
    open_edited(&mut app, o, |d| {
        let (kind, work) = match program {
            Some(Module::Architecture) => ("cad", Some("architecture")),
            Some(Module::Gis) => ("gis", None),
            _ => ("cad", Some("map")),
        };
        d["settings"]["workspace"] = json!(kind);
        if let Some(work) = work {
            d["settings"]["cadWork"] = json!(work);
        }
        if program == MIMARI {
            d["settings"]["srid"] = json!(0);
        }
    });
    assert!(app.document.is_some(), "{program:?}: the drawing opens");
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 4.0,
            min_y: N - 10.0,
            max_x: E + 34.0,
            max_y: N + 18.0,
        },
        24.0,
    );
    crate::scenes::hover(&mut app, [8.0, -6.0]);
    app
}

/// `name`'s window in a snapshot, then `act` over it (a click opening a menu), then the picture.
fn shoot_after(
    app: &mut App,
    name: &str,
    act: impl FnOnce(&mut kentos_ui::snapshot::Snapshot, &mut App),
) {
    if !wanted(name) {
        return;
    }
    let size = app.window_size;
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
    snapshot.settle(app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    act(&mut snapshot, app);
    snapshot.settle(app, App::view, &mut |app: &mut App, message| {
        let _ = app.update(message);
    });
    let file = out.join(format!("{name}.png"));
    snapshot
        .render(app.view(), &app.theme())
        .save(&file)
        .expect("writes the picture");
    println!("{}", file.display());
}

/// The second part's pictures (docs/adr/0802, the tools' options and the windows' choices): `.run/shots/ayrim2-*`,
/// 1440×900, dark (and a few light, `-acik`). Not a correctness test (the tests above are).
///
/// ```text
/// KENTOS_SHOTS_ONLY=ayrim2 RUST_MIN_STACK=67108864 cargo test -p kentos-cad module_surface_tests::pictures_of_the_options -- --ignored --nocapture --test-threads=1
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn pictures_of_the_options() {
    use crate::app_menu::{Event as MenuEvent, Pane};
    use crate::scenes::press_caption;
    use crate::scenes::{at, click, run};
    for (theme, suffix) in [("dark", ""), ("light", "-acik")] {
        // The window as it opens: the status bar's lamps, KentOS Harita's too.
        for (program, word) in [(MIMARI, "mimari"), (HARITA, "harita"), (GIS, "gis")] {
            let mut app = ground(program, theme);
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-pencere{suffix}"),
                |_, _| {},
            );
        }
        if !suffix.is_empty() {
            continue;
        }
        // KentOS Mimari: Ölçülendirme without Semt, Nokta with Kot alone, Kuzey oku without Coğrafi kuzey.
        let mut app = ground(MIMARI, theme);
        run(&mut app, "tool.dimension");
        shoot_after(&mut app, "ayrim2-mimari-olcu", |_, _| {});
        run(&mut app, "tool.point");
        shoot_after(&mut app, "ayrim2-mimari-nokta", |_, _| {});
        run(&mut app, "tool.northArrow");
        shoot_after(&mut app, "ayrim2-mimari-kuzey-oku", |shot, app| {
            press_caption(shot, app, "Plan kuzeyi", false, false);
        });
        app.cancel();
        // KentOS Harita: the same tools with every option.
        let mut harita = ground(HARITA, theme);
        run(&mut harita, "tool.dimension");
        shoot_after(&mut harita, "ayrim2-harita-olcu", |_, _| {});
        run(&mut harita, "tool.northArrow");
        shoot_after(&mut harita, "ayrim2-harita-kuzey-oku", |shot, app| {
            press_caption(shot, app, "Plan kuzeyi", false, false);
        });
        // KentOS GIS: Böl without Blok, Çoklu çizgi without Genişlik.
        let mut gis = ground(GIS, theme);
        run(&mut gis, "tool.divide");
        shoot_after(&mut gis, "ayrim2-gis-bol", |_, _| {});
        run(&mut gis, "tool.polyline");
        click(&mut gis, [2.0, -6.0]);
        crate::scenes::hover(&mut gis, [12.0, -6.0]);
        shoot_after(&mut gis, "ayrim2-gis-coklu-cizgi", |_, _| {});
        gis.cancel();
        // The road's edge's grip menu and Öznitelikler: KentOS Harita's with widths, KentOS GIS's without.
        for (program, word) in [(HARITA, "harita"), (GIS, "gis")] {
            let mut app = ground(program, theme);
            // The road (object 1) selected: a click in KentOS GIS takes the active layer's objects alone.
            app.selection.set([kentos_domain::Slot(1)]);
            // Genel closed: Geometri's rows in view.
            let general = Message::Cad(crate::cad::Event::Properties(
                crate::properties::Event::Toggle("general"),
            ));
            let _ = app.update(general.clone());
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-oznitelik-cizgi"),
                |_, _| {},
            );
            let _ = app.update(general);
            let middle = at(&app, [10.0, 0.0]);
            let _ = app.update(Message::Viewport(crate::viewport::Event::Moved(middle)));
            let _ = app.update(Message::Viewport(crate::viewport::Event::RightPressed(
                middle,
            )));
            let _ = app.update(Message::Viewport(crate::viewport::Event::RightClick(
                middle,
            )));
            shoot_after(&mut app, &format!("ayrim2-{word}-tutamac"), |_, _| {});
            let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(
                crate::drawing_menus::Event::Closed,
            )));
            // The parcel (object 2).
            app.selection.set([kentos_domain::Slot(2)]);
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-oznitelik-alan"),
                |_, _| {},
            );
        }
        // İçe aktar: PDF after NCZ.
        for (program, word) in [(MIMARI, "mimari"), (HARITA, "harita")] {
            let mut app = ground(program, theme);
            let _ = app.update(Message::AppMenu(MenuEvent::Toggle));
            let _ = app.update(Message::AppMenu(MenuEvent::Show(Pane::Import)));
            shoot_after(&mut app, &format!("ayrim2-{word}-ice-aktar"), |_, _| {});
        }
        // Uygulama ayarları: Yeni projeler without the unit in KentOS Harita, Karelaj by the program's axes.
        let mut harita = ground(HARITA, theme);
        harita.open_settings_at(SettingsSection::NewProjects);
        shoot_after(&mut harita, "ayrim2-harita-yeni-projeler", |_, _| {});
        let _ = harita.update(Message::DialogClosed);
        for (program, word) in [(MIMARI, "mimari"), (GIS, "gis")] {
            let mut app = ground(program, theme);
            app.open_settings_at(SettingsSection::Snap);
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-kenetleme"),
                |shot, app| {
                    let page = iced::Point::new(820.0, 500.0);
                    shot.input(
                        app,
                        App::view,
                        &mut |app: &mut App, message| {
                            let _ = app.update(message);
                        },
                        kentos_ui::snapshot::Input::Scroll(page, -9.0),
                    );
                },
            );
            let _ = app.update(Message::DialogClosed);
        }
        // Katman stili's list: the classic renderers in KentOS Mimari, the thematic ones too in KentOS Harita and GIS.
        for (program, word) in [(MIMARI, "mimari"), (HARITA, "harita"), (GIS, "gis")] {
            let mut app = ground(program, theme);
            let _ = app.update(Message::Cad(crate::cad::Event::LayerStyle(
                crate::style::layer_style::Event::Open(Some("parsel".into())),
            )));
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-katman-stili"),
                |shot, app| {
                    press_caption(shot, app, "Basit", false, false);
                },
            );
        }
        // Stil yöneticisi: KentOS Mimari's without MPYY, KentOS Harita's with it.
        for (program, word) in [(MIMARI, "mimari"), (HARITA, "harita")] {
            let mut app = ground(program, theme);
            let _ = app.open_style_manager(None, None);
            if let Some(m) = app.cad.styles.manager.as_mut() {
                m.at = (kentos_native_style::library::Source::System, Vec::new());
            }
            shoot_after(
                &mut app,
                &format!("ayrim2-{word}-stil-yoneticisi"),
                |_, _| {},
            );
        }
        // Noktalar' İşlemler ▾: Cihaza gönder where the program offers it.
        for (program, word) in [(HARITA, "harita"), (GIS, "gis")] {
            let mut app = ground(program, theme);
            app.show_bottom(BottomTab::Points);
            shoot_after(&mut app, &format!("ayrim2-{word}-noktalar"), |shot, app| {
                // The bottom panel's İşlemler ▾, not the dock's İşlemler.
                let at = crate::files_testing::find_texts(shot, app, "İşlemler")
                    .into_iter()
                    .find(|r| r.y > 600.0 && r.x < 1100.0)
                    .expect("İşlemler ▾ in the bar")
                    .center();
                shot.input(
                    app,
                    App::view,
                    &mut |app: &mut App, message| {
                        let _ = app.update(message);
                    },
                    kentos_ui::snapshot::Input::Click(at),
                );
            });
        }
    }
}

/// The pictures (`.run/gui-evidence/kullanim-9195/`): kentos-cad with nothing open (the common surfaces), then a CBS,
/// a building's, a map's and a road's project, each showing its module's dock, bottom tabs and status bar as its
/// program does (docs/adr/9195 §2).
#[test]
#[ignore = "pictures for the owner"]
fn kentos_cad_follows_the_project_pictures() {
    let open = |app: &mut App| {
        app.command_expanded = true;
        let task = app.update(Message::Swallowed);
        drive(app, task);
    };
    crate::files_testing::usage_shots("9195", "01-proje-yok", || {
        let mut app = started(None);
        open(&mut app);
        app
    });
    for (module, name) in [
        (Module::Gis, "02-cbs"),
        (Module::Architecture, "03-mimari"),
        (Module::Map, "04-harita"),
        (Module::Road, "05-yol"),
    ] {
        crate::files_testing::usage_shots("9195", name, || {
            let mut app = in_cad(module);
            open(&mut app);
            app
        });
    }
}
