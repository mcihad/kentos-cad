//! App state acceptance: the worker, review, explicit keep, stale results and real Job commit.
use super::*;
use kentos_commands::{DimensionsCreate, DocumentSnapshotV1};
use kentos_domain::{Document as Model, Slot};
use kentos_native_application::ExecutionContext;
use serde_json::{Value, json};

fn app_with_array_source() -> App {
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/commands/v1/cad.arrays.adopt.json"
    )))
    .unwrap();
    let mut model =
        Model::from_snapshot(DocumentSnapshotV1::from_json(&fixture["setup"].to_string()).unwrap())
            .unwrap();
    let a = model.uid(Slot(4)).unwrap().to_string();
    let b = model.uid(Slot(5)).unwrap().to_string();
    let input: DimensionsCreate = serde_json::from_value(json!({"measure":{"kind":"aligned",
        "a":{"kind":"place","uid":a,"path":[0],"place":{"kind":"start"}},
        "b":{"kind":"place","uid":b,"path":[0],"place":{"kind":"start"}}},
        "at":{"x":7.,"y":1.},"layerId":"a","height":0.18}))
    .unwrap();
    let made = kentos_native_application::dimensions_create::execute(
        &mut ExecutionContext::new(&mut model),
        input,
    );
    assert!(matches!(made, CommandResult::Completed { .. }), "{made:?}");
    let mut app = crate::files_testing::app_with_drawing();
    app.document = Some(crate::document::Document::from_v2(model.to_snapshot_v2(), None).unwrap());
    crate::files_testing::make_cad(&mut app);
    app.selection.set([Slot(4)]);
    app
}
fn complete_search(app: &mut App) {
    let _ = app.array_find_event(Event::Run);
    assert_eq!(app.dialog, None);
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let token = w.token;
    let doc = &app.document.as_ref().unwrap().model;
    let input = w.input(doc).unwrap();
    let answer = kentos_native_application::arrays_find::inspect(doc, &input, || false);
    let _ = app.array_find_event(Event::Ready(token, Box::new(answer)));
}
fn complete_review(app: &mut App) {
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let token = w.token;
    let answer = kentos_native_application::arrays_adopt::inspect(
        &app.document.as_ref().unwrap().model,
        &w.review.as_ref().unwrap().input,
        || false,
    );
    let _ = app.array_find_event(Event::Reviewed(token, Box::new(answer)));
}
fn ready_review(app: &mut App) {
    app.open_array_find();
    complete_search(app);
    let _ = app.array_find_event(Event::Review(0));
    complete_review(app);
}

#[test]
fn search_show_review_assignment_and_real_job_preserve_all_roots_dimension_refs_and_one_undo() {
    let mut app = app_with_array_source();
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    let selected = app.selection.ids().to_vec();
    ready_review(&mut app);
    assert_eq!(app.selection.ids(), selected);
    assert_eq!(
        app.dialog_title().as_deref(),
        Some("Diziye bağlamayı incele")
    );
    let _ = app.array_find_event(Event::Show(0));
    assert_eq!(app.dialog, None);
    assert_eq!(app.selection.ids().len(), 5);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.array_find_event(Event::Review(0));
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let r = w.review.as_ref().unwrap();
    assert_eq!(r.choices.len(), 1);
    assert_eq!(r.place, 2.);
    assert_eq!(r.plan.as_ref().unwrap().missing, 3);
    assert_eq!(r.plan.as_ref().unwrap().kept, 0);
    let _ = app.array_find_event(Event::KeepOptions);
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    let r = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .review
        .as_ref()
        .unwrap();
    assert_eq!(
        (
            r.plan.as_ref().unwrap().missing,
            r.plan.as_ref().unwrap().kept
        ),
        (2, 1)
    );
    assert!(available_choices(r).is_empty());
    assert!(r.input.items[1].kept);
    assert!(
        app.array_find_control(Control::Press("Yer 2 atamasını kaldır"))
            .unwrap()
            .is_some()
    );
    assert!(
        app.array_find_control(Control::Press("Yer 1 atamasını kaldır"))
            .unwrap()
            .is_none()
    );
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before,
        "review is read only"
    );
    let _ = app.array_find_event(Event::Unassign(1));
    complete_review(&mut app);
    assert_eq!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .review
            .as_ref()
            .unwrap()
            .plan
            .as_ref()
            .unwrap()
            .missing,
        3
    );
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    let _ = app.array_find_event(Event::Apply);
    for _ in 0..5000 {
        let _ = app.array_find_event(Event::Tick);
        if app.cad.blocks_panel.arrays.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(
        app.cad.blocks_panel.arrays.is_none(),
        "job must finish and close review"
    );
    let model = &mut app.document.as_mut().unwrap().model;
    let after = model.to_snapshot_v2();
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.uids, before.uids);
    assert_eq!(after.blocks, before.blocks);
    assert_eq!(after.settings, before.settings);
    assert_eq!(after.arrays.len(), 1);
    assert!(after.arrays[0].items[1].kept);
    assert!(after.arrays[0].items[2].uid.is_none() && after.arrays[0].items[6].uid.is_none());
    assert_eq!(
        model.undo().as_deref(),
        Some("Mevcut blokları diziye bağla")
    );
    assert_eq!(model.to_snapshot_v2(), before);
    model.redo();
    assert_eq!(model.to_snapshot_v2(), after);
}

