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

/// The panel's pictures: the whole plan in the light theme at 1440×900, the two areas selected in the dark one at
/// 1100×650, each with the area table and then with EK-2, the green and the walking distances (`cargo test -p kentos-desktop-map --lib plan_analysis_panel_tests::screens -- --ignored --nocapture`).
#[test]
#[ignore]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;
    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/gui-evidence");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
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
        for key in ["alan", "nufus"] {
            let _ = app.update(Message::from(map::Event::PlanAnalysis(P::Toggle(key))));
        }
        shot(&mut app, "donati");
    }
}
