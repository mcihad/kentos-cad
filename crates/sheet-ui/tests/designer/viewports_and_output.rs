//! Viewports, scales, viewports, page setups, plot profiles and inks, failed outputs and the lists (designer.rs holds their helpers.)

use super::*;

/// A fixed viewport's scale and centre from the drawing (docs/adr/0206 §1): Çizim
/// ölçeğini al gives the project's plot scale, Görünüme sığdır the drawing
/// area's centre and the largest standard scale its view fits at (each in one
/// step), Görünümden al the centre alone; the scale typed stays the user's.
#[test]
fn a_viewport_takes_its_scale_and_place_from_the_drawing() {
    let view = |d: &Designer| match &item(d, "Görünüm penceresi").kind {
        ItemKind::Viewport(m) => (m.view.scale, m.view.center),
        other => panic!("{other:?}"),
    };
    // The viewport made at 1/1000; the project's scale is 1/2500 since.
    let mut d = Designer::new(context());
    new_sheet(&mut d);
    assert_eq!(view(&d).0, 1000);
    d.set_context(Context {
        capabilities: Capabilities {
            plot_scale: Some(2500),
            ..context().capabilities
        },
        // The drawing area shows 1 200 × 600 m about (500 300, 4 420 150).
        center: Some(GroundPoint {
            x: 500_300.0,
            y: 4_420_150.0,
        }),
        view_size: Some([1_200.0, 600.0]),
        ..context()
    });
    let viewport = item(&d, "Görünüm penceresi").clone();
    d.update(Message::Select(vec![viewport.id.clone()]));
    d.update(Message::ViewportScaleFromDrawing);
    assert_eq!(view(&d).0, 2500);
    assert_eq!(
        view(&d).1.map(|c| (c.x, c.y)),
        Some((500_000.0, 4_420_000.0)),
        "the centre stays"
    );
    // The frame's width and height in metres of paper, and the scale the view needs.
    let (fw, fh) = (
        f64::from(viewport.frame.width) / 1e6,
        f64::from(viewport.frame.height) / 1e6,
    );
    let need = (1_200.0 / fw).max(600.0 / fh);
    let want = [
        100, 200, 250, 500, 1000, 2000, 2500, 5000, 10000, 25000, 50000, 100000,
    ]
    .into_iter()
    .find(|s| f64::from(*s) >= need)
    .expect("a standard scale");
    d.update(Message::ViewportFitView);
    let (scale, centre) = view(&d);
    assert_eq!(scale, want, "{need}");
    assert_eq!(centre.map(|c| (c.x, c.y)), Some((500_300.0, 4_420_150.0)));
    d.update(Message::Undo);
    assert_eq!(view(&d).0, 2500, "one step");
    // Görünümden al: the centre alone.
    d.set_context(Context {
        center: Some(GroundPoint {
            x: 500_010.0,
            y: 4_420_020.0,
        }),
        ..d.context().clone()
    });
    d.update(Message::ViewportCentreFromView);
    let (scale, centre) = view(&d);
    assert_eq!(scale, 2500);
    assert_eq!(centre.map(|c| (c.x, c.y)), Some((500_010.0, 4_420_020.0)));
}

/// A coordinate list's source and headings (docs/adr/0206 §2, §3): the
/// objects taken by their ids (the host answers “Seçimi al” with them), a
/// layer, the drawing's choice now; the points numbered; a heading written
/// and, emptied, its default again; each one step.
#[test]
fn a_coordinate_list_takes_its_objects_and_headings() {
    use kentos_sheet::kinds::{CoordSource, PointNaming};
    let mut d = Designer::new(Context {
        layers: vec![("parsel".into(), "Parsel".into())],
        ..context()
    });
    new_sheet(&mut d);
    d.update(Message::Tool(Tool::Add {
        tool: "coordinateList".into(),
        preset: None,
    }));
    press(&mut d, [40_000.0, 40_000.0], false);
    d.update(Message::Stage(StageEvent::Release {
        at: [40_000.0, 40_000.0],
        shift: false,
        ctrl: false,
        alt: false,
    }));
    let list = |d: &Designer| match &d.open_sheet().unwrap().items.last().unwrap().kind {
        ItemKind::CoordinateList(c) => c.clone(),
        other => panic!("{other:?}"),
    };
    // A new list reads the drawing's choice now, as before.
    assert!(matches!(list(&d).source, CoordSource::Selection(_)));
    assert!(matches!(
        d.chosen_coordinate_source(),
        Some(CoordSource::Selection(_))
    ));
    // “Seçimi al” is the host's; it answers with the objects' ids.
    assert!(d.update(Message::CoordTakeSelection).is_empty());
    d.update(Message::CoordObjects(vec![
        "0192f6a0-0000-7000-8000-000000000001".into(),
    ]));
    assert!(matches!(&list(&d).source, CoordSource::Objects(o) if o.uids.len() == 1));
    d.update(Message::CoordLayer("parsel".into()));
    assert!(matches!(&list(&d).source, CoordSource::Layer(l) if l.layer == "parsel"));
    d.update(Message::CoordLive);
    assert!(matches!(list(&d).source, CoordSource::Selection(_)));
    d.update(Message::CoordNumbered(true));
    assert!(matches!(list(&d).naming, PointNaming::Sequence(_)));
    d.update(Message::CoordHeading("east", "Sağa (Y)".into()));
    assert_eq!(
        list(&d).columns.and_then(|c| c.east).as_deref(),
        Some("Sağa (Y)")
    );
    d.update(Message::CoordHeading("east", "  ".into()));
    assert_eq!(list(&d).columns.and_then(|c| c.east), None);
    d.update(Message::Undo);
    assert_eq!(
        list(&d).columns.and_then(|c| c.east).as_deref(),
        Some("Sağa (Y)"),
        "one step"
    );
}