#[test]
fn stopped_and_late_results_never_replace_a_new_search_or_commit_a_cancelled_job() {
    let mut app = app_with_array_source();
    app.open_array_find();
    let _ = app.array_find_event(Event::Run);
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let token = w.token;
    let answer = kentos_native_application::arrays_find::inspect(
        &app.document.as_ref().unwrap().model,
        &w.input(&app.document.as_ref().unwrap().model).unwrap(),
        || false,
    );
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    let _ = app.array_find_event(Event::Stop);
    let _ = app.array_find_event(Event::Ready(token, Box::new(answer)));
    assert!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .output
            .is_none()
    );
    complete_search(&mut app);
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    let _ = app.array_find_event(Event::Apply);
    assert!(app.cad.blocks_panel.arrays.as_ref().unwrap().job.is_some());
    let _ = app.array_find_event(Event::Stop);
    let _ = app.array_find_event(Event::Tick);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    assert!(
        app.array_find_control(Control::Press("Diziye bağla"))
            .unwrap()
            .is_none()
    );
    let _ = app.array_find_event(Event::Refresh);
    complete_review(&mut app);
    assert!(
        app.array_find_control(Control::Press("Diziye bağla"))
            .unwrap()
            .is_some(),
        "stop has a direct recovery path"
    );
}

#[test]
fn a_changed_document_rejects_old_review_and_late_query_even_after_undo() {
    for reviewing in [false, true] {
        let mut app = app_with_array_source();
        app.open_array_find();
        if reviewing {
            complete_search(&mut app);
            let _ = app.array_find_event(Event::Review(0));
            complete_review(&mut app);
        } else {
            let _ = app.array_find_event(Event::Run);
        }
        let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
        let token = w.token;
        let input = w.input(&app.document.as_ref().unwrap().model).unwrap();
        let answer = kentos_native_application::arrays_find::inspect(
            &app.document.as_ref().unwrap().model,
            &input,
            || false,
        );
        let doc = &mut app.document.as_mut().unwrap().model;
        let Entity::Insert(mut moved) = doc.get(Slot(1)).unwrap().clone() else {
            panic!("insert")
        };
        moved.p.x += 1.;
        doc.update(Slot(1), Entity::Insert(moved));
        doc.undo();
        let before = doc.to_snapshot_v2();
        let event = if reviewing {
            Event::Apply
        } else {
            Event::Ready(token, Box::new(answer))
        };
        let _ = app.array_find_event(event);
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
        assert!(w.job.is_none());
        assert!(!w.busy);
        assert!(w.refused.as_ref().unwrap().contains("Çizim değişti"));
        assert!(w.review.as_ref().is_none_or(|r| r.plan.is_none()));
    }
}

