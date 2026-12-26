//! What a turn draws, followed in the panel (docs/adr/9520 §4), against a provider on this computer: a room drawn in
//! one call and taken back in one step, the agent told of it; a delete planned by the program and asked in the panel
//! without another round of the model; two deletes approved together; the thinking's length kept with the agent.

use std::sync::{Mutex, OnceLock, PoisonError};

use iced::futures::StreamExt as _;
use kentos_agent::{AgentProfile, Effort, KeySource, ProviderKind};
use kentos_ui::widget::ai::{AiEvent, Phase, PromptState, ToolPhase};
use serde_json::{Value, json};

use super::tests::{Provider, calls, chatting, chatting_in, says, send};
use super::{Event, msg};
use crate::app::{App, Message};
use crate::files_testing::drive;

fn room() -> Value {
    json!({ "label": "Oda", "items": [
        { "kind": "wall", "as": "d", "layer": "Duvar", "closed": true, "width": 0.25,
          "pts": [[1000, 1000], [1006, 1000], [1006, 1004], [1000, 1004]] },
        { "kind": "door", "layer": "Kapı", "wall": "d", "at": [1003, 1000], "type": "Kapı 90" },
        { "kind": "window", "layer": "Pencere", "wall": "d", "at": [1006, 1002], "type": "Pencere 120" },
        { "kind": "space", "layer": "Mahal", "at": [1003, 1002], "name": "Oda" },
        { "kind": "dimension", "layer": "Ölçü", "pts": [[1000, 1000], [1006, 1000]], "offset": -1 } ] })
}

fn objects(app: &App) -> usize {
    app.document.as_ref().expect("a drawing").model.len()
}

fn sized(app: &mut App) {
    let _ = app.update(Message::Viewport(crate::viewport::Event::Resized(
        iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(900.0, 700.0)),
    )));
}

fn uids(app: &mut App, n: usize) -> Vec<String> {
    let list = kentos_headless::agent_tools::call(
        &mut super::host::AppHost(app),
        &mut kentos_headless::agent_tools::Guard::new(),
        "scene.entities",
        &json!({ "limit": n }),
    )
    .expect("the objects");
    list["items"]
        .as_array()
        .expect("a list")
        .iter()
        .take(n)
        .map(|e| e["uid"].as_str().expect("its id").to_owned())
        .collect()
}