/// Ad ver (docs/adr/0247): a sheet's and an item's name typed in place, one undo step each;
/// Esc leaves the name, an empty name is not kept; F2 names the one chosen item.
#[test]
fn a_sheet_and_an_item_are_renamed_in_place() {
    use iced::keyboard::{Key, Modifiers, key::Named};

    let mut d = designer();
    let sheet = d.open_sheet().unwrap().id.clone();
    assert_eq!(
        d.update(Message::StartRenameSheet(sheet.clone())),
        [Effect::FocusRename]
    );
    d.update(Message::RenameText("Vaziyet planı".into()));
    d.update(Message::RenameSubmit);
    assert_eq!(d.open_sheet().unwrap().name, "Vaziyet planı");
    assert!(d.undo_label().is_some());
    // Esc: as it was.
    d.update(Message::StartRenameSheet(sheet.clone()));
    d.update(Message::RenameText("Başka".into()));
    d.update(Message::RenameCancel);
    assert_eq!(d.open_sheet().unwrap().name, "Vaziyet planı");
    // An empty name is not kept.
    d.update(Message::StartRenameSheet(sheet));
    d.update(Message::RenameText("  ".into()));
    d.update(Message::RenameSubmit);
    assert_eq!(d.open_sheet().unwrap().name, "Vaziyet planı");

    // F2 with one item chosen: its name in the tree.
    let first = d.open_sheet().unwrap().items[0].id.clone();
    d.update(Message::Select(vec![first.clone()]));
    let f2 = d
        .key(&Key::Named(Named::F2), Modifiers::empty())
        .expect("F2 names the chosen item");
    assert_eq!(d.update(f2), [Effect::FocusRename]);
    d.update(Message::RenameText("Antet 1".into()));
    d.update(Message::RenameSubmit);
    let named = d
        .open_sheet()
        .unwrap()
        .items
        .iter()
        .find(|i| i.id == first)
        .unwrap();
    assert_eq!(named.name, "Antet 1");
    // Esc while typing goes to the box, not the choice.
    d.update(Message::StartRenameItem(first.clone()));
    let esc = d
        .key(&Key::Named(Named::Escape), Modifiers::empty())
        .unwrap();
    assert!(matches!(esc, Message::RenameCancel));
    d.update(esc);
    assert_eq!(d.selection(), [first]);
}

/// The inspector's two new fit buttons use the independent command cases' same physical result.
#[test]
fn fit_drawing_and_selection_match_the_shared_command_cases_and_undo() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/cad.sheets.fit.json"
    ))
    .unwrap();
    let mut checked = 0;
    for case in fixture["cases"].as_array().unwrap() {
        let step = &case["steps"][1];
        let input = &step["input"];
        if step["op"] != "execute"
            || step["result"]["status"] != "completed"
            || input["marginPct"] != 5
            || input["standardScales"] != false
        {
            continue;
        }
        let source: Item = serde_json::from_value(
            case["steps"][0]["input"]["ops"][0]["sheet"]["items"][0].clone(),
        )
        .unwrap();
        let sheet: kentos_sheet::Sheet =
            serde_json::from_value(case["steps"][0]["input"]["ops"][0]["sheet"].clone()).unwrap();
        let bounds = input
            .get("bounds")
            .map(|v| serde_json::from_value(v.clone()).unwrap())
            .unwrap_or([0., 0., 5., 0.]);
        for message in [Message::ViewportFitDrawing, Message::ViewportFitSelection] {
            let mut d = Designer::new(Context {
                drawing_bounds: Some(bounds),
                selection_bounds: Some(bounds),
                ..context()
            });
            let book = kentos_sheet::SheetBook {
                sheets: vec![sheet.clone()],
                ..Default::default()
            };
            d.load(book.clone());
            d.update(Message::Tab(1));
            d.update(Message::Select(vec![source.id.clone()]));
            d.update(message);
            assert!(d.error().is_none(), "{}: {:?}", case["name"], d.error());
            let ItemKind::Viewport(m) = &d.book().sheets[0].items[0].kind else {
                panic!()
            };
            let v = &m.view;
            assert_eq!(
                v.scale,
                step["result"]["output"]["sheets"][0]["viewports"][0]["scale"]
                    .as_u64()
                    .unwrap() as u32,
                "{}",
                case["name"]
            );
            assert_eq!(
                v.center,
                Some(GroundPoint {
                    x: bounds[0] + (bounds[2] - bounds[0]) / 2.,
                    y: bounds[1] + (bounds[3] - bounds[1]) / 2.
                })
            );
            d.update(Message::Undo);
            assert_eq!(d.book(), &book, "{}", case["name"]);
        }
        checked += 1;
    }
    assert!(
        checked >= 12,
        "{checked} independent cases reached the inspector"
    );
}

