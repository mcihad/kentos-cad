//! A data layer's edit session on the desktop (docs/adr/9103 §5): opened from Katmanlar, a row drawn, a row taken by
//! Seç and moved, a row deleted by its key, the save written to the GeoPackage and taken out of the drawing, the question
//! before a layer with changes closes and before the drawing is left.

use kentos_interaction::DataRegion;
use kentos_native_application::ExecutionContext;
use kentos_native_application::data_write;

use crate::app::{Dialog, Then};
use crate::data_edits::{Answer, Event};
use crate::data_layers_tests::{answer_pages, node, parcel_point, parcels, read_whole_as};
use crate::files_testing::app_with_drawing;

/// A polygon drawn on `layer` by `cad.entities.create`, as a drawing tool writes it: a new row.
fn draw(app: &mut crate::app::App, layer: &str, x: f64, y: f64) -> kentos_commands::CommandResult<kentos_commands::EntitiesCreated> {
    let p = |dx: f64, dy: f64| serde_json::json!({ "x": x + dx, "y": y + dy });
    let input = serde_json::from_value(serde_json::json!({
        "layerId": layer,
        "objects": [{
            "geometry": { "kind": "polygon", "pts": [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 10.0), p(0.0, 10.0)] },
            "attrs": { "ada": "300", "kullanim": "Yeni" }
        }]
    }))
    .expect("an input");
    let doc = app.document.as_mut().expect("a drawing");
    kentos_native_application::create::execute(&mut ExecutionContext::new(&mut doc.model), input)
}

/// The rows of `keys` as the table holds them now.
fn rows(app: &crate::app::App, layer: &kentos_commands::LayerNode, keys: &[i64]) -> Vec<(i64, kentos_commands::Entity)> {
    let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
    data_write::rows_to_take(layer, &settings, keys, &|| false).expect("read")
}

/// The save the window runs on a thread, run here and its outcome handed back. (Event::Save itself starts its thread
/// at once: sent here, the rows would be written twice.)
fn save(app: &mut crate::app::App, layer: &str) {
    let doc = &app.document.as_ref().expect("a drawing").model;
    let writes = data_write::writes_of(doc, layer).expect("being edited");
    let outcome = data_write::write_group(std::slice::from_ref(&writes), doc.settings(), false)
        .map(|keys| (vec![writes], keys));
    if let Err(failure) = &outcome {
        panic!("not written: {}", failure.message());
    }
    let _ = app.data_edits_event(Event::Saved(vec![layer.to_owned()], Box::new(outcome)));
}

