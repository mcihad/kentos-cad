//! The exchange windows driven as the user drives them, without a window:
//! the file comes from `Picker::File` (the trace player's picker), the app's
//! own tasks run to their end (`drive`), and the files are the shared
//! fixtures the readers are tested with (fixtures/formats/v1).

use std::path::PathBuf;

use kentos_commands::{Entity, LayerNodeType};

use super::{Event, Window, coord_export, coord_import, drawing_import, dxf_export};
use crate::app::{App, Dialog, Message, Picker};
use crate::files_testing::{app_with_drawing, drive, last_said, scratch};

pub(super) fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/formats/v1")
        .join(name)
}

pub(super) fn send(app: &mut App, event: Event) {
    let task = app.update(Message::Exchange(Box::new(event)));
    drive(app, task);
}

pub(super) fn run(app: &mut App, id: &'static str) {
    let task = app.run(id);
    drive(app, task);
}

/// Whether the command line said a line starting so.
pub(super) fn said(app: &App, start: &str) -> bool {
    app.log
        .lines()
        .any(|l| l.level != kentos_interaction::Level::Command && l.text.starts_with(start))
}

/// A worker's answer is its own window's (docs/adr/9401 §5): a file still being written when its window was closed and
/// another opened finishes without closing that other window, and says what it wrote.
#[test]
fn a_late_answer_does_not_close_another_window() {
    let mut app = app_with_drawing();
    let path = scratch("gec-yanit").join("nesneler.csv");
    run(&mut app, "file.export.csv");
    assert!(matches!(app.exchange, Some(Window::CsvExport(_))));
    // Kaydet: the write starts on a thread of its own; its answer is held back here.
    let writing = app.update(Message::Exchange(Box::new(Event::Csv(
        super::csv_exchange::Event::SavePicked(Some(path.clone())),
    ))));
    // Meanwhile the window is closed and DXF dışa aktar opened.
    app.close_exchange();
    run(&mut app, "file.export.dxf");
    assert!(matches!(app.exchange, Some(Window::DxfExport(_))));
    drive(&mut app, writing);
    assert!(path.exists(), "the file is written");
    assert!(
        matches!(app.exchange, Some(Window::DxfExport(_))) && app.shows(&crate::exchange::EXCHANGE),
        "the other window stays open"
    );
    assert!(
        said(&app, &format!("{} yazıldı", path.display())),
        "{}",
        last_said(&app)
    );
}

/// A worker's failure is said when its window is gone (docs/adr/9401 §5): it was written on the window only, and a
/// write that failed after its window was closed said nothing at all.
#[test]
fn a_late_failure_is_said() {
    let mut app = app_with_drawing();
    // A folder: no file can be written in its place.
    let folder = scratch("gec-hata");
    run(&mut app, "file.export.csv");
    let writing = app.update(Message::Exchange(Box::new(Event::Csv(
        super::csv_exchange::Event::SavePicked(Some(folder)),
    ))));
    app.close_exchange();
    drive(&mut app, writing);
    assert!(app.exchange.is_none());
    assert!(said(&app, "CSV yazılamadı."), "{}", last_said(&app));
}

pub(super) fn count(app: &App) -> usize {
    app.document.as_ref().expect("open").model.len()
}

#[test]
fn a_dxf_goes_in_as_one_undo_step_with_its_layers_in_a_group_named_after_the_file() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("entities.dxf"));
    let before = count(&app);
    run(&mut app, "file.import.dxf");
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::exchange::EXCHANGE
        )))
    );
    let Some(Window::DrawingImport(state)) = &app.exchange else {
        panic!("the DXF window");
    };
    assert!(
        format!("{state:?}").contains("reading: None"),
        "the file was read"
    );

    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(app.dialog, None, "the window closes after the import");
    let model = &app.document.as_ref().expect("open").model;
    let added = model.len() - before;
    assert!(added > 0);
    let group = model
        .layers()
        .nodes()
        .iter()
        .find(|n| n.name == "entities.dxf")
        .expect("a group named after the file");
    assert_eq!(group.kind, LayerNodeType::Group);
    assert!(!group.children.is_empty());
    // The import's summary; what the file left out is said after it (its IMAGE of no size, docs/adr/9227).
    assert!(
        app.log
            .lines()
            .rev()
            .take(3)
            .any(|l| l.text.starts_with("“entities.dxf”:") && l.text.contains("nesne")),
        "{}",
        last_said(&app)
    );

    // One undo step takes every object back, and the layers made for them
    // (as on the web since bdaed77; docs/adr/0076).
    let _ = app.update(Message::Run("edit.undo"));
    let model = &app.document.as_ref().expect("open").model;
    assert_eq!(model.len(), before);
    assert!(
        !model
            .layers()
            .nodes()
            .iter()
            .any(|n| n.name == "entities.dxf")
    );
}

#[test]
fn another_coordinate_system_blocks_the_import_and_nothing_changes() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("entities.dxf"));
    let before = count(&app);
    run(&mut app, "file.import.dxf");
    // ED50 / TM36 while the project is TUREF / TM36: a datum transformation that does not exist yet.
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Crs(2322)),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::exchange::EXCHANGE
        ))),
        "the window stays"
    );
    assert_eq!(count(&app), before);
    // Back to the project's system, and it goes in.
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Crs(5256)),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert!(count(&app) > before);
}

#[test]
fn layers_left_out_bring_nothing_and_none_chosen_imports_nothing() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("entities.dxf"));
    let before = count(&app);
    run(&mut app, "file.import.dxf");
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::ToggleAll),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app), before, "every layer left out");
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::exchange::EXCHANGE
        )))
    );
}

#[test]
fn a_coordinate_list_goes_to_a_new_point_layer_named_after_the_file() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("netcad.ncn"));
    let before = count(&app);
    run(&mut app, "file.import.ncn");
    send(&mut app, Event::CoordImport(coord_import::Event::Run));
    assert_eq!(app.dialog, None, "{:?}", app.exchange);
    let model = &app.document.as_ref().expect("open").model;
    assert_eq!(model.len() - before, 4);
    let layer = model
        .layers()
        .leaves()
        .into_iter()
        .find(|l| l.name == "netcad")
        .expect("a layer named after the file")
        .clone();
    assert_eq!(layer.style.color, "ink");
    assert!(layer.style.point.is_some() && layer.style.label.is_some());
    // Coordinates exactly as written: Y is east (x), X north (y).
    let first = model.by_layer(&layer.id).next().expect("a point").clone();
    let Entity::Point(p) = first else {
        panic!("a point")
    };
    assert_eq!(
        (p.p.x, p.p.y, p.z),
        (452_345.123, 4_412_345.678, Some(105.2))
    );
    assert_eq!(p.base.label.as_deref(), Some("1001"));
    assert_eq!(
        last_said(&app),
        "“netcad.ncn”: 4 nokta “netcad” katmanına alındı (yeni katman). Tek adımda geri alınabilir."
    );
}