#[test]
fn common_viewport_cases_replay_through_the_designer_and_undo() {
    use kentos_sheet::SheetBook;
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../fixtures/sheet/v1/viewports.json")).unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut book = SheetBook::default();
        book.sheets
            .push(serde_json::from_value(case["sheet"].clone()).unwrap());
        let mut d = Designer::new(context());
        d.load(book.clone());
        d.update(Message::Tab(1));
        let mut operation = case["operation"].clone();
        operation.as_object_mut().unwrap().remove("op");
        d.update(Message::ViewportConfigure(Box::new(
            serde_json::from_value(operation).unwrap(),
        )));
        if case["expected"]["error"].is_string() {
            assert!(d.error().is_some(), "{}", case["name"]);
            assert_eq!(d.book(), &book);
            continue;
        }
        assert!(d.error().is_none(), "{}: {:?}", case["name"], d.error());
        let ItemKind::Viewport(viewport) = &d.book().sheets[0].items[0].kind else {
            panic!()
        };
        let view = &viewport.view;
        assert!(
            (view.denominator() - case["expected"]["denominator"].as_f64().unwrap()).abs() < 1e-9
        );
        d.update(Message::Undo);
        assert_eq!(d.book(), &book);
    }
}

#[test]
fn drawing_scale_button_keeps_the_exact_fractional_project_denominator() {
    let mut d = designer();
    let mut ctx = context();
    ctx.exact_plot_scale = Some(37.5);
    ctx.capabilities.plot_scale = Some(38);
    d.set_context(ctx);
    let id = d.book().sheets[0]
        .items
        .iter()
        .find(|i| matches!(i.kind, ItemKind::Viewport(_)))
        .unwrap()
        .id
        .clone();
    d.update(Message::Select(vec![id.clone()]));
    d.update(Message::ViewportScaleFromDrawing);
    assert!(d.error().is_none(), "{:?}", d.error());
    let ItemKind::Viewport(viewport) = &d.book().item(&id).unwrap().kind else {
        panic!()
    };
    let view = &viewport.view;
    assert_eq!(view.denominator(), 37.5);
}

#[test]
fn exact_scale_text_and_presets_keep_the_pair_and_unrelated_changes_do_not_round_it() {
    use kentos_sheet::ops::Op;
    use kentos_sheet::viewport::SetViewport;
    use kentos_ui::{attribute::Value, widget::inspector::Event};
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../fixtures/sheet/v1/viewports.json")).unwrap();
    for case in data["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["expected"].get("ratio").is_some())
    {
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(case["sheet"].clone()).unwrap());
        let op: Op = serde_json::from_value(case["operation"].clone()).unwrap();
        let book = kentos_sheet::ops::apply_all(&book, &[op]).unwrap().book;
        let mut d = Designer::new(context());
        d.load(book.clone());
        d.update(Message::Tab(1));
        d.update(Message::Select(vec!["viewport".into()]));
        let n = case["expected"]["denominator"].as_f64().unwrap();
        let index = d
            .kind_field_names()
            .iter()
            .position(|p| *p == "Ölçek (1:…)")
            .unwrap();
        d.update(Message::Inspector(Event::Set {
            id: index,
            value: Value::Text(n.to_string()),
        }));
        assert!(d.error().is_none(), "{:?}", d.error());
        let ItemKind::Viewport(viewport) = &d.book().sheets[0].items[0].kind else {
            panic!()
        };
        let v = &viewport.view;
        assert_eq!(v.denominator(), n);
        d.update(Message::Undo);
        assert_eq!(d.book(), &book);
        d.update(Message::Opacity(73.));
        let ItemKind::Viewport(viewport) = &d.book().sheets[0].items[0].kind else {
            panic!()
        };
        let v = &viewport.view;
        assert_eq!(
            serde_json::to_value(v.ratio).unwrap()["paper"].as_f64(),
            case["expected"]["ratio"]["paper"].as_f64()
        );
        assert_eq!(v.denominator(), n);
    }
    for ratio in kentos_sheet::viewport::standard_ratios() {
        let mut d = designer();
        let id = item(&d, "Görünüm penceresi").id.clone();
        d.update(Message::ViewportConfigure(Box::new(SetViewport {
            id: id.clone(),
            ratio: Some(*ratio),
            ..Default::default()
        })));
        let ItemKind::Viewport(viewport) = &d.book().item(&id).unwrap().kind else {
            panic!()
        };
        let v = &viewport.view;
        assert_eq!(v.ratio, Some(*ratio));
    }
}

#[test]
fn clipping_cases_replay_in_the_designer_without_changing_camera_or_bypassing_item_locks() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/viewport-clips.json"
    ))
    .unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(case["sheet"].clone()).unwrap());
        let mut d = Designer::new(context());
        d.load(book.clone());
        d.update(Message::Tab(1));
        let mut raw = case["operation"].clone();
        raw.as_object_mut().unwrap().remove("op");
        d.update(Message::ViewportConfigure(Box::new(
            serde_json::from_value(raw).unwrap(),
        )));
        if case["expected"]["error"].is_string() {
            assert!(d.error().is_some());
            assert_eq!(d.book(), &book);
            continue;
        }
        assert!(d.error().is_none(), "{}: {:?}", case["name"], d.error());
        let ItemKind::Viewport(viewport) = &d.book().sheets[0].items[0].kind else {
            panic!()
        };
        assert_eq!(
            serde_json::to_value(&viewport.clip).unwrap(),
            case["expected"]["clip"]
        );
        assert_eq!(
            viewport.frame_plot,
            case["expected"]["framePlot"].as_bool().unwrap()
        );
        let changed = d.book() != &book;
        d.update(Message::Undo);
        if changed {
            assert_eq!(d.book(), &book);
        }
    }
}