fn asked(body: &Value) -> String {
    body["messages"]
        .as_array()
        .and_then(|m| m.iter().rev().find(|m| m["role"] == "user"))
        .and_then(|m| m["content"].as_str())
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn a_room_drawn_in_one_call_is_shown_and_taken_back_in_one_step() {
    let provider = Provider::start(|n, _| match n {
        0 => calls("c1", "scene__draw", &room()),
        1 => says("6 × 4 m oda çizildi."),
        _ => says("Anladım."),
    });
    let mut app = chatting(&provider);
    sized(&mut app);
    let before = objects(&app);
    let (message, task) = send(&mut app, "6 × 4 oda çiz.");
    drive(&mut app, task);

    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(objects(&app), before + 5, "{:?}", said.tools);
    assert_eq!(said.phase, Phase::Complete, "{:?}", said.failure);
    assert_eq!(
        said.tools.len(),
        1,
        "the line written while the call came is the call's"
    );
    assert!(
        said.tools[0].name.ends_with("5 nesne eklendi"),
        "{}",
        said.tools[0].name
    );
    let wrote = app.assistant.wrote.clone().expect("the strip");
    assert_eq!(wrote.words(), "5 nesne eklendi");
    assert!(app.assistant_can_undo(&wrote));
    // It was drawn a kilometre away from the view: the view went there.
    let v = app.viewport.camera.visible_bounds();
    let inside = v.min_x < 1000.0 && v.max_x > 1006.0 && v.min_y < 1000.0 && v.max_y > 1004.0;
    assert!(inside, "{v:?} {}", app.viewport.camera.width);
    // The model was told the drawing's state and not offered a picture it cannot see; the user sees their own words.
    let bodies = provider.bodies();
    assert_eq!(bodies.len(), 2, "one call, one answer");
    let first = asked(&bodies[0]);
    assert!(
        first.starts_with("6 × 4 oda çiz.") && first.contains("<cizim_durumu>"),
        "{first}"
    );
    let tools = bodies[0]["tools"].to_string();
    assert!(tools.contains("scene__draw") && !tools.contains("scene__picture"));
    let users: Vec<_> = app
        .assistant
        .chat
        .messages()
        .map(|m| m.body.clone())
        .collect();
    assert_eq!(users[users.len() - 2], "6 × 4 oda çiz.");

    let _ = app.update(msg(Event::Undo));
    assert_eq!(objects(&app), before, "one step");
    assert!(app.assistant.wrote.is_none());
    let (_, task) = send(&mut app, "Vazgeçtim.");
    drive(&mut app, task);
    assert!(asked(&provider.bodies()[2]).contains("geri aldı"));
}

/// Runs a turn, `answer` giving the panel's event once a call waits; whether one waited.
fn until_asked(
    app: &mut App,
    task: iced::Task<Message>,
    n: usize,
    answer: &dyn Fn(&App) -> Event,
) -> bool {
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn's events");
    let mut done = false;
    while let Some(action) = iced::futures::executor::block_on(stream.next()) {
        let iced_runtime::Action::Output(m) = action else {
            continue;
        };
        let next = app.update(m);
        drive(app, next);
        if !done && app.assistant.waiting() == n {
            let event = answer(app);
            let next = app.update(msg(event));
            drive(app, next);
            done = true;
        }
    }
    done
}

#[test]
fn a_delete_is_planned_by_the_program_and_asked_without_another_round() {
    let target = std::sync::Arc::new(OnceLock::<String>::new());
    let uid = std::sync::Arc::clone(&target);
    let provider = Provider::start(move |n, _| match n {
        0 => calls(
            "c1",
            "cad__run",
            &json!({ "command": "cad.entities.delete", "input": { "uids": [uid.get()] }, "mode": "auto" }),
        ),
        _ => says("Sildim."),
    });
    let mut app = chatting(&provider);
    let before = objects(&app);
    target.set(uids(&mut app, 1).remove(0)).expect("once");
    let (message, task) = send(&mut app, "Şunu sil.");
    let waited = until_asked(&mut app, task, 1, &|app| {
        assert_eq!(objects(app), before, "nothing before the user's word");
        let card = &app
            .assistant
            .chat
            .messages()
            .last()
            .expect("the answer")
            .tools[0];
        assert_eq!(card.phase, ToolPhase::Approval);
        assert!(
            card.detail.starts_with("1 nesne silinecek."),
            "{}",
            card.detail
        );
        assert!(!card.detail.contains("planId"), "{}", card.detail);
        Event::Chat(AiEvent::ApproveTool {
            message,
            tool: card.id,
            approved: true,
        })
    });
    assert!(waited);
    assert_eq!(objects(&app), before - 1);
    assert_eq!(
        provider.bodies().len(),
        2,
        "the call and the answer: no round for the plan"
    );
}

/// Two deletes in one answer, approved together: the second's plan is made again after the first is written.
#[test]
fn two_waiting_deletes_are_approved_together() {
    let targets = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
    let kept = std::sync::Arc::clone(&targets);
    let provider = Provider::start(move |n, _| {
        let uids = kept.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let delete = |i: usize| {
            json!({ "command": "cad.entities.delete", "input": { "uids": [uids[i]] }, "mode": "auto" }).to_string()
        };
        if n > 0 {
            return says("İkisini de sildim.");
        }
        let call = |i: usize| {
            json!({ "index": i, "id": format!("c{i}"), "type": "function",
                "function": { "name": "cad__run", "arguments": delete(i) } })
        };
        let chunk = |delta: Value, finish: Value| {
            let c = json!({ "id": "t", "object": "chat.completion.chunk", "created": 1, "model": "deneme-modeli",
                "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }] });
            format!("data: {c}\n\n")
        };
        let sse = [
            chunk(
                json!({ "role": "assistant", "content": null, "tool_calls": [call(0), call(1)] }),
                Value::Null,
            ),
            chunk(json!({}), json!("tool_calls")),
            "data: [DONE]\n\n".to_owned(),
        ];
        (200, sse.concat())
    });
    let mut app = chatting(&provider);
    let before = objects(&app);
    *targets.lock().unwrap_or_else(PoisonError::into_inner) = uids(&mut app, 2);
    let (message, task) = send(&mut app, "İkisini sil.");
    assert!(until_asked(&mut app, task, 2, &|_| Event::AnswerAll(true)));
    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(
        said.phase,
        Phase::Complete,
        "{:?} {:?}",
        said.failure,
        said.tools
    );
    assert_eq!(objects(&app), before - 2, "{:?}", said.tools);
    let wrote = app.assistant.wrote.clone().expect("the strip");
    assert_eq!(wrote.words(), "2 nesne silindi");
    let _ = app.update(msg(Event::Undo));
    assert_eq!(objects(&app), before, "both steps");
}

/// A new building project, as Yeni opens one: 1:100, nothing drawn.
fn new_building() -> App {
    let mut app = App::boot(None).0;
    let doc =
        crate::project::new::new_document(&crate::project::new::choices()).expect("a project");
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    app
}

/// An agent of Anthropic's in the panel; no provider is asked.
fn with_claude() -> App {
    let mut app = new_building();
    let mut agent = AgentProfile::new(ProviderKind::Anthropic, "Çizim asistanı", "claude-opus-5-6");
    agent.key = KeySource::Session;
    let store = &app.assistant.store;
    let agent = store.add(agent).expect("added");
    store.set_default(&agent.id).expect("the default");
    app.assistant.refresh();
    let _ = app.update(Message::Run("view.assistant"));
    app
}

#[test]
fn the_thinkings_length_is_kept_with_the_agent_and_the_picture_offered_to_one_that_sees() {
    let mut app = with_claude();
    let _ = app.update(msg(Event::Effort(1)));
    assert_eq!(
        app.assistant.agent().and_then(|a| a.effort),
        Some(Effort::Low)
    );
    let _ = app.update(msg(Event::Effort(0)));
    assert_eq!(app.assistant.agent().and_then(|a| a.effort), None);
    assert!(
        super::tool_specs(&mut app)
            .iter()
            .any(|t| t.name == "scene.picture")
    );
}

/// Asistan opened takes its column; another panel put in front of it gives the others their places back, and the
/// panel's own button does both.
#[test]
fn the_chat_takes_its_column_and_gives_it_back() {
    use crate::app::Panel;
    use kentos_ui::widget::docking::Event as Dock;
    let mut app = crate::files_testing::app_with_drawing();
    assert!(app.docks.is_shown(Panel::Properties));
    let _ = app.update(Message::Run("view.assistant"));
    assert!(app.docks.is_shown(Panel::Assistant) && !app.docks.is_shown(Panel::Properties));
    let _ = app.update(msg(Event::Tall));
    assert!(app.docks.is_shown(Panel::Properties), "Küçült");
    let _ = app.update(msg(Event::Tall));
    assert!(!app.docks.is_shown(Panel::Properties), "Büyüt");
    let _ = app.update(Message::Dock(Dock::Selected(Panel::Layers)));
    assert!(app.docks.is_shown(Panel::Layers) && app.docks.is_shown(Panel::Properties));
}

/// The pictures (`.run/gui-evidence/kullanim-9520/`): the panel before a word is said, after a plan drawn in one call,
/// with a delete waiting, and the settings' connection for other programs.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib assistant::drawn_tests::screens -- --ignored --nocapture"]
fn screens() {
    use crate::files_testing::usage_shots;
    crate::drawing_fonts::load();
    usage_shots("9520", "01-bos", with_claude);
    usage_shots("9520", "02-cizdi", || {
        let provider = Provider::start(|n, _| match n {
            0 => calls("c1", "scene__draw", &plan()),
            _ => says(
                "9 × 6 m tek katlı planı çizdim: salon, yatak odası ve banyo. Dış duvarlar 25 cm, iç duvarlar 10 cm; \
                 ölçüleri verilmediği için alışılmış değerleri aldım.",
            ),
        });
        let mut app = chatting_in(new_building(), &provider);
        let _ = app.update(Message::Run("view.assistant"));
        sized(&mut app);
        let (_, task) = send(&mut app, "9 × 6 m bir plan çiz: salon, yatak odası, banyo.");
        drive(&mut app, task);
        app
    });
    usage_shots("9520", "03-onay", || {
        let provider = Provider::start(|_, _| says("Tamam."));
        let mut app = chatting(&provider);
        let _ = app.update(Message::Run("view.assistant"));
        app.assistant.chat.prompt = PromptState::with_text("Bu iki alanı sil.");
        let _ = app.update(msg(Event::Chat(AiEvent::Submit)));
        let ids = uids(&mut app, 2);
        for (i, uid) in ids.iter().enumerate() {
            let _ = app.update(msg(Event::Agent(
                app.assistant.chat.pending().expect("a turn"),
                kentos_agent::Event::ToolCall {
                    id: format!("c{i}"),
                    name: "cad.run".into(),
                    input: json!({ "command": "cad.entities.delete", "input": { "uids": [uid] }, "mode": "auto" }),
                },
            )));
        }
        app
    });
    usage_shots("9520", "05-ciziyor", || {
        let provider = Provider::start(|_, _| says("Tamam."));
        let mut app = chatting_in(new_building(), &provider);
        let _ = app.update(Message::Run("view.assistant"));
        let (message, _task) = send(&mut app, "9 × 6 m bir plan çiz: salon, yatak odası, banyo.");
        let written = plan().to_string();
        let _ = app.update(msg(Event::Agent(
            message,
            kentos_agent::Event::Drafting {
                name: "scene.draw".into(),
                piece: written
                    .chars()
                    .take(written.chars().count() * 2 / 3)
                    .collect(),
            },
        )));
        app
    });
    usage_shots("9520", "04-ayarlar", || {
        let mut app = with_claude();
        app.open_settings_at(crate::settings_sections::Section::Ai);
        app
    });
}

/// A small plan as a model writes one.
fn plan() -> Value {
    json!({ "label": "9 × 6 plan", "items": [
        { "kind": "wall", "as": "dis", "layer": "Duvar", "closed": true, "width": 0.25,
          "pts": [[60, 0], [69, 0], [69, 6], [60, 6]] },
        { "kind": "wall", "as": "ic1", "layer": "Duvar", "width": 0.1, "pts": [[65, 0], [65, 6]] },
        { "kind": "wall", "as": "ic2", "layer": "Duvar", "width": 0.1, "pts": [[65, 2.2], [69, 2.2]] },
        { "kind": "door", "layer": "Kapı", "wall": "dis", "at": [61.2, 0], "type": "Kapı 90" },
        { "kind": "door", "layer": "Kapı", "wall": "ic1", "at": [65, 4.8], "type": "Kapı 90" },
        { "kind": "door", "layer": "Kapı", "wall": "ic1", "at": [65, 1.1], "type": "Kapı 80" },
        { "kind": "window", "layer": "Pencere", "wall": "dis", "at": [62.5, 6], "type": "Pencere 120" },
        { "kind": "window", "layer": "Pencere", "wall": "dis", "at": [69, 4.2], "type": "Pencere 120" },
        { "kind": "space", "layer": "Mahal", "at": [62.5, 3], "name": "Salon" },
        { "kind": "space", "layer": "Mahal", "at": [67, 4.2], "name": "Yatak odası" },
        { "kind": "space", "layer": "Mahal", "at": [67, 1.1], "name": "Banyo" },
        { "kind": "dimension", "layer": "Ölçü", "pts": [[60, 0], [65, 0], [69, 0]], "offset": -1 },
        { "kind": "dimension", "layer": "Ölçü", "pts": [[69, 0], [69, 6]], "offset": -1 } ] })
}