/// A workbook is no coordinate list (docs/adr/0223 §6): the window reads
/// nothing from it, says where its points come in and imports nothing.
#[test]
fn a_workbook_in_the_coordinate_list_window_points_to_tablodan_nokta() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/processing/v1/nokta-wgs84.ods"),
    );
    let before = count(&app);
    run(&mut app, "file.import.ncn");
    let Some(Window::CoordImport(state)) = &app.exchange else {
        panic!("the coordinate list window");
    };
    let read = state.last_read().expect("read");
    assert_eq!((read.points, read.data_lines), (0, 0));
    assert_eq!(
        read.hints,
        vec![kentos_formats::coords::NOT_TEXT.to_owned()]
    );
    send(&mut app, Event::CoordImport(coord_import::Event::Run));
    assert_eq!(count(&app), before, "nothing is imported");
}

/// docs/adr/9329: Yeni katman always makes a new layer. A name a layer has (“çizim”, the sample's “Çizim” without
/// regard to case or Turkish marks) is refused with the way to that layer; picked in Hedef katman, the points go onto
/// it. A new layer keeps the file it came from.
#[test]
fn a_coordinate_list_takes_a_layer_of_the_drawing_only_when_it_is_picked() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("netcad.ncn"));
    run(&mut app, "file.import.ncn");
    let before = count(&app);
    send(
        &mut app,
        Event::CoordImport(coord_import::Event::Name("çizim".into())),
    );
    send(&mut app, Event::CoordImport(coord_import::Event::Run));
    assert_eq!(count(&app), before, "a name a layer has takes nothing");
    let Some(Window::CoordImport(_)) = &app.exchange else {
        panic!("the window stays open");
    };
    // Picked in Hedef katman: onto the drawing's “Çizim”.
    let cizim = app
        .document
        .as_ref()
        .expect("open")
        .model
        .layers()
        .leaves()
        .iter()
        .find(|l| l.name == "Çizim")
        .map(|l| l.id.clone())
        .expect("the sample's Çizim");
    send(
        &mut app,
        Event::CoordImport(coord_import::Event::Target(Some(cizim))),
    );
    send(&mut app, Event::CoordImport(coord_import::Event::Run));
    assert!(count(&app) > before);
    assert!(
        last_said(&app).contains("“Çizim” katmanına alındı"),
        "{}",
        last_said(&app)
    );
    // The file's name offered next is free, and its new layer keeps where it came from.
    app.picker = Picker::File(fixture("netcad.ncn"));
    run(&mut app, "file.import.ncn");
    send(&mut app, Event::CoordImport(coord_import::Event::Run));
    let model = &app.document.as_ref().expect("open").model;
    let made = model
        .layers()
        .leaves()
        .into_iter()
        .find(|l| l.name == "netcad")
        .expect("a new layer “netcad”");
    let origin = model
        .layers()
        .info_of(&made.id)
        .and_then(|i| i.origin)
        .expect("its origin");
    assert_eq!(origin.driver, "ncn");
    assert!(origin.address.ends_with("netcad.ncn"), "{}", origin.address);
    assert_eq!(origin.sha256.as_deref().map(str::len), Some(64));
}

#[test]
fn a_dxf_export_writes_what_the_reader_reads_back() {
    let mut app = app_with_drawing();
    let dir = scratch("export-dxf");
    let path = dir.join("cizim.dxf");
    app.picker = Picker::File(path.clone());
    run(&mut app, "file.export.dxf");
    send(
        &mut app,
        Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
    );
    send(&mut app, Event::DxfExport(dxf_export::Event::Run));
    assert_eq!(app.dialog, None);
    // The writer's notes follow the line that says the file was written.
    assert!(
        said(&app, "“cizim.dxf” yazıldı:"),
        "{:?}",
        app.log.lines().collect::<Vec<_>>()
    );
    let bytes = std::fs::read(&path).expect("written");
    let back = kentos_formats::dxf::read(&bytes, &Default::default()).expect("reads");
    assert_eq!(back.entities.len(), count(&app));
    assert!(
        !app.document.as_ref().expect("open").model.is_dirty(),
        "an export is not an edit"
    );
}

/// A local project's DXF (docs/adr/0165 §2): a file in inches comes in in
/// metres, its unit said; the drawing goes out in the project's millimetres
/// ($INSUNITS 4) and reads back the same.
#[test]
fn a_local_projects_dxf_goes_in_and_out_in_its_unit() {
    let mut app = app_with_drawing();
    {
        let model = &mut app.document.as_mut().expect("open").model;
        let settings = kentos_commands::ProjectSettings {
            srid: 0,
            drawing_unit: Some(kentos_commands::DrawingUnit::Mm),
            ..model.settings().clone()
        };
        model.set_settings(settings);
    }
    app.picker = Picker::File(fixture("units.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let line = |app: &App| {
        app.document
            .as_ref()
            .expect("open")
            .model
            .entities()
            .find_map(|e| match e {
                Entity::Line(l) if l.za == Some(0.0508) => Some((l.a, l.b)),
                _ => None,
            })
    };
    let (a, b) = line(&app).expect("the inch line, in metres");
    assert_eq!((a.x, a.y, b.x, b.y), (0.0, 0.0, 0.254, 0.0));

    let dir = scratch("export-dxf-mm");
    let path = dir.join("plaka.dxf");
    app.picker = Picker::File(path.clone());
    run(&mut app, "file.export.dxf");
    send(
        &mut app,
        Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
    );
    send(&mut app, Event::DxfExport(dxf_export::Event::Run));
    let bytes = std::fs::read(&path).expect("written");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("$INSUNITS\r\n 70\r\n4\r\n"), "millimetres");
    let back = kentos_formats::dxf::read(
        &bytes,
        &kentos_commands::DxfReadOptions {
            unit: Some(kentos_commands::DrawingUnit::Mm),
            ..Default::default()
        },
    )
    .expect("reads");
    assert!(back.entities.iter().any(|e| matches!(
        e,
        Entity::Line(l) if l.b.x == 0.254 && l.za == Some(0.0508)
    )));
}