#[test]
fn occupied_source_places_are_never_overwritten_and_invalid_local_assignment_blocks_apply() {
    let mut app = app_with_array_source();
    ready_review(&mut app);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    for place in [1., 4., f64::NAN, 2.5, 10001.] {
        let _ = app.array_find_event(Event::KeepPlace(place));
        let _ = app.array_find_event(Event::Assign);
        assert!(
            app.cad
                .blocks_panel
                .arrays
                .as_ref()
                .unwrap()
                .refused
                .is_some()
        );
        assert!(
            app.array_find_control(Control::Press("Diziye bağla"))
                .unwrap()
                .is_none()
        );
        let _ = app.array_find_event(Event::Apply);
        assert!(app.cad.blocks_panel.arrays.as_ref().unwrap().job.is_none());
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
    }
    let _ = app.array_find_event(Event::KeepPlace(2.));
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    assert!(
        app.array_find_control(Control::Press("Diziye bağla"))
            .unwrap()
            .is_some()
    );
}

#[test]
fn missing_source_invalid_tolerance_and_cancelled_options_leave_existing_search_intact() {
    let mut app = app_with_array_source();
    app.selection.clear();
    app.open_array_find();
    assert!(
        app.array_find_control(Control::Press("Bul"))
            .unwrap()
            .is_none()
    );
    app.array_find_close_dialog();
    assert!(app.cad.blocks_panel.arrays.is_none());
    app.selection.set([Slot(4)]);
    app.open_array_find();
    let _ = app.array_find_event(Event::Tolerance(0.));
    assert!(
        app.array_find_control(Control::Press("Bul"))
            .unwrap()
            .is_none()
    );
    let _ = app.array_find_event(Event::Tolerance(1e-6));
    complete_search(&mut app);
    let before = app.cad.blocks_panel.arrays.as_ref().unwrap().output.clone();
    let _ = app.array_find_event(Event::Settings);
    let _ = app.array_find_event(Event::Hidden);
    let _ = app.array_find_event(Event::Tolerance(0.0001));
    app.array_find_close_dialog();
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    assert!(!w.hidden);
    assert_eq!(w.tolerance, 1e-6);
    assert_eq!(w.output, before);
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    let _ = app.array_find_event(Event::ShowKept);
    assert_eq!(app.dialog, None);
    assert_eq!(app.selection.ids(), [Slot(2)]);
    let _ = app.array_find_event(Event::Review(0));
    assert!(app.shows(&crate::blocks_panel::ARRAY_FIND));
    assert!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .review
            .as_ref()
            .unwrap()
            .plan
            .is_some()
    );
    app.open_block_find();
    assert!(
        app.cad.blocks_panel.arrays.is_none(),
        "the old block workflow remains independent"
    );
    assert!(app.cad.blocks_panel.find.is_some());
}

#[test]
fn typed_aliases_open_the_same_cad_dialog_and_never_run_without_a_document() {
    for name in ["array.find", "DIZIBUL", "dizibul", "DİZİBUL", "FINDARRAYS"] {
        let mut app = app_with_array_source();
        let _ = app.run_typed(name);
        assert_eq!(
            app.dialog,
            Some(crate::app::Dialog::Own(crate::dialogs::Shown(
                &crate::blocks_panel::ARRAY_FIND
            ))),
            "{name}: {:?}",
            app.log
        );
        assert!(
            app.cad
                .blocks_panel
                .arrays
                .as_ref()
                .unwrap()
                .source
                .is_some()
        );
    }
    let mut architecture = app_with_array_source();
    architecture.program = Some(kentos_launch::Module::Architecture);
    assert!(architecture.available("array.find"));
    let _ = architecture.run_typed("DIZIBUL");
    assert!(architecture.shows(&crate::blocks_panel::ARRAY_FIND));
    let (empty, _) = App::boot(None);
    assert!(!empty.available("array.find"));
}

