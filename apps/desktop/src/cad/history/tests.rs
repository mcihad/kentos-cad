//! Komut geçmişi's calls (docs/adr/0284) on the desktop.

use kentos_commands::{ReplayJournal, ReplayOutcome};
use kentos_native_application::ExecutionContext;
use serde_json::json;

use super::{Call, Event};
use crate::app::{App, Message};
use crate::tools_scenes::{E, N, Objects, click, open, run, typed};

/// A drawing on Çizim, Yol and Parsel, the view on the first 30 m.
pub(crate) fn drawing() -> App {
    let mut app = crate::files_testing::app_with_drawing();
    prepare(&mut app);
    app
}

/// [`drawing`] in `app`.
pub(crate) fn prepare(app: &mut App) {
    open(app, Objects::new());
    app.viewport.camera.fit(
        &kentos_render_wgpu::Bounds {
            min_x: E - 2.0,
            min_y: N - 2.0,
            max_x: E + 30.0,
            max_y: N + 20.0,
        },
        24.0,
    );
}

/// A circle drawn with Daire: its centre clicked, its radius typed.
pub(crate) fn circle_drawn(app: &mut App) {
    run(app, "tool.circle");
    click(app, [10.0, 8.0]);
    typed(app, "7.5");
    let _ = app.update(Message::LogFrame);
}

/// A circle refused by the command: its radius below zero.
pub(crate) fn circle_refused(app: &mut App) {
    let doc = &mut app.document.as_mut().expect("a drawing").model;
    let input = serde_json::from_value(json!({
        "layerId": "yol", "c": {"x": E + 20.0, "y": N + 4.0}, "r": -2.0
    }))
    .expect("the input reads");
    let _ = kentos_native_application::circle::execute(&mut ExecutionContext::new(doc), input);
    let _ = app.update(Message::LogFrame);
}

#[test]
fn a_tool_s_command_is_in_the_history_with_its_python_and_replay() {
    let mut app = drawing();
    circle_drawn(&mut app);
    let calls: Vec<_> = app
        .cad
        .history
        .entries
        .iter()
        .filter_map(|e| match &e.call {
            Call::Row(r) => Some((e.id, r.command.clone())),
            Call::Refused(_) => None,
        })
        .collect();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].1.as_deref(), Some("cad.circle.create"));
    let id = calls[0].0;
    let entry = app.cad.history.get(id).expect("the call").clone();

    let row = app.row_now(&entry).expect("its row");
    let layer = |id: &str| (id == "cizim").then(|| "Çizim".to_owned());
    let words = super::text::inputs(row.input.as_ref().expect("its input"), &layer);
    assert!(words.contains("Merkez: 487010, 4420008"), "{words}");
    assert!(words.contains("Yarıçap: 7.5"), "{words}");
    assert_eq!(super::text::outcome(row), "1 nesne eklendi");

    let python = app.python_of(&entry).expect("its Python");
    assert!(
        python.starts_with("# Daire oluştur — cad.circle.create v1\n"),
        "{python}"
    );
    assert!(python.contains("command = cad.circle.create\n"), "{python}");
    assert!(python.contains("\"r\": 7.5"), "{python}");

    // Shown under it, then copied: the log says where it went.
    let _ = app.update(Message::Cad(crate::cad::Event::History(Event::Toggle(id))));
    assert_eq!(app.cad.history.open, Some(id));
    let _ = app.update(Message::Cad(crate::cad::Event::History(Event::CopyPython(
        id,
    ))));
    assert!(app.log.said(
        kentos_interaction::Level::Info,
        "Python kodu panoya kopyalandı"
    ));

    // The replay input runs the same command again on the drawing as it was.
    let replay: ReplayJournal =
        serde_json::from_str(&app.replay_of(&entry).expect("its replay input"))
            .expect("kentos.replay/1");
    assert_eq!(replay.format, "kentos.replay/1");
    assert_eq!(replay.calls.len(), 1);
    let _ = app.run("edit.undo");
    let undone = app.row_now(&entry).expect("its row").status;
    assert_eq!(
        undone,
        kentos_commands::CallStatus::Undone,
        "read as the drawing has it now"
    );
    assert!(super::text::outcome(app.row_now(&entry).expect("row")).ends_with("geri alındı"));
    let doc = &mut app.document.as_mut().expect("a drawing").model;
    let report = kentos_native_application::replay::replay(doc, None, &replay);
    assert_eq!(report.steps[0].outcome, ReplayOutcome::Same, "{report:?}");
}