/// A DXF's blocks go out as they came in (docs/adr/0144 §5): imported, the
/// drawing written as a DXF, and that file imported again gives the same
/// definitions and inserts; the window said how the blocks are written.
#[test]
fn a_dxfs_blocks_go_out_to_dxf_as_blocks() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("blocks.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let had = blocks_of(&app).len();
    // DAIRE's, kept with its own y factor (docs/adr/0315 §3), and KENDI's; KAPI's opened for its height (docs/adr/2100).
    assert_eq!(inserts(&app), 2);
    let dir = scratch("export-dxf-blocks");
    let path = dir.join("bloklar.dxf");
    app.picker = Picker::File(path.clone());
    run(&mut app, "file.export.dxf");
    send(
        &mut app,
        Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
    );
    send(&mut app, Event::DxfExport(dxf_export::Event::Run));
    assert!(said(&app, "“bloklar.dxf” yazıldı:"), "{}", last_said(&app));
    let back =
        kentos_formats::dxf::read(&std::fs::read(&path).expect("written"), &Default::default())
            .expect("reads");
    // The blocks the inserts place, in the order the objects place them; DAIRE's stretched insert is kept now
    // (docs/adr/0315 §3). KAPI (and NO inside it) came in opened for KAPI's height (docs/adr/2100 §2): no insert
    // places them, so they are not written.
    let names: Vec<&str> = back.blocks.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["DAIRE", "KENDI"]);
    let placed = back
        .entities
        .iter()
        .filter(|e| matches!(e, Entity::Insert(_)))
        .count();
    assert_eq!(placed, 2);
    assert_eq!(had, 4, "every block the file defines came in");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_coordinate_list_export_writes_every_point_exactly() {
    let mut app = app_with_drawing();
    let dir = scratch("export-ncn");
    let path = dir.join("noktalar.ncn");
    app.picker = Picker::File(path.clone());
    run(&mut app, "file.export.ncn");
    send(
        &mut app,
        Event::CoordExport(coord_export::Event::Scope(coord_export::Pick::Of(
            dxf_export::Scope::All,
        ))),
    );
    send(&mut app, Event::CoordExport(coord_export::Event::Run));
    let text = std::fs::read_to_string(&path).expect("written");
    let model = &app.document.as_ref().expect("open").model;
    let points: Vec<_> = model
        .entities()
        .filter_map(|e| match e {
            Entity::Point(p) => Some(p),
            _ => None,
        })
        .collect();
    assert_eq!(text.lines().count(), points.len());
    let back = kentos_formats::coords::read(
        text.as_bytes(),
        &kentos_commands::CoordReadOptions {
            entities: true,
            ..Default::default()
        },
    );
    let result = back.result.expect("objects");
    for (written, read) in points.iter().zip(&result.entities) {
        let Entity::Point(read) = read else {
            panic!("a point")
        };
        assert_eq!((written.p.x, written.p.y), (read.p.x, read.p.y));
    }
    assert!(last_said(&app).contains("nokta."), "{}", last_said(&app));
}

/// Pictures of the four windows for the owner, in the dark and the light
/// theme, at 1440×900 and at the smallest window (1100×650), written to
/// `.run/shots` (never committed); not run by default:
///
/// ```text
/// cargo test -p kentos-desktop exchange::tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
        let picture = |app: &mut App, name: &str| {
            let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(app, App::view, &mut update);
            let _ = snapshot.render(app.view(), &app.theme());
            let file = out.join(format!("{name}-{width}x{height}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        for mode in ["dark", "light"] {
            let fresh = || {
                let mut app = app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                app
            };
            let mut app = fresh();
            app.picker = Picker::File(fixture("entities.dxf"));
            run(&mut app, "file.import.dxf");
            picture(&mut app, &format!("aktar-{mode}-1-dxf"));
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::Crs(2322)),
            );
            picture(&mut app, &format!("aktar-{mode}-2-dxf-baska-sistem"));

            let mut app = fresh();
            app.picker = Picker::File(fixture("netcad.ncn"));
            run(&mut app, "file.import.ncn");
            picture(&mut app, &format!("aktar-{mode}-3-koordinat"));
            send(&mut app, Event::CoordImport(coord_import::Event::Run));
            picture(&mut app, &format!("aktar-{mode}-4-koordinat-alindi"));

            let mut app = fresh();
            run(&mut app, "file.export.dxf");
            picture(&mut app, &format!("aktar-{mode}-5-dxf-ver"));
            let mut app = fresh();
            run(&mut app, "file.export.ncn");
            picture(&mut app, &format!("aktar-{mode}-6-koordinat-ver"));

            // A DXF with blocks, read a second time: its names are the drawing's now (docs/adr/0144 §5).
            let mut app = fresh();
            app.picker = Picker::File(fixture("blocks.dxf"));
            run(&mut app, "file.import.dxf");
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            app.picker = Picker::File(fixture("blocks.dxf"));
            run(&mut app, "file.import.dxf");
            picture(&mut app, &format!("aktar-{mode}-7-dxf-bloklar"));
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::Explode),
            );
            picture(&mut app, &format!("aktar-{mode}-8-dxf-bloklari-patlat"));

            // The drawing with the file's blocks going out to DXF: the window says how they are written.
            let mut app = fresh();
            app.picker = Picker::File(fixture("blocks.dxf"));
            run(&mut app, "file.import.dxf");
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            run(&mut app, "file.export.dxf");
            send(
                &mut app,
                Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
            );
            picture(&mut app, &format!("aktar-{mode}-9-dxf-ver-bloklar"));

            // A block with attribute definitions (docs/adr/0144 §7): the window says what
            // became of each ATTDEF and ATTRIB; in, the inserts show their values.
            let mut app = fresh();
            app.picker = Picker::File(fixture("attributes.dxf"));
            run(&mut app, "file.import.dxf");
            picture(&mut app, &format!("aktar-{mode}-10-dxf-oznitelikler"));
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            app.selection.set(Vec::<kentos_domain::Slot>::new());
            let frame = kentos_render_wgpu::Bounds {
                min_x: 487089.0,
                min_y: 4420197.5,
                max_x: 487114.5,
                max_y: 4420203.0,
            };
            app.viewport.camera.fit(&frame, 48.0);
            let _ = app.update(Message::Run("block.panel"));
            picture(
                &mut app,
                &format!("aktar-{mode}-11-dxf-oznitelikler-alindi"),
            );

            // Out to DXF again: the window says the attributes go as ATTDEF and ATTRIB, and the
            // file written comes back into a new drawing with its inserts' values.
            let dir = scratch(&format!("screens-attributes-{mode}"));
            let path = dir.join("oznitelikler.dxf");
            app.picker = Picker::File(path.clone());
            run(&mut app, "file.export.dxf");
            send(
                &mut app,
                Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
            );
            picture(&mut app, &format!("aktar-{mode}-12-dxf-ver-oznitelikler"));
            send(&mut app, Event::DxfExport(dxf_export::Event::Run));
            let mut app = fresh();
            app.picker = Picker::File(path);
            run(&mut app, "file.import.dxf");
            picture(&mut app, &format!("aktar-{mode}-13-dxf-oznitelikler-geri"));
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            app.selection.set(Vec::<kentos_domain::Slot>::new());
            app.viewport.camera.fit(&frame, 48.0);
            let _ = app.update(Message::Run("block.panel"));
            picture(
                &mut app,
                &format!("aktar-{mode}-14-dxf-oznitelikler-geri-alindi"),
            );
            let _ = std::fs::remove_dir_all(&dir);

            // Texts (docs/adr/0145 §7): the window says what became of the aligned and
            // fitted ones; in, each stands on its alignment point (selected: its grip
            // shows it); out again, the window says the masks are KentOS's. The web's
            // are `shots.mjs texts` (import-dxf-texts…, export-dxf-texts).
            let mut app = fresh();
            app.picker = Picker::File(fixture("texts.dxf"));
            run(&mut app, "file.import.dxf");
            picture(&mut app, &format!("aktar-{mode}-15-dxf-yazilar"));
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            let texts: Vec<kentos_domain::Slot> = app
                .document
                .as_ref()
                .expect("open")
                .model
                .entities()
                .filter(|e| matches!(e, Entity::Text(_)))
                .map(|e| kentos_domain::Slot(e.base().id))
                .collect();
            app.selection.set(texts);
            // The twelve alignments and the MTEXTs, then the aligned, fitted, widened and
            // masked ones with the blocks.
            for (frame, name) in [
                ((-6.0, -4.0, 68.0, 76.0), "16-dxf-yazilar-hizalar"),
                ((92.0, -4.0, 232.0, 26.0), "17-dxf-yazilar-digerleri"),
            ] {
                let (min_x, min_y, max_x, max_y) = frame;
                let frame = kentos_render_wgpu::Bounds {
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                };
                app.viewport.camera.fit(&frame, 24.0);
                picture(&mut app, &format!("aktar-{mode}-{name}"));
            }
            app.selection.set(Vec::<kentos_domain::Slot>::new());
            run(&mut app, "file.export.dxf");
            send(
                &mut app,
                Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
            );
            picture(&mut app, &format!("aktar-{mode}-18-dxf-ver-yazilar"));
        }
    }
}