#[test]
fn queries_respect_python_echo_and_closing_the_dock_cancels_the_worker() {
    use kentos_ui::widget::python::EntryKind;
    let mut app = app_with_array_source();
    app.open_array_find();
    complete_search(&mut app);
    assert!(!app.python.repl.entries().any(|e| e.kind == EntryKind::Echo));
    assert!(
        app.settings
            .choose(&[(crate::python::echo::SETTING, json!(true))])
            .is_empty()
    );
    let _ = app.array_find_event(Event::Run);
    let echoes: Vec<_> = app
        .python
        .repl
        .entries()
        .filter(|e| e.kind == EntryKind::Echo)
        .collect();
    assert_eq!(echoes.len(), 1);
    assert!(echoes[0].text.contains("cad.arrays.find"));
    let cancel = Arc::clone(&app.cad.blocks_panel.arrays.as_ref().unwrap().cancel);
    let _ = app.update(Message::Dock(kentos_ui::widget::docking::Event::Closed(
        crate::app::Panel::Blocks,
    )));
    assert!(cancel.load(Ordering::Relaxed));
    assert!(app.cad.blocks_panel.arrays.is_none());
}

#[test]
fn grid_settings_cancel_restores_line_search_and_coordinates_address_the_requested_empty_place() {
    let mut app = app_with_array_source();
    app.open_array_find();
    complete_search(&mut app);
    let _ = app.array_find_event(Event::Settings);
    let _ = app.array_find_event(Event::PatternKind(ArrayFindKind::Grid));
    assert_eq!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .input(&app.document.as_ref().unwrap().model)
            .unwrap()
            .kind,
        Some(ArrayFindKind::Grid)
    );
    app.array_find_close_dialog();
    assert_eq!(
        app.cad.blocks_panel.arrays.as_ref().unwrap().kind,
        ArrayFindKind::Line
    );
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    // A 2x4 grid's place 7 is row 2, column 3. This edits only the assignment draft.
    app.cad
        .blocks_panel
        .arrays
        .as_mut()
        .unwrap()
        .review
        .as_mut()
        .unwrap()
        .input
        .layout = ArrayLayout::Grid {
        rows: 2,
        cols: 4,
        dx: 2.,
        dy: 3.,
    };
    let _ = app.array_find_event(Event::KeepRow(2.));
    let _ = app.array_find_event(Event::KeepCol(3.));
    assert_eq!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .review
            .as_ref()
            .unwrap()
            .place,
        7.
    );
    let _ = app.array_find_event(Event::KeepRow(0.));
    assert!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .refused
            .is_some()
    );
    assert!(
        app.array_find_control(Control::Press("Diziye bağla"))
            .unwrap()
            .is_none()
    );
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    assert_eq!(
        place_schema(
            &w.review.as_ref().unwrap().input.layout,
            &w.review.as_ref().unwrap().input.items
        )
        .lines()
        .count(),
        2
    );
}

#[test]
fn actual_grid_search_review_row_column_keep_and_apply_reuses_the_native_job() {
    let raw: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/commands/v1/cad.arrays.find.json"
    )))
    .unwrap();
    let case = raw["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"].as_str().unwrap().starts_with("grid iki"))
        .unwrap();
    let model =
        Model::from_snapshot(DocumentSnapshotV1::from_json(&case["setup"].to_string()).unwrap())
            .unwrap();
    let mut app = crate::files_testing::app_with_drawing();
    app.document = Some(crate::document::Document::from_v2(model.to_snapshot_v2(), None).unwrap());
    crate::files_testing::make_cad(&mut app);
    app.selection.set([Slot(4)]);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    app.open_array_find();
    let _ = app.array_find_event(Event::PatternKind(ArrayFindKind::Grid));
    complete_search(&mut app);
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    let r = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .review
        .as_ref()
        .unwrap();
    assert_eq!(
        r.input.layout,
        ArrayLayout::Grid {
            rows: 3,
            cols: 3,
            dx: 2.,
            dy: 3.
        }
    );
    assert_eq!(r.plan.as_ref().unwrap().missing, 2);
    let _ = app.array_find_event(Event::KeepRow(1.));
    let _ = app.array_find_event(Event::KeepCol(3.));
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    let r = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .review
        .as_ref()
        .unwrap();
    assert_eq!(
        (
            r.plan.as_ref().unwrap().missing,
            r.plan.as_ref().unwrap().kept
        ),
        (1, 1)
    );
    assert!(r.input.items[2].kept);
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.array_find_event(Event::Apply);
    for _ in 0..5000 {
        let _ = app.array_find_event(Event::Tick);
        if app.cad.blocks_panel.arrays.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(app.cad.blocks_panel.arrays.is_none());
    let model = &mut app.document.as_mut().unwrap().model;
    let after = model.to_snapshot_v2();
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.uids, before.uids);
    assert_eq!(after.arrays.len(), 1);
    assert!(after.arrays[0].items[2].kept);
    model.undo();
    assert_eq!(model.to_snapshot_v2(), before);
    model.redo();
    assert_eq!(model.to_snapshot_v2(), after);
}