#[test]
fn model_scope_replays_twenty_four_rotated_paper_probes_and_navigation_keeps_paper_view() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/viewport-navigation.json"
    ))
    .unwrap();
    for case in data["cases"].as_array().unwrap() {
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(case["sheet"].clone()).unwrap());
        let mut d = Designer::new(context());
        d.load(book.clone());
        d.update(Message::Tab(1));
        assert_eq!(
            d.update(Message::EnterModel("viewport".into())),
            vec![Effect::ModelScope(true)]
        );
        let at: [f64; 2] = serde_json::from_value(case["paper"].clone()).unwrap();
        let effects = d.update(Message::Stage(StageEvent::Press {
            at,
            px: Point::ORIGIN,
            size: STAGE,
            shift: false,
            ctrl: false,
            alt: false,
        }));
        let [Effect::ModelPointer(p)] = effects.as_slice() else {
            panic!("{effects:?}")
        };
        for j in 0..2 {
            assert!((p.world[j] - case["world"][j].as_f64().unwrap()).abs() < 1e-8);
        }
        assert_eq!(
            d.book(),
            &book,
            "enter and pointer never duplicate model/paper objects"
        );
        assert!(d.apply(
            vec![serde_json::from_value(case["operation"].clone()).unwrap()],
            "Görünüm"
        ));
        assert_eq!(d.model_scope(), Some("viewport"));
        d.update(Message::Undo);
        assert_eq!(d.book(), &book);
        assert_eq!(
            d.update(Message::Stage(StageEvent::DoubleClick {
                at: [-100000., -100000.]
            })),
            vec![Effect::ModelScope(false)]
        );
        assert!(d.model_scope().is_none());
    }
}

#[test]
fn twenty_live_view_links_follow_context_and_inspector_but_keep_the_capture() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/viewport-links.json"
    ))
    .unwrap();
    for c in data["cases"].as_array().unwrap() {
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(c["sheet"].clone()).unwrap());
        let mut d = Designer::new(context());
        d.load(book);
        d.update(Message::Tab(1));
        let mut raw = c["operation"].clone();
        raw.as_object_mut().unwrap().remove("op");
        d.update(Message::ViewportConfigure(Box::new(
            serde_json::from_value(raw).unwrap(),
        )));
        let saved = d.book().clone();
        assert!(d.findings().iter().any(|f| f.code == "missing_named_view"));
        let mut ctx = context();
        ctx.named_views = serde_json::from_value(c["views"].clone()).unwrap();
        d.set_context(ctx);
        let viewport = d
            .display_list()
            .unwrap()
            .prims
            .iter()
            .find_map(|p| match p {
                kentos_sheet::display::Prim::Viewport(m) => Some(m),
                _ => None,
            })
            .unwrap();
        assert!((viewport.view.scale - c["expected"]["scale"].as_f64().unwrap()).abs() < 1e-10);
        assert_eq!(d.book(), &saved);
        assert!(!d.findings().iter().any(|f| f.code == "missing_named_view"));
        d.update(Message::Select(vec!["viewport".into()]));
        assert_eq!(
            d.update(Message::EnterModel("viewport".into())),
            vec![Effect::ModelScope(true)]
        );
        assert!(
            (d.active_viewport().unwrap().denominator - c["expected"]["scale"].as_f64().unwrap())
                .abs()
                < 1e-10
        );
        d.update(Message::ReturnPaper);
        d.update(Message::ViewportConfigure(Box::new(
            kentos_sheet::viewport::SetViewport {
                id: "viewport".into(),
                source: Some(kentos_sheet::viewport::Source::Drawing),
                ..Default::default()
            },
        )));
        assert!(
            !matches!(&d.book().item("viewport").unwrap().kind,ItemKind::Viewport(m) if m.source.is_link())
        );
    }
}

#[test]
fn twenty_annotation_choices_and_layer_overrides_work_with_locked_camera_and_undo() {
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/viewport-annotations.json"
    ))
    .unwrap();
    for c in data["cases"].as_array().unwrap() {
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(c["sheet"].clone()).unwrap());
        let mut d = Designer::new(context());
        d.load(book.clone());
        d.update(Message::Tab(1));
        d.update(Message::Select(vec!["viewport".into()]));
        let mut raw = c["operation"].clone();
        raw.as_object_mut().unwrap().remove("op");
        d.update(Message::ViewportConfigure(Box::new(
            serde_json::from_value(raw).unwrap(),
        )));
        let m = d
            .display_list()
            .unwrap()
            .prims
            .iter()
            .find_map(|p| match p {
                kentos_sheet::display::Prim::Viewport(m) => Some(m),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            m.view.annotation_denominator(),
            c["expected"]["annotation"].as_f64().unwrap()
        );
        assert_eq!(m.view.scale, c["expected"]["physical"].as_f64().unwrap());
        assert!(
            matches!(&d.book().item("viewport").unwrap().kind,ItemKind::Viewport(m) if m.view_locked)
        );
        d.update(Message::Undo);
        assert_eq!(d.book(), &book);
    }
}