/// A DXF's leaders come into the drawing as leaders with their notes, the
/// MTEXTs they name no texts of their own; the block's leader in its
/// definition (docs/adr/0146 §8, fixtures/formats/v1/leaders.dxf).
#[test]
fn a_dxfs_leaders_come_in_with_their_notes() {
    let mut app = app_with_drawing();
    let before = count(&app);
    app.picker = Picker::File(fixture("leaders.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let model = &app.document.as_ref().expect("open").model;
    assert_eq!(model.len() - before, 12);
    let notes: Vec<Option<String>> = model
        .entities()
        .filter_map(|e| match e {
            Entity::Leader(l) => Some(l.text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        notes,
        [
            Some("Mevcut bina"),
            Some("Ø150 PVC"),
            None,
            Some("Vana"),
            None,
            None,
            None,
            Some("Ada 101"),
            None,
        ]
        .map(|n| n.map(str::to_owned))
    );
    let vana = model
        .blocks()
        .iter()
        .find(|b| b.name == "VANA")
        .expect("VANA");
    assert!(
        vana.entities
            .iter()
            .any(|e| matches!(e, Entity::Leader(l) if l.text.as_deref() == Some("V")))
    );
}

/// One picture of the exchange windows in `out` (`name`-WxH.png).
pub(super) fn shot(app: &mut App, out: &std::path::Path, name: &str, (width, height): (f32, f32)) {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
    let mut update = |app: &mut App, message| {
        let _ = app.update(message);
    };
    snapshot.settle(app, App::view, &mut update);
    let file = out.join(format!("{name}-{width}x{height}.png"));
    snapshot
        .render(app.view(), &app.theme())
        .save(&file)
        .expect("writes the picture");
    println!("{}", file.display());
}

/// Leaders (docs/adr/0146 §8): the window says what became of the LEADERs'
/// MTEXTs, the hookline, the spline path, the MULTILEADERs' other lines and
/// block content; in, every leader with its note; out again, the window
/// says how leaders are written. The web's are `shots.mjs leaders`
/// (import-dxf-leaders…, export-dxf-leaders).
///
/// ```text
/// cargo test -p kentos-desktop exchange::tests::leader_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn leader_screens() {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for size in [(1440.0, 900.0), (1100.0, 650.0)] {
        for mode in ["dark", "light"] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            app.picker = Picker::File(fixture("leaders.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-19-dxf-kilavuzlar"),
                size,
            );
            send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
            app.selection.set(Vec::<kentos_domain::Slot>::new());
            let frame = kentos_render_wgpu::Bounds {
                min_x: -6.0,
                min_y: -24.0,
                max_x: 170.0,
                max_y: 14.0,
            };
            app.viewport.camera.fit(&frame, 24.0);
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-20-dxf-kilavuzlar-alindi"),
                size,
            );
            run(&mut app, "file.export.dxf");
            send(
                &mut app,
                Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
            );
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-21-dxf-ver-kilavuzlar"),
                size,
            );
        }
    }
}