#[test]
fn a_data_layers_changes_wait_in_the_drawing_until_saved_and_are_asked_about_before_it_closes() {
    crate::data_layers::register();
    let path = parcels("oturum", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let id = layer.id.clone();

    // Not being edited: a drawn polygon is refused, nothing written.
    assert!(matches!(draw(&mut app, &id, 486_400.0, 4_420_100.0), kentos_commands::CommandResult::Failed { .. }));
    assert_eq!(app.document.as_ref().expect("a drawing").model.count(&id), 0);

    // Düzenlemeyi başlat: the layer opens and becomes the active one.
    let _ = app.data_edits_event(Event::Start(id.clone()));
    let model = &app.document.as_ref().expect("a drawing").model;
    assert!(model.editing(&id));
    assert_eq!(model.layers().active(), id);

    // A new row drawn; the 22nd parcel taken by Seç's click and moved 3 m east; the 5th deleted by its key.
    assert!(matches!(draw(&mut app, &id, 486_400.0, 4_420_100.0), kentos_commands::CommandResult::Completed { .. }));
    let at = parcel_point(42.0, 42.0);
    app.gis.data_pick.wanted.push(DataRegion::Point { at, reach: 0.5 });
    let _ = app.data_pick_tasks();
    let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
    let keys = crate::data_pick::keys_in(&layer, &settings, DataRegion::Point { at, reach: 0.5 }, 10).expect("keys");
    assert_eq!(keys, vec![22]);
    let taken = data_write::rows_to_take(&layer, &settings, &keys, &|| false).expect("rows");
    let asked = app.gis.data_pick.asked;
    let _ = app.data_pick_event(crate::data_pick::Event::Answered(
        asked,
        vec![crate::data_pick::Got::Rows(id.clone(), taken)],
        Vec::new(),
    ));
    let model = &app.document.as_ref().expect("a drawing").model;
    let slot = *app.selection.ids().first().expect("the taken row is selected");
    let kentos_commands::Entity::Polygon(mut p) = model.get(slot).cloned().expect("its object") else {
        panic!("a parcel is an area");
    };
    for v in &mut p.pts {
        v.x += 3.0;
    }
    let doc = app.document.as_mut().expect("a drawing");
    assert!(doc.model.update(slot, kentos_commands::Entity::Polygon(p)));
    assert_eq!(doc.model.delete_data_rows(&id, &[5]), Ok(1));
    let c = doc.model.data_changes(&id);
    assert_eq!((c.added.len(), c.changed.len(), c.deleted.len()), (1, 1, 1));
    assert_eq!(crate::data_edits::counts_words(1, 1, 1), "1 yeni, 1 değişen, 1 silinen satır");

    // Değişiklikleri kaydet: one transaction; what was written leaves the drawing, the layer stays open.
    save(&mut app, &id);
    let model = &app.document.as_ref().expect("a drawing").model;
    assert_eq!(model.count(&id), 0, "the rows are in the table now");
    assert!(model.editing(&id) && !model.data_modified(&id));
    assert!(rows(&app, &layer, &[5]).is_empty(), "the 5th is gone");
    let moved = rows(&app, &layer, &[22]);
    let kentos_commands::Entity::Polygon(p) = &moved[0].1 else {
        panic!("an area");
    };
    assert!(p.pts.iter().any(|v| (v.x - (486_500.0 + 30.0 + 3.0)).abs() < 1e-6), "{:?}", p.pts);
    let new = rows(&app, &layer, &[41]);
    assert_eq!(new.len(), 1, "the new row took the next key");
    assert_eq!(new[0].1.base().attrs.get("kullanim").map(String::as_str), Some("Yeni"));

    // Düzenlemeyi bitir with a change: asked; Kaydetme lets it go and closes the layer.
    assert!(matches!(draw(&mut app, &id, 486_420.0, 4_420_100.0), kentos_commands::CommandResult::Completed { .. }));
    let _ = app.data_edits_event(Event::Stop(id.clone()));
    assert_eq!(app.dialog, Some(Dialog::Gis(crate::gis::GisDialogKind::DataEdits)));
    let _ = app.data_edits_question();
    let _ = app.data_edits_event(Event::Answer(Answer::Discard));
    let model = &app.document.as_ref().expect("a drawing").model;
    assert!(!model.editing(&id) && model.count(&id) == 0);
    assert!(rows(&app, &layer, &[42]).is_empty(), "nothing more was written");

    // Leaving the drawing with a change: asked first; Vazgeç leaves everything as it was.
    let _ = app.data_edits_event(Event::Start(id.clone()));
    assert!(matches!(draw(&mut app, &id, 486_420.0, 4_420_100.0), kentos_commands::CommandResult::Completed { .. }));
    let _ = app.leave(Then::CloseTab);
    assert_eq!(app.dialog, Some(Dialog::Gis(crate::gis::GisDialogKind::DataEdits)));
    let _ = app.data_edits_event(Event::Answer(Answer::Cancel));
    let model = &app.document.as_ref().expect("a drawing").model;
    assert!(model.editing(&id) && model.data_modified(&id));
    assert!(app.dialog.is_none());
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_box_of_sec_keeps_the_rows_wholly_inside_it_or_meeting_it() {
    crate::data_layers::register();
    let path = parcels("cerceve", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
    // From inside the first parcel to inside the 23rd: only the 22nd (second row, second column) lies wholly inside.
    let (a, b) = (parcel_point(5.0, 5.0), parcel_point(65.0, 65.0));
    let window = crate::data_pick::keys_in(&layer, &settings, DataRegion::Box { a, b, crossing: false }, 100).expect("keys");
    assert_eq!(window, vec![22]);
    let mut crossing =
        crate::data_pick::keys_in(&layer, &settings, DataRegion::Box { a, b, crossing: true }, 100).expect("keys");
    crossing.sort_unstable();
    assert_eq!(crossing, vec![1, 2, 3, 21, 22, 23]);
    // Past the most a session takes: refused with the count.
    let refused = crate::data_pick::keys_in(&layer, &settings, DataRegion::Box { a, b, crossing: true }, 3);
    assert!(refused.is_err_and(|why| why.contains("en çok 3 satır")));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_layer_being_edited_is_read_whole_and_kept_for_the_snap() {
    crate::data_layers::register();
    let path = parcels("kenet", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    // Not edited and not labelled: nothing kept. Edited: the read's rows, whole.
    assert!(read_whole_as(&crate::data_view::DataView::new(), &app, &layer, false).is_none());
    let (_, _, doc) = read_whole_as(&crate::data_view::DataView::new(), &app, &layer, true).expect("kept");
    assert_eq!(doc.len(), 40);
    // The 22nd parcel's corner (its second row, second column), snapped from a hair away: the row's own vertex.
    let spatial = kentos_interaction::Spatial::of(&doc);
    let corner = parcel_point(30.0, 30.0);
    let near = kentos_interaction::Vec2::new(corner.x + 0.2, corner.y - 0.15);
    let endpoint = kentos_interaction::snap_kinds(|k| k == "snap.endpoint");
    let hit = spatial.snap_ex(near, 0.5, endpoint, None, &Default::default()).expect("a snap");
    assert_eq!((hit.point.x, hit.point.y), (corner.x, corner.y));
    let _ = std::fs::remove_file(&path);
}

/// A measuring tool runs (docs/adr/9351): a layer neither edited nor labelled keeps its read's rows whole for the snap
/// too, so Mesafe ölç lands on a parcel's corner.
#[test]
fn a_measuring_tool_keeps_every_shown_layer_for_the_snap() {
    crate::data_layers::register();
    let path = parcels("olcum-kenet", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let view = crate::data_view::DataView::new();
    view.snap_all(true);
    let (_, _, doc) = read_whole_as(&view, &app, &layer, false).expect("kept while measuring");
    assert_eq!(doc.len(), 40);
    let spatial = kentos_interaction::Spatial::of(&doc);
    let corner = parcel_point(30.0, 30.0);
    let near = kentos_interaction::Vec2::new(corner.x + 0.2, corner.y - 0.15);
    let endpoint = kentos_interaction::snap_kinds(|k| k == "snap.endpoint");
    let hit = spatial.snap_ex(near, 0.5, endpoint, None, &Default::default()).expect("a snap");
    assert_eq!((hit.point.x, hit.point.y), (corner.x, corner.y));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn a_cell_of_an_edited_layer_takes_its_row_and_writes_the_value_into_the_session() {
    use crate::features::data::DataEvent;
    crate::data_layers::register();
    let path = parcels("hucre", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let id = layer.id.clone();
    app.gis.features.layer = Some(id.clone());
    app.command_expanded = true;
    app.bottom_tab = crate::bottom::BottomTab::Table;
    let _ = app.data_table_event(DataEvent::Range(0, 12));
    answer_pages(&mut app);

    // Not being edited: the double click says how to start, no editor opens.
    let _ = app.data_table_event(DataEvent::Edit(3, "kullanim".into()));
    assert!(app.gis.features.data.cell_editing().is_none());

    let _ = app.data_edits_event(Event::Start(id.clone()));
    let _ = app.data_table_event(DataEvent::Edit(3, "kullanim".into()));
    assert_eq!(app.gis.features.data.cell_editing(), Some((3, "kullanim".to_owned(), "Konut".to_owned())));
    let _ = app.data_table_event(DataEvent::Input("Okul".into()));
    // Enter: the row is not taken yet, so it is read off the thread; here read and handed back.
    let _ = app.data_table_event(DataEvent::Enter);
    let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
    let row = data_write::rows_to_take(&layer, &settings, &[3], &|| false);
    let _ = app.data_table_event(DataEvent::Taken(1, 3, "kullanim".into(), Some("Okul".into()), row));
    let model = &app.document.as_ref().expect("a drawing").model;
    let c = model.data_changes(&id);
    assert_eq!((c.added.len(), c.changed.len(), c.deleted.len()), (0, 1, 0));
    assert_eq!(c.changed[0].now.base().attrs.get("kullanim").map(String::as_str), Some("Okul"));
    // Taken now: the next cell of the row is written at once.
    let _ = app.data_table_event(DataEvent::Edit(3, "ada".into()));
    let _ = app.data_table_event(DataEvent::Input("999".into()));
    let _ = app.data_table_event(DataEvent::Enter);
    let model = &app.document.as_ref().expect("a drawing").model;
    let c = model.data_changes(&id);
    assert_eq!(c.changed[0].now.base().attrs.get("ada").map(String::as_str), Some("999"));
    assert!(model.can_undo(), "each value is an undo step");

    save(&mut app, &id);
    let saved = rows(&app, &layer, &[3]);
    let attrs = &saved[0].1.base().attrs;
    assert_eq!(attrs.get("kullanim").map(String::as_str), Some("Okul"));
    assert_eq!(attrs.get("ada").map(String::as_str), Some("999"));

    // Saved: the row left the drawing, so the table reads its rows again where it is; the rows read before stay shown
    // until the new ones come.
    let _ = app.data_table_tasks();
    let again = app.gis.features.data.pending();
    assert!(again.iter().any(|(_, page, _)| *page == 0), "the first page read again: {again:?}");
    let shown = |app: &crate::app::App| app.gis.features.data.row(2).map(|r| (r.key, r.attrs.get("kullanim").cloned()));
    assert_eq!(shown(&app), Some((3, Some("Konut".to_owned()))), "the rows read before, meanwhile");
    for (generation, page, input) in again {
        let node = app.data_table_layer().expect("a data layer in the table");
        let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
        let answer = kentos_native_application::layers_rows::read(&node, &settings, &input, &|| false)
            .map(Box::new)
            .map_err(|e| e.message);
        let _ = app.data_table_event(DataEvent::Answered(generation, page, answer));
    }
    assert_eq!(shown(&app), Some((3, Some("Okul".to_owned()))), "the table's row as written");
    let _ = app.data_table_tasks();
    assert!(app.gis.features.data.pending().is_empty(), "read once");
    let _ = std::fs::remove_file(&path);
}

/// The view asked as the drawing area asks it each frame: the layer's writes from the drawing, a view that has not
/// stopped moving when `settled` is false.
fn want(view: &crate::data_view::DataView, app: &crate::app::App, layer: &kentos_commands::LayerNode, settled: bool) {
    let doc = &app.document.as_ref().expect("a drawing").model;
    let look = kentos_plot::layers::Look {
        line_types: Default::default(),
        palette: kentos_native_style::StylePalette::graphite(),
        symbol_scale: 1000.0,
        screen: false,
        hairlines: false,
        hold_weights: true,
        fixed_weights: false,
        weight_scale: 1.0,
        origin: kentos_render_wgpu::scene::scene_origin(app.document.as_ref().expect("a drawing")),
        view_build: Default::default(),
        view_colors: Default::default(),
        phasing: Default::default(),
        reading_unit: kentos_native_style::reading_unit(doc.settings()),
    };
    let bounds = kentos_geometry_core::geometry::Bounds { min_x: 486_380.0, min_y: 4_420_080.0, max_x: 487_150.0, max_y: 4_420_300.0 };
    view.want(
        &[layer],
        doc.settings(),
        doc.styles(),
        &bounds,
        1.0,
        &look,
        &kentos_native_style::library::StyleLibrary::default(),
        settled,
        &|l| doc.data_hidden(l),
        &|l| doc.editing(l),
        &|l| doc.data_written_on(l),
    );
}

/// Waits until the view's drawn read is another than `before`; the objects it keeps (the layer is being edited).
fn drawn_after(view: &crate::data_view::DataView, layer: &str, before: Option<u64>) -> usize {
    let start = std::time::Instant::now();
    let mut kept = 0;
    loop {
        if let Some((_, _, doc)) = view.take_labels().into_iter().find(|(l, _, _)| l == layer) {
            kept = doc.len();
        }
        if view.drawn_read(layer).is_some() && view.drawn_read(layer) != before && kept > 0 {
            return kept;
        }
        assert!(start.elapsed() < std::time::Duration::from_secs(30), "the read is drawn");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

/// A saved object stays on the screen: the save takes it out of the drawing, the view draws it as written at once and
/// reads the table again without waiting for a pan or a zoom; once that read is whole the row is drawn from the table
/// and what was held goes.
#[test]
fn a_saved_object_stays_on_the_screen_while_the_table_is_read_again() {
    crate::data_layers::register();
    let path = parcels("kalici", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let id = layer.id.clone();
    let _ = app.data_edits_event(Event::Start(id.clone()));
    let view = crate::data_view::DataView::new();
    want(&view, &app, &layer, true);
    assert_eq!(drawn_after(&view, &id, None), 40, "the table's rows");
    let first = view.drawn_read(&id);
    let parts = view.parts(&id).len();

    // A new row drawn and saved: it leaves the drawing, the layer counts a write.
    assert!(matches!(draw(&mut app, &id, 486_400.0, 4_420_100.0), kentos_commands::CommandResult::Completed { .. }));
    let model = &app.document.as_ref().expect("a drawing").model;
    let written: Vec<kentos_commands::Entity> =
        model.entities().filter(|e| e.base().layer_id == id).cloned().collect();
    assert_eq!(written.len(), 1);
    save(&mut app, &id);
    let model = &app.document.as_ref().expect("a drawing").model;
    assert_eq!(model.count(&id), 0, "the row is in the table now");
    assert_eq!(model.data_written_on(&id), 1);

    // The window holds what the save took out: drawn with the layer's look at once.
    view.hold(&id, 1, &written);
    assert_eq!(view.parts(&id).len(), parts + 1, "the saved object is drawn while the table is read");

    // The next frame reads the table again although the view is still moving; the read whole, the row is the table's
    // and nothing is held.
    want(&view, &app, &layer, false);
    assert_eq!(drawn_after(&view, &id, first), 41, "the new row read from the table");
    assert_eq!(view.parts(&id).len(), parts, "what was held went");
    let _ = std::fs::remove_file(&path);
}

/// Bilgi's row is Öznitelikler's record too: its fields with the row's values come first; while the layer is not being
/// edited they are only shown, with how to start; while it is, a value written there takes the row into the session
/// (read off the thread, as the table's cell does) and writes it, and the panel goes on with the row's object.
#[test]
fn bilgis_row_is_shown_and_written_in_the_inspector() {
    use crate::properties::{Editor, Event as Properties, Field};
    crate::data_layers::register();
    let path = parcels("denetci", 40);
    let address = path.display().to_string();
    let mut app = app_with_drawing();
    // A CBS project: a record's values come first.
    {
        let doc = app.document.as_mut().expect("a drawing");
        let mut settings = doc.settings().clone();
        settings.workspace = Some(kentos_commands::Workspace::Gis);
        doc.model.set_settings(settings);
    }
    app.add_data_layers(vec![crate::data_layers::describe(&address, "parseller").expect("described")])
        .expect("added");
    let layer = node(&app, "parseller").expect("the layer").clone();
    let id = layer.id.clone();
    crate::tools_scenes::run(&mut app, "tool.identify");
    let at = parcel_point(42.0, 42.0);
    crate::tools_scenes::click(&mut app, [at.x - crate::tools_scenes::E, at.y - crate::tools_scenes::N]);
    let settings = app.document.as_ref().expect("a drawing").model.settings().clone();
    let (found, _) = crate::data_info::ask(std::slice::from_ref(&layer), &settings, at, 0.5);
    let found = found.expect("a row under the point");
    assert_eq!(found.key, 22);
    let _ = app.data_info_event(crate::data_info::Event::Answered(1, vec![found], Vec::new(), Vec::new(), false));

    let fields = |app: &crate::app::App| {
        let doc = app.document.as_ref().expect("a drawing");
        let panel = app.properties_panel(doc);
        let ids: Vec<String> = panel.sections.iter().map(|s| s.id.to_string()).collect();
        assert_eq!(panel.sections[0].id, "fields", "the values first: {ids:?}");
        panel.sections[0].rows.clone()
    };
    let rows = fields(&app);
    let shown: Vec<(&str, &str)> = rows.iter().filter(|r| !r.note).map(|r| (r.label.as_ref(), r.value.as_str())).collect();
    assert_eq!(shown, [("ada", "101"), ("kullanim", "Park"), ("alan", shown[2].1)]);
    assert!(rows.iter().all(|r| r.editor.is_none()), "not being edited: only shown");
    let notice = |app: &crate::app::App| app.properties_panel(app.document.as_ref().expect("a drawing")).notice;
    assert!(notice(&app).is_some_and(|n| n.contains("Düzenlemeyi başlat")), "how to start is said");

    // Being edited: each field has its editor, writing the row's field.
    let _ = app.data_edits_event(Event::Start(id.clone()));
    let rows = fields(&app);
    let kullanim = rows.iter().find(|r| r.label == "kullanim").expect("kullanim");
    assert!(matches!(&kullanim.editor, Some(Editor::Text(Field::DataRow(l, 22, f))) if *l == id && f == "kullanim"));
    assert_eq!(notice(&app), None, "being edited: nothing to say");
    // A value written: the row is read to be taken after the update (here read and handed back), then written.
    app.properties_event(Properties::Commit(Field::DataRow(id.clone(), 22, "kullanim".into()), "Okul".into()));
    assert_eq!(app.gis.data_info.writes.len(), 1);
    let _ = app.data_info_tasks();
    assert!(app.gis.data_info.writes.is_empty());
    let taken = data_write::rows_to_take(&layer, &settings, &[22], &|| false);
    let write = crate::data_info::RowWrite { layer: id.clone(), key: 22, field: "kullanim".into(), value: Some("Okul".into()) };
    let _ = app.data_info_event(crate::data_info::Event::Taken(1, write, taken));
    let c = app.document.as_ref().expect("a drawing").model.data_changes(&id);
    assert_eq!(c.changed.len(), 1);
    assert_eq!(c.changed[0].now.base().attrs.get("kullanim").map(String::as_str), Some("Okul"));
    // Taken now: the panel is the row's object's, its values first; the next value is written at once.
    let rows = fields(&app);
    let kullanim = rows.iter().find(|r| r.label == "kullanim").expect("kullanim");
    assert_eq!(kullanim.value, "Okul");
    assert!(matches!(&kullanim.editor, Some(Editor::Text(Field::Attribute(..)))));
    app.properties_event(Properties::Commit(Field::DataRow(id.clone(), 22, "ada".into()), "999".into()));
    assert!(app.gis.data_info.writes.is_empty(), "nothing read: the row is taken");
    let c = app.document.as_ref().expect("a drawing").model.data_changes(&id);
    assert_eq!(c.changed[0].now.base().attrs.get("ada").map(String::as_str), Some("999"));
    let _ = std::fs::remove_file(&path);
}
