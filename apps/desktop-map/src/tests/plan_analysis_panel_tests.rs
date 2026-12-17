//! Plan analizi (plan_analysis_panel.rs, docs/adr/9255 §15) on the shared cases' plan (zoning_analysis_cases.py): the
//! panel reads the whole plan, the decision areas selected alone, and reads again when the drawing changes; a walking
//! row's button selects the dwellings beyond it. And its pictures.

use crate::map;
use crate::map_ext::*;
use kentos_commands::{AnalysisScope, CommandResult, ZoningAnalyzed};
use kentos_domain::Slot;
use kentos_launch::Module;
use serde_json::Value;

use crate::app::{App, Message, Panel};
use crate::plan_analysis_panel::Event as P;

/// `cad.zoning.analysis`'s plan: 300 × 200 m, one road, six decision areas inside and one outside.
fn snapshot() -> kentos_commands::DocumentSnapshotV2 {
    let cases: Value = serde_json::from_str(include_str!(
        "../../../../fixtures/commands/v1/cad.zoning.analysis.json"
    ))
    .expect("cases");
    serde_json::from_value(cases["setup"].clone()).expect("the drawing reads")
}

fn opened() -> App {
    let (mut app, _) = App::boot(None);
    app.program = Some(Module::Map);
    let doc = crate::document::Document::from_v2(snapshot(), None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

fn read(app: &App) -> ZoningAnalyzed {
    match app.plan_analysis_read().expect("a drawing") {
        CommandResult::Completed { output, .. } => output,
        other => panic!("no analysis: {other:?}"),
    }
}

#[test]
fn the_panel_reads_the_plan_the_selection_and_again_when_the_drawing_changes() {
    let mut app = opened();
    let whole = read(&app);
    assert_eq!(
        (whole.scope, whole.areas, whole.plan_area),
        (AnalysisScope::Plan, 6, 60_000.0)
    );
    assert_eq!(whole.unassigned.areas, 1, "K6 has no use");
    // The two areas selected (the road with them is no decision area): those alone.
    app.selection.set(vec![Slot(3), Slot(5), Slot(2)]);
    let chosen = read(&app);
    assert_eq!((chosen.scope, chosen.areas), (AnalysisScope::Selection, 2));
    assert_eq!(chosen.road_share, None);
    // The drawing changes: K6 painted a park; the panel reads it again.
    app.selection.set(Vec::new());
    let doc = app.document.as_mut().expect("a drawing");
    let uid = doc.model.uid(Slot(8)).expect("K6").to_string();
    let result = kentos_native_application::zoning_uses::execute(
        &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
        kentos_commands::ZoningAreasAssign {
            uids: vec![uid],
            usage: Some(Some("park".into())),
            order: None,
            floors: None,
            height: None,
            taks: None,
            kaks: None,
            front: None,
            side: None,
            rear: None,
            sign_layer_id: None,
            expected_revision: None,
        },
    );
    assert!(matches!(result, CommandResult::Completed { .. }));
    let after = read(&app);
    assert_eq!(after.unassigned.areas, 0);
    assert!(after.green.area > whole.green.area);
}

#[test]
fn a_walking_row_selects_the_dwellings_beyond_it() {
    let mut app = opened();
    let a = read(&app);
    let anaokulu = a
        .walking
        .iter()
        .find(|w| w.id == "anaokulu")
        .expect("the row");
    assert_eq!(anaokulu.facilities, 0);
    assert_eq!(
        anaokulu.unserved.len(),
        2,
        "both dwellings, no kindergarten"
    );
    let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Select(
        anaokulu.unserved.clone(),
    ))));
    let mut picked: Vec<u32> = app.selection.ids().iter().map(|s| s.0).collect();
    picked.sort_unstable();
    assert_eq!(picked, vec![3, 6], "K1 and K4, the dwellings");
}