fn app_with_polar_source() -> App {
    let raw: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/commands/v1/cad.arrays.find.json"
    )))
    .unwrap();
    let case = raw["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| {
            c["name"]
                .as_str()
                .unwrap()
                .starts_with("kutupsal: iki eksik")
        })
        .unwrap();
    let model =
        Model::from_snapshot(DocumentSnapshotV1::from_json(&case["setup"].to_string()).unwrap())
            .unwrap();
    let mut app = crate::files_testing::app_with_drawing();
    app.document = Some(crate::document::Document::from_v2(model.to_snapshot_v2(), None).unwrap());
    crate::files_testing::make_cad(&mut app);
    app.selection.set([Slot(1)]);
    app
}

#[test]
fn a_polar_candidate_reviews_the_circle_and_explicit_keep_then_commits_one_undo() {
    let mut app = app_with_polar_source();
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    app.open_array_find();
    let message = app
        .array_find_control(Control::Pick("Düzen türü", "Kutupsal (tam çember)"))
        .unwrap()
        .unwrap();
    let _ = app.update(message);
    complete_search(&mut app);
    let output = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    assert_eq!(output.matches.len(), 1);
    assert_eq!(
        (output.matches[0].present, output.matches[0].missing),
        (6, 2)
    );
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let r = w.review.as_ref().unwrap();
    assert!(matches!(
        r.input.layout,
        ArrayLayout::Polar {
            count: 8,
            fill: 360.,
            rotate: false,
            ..
        }
    ));
    assert_eq!(r.place, 3.);
    assert_eq!(r.choices.len(), 1);
    assert!(layout_text(&r.input.layout, &app.format()).contains("Merkez"));
    assert!(place_schema(&r.input.layout, &r.input.items).contains("saat yönünün tersine"));
    let _ = app.array_find_event(Event::KeepOptions);
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    let plan = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .review
        .as_ref()
        .unwrap()
        .plan
        .as_ref()
        .unwrap();
    assert_eq!((plan.missing, plan.kept), (1, 1));
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
    let _ = app.array_find_event(Event::Apply);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        let _ = app.array_find_event(Event::Tick);
        if app.cad.blocks_panel.arrays.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(app.cad.blocks_panel.arrays.is_none());
    let model = &mut app.document.as_mut().unwrap().model;
    let after = model.to_snapshot_v2();
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.uids, before.uids);
    assert_eq!(after.arrays.len(), 1);
    assert!(after.arrays[0].items[2].kept);
    model.undo();
    assert_eq!(model.to_snapshot_v2(), before);
    model.redo();
    assert_eq!(model.to_snapshot_v2(), after);
}

#[test]
fn polar_settings_cancel_restores_the_previous_family_without_changing_the_model() {
    let mut app = app_with_array_source();
    app.open_array_find();
    complete_search(&mut app);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    let _ = app.array_find_event(Event::Settings);
    let _ = app.array_find_event(Event::PatternKind(ArrayFindKind::Polar));
    assert_eq!(
        app.cad
            .blocks_panel
            .arrays
            .as_ref()
            .unwrap()
            .input(&app.document.as_ref().unwrap().model)
            .unwrap()
            .kind,
        Some(ArrayFindKind::Polar)
    );
    app.array_find_close_dialog();
    assert_eq!(
        app.cad.blocks_panel.arrays.as_ref().unwrap().kind,
        ArrayFindKind::Line
    );
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
}