#[test]
fn a_refused_call_says_its_code_and_gives_its_python() {
    let mut app = drawing();
    circle_refused(&mut app);
    let entry = app
        .cad
        .history
        .entries
        .iter()
        .find(|e| matches!(e.call, Call::Refused(_)))
        .expect("the refused call")
        .clone();
    let Call::Refused(r) = &entry.call else {
        unreachable!()
    };
    let said = super::text::refusal(r);
    assert!(
        said.starts_with("Reddedildi, hiçbir şey yazılmadı · "),
        "{said}"
    );
    assert!(
        said.contains(&r.error.as_ref().expect("its error").code),
        "{said}"
    );
    assert!(app.python_of(&entry).is_some());
    let replay: ReplayJournal =
        serde_json::from_str(&app.replay_of(&entry).expect("its replay input")).expect("reads");
    let doc = &mut app.document.as_mut().expect("a drawing").model;
    let report = kentos_native_application::replay::replay(doc, None, &replay);
    assert_eq!(
        report.steps[0].outcome,
        ReplayOutcome::Failed,
        "refused again"
    );
}

#[test]
fn the_replay_input_is_saved_where_asked_and_cleared_with_the_history() {
    let mut app = drawing();
    circle_drawn(&mut app);
    let id = app.cad.history.entries[0].id;
    let dir = std::env::temp_dir().join(format!("kentos-history-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let path = dir.join("komut.json");
    let _ = app.update(Message::Cad(crate::cad::Event::History(Event::SaveTo(
        id,
        Some(path.clone()),
    ))));
    let text = std::fs::read_to_string(&path).expect("written");
    assert!(text.contains("\"format\": \"kentos.replay/1\""));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = app.update(Message::HistoryCleared);
    assert!(app.cad.history.entries.is_empty());
    // A call after the clearing is listed; the ones before do not come back.
    circle_drawn(&mut app);
    assert_eq!(app.cad.history.entries.len(), 1);
}

#[test]
fn an_edit_without_a_command_has_no_buttons() {
    let mut app = drawing();
    let doc = app.document.as_mut().expect("a drawing");
    let mut settings = doc.settings().clone();
    settings.plot_scale = 750.0;
    doc.model.set_settings(settings);
    circle_drawn(&mut app);
    let edit = app
        .cad
        .history
        .entries
        .iter()
        .find(|e| matches!(&e.call, Call::Row(r) if r.kind == kentos_commands::CallKind::Edit))
        .expect("the settings' edit")
        .clone();
    let Call::Row(row) = &edit.call else {
        unreachable!()
    };
    assert_eq!(
        super::text::row_title(row),
        "Komutsuz düzenleme: Proje ayarları"
    );
    assert!(app.python_of(&edit).is_none());
    assert!(
        app.call_buttons(&edit, false).is_none(),
        "no Python, copy, play or save on an edit made without a command"
    );
    let call = app
        .cad
        .history
        .entries
        .iter()
        .find(|e| matches!(&e.call, Call::Row(r) if r.kind == kentos_commands::CallKind::Command))
        .expect("Daire's call")
        .clone();
    assert!(app.call_buttons(&call, false).is_some());
}

#[test]
fn block_only_file_update_does_not_claim_the_drawing_was_unchanged() {
    let mut app = crate::files_testing::app_with_drawing();
    let mut source = kentos_kcad::decode(include_bytes!(
        "../../../../../fixtures/kcad/v2/dynamic-blocks.kcad"
    ))
    .expect("fixture");
    app.document = Some(crate::document::Document::from_v2(source.clone(), None).expect("drawing"));
    let id = source.blocks[0].id;
    let instances = source.entities.clone();
    source.blocks[0].entities.push(
        serde_json::from_value(json!({
            "kind":"line","id":5,"layerId":"","attrs":{},
            "a":{"x":0.06,"y":0.45},"b":{"x":0.3,"y":0.45}
        }))
        .expect("new piece"),
    );
    let folder = crate::files_testing::scratch("history-block-outcome");
    let path = folder.join("updated.dxf");
    crate::document::write(&source, &path).expect("source file");
    app.blocks_redefine_chosen(id, Some(path.clone()));
    let _ = app.update(Message::LogFrame);
    let entry = app.cad.history.entries.iter().find(|e| {
        matches!(&e.call, Call::Row(r) if r.command.as_deref() == Some("file.import.block"))
    }).expect("file command in history").clone();
    let row = app.row_now(&entry).expect("current row");
    assert_ne!(row.base, row.revision);
    assert!(row.created.is_empty() && row.changed.is_empty() && row.removed.is_empty());
    assert_eq!(super::text::outcome(row), "Çizim güncellendi");
    assert_eq!(
        app.document
            .as_ref()
            .unwrap()
            .model
            .to_snapshot_v2()
            .entities,
        instances
    );

    app.blocks_redefine_chosen(id, Some(path));
    let _ = app.update(Message::LogFrame);
    let unchanged = app
        .cad
        .history
        .entries
        .iter()
        .rev()
        .find_map(|e| match &e.call {
            Call::Row(row) if row.command.as_deref() == Some("file.import.block") => Some(row),
            _ => None,
        })
        .expect("no-op command");
    assert_eq!(unchanged.base, unchanged.revision);
    assert_eq!(super::text::outcome(unchanged), "Çizimde değişiklik yok");
    let _ = app.run("edit.undo");
    assert_eq!(
        super::text::outcome(app.row_now(&entry).expect("undo row")),
        "Çizim güncellendi · geri alındı"
    );
    std::fs::remove_dir_all(folder).unwrap();
}

/// A key a call's input carries (a service address written with its key, a note) is written hidden in the call's
/// Python, the history's script and its replay: they are copied and shared (docs/adr/8057 §111, ECO-API-13).
#[test]
fn a_key_in_a_call_is_hidden_in_its_python_and_replay() {
    let mut app = drawing();
    circle_drawn(&mut app);
    let key = format!("{}{}", "sk-p", "roj-") + &"aB3dE5gH7jK9mN2pQ4sT6vW8yZ0cF1x".repeat(2);
    for entry in &mut app.cad.history.entries {
        if let Call::Row(row) = &mut entry.call
            && let Some(input) = row.input.as_mut()
        {
            input["comment"] = json!(format!(
                "Altlık servisi https://tiles.ornek.bel.tr/{{z}}/{{x}}/{{y}}?k={key}"
            ));
        }
    }
    let entry = app
        .cad
        .history
        .entries
        .iter()
        .find(|e| matches!(e.call, Call::Row(_)))
        .expect("the call")
        .clone();
    let python = app.python_of(&entry).expect("its Python");
    let script = app.python_script_of_history().expect("the script");
    for (what, text) in [("Python", &python), ("betik", &script)] {
        assert!(!text.contains(&key), "{what}:\n{text}");
        assert!(
            text.contains("‹OpenAI API anahtarı gizlendi›"),
            "{what}:\n{text}"
        );
    }
    // The replay's journal row the same way, each text alone: a private key's armour hidden whole inside its text,
    // the JSON around it as it was.
    let armour = format!(
        "-----BEGIN {} KEY-----\nMIIE\n-----END {} KEY-----",
        "PRIVATE", "PRIVATE"
    );
    let row =
        json!({ "calls": [{ "input": { "comment": format!("{key} ve\n{armour}"), "r": 7.5 } }] });
    let hidden = super::without_secrets(&row);
    assert_eq!(
        hidden,
        json!({ "calls": [{ "input": {
            "comment": "‹OpenAI API anahtarı gizlendi› ve\n‹özel anahtar gizlendi›", "r": 7.5 } }] })
    );
}