#[test]
fn named_page_setups_save_apply_to_another_sheet_and_undo_as_one_step() {
    use kentos_sheet_ui::page_setup::{Area, SetupMessage as P};
    let mut d = designer();
    let initial = d.book().clone();
    for message in [
        P::Open,
        P::Name("Ofis".into()),
        P::Area(Area::Window),
        P::Window(0, 30.),
        P::Window(1, 20.),
        P::Window(2, 100.),
        P::Window(3, 80.),
        P::Fit(true),
        P::Center(true),
        P::Offset(0, 5.),
        P::Save,
    ] {
        d.update(Message::PageSetup(message));
    }
    assert!(d.error().is_none(), "{:?}", d.error());
    let setup = d.book().page_setups[0].clone();
    assert_eq!(setup.name, "Ofis");
    assert!(d.open_sheet().unwrap().plot.is_some());
    d.update(Message::Undo);
    assert_eq!(d.book(), &initial);
    d.update(Message::Redo);
    new_sheet(&mut d);
    let second = d.open_sheet().unwrap().id.clone();
    for message in [P::Open, P::Load(setup.id.clone()), P::Apply] {
        d.update(Message::PageSetup(message));
    }
    assert_eq!(d.open_sheet().unwrap().id, second);
    assert_eq!(
        d.open_sheet().unwrap().plot.as_ref().unwrap().settings,
        setup.settings
    );
    d.update(Message::PageSetup(P::Open));
    d.update(Message::PageSetup(P::Remove(setup.id)));
    assert!(d.book().page_setups.is_empty());
    assert!(d.open_sheet().unwrap().plot.is_some());
}

#[test]
fn plot_profile_choice_transfer_and_last_sheet_removal_keep_both_libraries() {
    use kentos_sheet::{ops::Op, plot_profile::SavePlotProfiles, print_setup::SavePageSetups};
    use kentos_sheet_ui::page_setup::SetupMessage as P;
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/plot-profiles.json"
    ))
    .unwrap();
    let p: kentos_sheet::plot_profile::PlotProfile =
        serde_json::from_value(data["cases"][10]["exchange"]["profile"].clone()).unwrap();
    let setups: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/page-setups.json"
    ))
    .unwrap();
    let setup = serde_json::from_value(setups["cases"][0]["setup"].clone()).unwrap();
    let mut d = designer();
    assert!(d.apply(
        vec![
            Op::SavePlotProfiles(SavePlotProfiles {
                profiles: vec![p.clone()]
            }),
            Op::SavePageSetups(SavePageSetups {
                setups: vec![setup]
            })
        ],
        "Baskı kaynakları"
    ));
    for m in [P::Open, P::Profile(p.id.clone()), P::Apply] {
        d.update(Message::PageSetup(m));
    }
    assert_eq!(
        d.open_sheet()
            .unwrap()
            .plot
            .as_ref()
            .unwrap()
            .settings
            .profile_snapshot,
        Some(p.clone())
    );
    let text = d.kpafta().unwrap();
    d.update(Message::ImportText("aynı kitap.kpafta".into(), text));
    d.update(Message::ImportChoose(false));
    assert!(d.error().is_none(), "{:?}", d.error());
    assert_eq!(d.book().plot_profiles.len(), 2);
    assert_eq!(d.book().page_setups.len(), 2);
    assert_ne!(d.book().plot_profiles[0].id, d.book().plot_profiles[1].id);
    assert_ne!(
        d.book().plot_profiles[0].name,
        d.book().plot_profiles[1].name
    );
    let ids = d
        .book()
        .sheets
        .iter()
        .map(|s| s.id.clone())
        .collect::<Vec<_>>();
    for id in ids {
        d.update(Message::RemoveSheet(id));
    }
    assert!(d.project_sheets().unwrap().is_some());
    assert_eq!(d.book().plot_profiles.len(), 2);
    assert_eq!(d.book().page_setups.len(), 2);
}

#[test]
fn editing_offsets_or_saving_a_preset_keeps_an_archived_profile_after_library_removal() {
    use kentos_sheet::{ops::Op, plot_profile::SavePlotProfiles};
    use kentos_sheet_ui::page_setup::SetupMessage as P;
    let data: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/sheet/v1/plot-profiles.json"
    ))
    .unwrap();
    let p: kentos_sheet::plot_profile::PlotProfile =
        serde_json::from_value(data["cases"][10]["exchange"]["profile"].clone()).unwrap();
    let mut d = designer();
    assert!(d.apply(
        vec![Op::SavePlotProfiles(SavePlotProfiles {
            profiles: vec![p.clone()]
        })],
        "Profil"
    ));
    for m in [P::Open, P::Profile(p.id.clone()), P::Apply] {
        d.update(Message::PageSetup(m));
    }
    assert!(d.apply(
        vec![Op::SavePlotProfiles(SavePlotProfiles { profiles: vec![] })],
        "Kitaplıktan kaldır"
    ));
    for m in [
        P::Open,
        P::Offset(0, 5.),
        P::Apply,
        P::Open,
        P::Name("Arşiv baskısı".into()),
        P::Save,
    ] {
        d.update(Message::PageSetup(m));
    }
    assert!(d.error().is_none(), "{:?}", d.error());
    assert_eq!(
        d.open_sheet()
            .unwrap()
            .plot
            .as_ref()
            .unwrap()
            .settings
            .profile_snapshot,
        Some(p.clone())
    );
    assert_eq!(d.book().page_setups[0].settings.profile_snapshot, Some(p));
}