#[test]
fn a_selected_source_and_guide_open_path_search_and_review_the_native_proposal() {
    let raw: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/commands/v1/cad.arrays.find.json"
    )))
    .unwrap();
    let case = raw["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "yol: köşede teğet hizalama ve iki boş yer")
        .unwrap();
    let model =
        Model::from_snapshot(DocumentSnapshotV1::from_json(&case["setup"].to_string()).unwrap())
            .unwrap();
    let mut app = crate::files_testing::app_with_drawing();
    app.document = Some(crate::document::Document::from_v2(model.to_snapshot_v2(), None).unwrap());
    crate::files_testing::make_cad(&mut app);
    app.selection.set([Slot(1), Slot(8)]);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    app.open_array_find();
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    assert_eq!(w.kind, ArrayFindKind::Path);
    assert!(w.path.is_some());
    complete_search(&mut app);
    let output = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .output
        .as_ref()
        .unwrap();
    assert_eq!(output.matches.len(), 1, "{output:?}");
    let _ = app.array_find_event(Event::Review(0));
    complete_review(&mut app);
    let r = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .review
        .as_ref()
        .unwrap();
    assert!(layout_text(&r.input.layout, &app.format()).contains("teğeti izler"));
    assert!(matches!(
        r.input.layout,
        ArrayLayout::Path {
            count: 8,
            align: true,
            ..
        }
    ));
    let _ = app.array_find_event(Event::Assign);
    complete_review(&mut app);
    let _ = app.array_find_event(Event::Apply);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        let _ = app.array_find_event(Event::Tick);
        if app.cad.blocks_panel.arrays.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    assert!(app.cad.blocks_panel.arrays.is_none());
    let model = &mut app.document.as_mut().unwrap().model;
    let after = model.to_snapshot_v2();
    assert_eq!(after.entities, before.entities);
    assert_eq!(after.uids, before.uids);
    assert!(after.arrays[0].items[2].kept);
    model.undo();
    assert_eq!(model.to_snapshot_v2(), before);
    model.redo();
    assert_eq!(model.to_snapshot_v2(), after);
}

#[test]
fn lattice_settings_find_and_review_preserve_roots_and_expose_independent_directions() {
    let mut app = app_with_array_source();
    let fixture: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/commands/v1/cad.arrays.adopt.json"
    )))
    .unwrap();
    let mut raw = fixture["setup"].clone();
    let mut entities = Vec::new();
    for r in 0..3 {
        for c in 0..4 {
            if [(0, 2), (2, 0)].contains(&(r, c)) {
                continue;
            }
            let (a, b) = (23_f64.to_radians(), 81_f64.to_radians());
            entities.push(json!({"kind":"insert","id":entities.len()+1,"layerId":"a","attrs":{},"block":raw["blocks"][0]["id"],
            "p":{"x":c as f64*2.*kentos_num::cos(a)+r as f64*3.*kentos_num::cos(b),"y":c as f64*2.*kentos_num::sin(a)+r as f64*3.*kentos_num::sin(b)},"scale":1.,"rotation":0.}));
        }
    }
    raw["entities"] = json!(entities);
    let model =
        Model::from_snapshot(DocumentSnapshotV1::from_json(&raw.to_string()).unwrap()).unwrap();
    app.document = Some(crate::document::Document::from_v2(model.to_snapshot_v2(), None).unwrap());
    app.selection.set([Slot(6)]);
    let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
    app.open_array_find();
    let _ = app.array_find_event(Event::PatternKind(ArrayFindKind::Lattice));
    complete_search(&mut app);
    let index = app
        .cad
        .blocks_panel
        .arrays
        .as_ref()
        .unwrap()
        .output
        .as_ref()
        .unwrap()
        .matches
        .iter()
        .position(|p| p.present == 10 && p.missing == 2)
        .unwrap();
    let _ = app.array_find_event(Event::Review(index));
    complete_review(&mut app);
    let w = app.cad.blocks_panel.arrays.as_ref().unwrap();
    let r = w.review.as_ref().unwrap();
    assert!(matches!(r.input.layout, ArrayLayout::Lattice { .. }));
    assert!(r.plan.is_some());
    assert_eq!(
        app.document.as_ref().unwrap().model.to_snapshot_v2(),
        before
    );
}
