//! Asistan (docs/adr/8056 §4) against a provider on this computer: no network, no key of anyone's, no file of the
//! user's (the agents stay in memory). A model that plans a closed area and executes the plan draws it, one undo step
//! said in the log as the assistant's; a write that takes something away waits for the user and, refused, is not run;
//! a refused key is said in the chat; Uygulama ayarları › Yapay zekâ keeps the agents and their default.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use iced::futures::StreamExt as _;
use kentos_agent::{AgentProfile, KeySource, ProviderKind, PythonRuns};
use kentos_ui::widget::ai::{AiEvent, Phase, PromptState, ToolPhase};
use serde_json::{Value, json};

use super::{AgentsEdit, Event, msg, needs_approval};
use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, drive};
use crate::settings_view::Edit;

/// A provider speaking Chat Completions on 127.0.0.1: each request is answered as `answer` says for it (its place and
/// body); the bodies are kept.
pub(crate) struct Provider {
    url: String,
    bodies: Arc<Mutex<Vec<Value>>>,
}

impl Provider {
    pub(crate) fn start(
        answer: impl Fn(usize, &Value) -> (u16, String) + Send + 'static,
    ) -> Provider {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a port");
        let url = format!("http://{}/v1", listener.local_addr().expect("its address"));
        let bodies = Arc::new(Mutex::new(Vec::new()));
        let kept = Arc::clone(&bodies);
        std::thread::spawn(move || {
            let mut asked = 0;
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut reader = BufReader::new(stream.try_clone().expect("the stream"));
                let mut request = String::new();
                let _ = reader.read_line(&mut request);
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim_end().is_empty() {
                        break;
                    }
                    if let Some((name, value)) = line.split_once(':')
                        && name.eq_ignore_ascii_case("content-length")
                    {
                        length = value.trim().parse().unwrap_or(0);
                    }
                }
                // What the server says of itself (its models, their context): this one says nothing.
                if request.starts_with("GET ") {
                    let _ = write!(
                        stream,
                        "HTTP/1.1 404 Yok\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                    );
                    continue;
                }
                let mut body = vec![0; length];
                let _ = reader.read_exact(&mut body);
                let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                let (status, text) = answer(asked, &body);
                asked += 1;
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push(body);
                let kind = if status == 200 {
                    "text/event-stream"
                } else {
                    "application/json"
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status} Durum\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
                let _ = stream.flush();
            }
        });
        Provider { url, bodies }
    }

    pub(crate) fn bodies(&self) -> Vec<Value> {
        self.bodies
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

fn chunk(delta: Value, finish: Option<&str>) -> String {
    let chunk = json!({ "id": "t", "object": "chat.completion.chunk", "created": 1, "model": "deneme-modeli",
        "choices": [{ "index": 0, "delta": delta, "finish_reason": finish }] });
    format!("data: {chunk}\n\n")
}

/// An answer calling tool `name` (as the wire names it) with `input`, its arguments in two pieces.
pub(crate) fn calls(id: &str, name: &str, input: &Value) -> (u16, String) {
    let arguments = input.to_string();
    let mut half = arguments.len() / 2;
    while !arguments.is_char_boundary(half) {
        half -= 1;
    }
    let (first, second) = arguments.split_at(half);
    let open = json!({ "role": "assistant", "content": null, "tool_calls": [{ "index": 0, "id": id, "type": "function",
        "function": { "name": name, "arguments": "" } }] });
    let piece = |p: &str| json!({ "tool_calls": [{ "index": 0, "function": { "arguments": p } }] });
    let usage = json!({ "id": "t", "object": "chat.completion.chunk", "created": 1, "model": "deneme-modeli",
        "choices": [], "usage": { "prompt_tokens": 120, "completion_tokens": 30, "total_tokens": 150 } });
    let sse = [
        chunk(open, None),
        chunk(piece(first), None),
        chunk(piece(second), None),
        chunk(json!({}), Some("tool_calls")),
        format!("data: {usage}\n\n"),
        "data: [DONE]\n\n".to_owned(),
    ];
    (200, sse.concat())
}

/// An answer that calls several tools at once: `(id, tool, input)` each.
pub(crate) fn calls_together(asked: &[(&str, &str, Value)]) -> (u16, String) {
    let asked: Vec<Value> = asked
        .iter()
        .enumerate()
        .map(|(i, (id, name, input))| {
            json!({ "index": i, "id": id, "type": "function",
                    "function": { "name": name, "arguments": input.to_string() } })
        })
        .collect();
    let open = json!({ "role": "assistant", "content": null, "tool_calls": asked });
    let sse = [
        chunk(open, None),
        chunk(json!({}), Some("tool_calls")),
        "data: [DONE]\n\n".to_owned(),
    ];
    (200, sse.concat())
}

/// An answer in words.
pub(crate) fn says(words: &str) -> (u16, String) {
    let sse = [
        chunk(json!({ "role": "assistant", "content": words }), None),
        chunk(json!({}), Some("stop")),
        "data: [DONE]\n\n".to_owned(),
    ];
    (200, sse.concat())
}

/// What the last tool result in a request said.
fn last_result(body: &Value) -> String {
    body["messages"]
        .as_array()
        .and_then(|m| m.iter().rev().find(|m| m["role"] == "tool"))
        .and_then(|m| m["content"].as_str())
        .unwrap_or_default()
        .to_owned()
}

/// The sample drawing, and the provider's agent the default with a key for this session only.
pub(super) fn chatting(provider: &Provider) -> App {
    chatting_in(app_with_drawing(), provider)
}

/// `app` with the provider's agent the default, its key for this session only.
pub(crate) fn chatting_in(mut app: App, provider: &Provider) -> App {
    let mut agent = AgentProfile::new(
        ProviderKind::OpenAiCompatible,
        "Deneme ajanı",
        "deneme-modeli",
    );
    agent.base_url = Some(provider.url.clone());
    agent.key = KeySource::Session;
    let store = &app.assistant.store;
    let agent = store.add(agent).expect("added");
    store.set_default(&agent.id).expect("the default");
    store.remember_session_key(&agent.id, "deneme-anahtari");
    app.assistant.refresh();
    app
}

pub(crate) fn send(app: &mut App, words: &str) -> (u64, iced::Task<Message>) {
    app.assistant.chat.prompt = PromptState::with_text(words);
    let task = app.update(msg(Event::Chat(AiEvent::Submit)));
    let message = app.assistant.chat.pending().expect("a turn under way");
    (message, task)
}

fn objects(app: &App) -> usize {
    app.document.as_ref().expect("a drawing").model.len()
}

/// The drawing's active layer, as the agent reads it.
fn layer(app: &mut App) -> String {
    let summary = kentos_headless::agent_tools::call(
        &mut super::host::AppHost(app),
        &mut kentos_headless::agent_tools::Guard::new(),
        "drawing.summary",
        &json!({}),
    )
    .expect("the summary");
    summary["activeLayer"]
        .as_str()
        .unwrap_or("cizim")
        .to_owned()
}

#[test]
fn the_agent_plans_then_draws_through_the_guard() {
    let layer_id = std::sync::Arc::new(Mutex::new(String::new()));
    let seen = std::sync::Arc::clone(&layer_id);
    let provider = Provider::start(move |n, body| {
        let input = json!({
            "layerId": *seen.lock().unwrap_or_else(PoisonError::into_inner),
            "pts": [{ "x": 0.0, "y": 0.0 }, { "x": 6.0, "y": 0.0 }, { "x": 6.0, "y": 4.0 }, { "x": 0.0, "y": 4.0 }],
        });
        match n {
            0 => calls(
                "call_1",
                "cad__run",
                &json!({ "command": "cad.polygon.create", "input": input, "mode": "plan" }),
            ),
            1 => {
                let plan: Value = serde_json::from_str(&last_result(body)).unwrap_or_default();
                let plan = plan["planId"].as_str().unwrap_or("yok");
                calls(
                    "call_2",
                    "cad__run",
                    &json!({ "command": "cad.polygon.create", "input": input, "mode": "execute", "planId": plan }),
                )
            }
            _ => says("6 × 4 m alan çizildi."),
        }
    });
    let mut app = chatting(&provider);
    *layer_id.lock().unwrap_or_else(PoisonError::into_inner) = layer(&mut app);
    let before = objects(&app);
    let (message, task) = send(&mut app, "Etkin katmana 6 × 4 m bir alan çiz.");
    drive(&mut app, task);

    assert_eq!(objects(&app), before + 1, "the plan was executed: one area");
    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(said.phase, Phase::Complete, "{:?}", said.failure);
    assert_eq!(said.body, "6 × 4 m alan çizildi.");
    assert_eq!(said.tools.len(), 2);
    assert!(
        said.tools.iter().all(|t| t.phase == ToolPhase::Complete),
        "{:?}",
        said.tools
    );
    assert_eq!(said.tools[0].name, "Kapalı alan oluştur · plan");
    assert_eq!(
        said.usage.map(|u| u.input_tokens),
        Some(240),
        "two rounds' tokens"
    );
    assert!(
        app.log
            .lines()
            .any(|l| l.text == "Asistan: cad.polygon.create"),
        "the write is the assistant's in the log"
    );
    // What the model was sent: the house rules, the tools by their wire names, the plan's result back.
    let bodies = provider.bodies();
    assert_eq!(bodies.len(), 3);
    let system = bodies[0]["messages"][0]["content"]
        .as_str()
        .unwrap_or_default();
    assert!(system.contains("mode: \"plan\""), "{system}");
    let tools: Vec<&str> = bodies[0]["tools"]
        .as_array()
        .expect("tools")
        .iter()
        .filter_map(|t| t["function"]["name"].as_str())
        .collect();
    assert!(
        tools.contains(&"cad__run") && tools.contains(&"catalog__search"),
        "{tools:?}"
    );
    assert!(
        last_result(&bodies[2]).contains("completed"),
        "{}",
        last_result(&bodies[2])
    );
    // The next turn goes on from what was said and done.
    let history = app.assistant.history.as_ref().expect("the history");
    assert_eq!(
        history.messages.len(),
        6,
        "user, call, result, call, result, answer"
    );
    // One undo step takes the area away.
    let _ = app.update(Message::Run("edit.undo"));
    assert_eq!(objects(&app), before);
}

#[test]
fn a_write_that_takes_away_waits_for_the_user_and_refused_is_not_run() {
    let provider = Provider::start(|n, _| match n {
        0 => calls(
            "call_1",
            "cad__run",
            &json!({ "command": "cad.entities.delete", "input": { "ids": [1] }, "mode": "execute", "planId": "p" }),
        ),
        _ => says("Tamam, silmedim."),
    });
    let mut app = chatting(&provider);
    let before = objects(&app);
    let (message, task) = send(&mut app, "Her şeyi sil.");
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn's events");
    let mut refused = false;
    while let Some(action) = iced::futures::executor::block_on(stream.next()) {
        let iced_runtime::Action::Output(m) = action else {
            continue;
        };
        let next = app.update(m);
        drive(&mut app, next);
        let waiting = app.assistant.chat.message(message).and_then(|m| {
            m.tools
                .iter()
                .find(|t| t.phase == ToolPhase::Approval)
                .map(|t| t.id)
        });
        if let Some(tool) = waiting {
            assert_eq!(app.assistant.chat.phase(), Phase::Waiting);
            let next = app.update(msg(Event::Chat(AiEvent::ApproveTool {
                message,
                tool,
                approved: false,
            })));
            drive(&mut app, next);
            refused = true;
        }
    }
    assert!(refused, "the delete waited for the user");
    assert_eq!(objects(&app), before, "nothing was deleted");
    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(said.body, "Tamam, silmedim.");
    assert_eq!(said.tools[0].phase, ToolPhase::Error);
    assert!(last_result(&provider.bodies()[1]).contains("onaylamadı"));
}

#[test]
fn a_refused_key_is_said_in_the_chat() {
    let provider = Provider::start(|_, _| {
        (
            401,
            json!({ "error": { "message": "Invalid API key", "type": "invalid_request_error" } })
                .to_string(),
        )
    });
    let mut app = chatting(&provider);
    let (message, task) = send(&mut app, "Merhaba");
    drive(&mut app, task);
    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(said.phase, Phase::Error);
    let why = said.failure.clone().unwrap_or_default();
    assert!(
        !why.contains("deneme-anahtari"),
        "the key never shows: {why}"
    );
    assert!(!app.assistant.busy());
}

#[test]
fn without_an_agent_the_chat_says_where_to_add_one() {
    let mut app = app_with_drawing();
    app.assistant.chat.prompt = PromptState::with_text("Merhaba");
    let _ = app.update(msg(Event::Chat(AiEvent::Submit)));
    let said = app.assistant.chat.messages().last().expect("the answer");
    assert!(
        said.failure
            .as_deref()
            .is_some_and(|f| f.contains("Yapay zekâ")),
        "{:?}",
        said.failure
    );
    // Ajan ekle opens Uygulama ayarları on Yapay zekâ with the form.
    let _ = app.update(msg(Event::Settings));
    assert_eq!(
        app.dialog,
        Some(crate::app::Dialog::Own(crate::dialogs::Shown(
            &crate::settings_view::SETTINGS
        )))
    );
    assert!(app.assistant.agents.editor.is_some());
}

pub(super) fn agents(app: &mut App, edit: AgentsEdit) {
    let task = app.update(Message::Settings(Edit::Agents(edit)));
    drive(app, task);
}

#[test]
fn the_settings_keep_the_agents_and_their_default() {
    let mut app = app_with_drawing();
    let deepseek = ProviderKind::ALL
        .iter()
        .position(|k| *k == ProviderKind::DeepSeek)
        .expect("DeepSeek");
    agents(&mut app, AgentsEdit::Add);
    agents(&mut app, AgentsEdit::Kind(deepseek));
    agents(&mut app, AgentsEdit::Name("İş ajanım".into()));
    // A provider that needs a key is not kept without one.
    agents(&mut app, AgentsEdit::Save);
    assert!(app.assistant.store.list().is_empty());
    agents(&mut app, AgentsEdit::Key("sk-deneme".into()));
    agents(&mut app, AgentsEdit::Keep(1));
    agents(&mut app, AgentsEdit::Save);
    let list = app.assistant.store.list();
    assert_eq!(list.len(), 1);
    assert!(list[0].default, "the first agent is the default");
    assert_eq!(list[0].key, KeySource::Session);
    assert_eq!(
        app.assistant.store.key_for(&list[0]).as_deref(),
        Some("sk-deneme")
    );
    assert!(
        app.assistant.store.path().is_none(),
        "tests never write the user's file"
    );
    assert_eq!(app.assistant.shown.0, "İş ajanım");
    // A second agent, then the default moved to it.
    agents(&mut app, AgentsEdit::Add);
    agents(&mut app, AgentsEdit::Name("Yedek".into()));
    agents(&mut app, AgentsEdit::Key("sk-yedek".into()));
    agents(&mut app, AgentsEdit::Save);
    let second = app
        .assistant
        .store
        .list()
        .into_iter()
        .find(|p| p.name == "Yedek")
        .expect("kept");
    assert!(!second.default);
    agents(&mut app, AgentsEdit::MakeDefault(second.id.clone()));
    assert_eq!(
        app.assistant.store.default_profile().map(|p| p.name),
        Some("Yedek".to_owned())
    );
    assert_eq!(app.assistant.shown.0, "Yedek");
    agents(&mut app, AgentsEdit::Remove(second.id));
    assert_eq!(
        app.assistant.shown.0, "İş ajanım",
        "the one left is the default"
    );
    // The agent's window is over the settings window: Esc closes it, the settings window stays.
    let _ = app.update(Message::Run("tools.options"));
    agents(&mut app, AgentsEdit::Add);
    assert!(app.agent_window().is_some());
    let _ = app.update(Message::DialogClosed);
    assert!(app.assistant.agents.editor.is_none());
    assert_eq!(
        app.dialog,
        Some(crate::app::Dialog::Own(crate::dialogs::Shown(
            &crate::settings_view::SETTINGS
        )))
    );
    let _ = app.update(Message::DialogClosed);
    assert_eq!(app.dialog, None);
}

/// The model field's suggestions: the provider's, then its list's, each once; all of them while the field holds one,
/// else those holding what is typed.
#[test]
fn the_model_field_suggests_the_providers_models() {
    let mut app = app_with_drawing();
    let deepseek = ProviderKind::ALL
        .iter()
        .position(|k| *k == ProviderKind::DeepSeek)
        .expect("DeepSeek");
    agents(&mut app, AgentsEdit::Add);
    agents(&mut app, AgentsEdit::Kind(deepseek));
    agents(
        &mut app,
        AgentsEdit::Models(Ok(vec!["deepseek-flash".into(), "deepseek-yeni".into()])),
    );
    let names = |app: &App| -> Vec<String> {
        let e = app.assistant.agents.editor.as_ref().expect("the form");
        super::settings::model_choices(e)
            .into_iter()
            .map(|(n, _)| n)
            .collect()
    };
    let all = names(&app);
    assert!(all.contains(&"deepseek-yeni".to_owned()), "{all:?}");
    assert_eq!(
        all.iter().filter(|n| *n == "deepseek-flash").count(),
        1,
        "each once"
    );
    agents(&mut app, AgentsEdit::Model("yen".into()));
    assert_eq!(names(&app), ["deepseek-yeni"]);
}

#[test]
fn a_write_waits_for_the_user_only_when_it_takes_away() {
    let run = |command: &str, mode: &str| json!({ "command": command, "input": {}, "mode": mode });
    assert!(needs_approval(
        "cad.run",
        &run("cad.entities.delete", "execute"),
        PythonRuns::Ask
    ));
    assert!(!needs_approval(
        "cad.run",
        &run("cad.entities.delete", "plan"),
        PythonRuns::Ask
    ));
    assert!(!needs_approval(
        "cad.run",
        &run("cad.polygon.create", "execute"),
        PythonRuns::Ask
    ));
    assert!(needs_approval(
        "arch.run",
        &run("cad.entities.edit", "execute"),
        PythonRuns::Ask
    ));
    let steps = |command: &str| {
        json!({ "steps": [{ "command": "cad.polygon.create", "input": {} }, { "command": command, "input": {} }],
            "mode": "execute" })
    };
    assert!(needs_approval(
        "command.batch",
        &steps("cad.entities.delete"),
        PythonRuns::Ask
    ));
    assert!(!needs_approval(
        "command.batch",
        &steps("cad.text.create"),
        PythonRuns::Ask
    ));
    assert!(needs_approval(
        "audit.apply_fix",
        &json!({ "command": "cad.entities.set", "mode": "execute" }),
        PythonRuns::Ask
    ));
    assert!(!needs_approval(
        "catalog.search",
        &json!({ "query": "sil" }),
        PythonRuns::Ask
    )); // The agent's own Python waits for the user unless the user let it run without asking (docs/adr/8057 §104).
    for tool in kentos_headless::agent_tools::PYTHON_RUNS {
        assert!(needs_approval(tool, &json!({ "id": "x" }), PythonRuns::Ask));
        assert!(!needs_approval(
            tool,
            &json!({ "id": "x" }),
            PythonRuns::Allow
        ));
    }
}

/// The doors the agent works through: the core's commands, the architecture's and the installed extensions'.
#[test]
fn the_program_offers_its_doors() {
    let mut app = app_with_drawing();
    let doors: Vec<_> = super::tool_specs(&mut app)
        .into_iter()
        .map(|t| t.name)
        .filter(|n| n.ends_with(".run") && !n.starts_with("audit."))
        .collect();
    assert_eq!(doors, ["cad.run", "arch.run", "extension.run"]);
}

/// docs/adr/8057 §22: Asistan's extension workshop is beside this app's extension folder; the package it makes there
/// opens Eklentiler's review, and nothing is installed by it.
#[test]
fn the_assistants_workshop_opens_its_package_for_review() {
    use kentos_headless::agent_tools::{self, Guard, Host};

    let root = std::env::temp_dir().join(format!("kentos-asistan-atolye-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let extensions = root.join("eklentiler");
    std::fs::create_dir_all(&extensions).unwrap();
    let (mut app, _) = App::boot(None);
    app.extensions = crate::extensions::Extensions::open(&extensions, false).0;
    let mut guard = Guard::new();
    let mut host = super::host::AppHost(&mut app);
    assert_eq!(host.workshop(), Some(root.join("eklenti-atolyesi")));
    assert!(
        agent_tools::offered_tools(&host)
            .iter()
            .any(|t| t.name == "extension.workshop.review"),
        "Asistan is offered the workshop"
    );
    let id = "tr.ornek.kapilar";
    let blueprint = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.blueprint",
        &json!({ "id": id, "name": "Kapı bilgi", "contributions": ["command", "drawingTool"] }),
    )
    .unwrap();
    agent_tools::call(
        &mut host,
        &mut guard,
        "extension.workshop.write",
        &json!({ "id": id, "files": blueprint["files"] }),
    )
    .unwrap();
    // Kapı 3's part that runs no code: bound with this app's policy and tool check in a registry of its own, nothing
    // left behind, the user's registry untouched (docs/adr/8057 §26).
    let verified = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.verify",
        &json!({ "id": id }),
    )
    .unwrap();
    assert_eq!(verified["dryRun"]["clean"], true, "{verified:#}");
    assert!(
        verified["dryRun"]["registered"]
            .as_array()
            .is_some_and(|r| r.iter().any(|c| c["kind"] == "drawingTool")),
        "{verified:#}"
    );
    let review = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.workshop.review",
        &json!({ "id": id }),
    )
    .unwrap();
    assert_eq!(review["review"]["opened"], true, "{review:#}");
    assert_eq!(review["review"]["installable"], true, "{review:#}");
    assert_eq!(
        app.dialog,
        Some(crate::app::Dialog::Own(crate::dialogs::Shown(
            &crate::extensions::EXTENSIONS
        )))
    );
    assert!(
        app.extension_review_window().is_some(),
        "the review is shown"
    );
    assert!(
        app.extensions
            .registry
            .as_ref()
            .unwrap()
            .extensions()
            .is_empty(),
        "nothing installed by it"
    );
    // The user says Kur: installed from the workshop's folder. The agent's later changes load without the app closing
    // (plan ADIM 21's hot_reload), and it reads what the user sees (preview_render).
    let _ = app.extensions_event(crate::extensions::Event::Install);
    let mut host = super::host::AppHost(&mut app);
    let reload = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.workshop.reload",
        &json!({ "id": id }),
    )
    .unwrap();
    assert_eq!(
        (
            reload["valid"].clone(),
            reload["reloaded"]["changed"].clone()
        ),
        (json!(true), json!(false)),
        "nothing changed since the review: {reload:#}"
    );
    let preview = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.workshop.preview",
        &json!({ "id": id }),
    )
    .unwrap();
    assert_eq!(preview["source"], "geliştirici klasörü", "{preview:#}");
    assert_eq!(preview["name"], "Kapı bilgi");
    assert!(
        preview["note"]
            .as_str()
            .is_some_and(|n| n.contains("talimatlara uymayın")),
        "the extension's words are data to the agent"
    );
    // An agent on the link reaches the same workshop by request (docs/adr/8057 §30): its package opens in the user's
    // review saying whose it is, the changes of what the user installed from its folder load, its look is read; a
    // folder the user did not install from is refused.
    let folder = root.join("eklenti-atolyesi").join(id);
    let package = folder.with_file_name(format!("{id}-0.1.0.kek"));
    let ask = |app: &mut App, method: &str, params: Value| {
        app.agent_request(&json!({ "method": method, "params": params }), "Ajan")
    };
    let opened = ask(
        &mut app,
        "review_workshop",
        json!({ "package": package.display().to_string(), "folder": folder.display().to_string() }),
    )
    .unwrap();
    assert_eq!(opened["opened"], true, "{opened:#}");
    assert_eq!(
        app.extensions
            .review
            .as_ref()
            .and_then(|r| r.agent.as_deref()),
        Some("bağlı ajan")
    );
    let _ = app.extensions_event(crate::extensions::Event::CancelReview);
    let reloaded = ask(
        &mut app,
        "reload_extension",
        json!({ "id": id, "folder": folder.display().to_string() }),
    )
    .unwrap();
    assert_eq!(reloaded["changed"], false, "{reloaded:#}");
    let look = ask(&mut app, "preview_extension", json!({ "id": id })).unwrap();
    assert_eq!(look["name"], "Kapı bilgi");
    let elsewhere = ask(
        &mut app,
        "reload_extension",
        json!({ "id": id, "folder": root.join("baska").display().to_string() }),
    );
    assert!(
        matches!(&elsewhere, Err((code, why)) if code == "invalid_input" && why.contains("bu atölyeden kurulmadı")),
        "{elsewhere:?}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// docs/adr/8057 §27 (plan ADIM 20's AI/MCP audit.run): an installed extension's audit rule is among the agent's
/// checks; the agent's run is the ribbon button's (the bottom panel's tab opens on it), the call answered when the run
/// ends with its findings and provenance; a finding's fix goes through the owner's guard and the tab marks it fixed;
/// an agent on the link starts a run the same way.
#[test]
fn the_agent_runs_an_extensions_audit_rule_and_applies_its_fix() {
    use kentos_headless::agent_tools::{self, Guard};

    const ID: &str = "tr.ornek.adsiz-denetim";
    const RULE: &str = "ext.tr.ornek.adsiz-denetim.adsiz";
    let provider = Provider::start(|n, _| match n {
        0 => calls("call_1", "audit__run", &json!({ "command": RULE })),
        _ => says("Bir adsız nesne buldum; düzeltmesi var."),
    });
    let mut app = chatting(&provider);
    let root = crate::files_testing::scratch("asistan-denetim");
    let extensions = root.join("eklentiler");
    std::fs::create_dir_all(&extensions).unwrap();
    app.extensions = crate::extensions::Extensions::open(&extensions, false).0;
    app.extensions_changed();
    // The extension made in the workshop and installed by the user (Kur), its audit and a drawing tool (it may write).
    let mut guard = Guard::new();
    let mut host = super::host::AppHost(&mut app);
    let blueprint = agent_tools::call(
        &mut host,
        &mut guard,
        "extension.blueprint",
        &json!({ "id": ID, "name": "Adsız denetimi", "contributions": ["audit", "drawingTool"] }),
    )
    .unwrap();
    for (name, args) in [
        (
            "extension.workshop.write",
            json!({ "id": ID, "files": blueprint["files"] }),
        ),
        ("extension.workshop.review", json!({ "id": ID })),
    ] {
        agent_tools::call(&mut host, &mut guard, name, &args).unwrap();
    }
    let _ = app.extensions_event(crate::extensions::Event::Install);
    // Who wrote it, KentOS's record as the review showed it (docs/adr/8057 §76): Asistan, kept with the extension.
    let generated = app
        .extensions
        .registry
        .as_ref()
        .and_then(|r| r.manifest(ID))
        .and_then(|m| m.generated.clone())
        .expect("Asistan's stamp");
    assert_eq!(generated.agent, "KentOS Asistan");
    assert_eq!(generated.kentos, env!("CARGO_PKG_VERSION"));
    // Among the checks, its Python not ready here.
    let providers = agent_tools::call(
        &mut super::host::AppHost(&mut app),
        &mut guard,
        "audit.list_providers",
        &json!({}),
    )
    .unwrap();
    let rule = providers["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["command"] == RULE)
        .unwrap_or_else(|| panic!("{providers:#}"))
        .clone();
    assert_eq!(rule["title"], "Adsız nesneler");
    assert_eq!(rule["ready"], false, "{rule:#}");
    // The run: its answer given here in place of the extension's process (no Python in tests).
    let (slot, uid) = {
        let doc = app.document.as_ref().unwrap();
        let slot = doc
            .model
            .entities()
            .next()
            .map(|e| kentos_domain::Slot(e.base().id))
            .unwrap();
        (slot, doc.model.uid(slot).unwrap().to_string())
    };
    let findings = json!({ "ok": true, "result": { "kind": "findings", "findings": [
        { "severity": "warning", "message": "Nesnenin adı yok.", "featureId": uid,
          "fix": { "title": "Ad yaz: Nesne-1", "command": "cad.entities.set",
                   "args": { "uids": [uid], "operation": "attributes", "attrs": { "ad": "Nesne-1" } } } }
    ] } });
    app.extensions.test_audit_answer = Some(Ok(findings.clone()));
    let (message, task) = send(&mut app, "Adsız nesneleri denetle.");
    drive(&mut app, task);
    let said = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(said.phase, Phase::Complete, "{:?}", said.failure);
    assert_eq!(said.tools.len(), 1);
    assert_eq!(
        said.tools[0].phase,
        ToolPhase::Complete,
        "{:?}",
        said.tools[0]
    );
    assert_eq!(said.tools[0].name, "Denetle · eklenti denetimi adsiz");
    assert_eq!(
        app.bottom_tab,
        crate::bottom::BottomTab::ExtAudit,
        "the user sees the run"
    );
    let report: Value = serde_json::from_str(&last_result(&provider.bodies()[1])).unwrap();
    assert_eq!(report["status"], "done", "{report:#}");
    assert_eq!(report["rule"], RULE);
    assert_eq!(report["extension"]["version"], "0.1.0", "{report:#}");
    assert!(
        report["extension"]["digest"]
            .as_str()
            .is_some_and(|d| d.starts_with("sha256:"))
    );
    assert_eq!(
        report["findings"][0]["fix"]["command"], "cad.entities.set",
        "{report:#}"
    );
    assert!(
        report["note"]
            .as_str()
            .is_some_and(|n| n.contains("talimat"))
    );
    // The fix through the guard: planned, executed as planned (Asistan waits for Onayla first), marked fixed.
    let mut host = super::host::AppHost(&mut app);
    let plan = agent_tools::call(
        &mut host,
        &mut guard,
        "audit.apply_fix",
        &json!({ "rule": RULE, "finding": 1, "mode": "plan" }),
    )
    .unwrap();
    let plan_id = plan["planId"]
        .as_str()
        .unwrap_or_else(|| panic!("{plan:#}"))
        .to_owned();
    let execute = json!({ "rule": RULE, "finding": 1, "mode": "execute", "planId": plan_id });
    assert!(needs_approval("audit.apply_fix", &execute, PythonRuns::Ask));
    let done = agent_tools::call(&mut host, &mut guard, "audit.apply_fix", &execute).unwrap();
    assert_eq!(done["marked"], true, "{done:#}");
    let named = app
        .document
        .as_ref()
        .unwrap()
        .model
        .get(slot)
        .unwrap()
        .base()
        .attrs
        .get("ad")
        .cloned();
    assert_eq!(named.as_deref(), Some("Nesne-1"));
    let again = agent_tools::call(
        &mut super::host::AppHost(&mut app),
        &mut guard,
        "audit.apply_fix",
        &json!({ "rule": RULE, "finding": 1, "mode": "plan" }),
    );
    assert!(
        matches!(&again, Err(e) if e.code == "already_fixed"),
        "{again:?}"
    );
    let report = app.ext_audit_report(0);
    assert_eq!(report["findings"][0]["fixed"], true);
    assert_eq!(report["findings"][0]["fix"], Value::Null, "applied once");
    assert!(
        report["changed"]
            .as_str()
            .is_some_and(|c| c.starts_with("Çizim denetimden sonra değişti")),
        "{report:#}"
    );
    // The link is a Unix socket; Windows has none yet.
    if cfg!(not(unix)) {
        let _ = std::fs::remove_dir_all(&root);
        return;
    }
    // An agent on the link starts a run the same way: its task goes to the runtime with the answer.
    let dir = crate::files_testing::scratch("asistan-denetim-bag");
    let (open, _task) = crate::python::link::Link::open(&dir.join("m.sock"), |heard| {
        Message::Python(crate::python::Event::Agent(heard))
    })
    .expect("the link");
    app.python.link = Some(open);
    let (answerer, answers) = crate::python::link::Answerer::testing();
    let _ = app.update(Message::Python(crate::python::Event::Agent(
        crate::python::link::Heard::Connected(7, answerer),
    )));
    app.extensions.test_audit_answer = Some(Ok(findings));
    let started = app.update(Message::Python(crate::python::Event::Agent(
        crate::python::link::Heard::Request(
            7,
            json!({ "id": 1, "method": "audit", "params": { "rule": RULE } }),
        ),
    )));
    let answer: Value = serde_json::from_str(&answers.try_recv().unwrap()).unwrap();
    assert_eq!(answer["result"]["status"], "running", "{answer:#}");
    drive(&mut app, started);
    assert_eq!(app.ext_audit_report(0)["status"], "done");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A model says nothing while its server reads a long request or holds a call back until it is whole: the panel's time
/// goes on all the same, and stops with the turn.
#[test]
fn the_time_of_a_turn_goes_on_while_the_model_says_nothing() {
    let provider = Provider::start(|_, _: &Value| says("Tamam."));
    let mut app = chatting(&provider);
    let waited = |app: &App, id: u64| app.assistant.chat.message(id).and_then(|m| m.waited);
    let _ = app.update(msg(Event::Second));
    let (message, task) = send(&mut app, "Merhaba");
    assert_eq!(waited(&app, message), None);
    let _ = app.update(msg(Event::Second));
    let first = waited(&app, message).expect("its time");
    std::thread::sleep(Duration::from_millis(5));
    let _ = app.update(msg(Event::Second));
    assert!(waited(&app, message).is_some_and(|now| now > first));
    drive(&mut app, task);
    assert!(app.assistant_turn().is_none());
    let last = waited(&app, message);
    let _ = app.update(msg(Event::Second));
    assert_eq!(waited(&app, message), last);
}