#[test]
fn twenty_plot_ink_drafts_use_the_same_fields_assignments_capture_and_single_undo() {
    use kentos_sheet::plot_profile::{PlotColor, PlotProfile};
    use kentos_sheet_ui::plot_profiles::{ColorMode, PlotMessage as P};
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../fixtures/sheet/v1/plot-ink.json")).unwrap();
    for c in data["cases"].as_array().unwrap() {
        let expected: PlotProfile = serde_json::from_value(c["profile"].clone()).unwrap();
        let style = &expected.entries[0].style;
        let mut d = Designer::new(Context {
            layers: vec![("cizim".into(), "Çizim".into())],
            ..context()
        });
        let mut book = kentos_sheet::SheetBook::default();
        book.sheets
            .push(serde_json::from_value(c["sheet"].clone()).unwrap());
        d.load(book);
        d.update(Message::Tab(1));
        d.update(Message::Select(vec!["box".into()]));
        let before = d.book().clone();
        let mode = match style.color {
            PlotColor::Object => ColorMode::Object,
            PlotColor::Black => ColorMode::Black,
            PlotColor::Grayscale => ColorMode::Gray,
            PlotColor::Color { .. } => ColorMode::Color,
        };
        let mut edits = vec![
            P::Open,
            P::New(expected.kind),
            P::Name(expected.name.clone()),
            P::Key(expected.entries[0].key.clone()),
            P::ColorMode(mode),
            P::Screening(f64::from(style.screening)),
            P::Weight(true),
            P::WeightMm(f64::from(style.line_weight.unwrap()) / 1000.),
            P::Dash(true),
            P::DashText(
                style
                    .dash
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|v| (f64::from(*v) / 1000.).to_string())
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            P::Opacity(true),
            P::Alpha(f64::from(style.opacity.unwrap())),
            P::Cap(style.cap),
            P::Join(style.join),
            P::AssignLayer("cizim".into()),
            P::AssignSelected,
        ];
        if let PlotColor::Color { value } = &style.color {
            edits.push(P::Color(value.clone()));
        }
        edits.push(P::Save(true));
        for edit in edits {
            d.update(Message::PlotProfiles(edit));
        }
        assert!(d.error().is_none(), "{} {:?}", c["name"], d.error());
        let p = &d.book().plot_profiles[0];
        assert_eq!(p.entries, expected.entries);
        assert_eq!(p.assignments, expected.assignments);
        assert_eq!(p.default_style, expected.default_style);
        assert_eq!(
            d.open_sheet()
                .unwrap()
                .plot
                .as_ref()
                .unwrap()
                .settings
                .profile_snapshot
                .as_ref(),
            Some(p)
        );
        assert_eq!(d.open_sheet().unwrap().items, before.sheets[0].items);
        d.update(Message::Undo);
        assert_eq!(d.book(), &before);
        d.update(Message::Redo);
        assert_eq!(d.book().plot_profiles.len(), 1);
    }
}

#[test]
fn a_failed_viewport_calculation_refuses_pdf_and_svg_instead_of_printing_a_placeholder() {
    struct Refused;
    impl kentos_sheet_ui::ViewportPainter for Refused {
        fn paint(
            &self,
            _: &kentos_sheet_ui::ViewportRequest<'_>,
            _: &mut iced::widget::canvas::Frame,
        ) -> bool {
            panic!("invalid geometry must not reach the raster fallback")
        }
        fn export_content(
            &self,
            _: &kentos_sheet_ui::ViewportRequest<'_>,
        ) -> Result<Option<kentos_sheet::pdf::ViewportContent>, String> {
            Err("plot_curve_too_complex: bölün".into())
        }
    }
    let d = designer();
    let host = kentos_sheet_ui::export::PdfHost {
        fonts: vec![],
        render: d.export_inputs(),
    };
    assert!(
        d.pdf(&Refused, host)
            .unwrap_err()
            .contains("plot_curve_too_complex")
    );
    assert!(
        d.svg(&Refused)
            .unwrap_err()
            .contains("plot_curve_too_complex")
    );
}

#[test]
fn an_unpaintable_raster_viewport_refuses_pdf_and_svg_instead_of_succeeding_with_gray_ink() {
    struct Missing;
    impl kentos_sheet_ui::ViewportPainter for Missing {
        fn paint(
            &self,
            _: &kentos_sheet_ui::ViewportRequest<'_>,
            _: &mut iced::widget::canvas::Frame,
        ) -> bool {
            false
        }
    }
    let d = designer();
    let host = kentos_sheet_ui::export::PdfHost {
        fonts: vec![],
        render: d.export_inputs(),
    };
    assert!(d.pdf(&Missing, host).unwrap_err().contains("çizilemedi"));
    assert!(d.svg(&Missing).unwrap_err().contains("çizilemedi"));
}