/// Dışarıda kalanları işaretle (docs/adr/9255 §43): the two dwellings, each beyond seven walking distances, marked on
/// the plan's notes layer — an outline and seven lines each — in one step; pressed again, the old marks give way.
#[test]
fn marking_writes_the_dwellings_left_outside_on_the_notes_layer_once() {
    let mut app = opened();
    let marks = |app: &App| -> Vec<(String, String)> {
        app.document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .filter_map(|e| {
                let what = e.base().attrs.get(kentos_commands::ZONING_MARK_ATTR)?;
                Some((e.base().layer_id.clone(), what.clone()))
            })
            .collect()
    };
    let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Mark)));
    let first = marks(&app);
    assert_eq!(first.len(), 2 + 14, "{first:?}");
    assert!(
        first.iter().all(|(layer, _)| layer == "notlar"),
        "{first:?}"
    );
    assert_eq!(first.iter().filter(|(_, w)| w == "sınır").count(), 2);
    let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Mark)));
    assert_eq!(marks(&app).len(), 16, "the old marks gave way");
    let doc = app.document.as_mut().expect("a drawing");
    assert_eq!(doc.model.undo().as_deref(), Some("Plan analizi işareti"));
}

/// Yol alanları (docs/adr/9255 §47): without a sidewalk nor a median nothing is drawn, said; the road given Kaldırım 3 m
/// in Yol düzenle's command, the button draws the two blocks' sidewalks beside it on the road layer, one undo step.
#[test]
fn yol_alanlari_draws_the_sidewalks_on_the_road_layer() {
    let mut app = opened();
    let _ = app.update(Message::Run("map.planRoadAreas"));
    let areas = |app: &App| -> Vec<String> {
        app.document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .filter(|e| {
                e.base()
                    .attrs
                    .contains_key(kentos_commands::ZONING_ROAD_AREA_ATTR)
            })
            .map(|e| e.base().layer_id.clone())
            .collect()
    };
    assert!(areas(&app).is_empty());
    let doc = app.document.as_mut().expect("a drawing");
    let road = doc.model.uid(Slot(2)).expect("the road").to_string();
    let result = kentos_native_application::zoning_road_edit::execute(
        &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
        kentos_commands::ZoningRoadsEdit {
            uids: vec![road],
            width: None,
            kind: None,
            turn: None,
            sidewalk: Some(3.0),
            median: None,
            cycle: None,
            trim_parcels: false,
            expected_revision: None,
        },
    );
    assert!(
        matches!(result, CommandResult::Completed { .. }),
        "{result:?}"
    );
    let _ = app.update(Message::Run("map.planRoadAreas"));
    let drawn = areas(&app);
    assert!(
        !drawn.is_empty() && drawn.iter().all(|l| l == "yollar"),
        "{drawn:?}"
    );
    let doc = app.document.as_mut().expect("a drawing");
    assert_eq!(doc.model.undo().as_deref(), Some("Yol alanları"));
}

/// The step list (docs/adr/9255 §26): the shared cases' plan has its boundary, one road, seven decision areas (one
/// outside the boundary) of which one has no use and two a building condition, and no parcels. An empty drawing has
/// none of them.
#[test]
fn the_step_list_counts_where_the_plan_stands() {
    let app = opened();
    let s = kentos_native_application::zoning_steps::read(
        &app.document.as_ref().expect("a drawing").model,
    );
    assert_eq!(s.boundary, Some(60_000.0));
    assert_eq!(s.roads, 1);
    assert_eq!((s.areas, s.unassigned, s.conditioned), (7, 1, 2));
    assert_eq!(s.parcels, 0);
    let empty = emptied();
    let s = kentos_native_application::zoning_steps::read(
        &empty.document.as_ref().expect("a drawing").model,
    );
    assert_eq!(
        s,
        kentos_native_application::zoning_steps::PlanSteps::default()
    );
}