/// A local project's DXF (docs/adr/0165 §2): a file in inches read into a
/// project in millimetres, the window saying the file's unit and that its
/// values come in the project's. The web's are `shots.mjs drawingunit`
/// (unit-dxf-import). Then the file's unit (docs/adr/0257 §4) and Kapalı
/// çoklu çizgiler (docs/adr/0258 §1, 28–29).
///
/// ```text
/// cargo test -p kentos-desktop exchange::tests::unit_screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn unit_screens() {
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for size in [(1440.0, 900.0), (1100.0, 650.0)] {
        for mode in ["dark", "light"] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            {
                let model = &mut app.document.as_mut().expect("open").model;
                let settings = kentos_commands::ProjectSettings {
                    srid: 0,
                    drawing_unit: Some(kentos_commands::DrawingUnit::Mm),
                    ..model.settings().clone()
                };
                model.set_settings(settings);
            }
            app.picker = Picker::File(fixture("units.dxf"));
            run(&mut app, "file.import.dxf");
            shot(&mut app, &out, &format!("aktar-{mode}-22-dxf-birim"), size);

            // Dosyanın birimi (docs/adr/0257 §4): declared, declared none and chosen, ignored by a
            // project with a coordinate system, blocks in another unit.
            let local = |app: &mut App, unit: Option<kentos_commands::DrawingUnit>| {
                let model = &mut app.document.as_mut().expect("open").model;
                let settings = kentos_commands::ProjectSettings {
                    srid: 0,
                    drawing_unit: unit,
                    ..model.settings().clone()
                };
                model.set_settings(settings);
            };
            local(&mut app, None);
            app.picker = Picker::File(fixture("dxf-units/mm.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-23-dxf-birim-bildirilen"),
                size,
            );
            local(&mut app, Some(kentos_commands::DrawingUnit::Mm));
            app.picker = Picker::File(fixture("dxf-units/unitless.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-24-dxf-birim-bildirmeyen"),
                size,
            );
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::FileUnit(Some(
                    kentos_commands::FileUnit::Cm,
                ))),
            );
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-25-dxf-birim-secilen"),
                size,
            );
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            app.picker = Picker::File(fixture("dxf-units/mm.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-26-dxf-birim-sistemli"),
                size,
            );
            app.picker = Picker::File(fixture("dxf-units/block-units.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-27-dxf-blok-birimi"),
                size,
            );
            // Kapalı çoklu çizgiler (docs/adr/0258 §1): the project type's choice, then a closed line chosen.
            app.picker = Picker::File(fixture("dxf-import/closed.dxf"));
            run(&mut app, "file.import.dxf");
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-28-dxf-kapali-cizgiler"),
                size,
            );
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::Closed(Some(
                    kentos_commands::ClosedPolylines::Line,
                ))),
            );
            shot(
                &mut app,
                &out,
                &format!("aktar-{mode}-29-dxf-kapali-cizgi-secilen"),
                size,
            );
        }
    }
}

/// A DXF's closed polylines (docs/adr/0258 §1): into a project that is not
/// CAD they go in as areas, the window saying a wide one's widths are lost; Kapalı çizgi
/// chosen, the file is read again and they go in closed lines with their
/// widths; a CAD project takes them as lines without being asked, and Alan
/// chosen there makes them areas again.
#[test]
fn closed_polylines_go_in_as_the_window_says() {
    // (area, closed, wide) of the file's layer's objects, in the drawing's order.
    let walls = |app: &App| -> Vec<(bool, bool, bool)> {
        let model = &app.document.as_ref().expect("open").model;
        let layer = model
            .layers()
            .leaves()
            .into_iter()
            .find(|l| l.name == "DUVAR")
            .expect("the file's layer")
            .id
            .clone();
        model
            .by_layer(&layer)
            .map(|e| match e {
                Entity::Polygon(p) => (true, p.closed, p.widths.is_some()),
                Entity::Polyline(p) => (false, p.closed, p.widths.is_some()),
                other => panic!("{other:?}"),
            })
            .collect()
    };
    let import = |cad: bool, chosen: Option<kentos_commands::ClosedPolylines>| {
        let mut app = app_with_drawing();
        {
            let model = &mut app.document.as_mut().expect("open").model;
            let settings = kentos_commands::ProjectSettings {
                srid: 0,
                drawing_unit: Some(kentos_commands::DrawingUnit::Mm),
                ..model.settings().clone()
            };
            model.set_settings(settings);
        }
        if cad {
            crate::files_testing::make_cad(&mut app);
        }
        app.picker = Picker::File(fixture("dxf-import/closed.dxf"));
        run(&mut app, "file.import.dxf");
        if chosen.is_some() {
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::Closed(chosen)),
            );
        }
        let Some(Window::DrawingImport(state)) = &app.exchange else {
            panic!("the DXF window");
        };
        let noted = format!("{state:?}").contains("Genişlikli kapalı çoklu çizgi");
        if noted {
            send(
                &mut app,
                Event::DrawingImport(drawing_import::Event::AllowPolylineLoss),
            );
        }
        send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
        assert_eq!(app.dialog, None, "the window closes after the import");
        (app, noted)
    };
    use kentos_commands::ClosedPolylines::{Area, Line};
    // The room, the open wide wall, the closed wide wall.
    let areas = [
        (true, false, false),
        (false, false, true),
        (true, false, false),
    ];
    let lines = [
        (false, true, false),
        (false, false, true),
        (false, true, true),
    ];
    for (cad, chosen, objects, noted) in [
        (false, None, areas, true),
        (false, Some(Line), lines, false),
        (true, None, lines, false),
        (true, Some(Area), areas, true),
    ] {
        let (app, said) = import(cad, chosen);
        assert_eq!(walls(&app), objects, "{cad} {chosen:?}");
        assert_eq!(said, noted, "{cad} {chosen:?}");
    }
}

/// A DXF goes in by `file.import.dxf` (docs/adr/0257 §3, §4): a file that
/// declares no unit is read in the project's; Dosyanın birimi reads it again
/// in the unit chosen; İçe aktar writes with the command, whose row the
/// journal keeps with the window's choices.
#[test]
fn a_dxf_goes_in_by_its_command_in_the_unit_chosen() {
    let mut app = app_with_drawing();
    {
        let model = &mut app.document.as_mut().expect("open").model;
        let settings = kentos_commands::ProjectSettings {
            srid: 0,
            drawing_unit: None,
            ..model.settings().clone()
        };
        model.set_settings(settings);
    }
    app.picker = Picker::File(fixture("dxf-units/unitless.dxf"));
    run(&mut app, "file.import.dxf");
    let decided = |app: &App| match &app.exchange {
        Some(Window::DrawingImport(s)) => format!("{s:?}"),
        _ => panic!("the DXF window"),
    };
    assert!(
        decided(&app).contains("source: Project"),
        "{}",
        decided(&app)
    );
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::FileUnit(Some(
            kentos_commands::FileUnit::Mm,
        ))),
    );
    assert!(decided(&app).contains("source: Chosen"), "read again");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(app.dialog, None, "the window closes after the import");
    let model = &app.document.as_ref().expect("open").model;
    let wall = model
        .entities()
        .find_map(|e| match e {
            Entity::Line(l) if l.base.layer_id.starts_with("import-") => Some((l.a, l.b)),
            _ => None,
        })
        .expect("the wall");
    assert_eq!((wall.0.x, wall.1.x), (0.0, 4.0), "4000 mm");
    let row = model.journal().last().expect("a row");
    assert_eq!(row.command.as_deref(), Some("file.import.dxf"));
    assert_eq!(row.label.as_deref(), Some("DXF: unitless.dxf"));
    let input = row.input.clone().expect("the input");
    assert_eq!(input["fileUnit"], "mm");
    assert!(
        input["path"]
            .as_str()
            .is_some_and(|p| p.ends_with("dxf-units/unitless.dxf")),
        "{input}"
    );
}