/// A viewport's level (docs/adr/0716): Kat writes the level whole (a patch's object merges key by key), Alt kat soluk keeps
/// it, Bütün katlar takes it away, each one step; Alt kat soluk with no level is no step.
#[test]
fn a_viewport_draws_a_level() {
    use kentos_sheet::kinds::ViewportLevel;
    let level = |d: &Designer| match &item(d, "Görünüm penceresi").kind {
        ItemKind::Viewport(m) => m.level.clone(),
        other => panic!("{other:?}"),
    };
    let on = |id: &str, below: bool| {
        Some(ViewportLevel {
            id: id.to_owned(),
            below,
            roof: false,
        })
    };
    let mut d = Designer::new(Context {
        levels: vec![
            ("zemin".into(), "Zemin kat".into()),
            ("kat-1".into(), "1. kat".into()),
        ],
        ..context()
    });
    new_sheet(&mut d);
    let viewport = item(&d, "Görünüm penceresi").id.clone();
    d.update(Message::Select(vec![viewport]));
    assert_eq!(level(&d), None, "a new viewport draws every level");
    d.update(Message::ViewportLevelBelow(true));
    assert_eq!(level(&d), None);
    d.update(Message::ViewportLevel(Some("kat-1".into())));
    assert_eq!(level(&d), on("kat-1", false));
    d.update(Message::ViewportLevelBelow(true));
    assert_eq!(level(&d), on("kat-1", true));
    d.update(Message::ViewportLevel(Some("zemin".into())));
    assert_eq!(level(&d), on("zemin", true), "Alt kat soluk is kept");
    d.update(Message::ViewportLevel(None));
    assert_eq!(level(&d), None);
    d.update(Message::Undo);
    assert_eq!(level(&d), on("zemin", true), "one step each");
    d.update(Message::Undo);
    d.update(Message::Undo);
    assert_eq!(level(&d), on("kat-1", false));
    d.update(Message::Undo);
    assert_eq!(level(&d), None);
    // A step would drop what Yinele brings back.
    assert!(d.can_redo());
    d.update(Message::ViewportLevelBelow(true));
    assert!(d.can_redo(), "Alt kat soluk with no level is no step");
    d.update(Message::Redo);
    assert_eq!(level(&d), on("kat-1", false));
}

/// docs/adr/0718: Yeni ▾'s Kat planı paftaları asks the default template's questions once, then makes a sheet per
/// level, each viewport drawing its level on the levels' box at the project's scale, in one step that Geri al takes back.
#[test]
fn kat_plani_paftalari_make_a_sheet_per_level() {
    use kentos_sheet::kinds::ViewportLevel;
    let mut d = Designer::new(Context {
        levels: vec![
            ("zemin".into(), "Zemin kat".into()),
            ("kat-1".into(), "1. kat".into()),
        ],
        level_bounds: Some([500_000.0, 4_420_000.0, 500_012.0, 4_420_008.0]),
        ..context()
    });
    let effects = d.update(Message::LevelSheets);
    if d.questions().is_some() {
        assert!(effects.is_empty(), "the questions first");
        let effects = d.update(Message::Questions(QuestionsMessage::Make));
        assert!(effects.contains(&Effect::ShowSheet), "{effects:?}");
    } else {
        assert!(effects.contains(&Effect::ShowSheet), "{effects:?}");
    }
    let book = d.book();
    let names: Vec<&str> = book.sheets.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["A-101 Zemin kat planı", "A-102 1. kat planı"]);
    for (sheet, level) in book.sheets.iter().zip(["zemin", "kat-1"]) {
        let viewport = sheet
            .items
            .iter()
            .find_map(|i| match &i.kind {
                ItemKind::Viewport(m) => Some(m),
                _ => None,
            })
            .expect("a viewport");
        assert_eq!(
            viewport.level,
            Some(ViewportLevel {
                id: level.into(),
                below: false,
                roof: false
            })
        );
        let v = &viewport.view;
        assert_eq!(v.scale, 1000, "the project's scale");
        assert_eq!(
            v.center.map(|c| (c.x, c.y)),
            Some((500_006.0, 4_420_004.0)),
            "the levels' box"
        );
    }
    assert_eq!(
        d.open_sheet().map(|s| s.name.as_str()),
        Some("A-101 Zemin kat planı")
    );
    d.update(Message::Undo);
    assert!(d.book().sheets.is_empty(), "one step");
}

#[test]
fn a_failed_host_preview_stays_visible_until_retry_or_reopening_output_options() {
    use kentos_sheet_ui::message::PdfMessage;
    let mut d = designer();
    d.update(Message::Print);
    let before = d.book().clone();
    d.print_preview_failed("R1C1 · Tablo alanı güncel değil.");
    assert_eq!(
        d.error(),
        Some("Baskı önizlenemedi: R1C1 · Tablo alanı güncel değil.")
    );
    assert_eq!(d.book(), &before);
    assert_eq!(
        d.update(Message::Pdf(PdfMessage::Preview)),
        [Effect::PrintPreview]
    );
    assert!(d.error().is_none());
    d.print_preview_failed("Kaynak okunamıyor.");
    d.update(Message::CloseDialog);
    d.update(Message::Print);
    assert!(d.error().is_none());
    assert_eq!(d.book(), &before);
}

#[test]
fn a_failed_host_output_reopens_options_without_losing_scope_or_changing_the_book() {
    use kentos_sheet_ui::message::{PdfMessage, PdfScope};
    let mut d = designer();
    d.update(Message::Print);
    d.update(Message::Pdf(PdfMessage::Scope(PdfScope::All)));
    let before = d.book().clone();
    let options = d.output_pdf_options();
    d.update(Message::Pdf(PdfMessage::Save));
    assert!(d.window(lend(&DemoViewports)).is_none());
    d.output_failed(ExportKind::Pdf, false, "P · Çizgi tipi eksik.");
    assert!(d.window(lend(&DemoViewports)).is_some());
    assert_eq!(d.error(), Some("Dışa aktarılamadı: P · Çizgi tipi eksik."));
    assert_eq!(d.output_pdf_options(), options);
    assert_eq!(d.book(), &before);
    d.update(Message::CloseDialog);
    d.update(Message::Print);
    assert!(d.error().is_none());
}