/// The shared cases' drawing with nothing drawn: an empty plan.
fn emptied() -> App {
    let (mut app, _) = App::boot(None);
    app.program = Some(Module::Map);
    let mut snap = snapshot();
    snap.entities.clear();
    snap.uids.clear();
    let doc = crate::document::Document::from_v2(snap, None).expect("opens");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// The walking measure (docs/adr/9255 §30): along the roads the children's garden, fronting no road, is beyond every
/// dwelling; back to the crow's flight it is within reach again.
#[test]
fn the_walking_distances_are_measured_along_the_roads_when_chosen() {
    let mut app = opened();
    let garden = |a: &ZoningAnalyzed| {
        a.walking
            .iter()
            .find(|w| w.id == "cocuk-bahcesi")
            .map(|w| w.unserved.len())
            .expect("the children's garden row")
    };
    assert_eq!(garden(&read(&app)), 0);
    let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Walking(
        kentos_commands::WalkingMeasure::Network,
    ))));
    let along = read(&app);
    assert_eq!(
        along.walking_measure,
        kentos_commands::WalkingMeasure::Network
    );
    assert_eq!(garden(&along), 2, "K1 and K4");
    let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Walking(
        kentos_commands::WalkingMeasure::Straight,
    ))));
    assert_eq!(garden(&read(&app)), 0);
}

/// Plan notları (docs/adr/9255 §27): notes added, changed and emptied in the panel are the drawing's notes block, each
/// one undo step; the block stands right of the plan's boundary.
#[test]
fn the_plan_s_notes_are_written_in_the_panel() {
    let mut app = opened();
    let send = |app: &mut App, e: P| {
        let _ = app.update(Message::from(map::Event::PlanAnalysis(e)));
    };
    let notes = |app: &App| {
        kentos_native_application::zoning_notes::notes(
            &app.document.as_ref().expect("a drawing").model,
        )
    };
    send(&mut app, P::Note(0, "Birinci not.".into()));
    send(&mut app, P::Note(1, " İkinci not. ".into()));
    assert_eq!(notes(&app), ["Birinci not.", "İkinci not."]);
    send(&mut app, P::Note(0, "Değişen not.".into()));
    assert_eq!(notes(&app), ["Değişen not.", "İkinci not."]);
    send(&mut app, P::Note(0, String::new()));
    assert_eq!(notes(&app), ["İkinci not."]);
    // A note left as it was writes nothing; an empty new one neither.
    let revision = app.document.as_ref().map(|d| d.model.revision());
    send(&mut app, P::Note(0, "İkinci not.".into()));
    send(&mut app, P::Note(1, "  ".into()));
    assert_eq!(app.document.as_ref().map(|d| d.model.revision()), revision);
    let doc = app.document.as_mut().expect("a drawing");
    assert_eq!(doc.model.undo().as_deref(), Some("Plan notları"));
    assert_eq!(notes(&app), ["Değişen not.", "İkinci not."]);
    // The block: its title and its text.
    let marked = app
        .document
        .as_ref()
        .expect("a drawing")
        .model
        .entities()
        .filter(|e| {
            e.base()
                .attrs
                .contains_key(kentos_commands::PLAN_NOTES_ATTR)
        })
        .count();
    assert_eq!(marked, 2);
}

/// Planın ayarları (docs/adr/9255 §25): a ready corner rule, the district's population typed with its thousands' dots
/// and taken away by an empty value, each one undo step; a person's area that is no number is said and changes
/// nothing.
#[test]
fn the_plan_s_settings_are_changed_in_the_panel() {
    let mut app = opened();
    let send = |app: &mut App, e: P| {
        let _ = app.update(Message::from(map::Event::PlanAnalysis(e)));
    };
    let design = |app: &App| {
        app.document
            .as_ref()
            .and_then(|d| d.model.zoning_plan())
            .and_then(|z| z.design.clone())
            .expect("a plan design")
    };
    send(
        &mut app,
        P::Corners(kentos_commands::PlanCornerPreset::Historic),
    );
    assert_eq!(
        kentos_commands::PlanCornerPreset::of(&design(&app).corners),
        Some(kentos_commands::PlanCornerPreset::Historic)
    );
    // The analysis says a missing district population; given, it says none.
    let warned = |app: &App| match app.plan_analysis_read() {
        Some(CommandResult::Completed { warnings, .. }) => warnings
            .iter()
            .any(|w| w.code == "district_population_missing"),
        _ => false,
    };
    send(&mut app, P::District("150.000".into()));
    assert_eq!(design(&app).district_population, Some(150_000));
    assert!(!warned(&app));
    send(&mut app, P::District(String::new()));
    assert_eq!(design(&app).district_population, None);
    assert!(warned(&app));
    let before = design(&app);
    send(&mut app, P::PersonArea("otuz".into()));
    assert_eq!(design(&app), before, "nothing changes");
    send(&mut app, P::PersonArea("40".into()));
    assert_eq!(design(&app).person_area, 40.0);
    // Each its own step: the last undone, the area a person has is 35 again.
    let doc = app.document.as_mut().expect("a drawing");
    assert_eq!(doc.model.undo().as_deref(), Some("Planın ayarları"));
    assert_eq!(design(&app).person_area, 35.0);
}