/// A DXF's attribute definitions come in with its blocks (docs/adr/0144 §7):
/// ROGAR's NO, KOT and ORTA; its first insert holds the ATTRIBs' values.
#[test]
fn a_dxfs_attribute_definitions_come_in_with_its_blocks() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("attributes.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let model = &app.document.as_ref().expect("open").model;
    let rogar = model
        .blocks()
        .iter()
        .find(|b| b.name == "ROGAR")
        .expect("ROGAR");
    let tags: Vec<&str> = rogar.attributes.iter().map(|a| a.tag.as_str()).collect();
    assert_eq!(tags, ["NO", "KOT", "ORTA"]);
    let valued = model.entities().find_map(|e| match e {
        Entity::Insert(i) if i.block == rogar.id && !i.base.attrs.is_empty() => {
            i.base.attrs.get("NO").cloned()
        }
        _ => None,
    });
    assert_eq!(valued.as_deref(), Some("R-12"));
}

/// A block's attributes go out to DXF as ATTDEF and ATTRIB and come back
/// (docs/adr/0144 §7): attributes.dxf imported, written as a DXF and read
/// again gives ROGAR's attribute definitions, and each insert the values it
/// showed (a default shown comes back as its value) and its other attributes.
#[test]
fn a_blocks_attributes_go_out_to_dxf_and_come_back() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("attributes.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let dir = scratch("export-dxf-attributes");
    let path = dir.join("oznitelikler.dxf");
    app.picker = Picker::File(path.clone());
    run(&mut app, "file.export.dxf");
    send(
        &mut app,
        Event::DxfExport(dxf_export::Event::Scope(dxf_export::Scope::All)),
    );
    send(&mut app, Event::DxfExport(dxf_export::Event::Run));
    assert!(
        said(&app, "“oznitelikler.dxf” yazıldı:"),
        "{}",
        last_said(&app)
    );
    let back =
        kentos_formats::dxf::read(&std::fs::read(&path).expect("written"), &Default::default())
            .expect("reads");
    let _ = std::fs::remove_dir_all(&dir);
    let model = &app.document.as_ref().expect("open").model;
    let rogar = model
        .blocks()
        .iter()
        .find(|b| b.name == "ROGAR")
        .expect("ROGAR");
    let written = back
        .blocks
        .iter()
        .find(|b| b.name == "ROGAR")
        .expect("ROGAR written");
    assert_eq!(written.attributes, rogar.attributes);
    let mine: Vec<&kentos_commands::InsertEntity> = model
        .entities()
        .filter_map(|e| match e {
            Entity::Insert(i) if i.block == rogar.id => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(mine.len(), 2);
    for i in mine {
        let theirs = back
            .entities
            .iter()
            .find_map(|e| match e {
                Entity::Insert(t) if t.block == written.id && t.p == i.p => Some(t),
                _ => None,
            })
            .expect("the insert written");
        let mut shown = i.base.attrs.clone();
        for a in &rogar.attributes {
            let value = i
                .base
                .attrs
                .get(&a.tag)
                .filter(|v| !v.is_empty())
                .or(a.value.as_ref())
                .cloned()
                .unwrap_or_default();
            shown.insert(a.tag.clone(), value);
        }
        assert_eq!(theirs.base.attrs, shown, "{:?}", i.p);
    }
}

fn blocks_of(app: &App) -> Vec<String> {
    let model = &app.document.as_ref().expect("open").model;
    model.blocks().iter().map(|b| b.name.clone()).collect()
}

fn inserts(app: &App) -> usize {
    let model = &app.document.as_ref().expect("open").model;
    model
        .entities()
        .filter(|e| matches!(e, Entity::Insert(_)))
        .count()
}

/// A DXF's blocks go in as definitions its inserts place, in the import's one
/// step, each under a name the drawing does not have yet; Blokları patlat
/// reads the file again and opens every insert (docs/adr/0144 §5).
#[test]
fn a_dxfs_blocks_go_in_as_definitions_and_blokları_patlat_opens_them() {
    let mut app = app_with_drawing();
    let (before, had) = (count(&app), blocks_of(&app));
    app.picker = Picker::File(fixture("blocks.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(app.dialog, None, "{:?}", app.exchange);
    assert_eq!(
        blocks_of(&app)[had.len()..],
        ["NO", "KAPI", "DAIRE", "KENDI"]
    );
    // DAIRE's, kept with its own y factor (docs/adr/0315 §3), and KENDI's; KAPI carries a height and stands at 100:
    // opened, its point at 101.5 as the file puts it (docs/adr/2100 §2).
    assert_eq!(inserts(&app), 2);
    assert!(
        app.log.lines().any(|l| l
            .text
            .contains("; 4 blok tanımı eklendi. Tek adımda geri alınabilir.")),
        "{}",
        last_said(&app)
    );

    // The same file again: its names are taken now.
    app.picker = Picker::File(fixture("blocks.dxf"));
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(
        blocks_of(&app)[had.len() + 4..],
        ["NO (2)", "KAPI (2)", "DAIRE (2)", "KENDI (2)"]
    );
    assert!(said(
        &app,
        "“blocks.dxf” içindeki 4 bloğun adı çizimde vardı; yeni adla alındı: “NO” → “NO (2)”, “KAPI” → “KAPI (2)”"
    ));
    assert_eq!(inserts(&app), 4);

    // Each import is one step; then Blokları patlat: no definition, no insert.
    let _ = app.update(Message::Run("edit.undo"));
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!((count(&app), blocks_of(&app)), (before, had.clone()));
    app.picker = Picker::File(fixture("blocks.dxf"));
    run(&mut app, "file.import.dxf");
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Explode),
    );
    let Some(Window::DrawingImport(state)) = &app.exchange else {
        panic!("the DXF window");
    };
    assert!(format!("{state:?}").contains("reading: None"), "read again");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(blocks_of(&app), had);
    assert_eq!(inserts(&app), 0);
    assert!(count(&app) > before);
    // A new window keeps blocks; “Başka dosya…” keeps the window's choice.
    let explode = |app: &App| match &app.exchange {
        Some(Window::DrawingImport(state)) => format!("{state:?}").contains("explode: true"),
        _ => panic!("the DXF window"),
    };
    app.picker = Picker::File(fixture("blocks.dxf"));
    run(&mut app, "file.import.dxf");
    assert!(!explode(&app));
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Explode),
    );
    app.picker = Picker::File(fixture("entities.dxf"));
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Another),
    );
    assert!(explode(&app));
}