/// UR-027: a text written in the inspector's editor and not applied is applied to its item when another item is
/// chosen, not dropped with the choice.
#[test]
fn a_text_written_and_not_applied_is_kept_when_another_item_is_chosen() {
    let mut d = designer();
    let sheet = &d.book().sheets[0];
    let texts: Vec<String> = sheet
        .items
        .iter()
        .filter(|i| matches!(i.kind, ItemKind::Text(_)))
        .map(|i| i.id.clone())
        .collect();
    let (first, other) = (texts[0].clone(), texts[1].clone());
    d.update(Message::Select(vec![first.clone()]));
    let field = d
        .kind_field_names()
        .iter()
        .position(|p| *p == "Metin")
        .expect("the text's field");
    d.update(Message::Inspector(
        kentos_ui::widget::inspector::Event::Edit {
            id: field,
            text: "Ada 101 vaziyet planı".into(),
        },
    ));
    d.update(Message::Select(vec![other]));
    let item = d.book().sheets[0]
        .items
        .iter()
        .find(|i| i.id == first)
        .expect("the item");
    let ItemKind::Text(t) = &item.kind else {
        panic!("a text")
    };
    assert_eq!(t.content, "Ada 101 vaziyet planı", "applied, not lost");
}

/// UR-028: a small shape over the viewport, chosen, its bottom-right handle dragged: the shape grows and stays chosen; the
/// viewport under the handle is not chosen instead.
#[test]
fn a_chosen_items_handle_wins_over_the_item_under_it() {
    let mut d = designer();
    let viewport = item(&d, "Görünüm penceresi").clone();
    let at = center(&viewport);
    d.update(Message::Tool(Tool::Add {
        tool: "shape".into(),
        preset: Some("ellipse".into()),
    }));
    drag(&mut d, at, [at[0] + 40_000.0, at[1] + 30_000.0], true);
    let shape = d.open_sheet().unwrap().items.last().unwrap().clone();
    assert_eq!(d.selection(), std::slice::from_ref(&shape.id));
    let corner = [
        f64::from(shape.frame.left + shape.frame.width),
        f64::from(shape.frame.top + shape.frame.height),
    ];
    drag(
        &mut d,
        corner,
        [corner[0] + 20_000.0, corner[1] + 15_000.0],
        true,
    );
    let after = d
        .open_sheet()
        .unwrap()
        .items
        .iter()
        .find(|i| i.id == shape.id)
        .unwrap()
        .clone();
    assert_eq!(
        d.selection(),
        std::slice::from_ref(&shape.id),
        "still the shape chosen"
    );
    assert!(
        after.frame.width > shape.frame.width + 10_000,
        "{:?} → {:?}",
        shape.frame,
        after.frame
    );
}

#[test]
fn a_list_row_clicked_with_shift_or_command_adds_and_takes_away_as_on_the_paper() {
    use iced::keyboard::Modifiers;
    let mut d = designer();
    let ids: Vec<_> = d
        .open_sheet()
        .expect("a sheet")
        .items
        .iter()
        .take(2)
        .map(|i| i.id.clone())
        .collect();
    assert_eq!(ids.len(), 2, "the template's items");
    d.update(Message::TreeClick(ids[0].clone(), false));
    d.set_modifiers(Modifiers::SHIFT);
    d.update(Message::TreeClick(ids[1].clone(), false));
    assert_eq!(d.selection(), ids.as_slice(), "Shift adds the row");
    d.set_modifiers(Modifiers::COMMAND);
    d.update(Message::TreeClick(ids[0].clone(), false));
    assert_eq!(
        d.selection(),
        std::slice::from_ref(&ids[1]),
        "⌘/Ctrl takes it away"
    );
    d.set_modifiers(Modifiers::empty());
    d.update(Message::TreeClick(ids[0].clone(), false));
    assert_eq!(
        d.selection(),
        std::slice::from_ref(&ids[0]),
        "a plain click chooses that row alone"
    );
}

#[test]
fn a_second_sheet_of_one_template_takes_a_name_of_its_own_and_lists_show_its_number() {
    let mut d = designer();
    new_sheet(&mut d);
    let names: Vec<String> = d.book().sheets.iter().map(|s| s.name.clone()).collect();
    assert_eq!(names.len(), 2);
    assert_ne!(names[0], names[1], "{names:?}");
    assert_eq!(names[1], format!("{} 2", names[0]));
    let mut sheet = d.book().sheets[0].clone();
    sheet.drawing_info = Some(kentos_sheet::drawing_set::DrawingInfo {
        number: "QA-001".into(),
        ..Default::default()
    });
    assert_eq!(sheet.listed_name(), format!("QA-001 · {}", names[0]));
    sheet.name = "QA-001 Kat planı".into();
    assert_eq!(
        sheet.listed_name(),
        "QA-001 Kat planı",
        "a name that starts with its number is not said twice"
    );
}

/// Yeni pafta starts with the program's own template, the gallery opening on it.
#[test]
fn yeni_pafta_starts_with_the_programs_own_template() {
    let mut d = Designer::new(context());
    let _ = d.update(Message::NewSheet);
    if d.questions().is_some() {
        let _ = d.update(Message::Questions(QuestionsMessage::Make));
    }
    assert_eq!(d.undo_label(), Some("Şablondan pafta: Mimari pafta"));
    d.update(Message::Gallery(GalleryMessage::Open));
    assert_eq!(d.gallery_cards()[0].id, "sys:cad-mimari");
}