/// The panel's pictures: the whole plan in the light theme at 1440×900, the two areas selected in the dark one at
/// 1100×650, each with the area table and then with EK-2, the green and the walking distances (`cargo test -p kentos-desktop-map --lib plan_analysis_panel_tests::screens -- --ignored --nocapture`).
#[test]
#[ignore]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    // The empty plan: the step list alone, the way in.
    {
        let size = Size::new(1440.0, 900.0);
        let mut app = emptied();
        let _ = app.update(Message::WindowResized(size));
        app.tab = "plan";
        let _ = app.update(Message::Run("map.planAnalysis"));
        app.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::PlanAnalysis,
            ));
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let file = out.join("plan-analizi-bos-koyu-genis.png");
        snapshot
            .render(app.view(), &app.theme())
            .save(&file)
            .expect("writes the picture");
        println!("{}", file.display());
    }
    for (theme, size, name, chosen) in [
        ("light", Size::new(1440.0, 900.0), "acik-genis", false),
        ("dark", Size::new(1100.0, 650.0), "koyu-dar", true),
    ] {
        let mut app = opened();
        let _ = app
            .settings
            .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
        app.apply_settings();
        let _ = app.update(Message::WindowResized(size));
        app.tab = "plan";
        let _ = app.update(Message::Run("map.planAnalysis"));
        app.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::PlanAnalysis,
            ));
        if chosen {
            app.selection.set(vec![Slot(3), Slot(6)]);
        }
        let mut snapshot = Snapshot::new(size).expect("a renderer");
        let mut update = |app: &mut App, m: Message| {
            let _ = app.update(m);
        };
        let mut shot = |app: &mut App, file: &str| {
            snapshot.settle(app, App::view, &mut update);
            let file = out.join(format!("plan-analizi-{file}-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        shot(&mut app, "alanlar");
        // The area table and the population closed: EK-2, the green and the walking distances in sight.
        for key in ["ayar", "alan", "nufus"] {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle(key))));
        }
        shot(&mut app, "donati");
        // Only the walking distances open, the marks' row under them (docs/adr/9255 §43); then back as they were.
        let only_walking = ["donati", "yesil", "dop", "not"];
        for key in only_walking {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle(key))));
        }
        // Öznitelikler closed for the picture: the panel has the column's height.
        app.docks
            .update(kentos_ui::widget::docking::Event::Closed(Panel::Properties));
        shot(&mut app, "yurume");
        // The marks pressed: each dwelling's outline and what it lacks, in the drawing; then taken back.
        let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Mark)));
        shot(&mut app, "isaretli");
        let _ = app.document.as_mut().expect("a drawing").model.undo();
        app.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::Properties,
            ));
        app.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::PlanAnalysis,
            ));
        for key in only_walking {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle(key))));
        }
        // EK-2 and the rest closed, Planın ayarları open again.
        for key in ["donati", "yesil", "yurume", "dop", "ayar"] {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle(key))));
        }
        shot(&mut app, "ayarlar");
        // Two notes written, Planın ayarları closed: Plan notları in sight.
        for (at, words) in [
            (0, "Bu plan 1/1000 ölçekli uygulama imar planıdır."),
            (
                1,
                "Ticaret alanlarında bodrum katlar otopark olarak kullanılır.",
            ),
        ] {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Note(
                at,
                words.into(),
            ))));
        }
        let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle("ayar"))));
        shot(&mut app, "notlar");
    }
}