/// A DXF of `n` lines on one layer, 1 m apart: large enough to go in a frame at a time.
fn many_lines(n: usize) -> String {
    let mut s = String::from("0\nSECTION\n2\nENTITIES\n");
    for i in 0..n {
        let y = 4_400_000.0 + i as f64;
        s.push_str(&format!(
            "0\nLINE\n8\nCIZGI\n10\n500000\n20\n{y}\n11\n500010\n21\n{y}\n"
        ));
    }
    s.push_str("0\nENDSEC\n0\nEOF\n");
    s
}

fn frame(app: &mut App) {
    send(app, Event::DrawingImport(drawing_import::Event::Frame));
}

#[test]
fn an_ncz_goes_in_with_its_smart_objects_drawn_as_symbols_and_zoning_signs() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("ncz/07-akilli-nesneler.ncz"));
    let before = count(&app);
    run(&mut app, "file.import.ncz");
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::exchange::EXCHANGE
        )))
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(app.dialog, None, "{:?}", app.exchange);
    let model = &app.document.as_ref().expect("open").model;
    assert_eq!(
        model.len() - before,
        16,
        "seven zoning signs (docs/adr/9379; TAKS/KAKS one sign, 9399), the roads' widths and the function's name as plan signs (docs/adr/9384), the note drawn, an unknown class a point"
    );
    let group = model
        .layers()
        .nodes()
        .iter()
        .find(|n| n.name == "07-akilli-nesneler.ncz")
        .expect("a group named after the file");
    let names: Vec<&str> = group.children.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "SM_YERLESIM",
            "SM_YAPILASMA",
            "SM_YOL",
            "SM_NOT",
            "SM_FONKADI"
        ]
    );
    // A settlement is a zoning sign: the system library's building order sign, its values the zoning profile's fields.
    let layer = &group.children[0].id;
    let sign = model
        .by_layer(layer)
        .find(|e| matches!(e, Entity::Point(_)))
        .expect("a sign");
    assert_eq!(
        sign.base().symbol.as_deref(),
        Some("mpyy.uip.yapi-duzeni.kat-adedi")
    );
    let attrs = &sign.base().attrs;
    assert_eq!(
        attrs.get("Akıllı nesne").map(String::as_str),
        Some("Yerleşim")
    );
    assert_eq!(attrs.get("Nizam").map(String::as_str), Some("A"));
    assert_eq!(attrs.get("OnCekme").map(String::as_str), Some("5"));
    assert!(
        app.log.lines().any(|l| l.text.contains("16 nesne")),
        "{}",
        last_said(&app)
    );
    // No decision layer: the signs read their own values, and the log says how to bind them.
    assert!(
        said(
            &app,
            "“07-akilli-nesneler.ncz” içindeki 10 imar işareti kendi değerlerini okuyor"
        ),
        "{}",
        last_said(&app)
    );
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(count(&app), before, "one undo step");
}

#[test]
fn an_ncz_in_another_zone_waits_for_the_user_to_say_its_system() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("ncz/01-her-tur.ncz"));
    let before = count(&app);
    run(&mut app, "file.import.ncz");
    // The file says ITRF, 3°, meridian 39: TUREF / TM39, while the project is TM36.
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app), before, "nothing goes in");
    assert_eq!(
        app.dialog,
        Some(Dialog::Own(crate::dialogs::Shown(
            &crate::exchange::EXCHANGE
        )))
    );
    let project = app.document.as_ref().expect("open").settings().srid;
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Crs(project)),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app) - before, 18);
}

#[test]
fn a_large_import_goes_in_a_frame_at_a_time_as_one_step_and_durdur_takes_it_back() {
    let n = drawing_import::AT_ONCE + 10_000;
    let dir = scratch("buyuk-ice-aktarma");
    let path = dir.join("cizgiler.dxf");
    std::fs::write(&path, many_lines(n)).expect("written");
    let mut app = app_with_drawing();
    app.picker = Picker::File(path.clone());
    let before = count(&app);
    assert!(
        !app.document.as_ref().expect("open").model.can_undo(),
        "a fresh drawing"
    );

    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert!(
        app.importing.is_some(),
        "a large file goes in a frame at a time"
    );
    assert_eq!(app.dialog, None, "the window gives way to the panel");
    // Meanwhile nothing else edits the drawing: the command waits.
    let _ = app.update(Message::Run("edit.undo"));
    assert!(app.importing.is_some());
    let mut frames = 0;
    while app.importing.is_some() {
        frame(&mut app);
        frames += 1;
        assert!(frames < 10_000, "the import ends");
    }
    assert!(frames > 1, "more than one frame");
    assert_eq!(count(&app) - before, n);
    // One undo step takes every object and the layers made for them.
    let model = &mut app.document.as_mut().expect("open").model;
    assert_eq!(model.undo().as_deref(), Some("DXF: cizgiler.dxf"));
    assert!(!model.can_undo(), "one undo step");
    assert_eq!(count(&app), before);
    let model = &app.document.as_ref().expect("open").model;
    assert!(
        !model
            .layers()
            .nodes()
            .iter()
            .any(|n| n.name == "cizgiler.dxf")
    );

    // Durdur half way: every object and layer it made goes, and no step is left.
    app.picker = Picker::File(path);
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    frame(&mut app);
    assert!(count(&app) > before, "some went in");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Stop));
    assert!(app.importing.is_none());
    assert_eq!(count(&app), before);
    let model = &app.document.as_ref().expect("open").model;
    assert!(!model.can_undo(), "no step recorded");
    assert!(
        !model
            .layers()
            .nodes()
            .iter()
            .any(|n| n.name == "cizgiler.dxf")
    );
    assert!(said(&app, "“cizgiler.dxf” içe aktarılması durduruldu"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A real Netcad NCZ imported as the user imports it, with pictures of the
/// window, of the drawing filling in and of the plan when it is in, and each
/// frame of the writing timed (the UI thread: the app's slice, the view, the
/// picture). Needs the file, which is not in the repository:
///
/// ```text
/// KENTOS_NCZ=/path/plan.ncz KENTOS_SNAPSHOT_BACKEND=wgpu \
///   cargo test --release -p kentos-desktop exchange::tests::ncz_screens -- --ignored --nocapture
/// ```
///
/// `KENTOS_NCZ_AT=easting,northing` also takes a close-up 300 m across there.
#[test]
#[ignore = "pictures and timings for the owner, with a real file, run by hand"]
fn ncz_screens() {
    use std::time::Instant;

    use iced::Size;
    use kentos_render_wgpu::Bounds;
    use kentos_ui::snapshot::Snapshot;

    let Ok(path) = std::env::var("KENTOS_NCZ") else {
        eprintln!("KENTOS_NCZ yok: bir .ncz dosyasının yolunu verin");
        return;
    };
    let out = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    let size = Size::new(1440.0, 900.0);
    let mut snapshot = Snapshot::new(size).expect("a renderer");
    let mut app = app_with_drawing();
    app.picker = Picker::File(PathBuf::from(&path));
    fn shot(snapshot: &mut Snapshot, out: &std::path::Path, app: &mut App, name: &str) {
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(app, App::view, &mut update);
        let file = out.join(format!("{name}.png"));
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
    let t = Instant::now();
    run(&mut app, "file.import.ncz");
    println!("okuma: {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
    shot(&mut snapshot, &out, &mut app, "ncz-1-pencere");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert!(app.importing.is_some(), "a large file");
    let (mut frames, mut worst, mut total, mut halfway) = (0usize, 0.0f64, 0.0f64, false);
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
    while app.importing.is_some() {
        let t = Instant::now();
        frame(&mut app);
        let a = ms(t);
        let t1 = Instant::now();
        let element = app.view();
        let v = ms(t1);
        let t2 = Instant::now();
        let _ = snapshot.render(element, &app.theme());
        let r = ms(t2);
        let all = ms(t);
        if all > 0.0 {
            println!("  kare {frames}: uygulama {a:.0} ms, görünüm {v:.0} ms, çizim {r:.0} ms");
        }
        worst = worst.max(all);
        total += all;
        frames += 1;
        if !halfway && frames >= 12 && app.importing.is_some() {
            halfway = true;
            shot(&mut snapshot, &out, &mut app, "ncz-2-yazilirken");
        }
    }
    println!(
        "yazma: {frames} kare, kare başına ort. {:.1} ms, en çok {worst:.1} ms, toplam {total:.0} ms",
        total / frames as f64
    );
    println!("{}", last_said(&app));
    shot(&mut snapshot, &out, &mut app, "ncz-3-bitti");
    if let Ok(at) = std::env::var("KENTOS_NCZ_AT") {
        let v: Vec<f64> = at
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if let [x, y] = v[..] {
            app.viewport.show(&Bounds {
                min_x: x - 150.0,
                min_y: y - 95.0,
                max_x: x + 150.0,
                max_y: y + 95.0,
            });
            shot(&mut snapshot, &out, &mut app, "ncz-4-semboller");
        }
    }
}

#[test]
fn polyline_loss_preview_requires_explicit_acceptance_and_each_new_file_resets_it() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("cad-io/ocs-0-width.dxf"));
    let before = count(&app);
    run(&mut app, "file.import.dxf");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(
        count(&app),
        before,
        "preview is not permission to flatten a source"
    );
    assert!(matches!(app.exchange, Some(Window::DrawingImport(_))));
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::AllowPolylineLoss),
    );
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Explode),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(
        count(&app),
        before,
        "changed read options need a fresh acceptance"
    );
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::AllowPolylineLoss),
    );
    // Picking another file, even the same path, needs a fresh acceptance.
    app.picker = Picker::File(fixture("cad-io/ocs-1-width.dxf"));
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Another),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app), before);
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::AllowPolylineLoss),
    );
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    assert_eq!(count(&app), before + 1);
    assert!(app.exchange.is_none());
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(count(&app), before);
}

#[test]
fn import_scale_framing_keeps_a_four_millimetre_part_visible_within_camera_limits() {
    let mut app = app_with_drawing();
    app.viewport.update(
        crate::viewport::Event::Resized(iced::Rectangle {
            x: 0.,
            y: 0.,
            width: 1000.,
            height: 700.,
        }),
        None,
    );
    app.zoom_to_bounds(&kentos_commands::Bounds {
        min_x: 10.,
        min_y: 20.,
        max_x: 10.004,
        max_y: 20.003,
    });
    let view = app.viewport.named("small");
    assert!(view.width <= 0.201 && view.height <= 0.141, "{view:?}"); // At the camera limit the 4 mm part spans 20 logical pixels, rather than vanishing in 20 m.
    assert!((view.center.x - 10.002).abs() < 1e-9 && (view.center.y - 20.0015).abs() < 1e-9);
}

/// GIS-052 (docs/adr/1109): the TM39 NCZ in the TM36 project goes in moved when “Projenin sistemine çevir” is asked:
/// the points land where an independent transform puts them (pyproj,
/// TUREF / TM39 → TUREF / TM36), the objects that do not move exactly are left out and said; one undo step.
#[test]
fn an_ncz_in_another_zone_goes_in_moved_when_asked() {
    let mut app = app_with_drawing();
    app.picker = Picker::File(fixture("ncz/01-her-tur.ncz"));
    let before = count(&app);
    run(&mut app, "file.import.ncz");
    let Some(super::Window::DrawingImport(s)) = &app.exchange else {
        panic!("the window")
    };
    let first = s
        .result
        .as_ref()
        .expect("read")
        .entities
        .iter()
        .find_map(|e| match e {
            kentos_commands::Entity::Point(p) => Some((p.p.x, p.p.y, p.base.label.clone())),
            _ => None,
        })
        .expect("a point");
    send(
        &mut app,
        Event::DrawingImport(drawing_import::Event::Convert(true)),
    );
    let mut shot = crate::files_testing::pictured(iced::Size::new(1440., 1000.));
    shot.settle(&mut app, App::view, &mut |app: &mut App, m| {
        drop(app.update(m))
    });
    crate::files_testing::evidence(&mut shot, &app, "cbs-kullanim", "gis-052-ncz-cevir");
    send(&mut app, Event::DrawingImport(drawing_import::Event::Run));
    let added = count(&app) - before;
    assert!(
        added > 0 && added < 18,
        "the straight ones moved, the rest left out: {added}"
    );
    let model = &app.document.as_ref().expect("open").model;
    let moved = model
        .entities()
        .find_map(|e| match e {
            kentos_commands::Entity::Point(p) if p.base.label == first.2 => Some((p.p.x, p.p.y)),
            _ => None,
        })
        .expect("the point moved");
    // pyproj (PROJ 9, EPSG:5257 → EPSG:5256) puts 1284 (421 000, 4 448 000) at (676 579.8990742341, 4 449 648.080327207).
    assert!(
        (moved.0 - 676_579.899_074_234_1).abs() < 1e-6
            && (moved.1 - 4_449_648.080_327_207).abs() < 1e-6,
        "{moved:?}"
    );
    assert!(first.0 == 421_000.0 && first.1 == 4_448_000.0);
    let doc = app.document.as_mut().expect("open");
    assert!(doc.model.undo().is_some());
    assert_eq!(count(&app), before, "one undo step");
}
