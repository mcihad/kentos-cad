//! An agent's run of an extension's command (docs/adr/8057 §131) and the panel a command names (§132): what the command
//! is and takes, its form filled and its run answered, what it may not do, how it ends without a word, and Asistan's
//! chat in front of the panel while it goes. The process's lines are given here as it would send them.

use iced::futures::StreamExt as _;
use kentos_python_env::python::Interpreter;
use kentos_python_env::uv::UvStatus;
use kentos_ui::widget::ai::{Phase, ToolPhase};
use kentos_ui::widget::docking::{Event as Dock, Side};
use serde_json::{Value, json};

use super::panels::PanelEvent;
use super::runner::Launch;
use super::*;
use crate::app::Panel;
use crate::assistant::tests::{Provider, calls, calls_together, chatting_in, says, send};
use crate::files_testing::drive;
use crate::python::host::Said;
use crate::python_setup::PythonEdit;
use crate::works::By;

pub(super) const VITRIN: &str = "tr.ornek.vitrin";
/// A command only its panel runs; the tests' manifest gives it words.
const SEARCH: &str = "ext.tr.ornek.vitrin.yapi-ara";
/// One only its panel runs too, without a word of what it does.
const PANELS_OWN: &str = "ext.tr.ornek.vitrin.deger-sec";
/// A command of the ribbon; the tests' manifest gives it words and a panel (`parsel-paneli`).
const SUMMARY: &str = "ext.tr.ornek.vitrin.katman-ozeti";
const DOES: &str = "Katmanları nesne sayılarıyla sayar.";

/// The demo extension, its Katman özeti with words and a panel, its Python ready.
pub(super) struct Trial {
    pub(super) app: App,
    root: PathBuf,
    python: PathBuf,
}

impl Trial {
    fn new(name: &str) -> Trial {
        Trial::with(name, crate::files_testing::app_with_drawing())
    }

    fn with(name: &str, app: App) -> Trial {
        Trial::of(name, app, vitrin(|_| {}))
    }

    pub(super) fn of(name: &str, mut app: App, package: Vec<u8>) -> Trial {
        let root = temp(name);
        let python = temp(&format!("{name}-python"));
        app.extensions = Extensions::open(&root, false).0;
        app.extensions_changed();
        app.python_setup.root = Some(python.clone());
        install(&mut app, "vitrin.kek", package);
        app.dialog = None;
        for edit in [
            PythonEdit::Enable(true),
            PythonEdit::Detected(UvStatus::Found {
                path: "/k/tools/uv".into(),
                version: "0.11.26".into(),
                bundled: true,
            }),
            PythonEdit::Found(Ok((
                Some(Interpreter {
                    version: "3.12.13".into(),
                    path: python.join("yorumlayici/cpython-3.12/bin/python3.12"),
                }),
                1,
            ))),
        ] {
            let _ = app.python_edit(edit);
        }
        app.extensions.python_reasons.insert(VITRIN.into(), None);
        Trial { app, root, python }
    }

    /// An agent's request on the link.
    fn ask(&mut self, method: &str, params: &Value) -> Result<Value, (String, String)> {
        let request = json!({ "method": method, "params": params });
        self.app.agent_request(&request, "Ajan")
    }

    /// The environment found: the call goes to a process (one that starts; its lines are given by [`Trial::say`]).
    pub(super) fn launch(&mut self, local: &str, by: By) {
        let package = self.app.extensions.registry.as_ref().unwrap();
        let launch = Launch::for_test(
            "/bin/sh".into(),
            package.package_dir(VITRIN).unwrap(),
            "vitrin.logic:deneme",
            "Deneme",
            true,
        )
        .asked_by(by);
        self.launched(local, Ok(launch));
    }

    pub(super) fn launched(&mut self, local: &str, launch: Result<Launch, String>) {
        let _ = self.app.extensions_event(Event::Launch(
            VITRIN.into(),
            "command".into(),
            local.into(),
            launch,
        ));
    }

    /// A line of the run's process, its id the run's.
    pub(super) fn say(&mut self, mut line: Value) {
        let runner = &self.app.extensions.runners[VITRIN];
        line["id"] = json!(runner.run.as_ref().expect("a run").id);
        let generation = runner.generation;
        let _ = self.app.extensions_event(Event::Runner(
            VITRIN.into(),
            generation,
            Said::Message(line),
        ));
    }

    fn report(&mut self, command: &str) -> Value {
        self.ask("extension_run_report", &json!({ "command": command }))
            .expect("its report")
    }

    pub(super) fn titles(&self) -> Vec<String> {
        let toasts = self.app.toasts.iter();
        toasts.map(|(_, t, _)| t.title().to_owned()).collect()
    }
}

impl Drop for Trial {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
        let _ = std::fs::remove_dir_all(&self.python);
    }
}

/// The demo extension's package, its files changed by `change`.
pub(super) fn vitrin(
    change: impl FnOnce(&mut std::collections::BTreeMap<String, Vec<u8>>),
) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/eklenti-vitrini/eklenti");
    let mut files = kentos_extension_host::store::read_files(&root).unwrap();
    files.retain(|path, _| !path.contains("__pycache__"));
    let mut manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    let commands = manifest["entrypoints"]["commands"].as_array_mut().unwrap();
    let command = commands.iter_mut().find(|c| c["id"] == "yapi-ara").unwrap();
    command["description"] = json!("Yapıları numarasıyla arar.");
    let command = &mut commands[0];
    assert_eq!(command["id"], "katman-ozeti");
    command["description"] = json!(DOES);
    command["panel"] = json!("parsel-paneli");
    command["inputs"] = json!(["gecerli"]);
    files.insert(
        "manifest.json".into(),
        serde_json::to_vec_pretty(&manifest).unwrap(),
    );
    change(&mut files);
    kentos_extensions::pack(&files, &Limits::default())
        .unwrap_or_else(|p| panic!("{p:#?}"))
        .bytes
}

/// What the command is and takes; what it does not take is refused with the panel as it was; what the agent gives is
/// written in the form, a choice by its words; the same call waits for the run; its rows go to the panel and to the
/// agent with what it found; asked again, it runs anew.
#[cfg(unix)]
#[test]
fn an_agent_runs_a_command_with_its_form_filled() {
    let mut t = Trial::new("ajan-formla");
    let card = t
        .ask("extension_command", &json!({ "command": SEARCH }))
        .expect("the command");
    assert_eq!(card["title"], "Yapı ara", "{card:#}");
    assert_eq!(card["ready"], true);
    let takes: Vec<&String> = card["params"]["properties"]
        .as_object()
        .expect("its fields")
        .keys()
        .collect();
    assert_eq!(takes, ["katman", "numarasiz", "sorgu"]);
    let unknown = t
        .ask("extension_command", &json!({ "command": "ext.yok.bu" }))
        .unwrap_err();
    assert_eq!(unknown.0, "unknown_command");

    // Not its field: refused before anything opens.
    let wrong = json!({ "command": SEARCH, "params": { "aranan": "Y-0" } });
    let (code, why) = t.ask("extension_run", &wrong).unwrap_err();
    assert_eq!(code, "invalid_input");
    assert!(why.contains("sorgu") && why.contains("numarasiz"), "{why}");
    assert!(t.app.extensions.panel().is_none(), "nothing opened");
    assert!(t.app.extensions.agent_run.is_none());

    // As a small model gives it: the box ticked in words.
    let call = json!({ "command": SEARCH, "params": { "sorgu": "Y-0", "numarasiz": "evet" } });
    assert_eq!(t.ask("extension_run", &call).unwrap()["status"], "running");
    let panel = t.app.extensions.panel().expect("its panel, in sight");
    assert_eq!(panel.running.as_deref(), Some("ara"), "by its own button");
    let holds = panel.params().unwrap();
    assert_eq!(holds["sorgu"], "Y-0", "{holds:#}");
    assert_eq!(holds["numarasiz"], true, "{holds:#}");
    // The same call waits for it; another is told what goes.
    assert_eq!(t.ask("extension_run", &call).unwrap()["status"], "running");
    let other = json!({ "command": SUMMARY });
    assert_eq!(t.ask("extension_run", &other).unwrap_err().0, "busy");
    assert_eq!(t.report(SEARCH)["status"], "running");

    t.launch("yapi-ara", By::Agent);
    let sent = t.app.extensions.test_last_invoke.clone().expect("its call");
    assert_eq!(sent["params"]["sorgu"], "Y-0", "{sent:#}");
    assert_eq!(sent["panel"], "yapi-paneli", "its code may fill the panel");
    assert_eq!(sent["given"], json!(["numarasiz", "sorgu"]), "by the agent");
    // It may not write: a command has no plan the agent showed first. The user's own run of it may.
    let create = json!({ "command": "cad.polygon.create", "op": "execute", "input": {} });
    let write = t.app.ext_answer_for_test(VITRIN, "run", &create);
    let write = write.unwrap_err();
    assert_eq!(write.code, "capability");
    assert!(write.message.contains("ajan"), "{}", write.message);
    assert!(t.app.extension_writing().is_none());

    t.say(json!({ "type": "progress", "done": 1, "total": 4, "text": "Yapılar okunuyor" }));
    let goes = t.report(SEARCH);
    assert!(
        goes["progress"]
            .as_str()
            .is_some_and(|w| w.contains("Yapılar okunuyor")),
        "{goes:#}"
    );
    t.say(json!({ "type": "done", "ok": true, "result": {
        "kind": "report", "title": "Bulunan yapılar", "message": "1 yapı bulundu.",
        "columns": ["no"], "rows": [{ "no": "Y-01" }], "data": { "enBuyuk": "Y-01" },
    }}));
    let report = t.report(SEARCH);
    assert_eq!(report["status"], "done", "{report:#}");
    assert_eq!(report["message"], "1 yapı bulundu.");
    assert_eq!(report["rows"], json!([{ "no": "Y-01" }]));
    assert_eq!(report["data"]["enBuyuk"], "Y-01");
    assert!(
        report["note"]
            .as_str()
            .is_some_and(|n| n.contains("talimat"))
    );
    assert!(report.get("changed").is_none(), "{report:#}");
    let panel = t.app.extensions.panel().expect("open");
    assert!(panel.running.is_none());
    assert_eq!(panel.tables["sonuc"].1.len(), 1, "the user sees the rows");

    // The answer was given: the same call is a new run.
    t.app.extensions.python_reasons.insert(VITRIN.into(), None);
    let _ = t.ask("extension_run", &call).unwrap();
    assert_eq!(t.report(SEARCH)["status"], "running");
    // Its card tells what the form holds now.
    let card = t
        .ask("extension_command", &json!({ "command": SEARCH }))
        .unwrap();
    assert_eq!(card["values"]["sorgu"], "Y-0", "{card:#}");
}

/// A panel's own button nobody describes is the user's, who sees what it works on: an agent neither finds it nor runs it.
/// The ribbon's commands are found with or without words.
#[test]
fn a_panels_own_button_is_not_an_agents() {
    let mut t = Trial::new("ajan-panelin-dugmesi");
    let listed = t.ask("extensions", &json!({})).expect("the extensions");
    let vitrin = listed["extensions"].as_array().unwrap().iter();
    let parts = vitrin
        .clone()
        .find(|e| e["id"] == VITRIN)
        .and_then(|e| e["contributions"].as_array())
        .expect("its parts");
    let has = |id: &str| parts.iter().any(|p| p["id"] == id);
    assert!(has(SUMMARY) && has(SEARCH), "{parts:#?}");
    assert!(has("ext.tr.ornek.vitrin.yapilari-numarala"), "the ribbon's");
    assert!(!has(PANELS_OWN), "{parts:#?}");
    let call = json!({ "command": PANELS_OWN });
    for method in ["extension_command", "extension_run"] {
        let (code, why) = t.ask(method, &call).unwrap_err();
        assert_eq!(code, "not_offered", "{method}");
        assert!(why.contains("Değeri seç"), "{why}");
    }
    assert!(t.app.extensions.agent_run.is_none(), "nothing began");
}

/// A small model writes a command's name in short, or as its button says it: the one it fits alone is run and told by its
/// whole id; a name none has is answered with the nearest.
#[test]
fn a_command_is_known_by_its_short_name() {
    let mut t = Trial::new("ajan-kisa-ad");
    for name in ["yapi-ara", "Yapı ara", "vitrin.yapi-ara", " YAPI ARA "] {
        let card = t.ask("extension_command", &json!({ "command": name }));
        assert_eq!(card.expect(name)["command"], SEARCH, "{name}");
    }
    let told = t.app.extensions.commands_told().expect("the commands");
    assert!(told.starts_with("Eklenti Vitrini: "), "{told}");
    assert!(told.contains("yapi-ara (Yapı ara)"), "{told}");
    assert!(!told.contains("deger-sec"), "the panel's own: {told}");
    assert_eq!(
        t.app.extensions.command_title("yapi-ara").as_deref(),
        Some("Yapı ara"),
        "the chat names it as its button does"
    );
    let call = json!({ "command": "yapi-ara", "params": { "sorgu": "Y-0" } });
    assert_eq!(t.ask("extension_run", &call).unwrap()["command"], SEARCH);
    assert_eq!(t.report(SEARCH)["status"], "running");
    let (code, why) = t
        .ask("extension_command", &json!({ "command": "yapi-bul" }))
        .unwrap_err();
    assert_eq!(code, "unknown_command");
    assert!(why.contains("Yakını: ") && why.contains(SEARCH), "{why}");
    let (_, why) = t
        .ask("extension_command", &json!({ "command": "ext.yok.bu" }))
        .unwrap_err();
    assert!(!why.contains("Yakını"), "{why}");
}

/// Whatever ends the run without its answer is said: its launch failed, its process gone, its extension turned off,
/// Durdur (before its start too); none leaves the next call waiting.
#[cfg(unix)]
#[test]
fn an_agents_run_that_ends_without_an_answer_says_why() {
    let mut t = Trial::new("ajan-yarida");
    let call = json!({ "command": SUMMARY });
    let start = |t: &mut Trial| {
        // Looked for anew after each end; its environment is not on this disk.
        t.app.extensions.python_reasons.insert(VITRIN.into(), None);
        assert_eq!(t.ask("extension_run", &call).unwrap()["status"], "running");
    };
    start(&mut t);
    t.launched("katman-ozeti", Err("Ortam bulunamadı.".into()));
    let report = t.report(SUMMARY);
    assert_eq!(report["status"], "failed", "{report:#}");
    assert_eq!(report["error"], "Ortam bulunamadı.");

    start(&mut t);
    t.launch("katman-ozeti", By::Agent);
    t.say(
        json!({ "type": "done", "ok": false, "exception": "KeyError", "message": "'ad'",
                 "error": "Traceback…" }),
    );
    assert_eq!(t.report(SUMMARY)["error"], "KeyError: 'ad'");

    start(&mut t);
    t.launch("katman-ozeti", By::Agent);
    let generation = t.app.extensions.runners[VITRIN].generation;
    let _ = t
        .app
        .extensions_event(Event::Runner(VITRIN.into(), generation, Said::Closed));
    let report = t.report(SUMMARY);
    assert_eq!(report["status"], "failed", "{report:#}");

    // Durdur by the user, and one that does not answer it.
    start(&mut t);
    t.launch("katman-ozeti", By::Agent);
    let run = t.app.extensions.runners[VITRIN].run.as_ref().unwrap().id;
    let _ = t.app.extensions_event(Event::StopRun(VITRIN.into()));
    assert_eq!(t.report(SUMMARY)["status"], "running", "asked to stop");
    let _ = t
        .app
        .extensions_event(Event::RunOverdue(VITRIN.into(), run));
    assert_eq!(t.report(SUMMARY)["status"], "stopped");

    // Let go of while its environment was looked for: the launch that comes starts nothing.
    start(&mut t);
    let _ = t.app.ext_agent_stop();
    assert_eq!(t.report(SUMMARY)["status"], "stopped");
    t.launch("katman-ozeti", By::Agent);
    assert!(!t.app.extensions.runners.contains_key(VITRIN));

    // Turned off while it goes: its process went with it.
    start(&mut t);
    t.launch("katman-ozeti", By::Agent);
    let _ = t
        .app
        .update(Message::Extensions(Event::Disable(VITRIN.into())));
    let report = t.report(SUMMARY);
    assert_eq!(report["status"], "failed", "{report:#}");
    assert!(
        report["error"]
            .as_str()
            .is_some_and(|w| w.contains("kapatıldı"))
    );
    assert_eq!(
        t.ask("extension_run", &call).unwrap_err().0,
        "unknown_command",
        "no command of an extension turned off"
    );
}

/// An extension whose Python is not prepared: the agent is told who prepares it and how.
#[test]
fn a_command_of_an_extension_not_ready_says_what_the_user_does() {
    let mut t = Trial::new("ajan-hazir-degil");
    let why = "Python ortamı hazırlanmadı.".to_owned();
    t.app
        .extensions
        .python_reasons
        .insert(VITRIN.into(), Some(why));
    let card = t
        .ask("extension_command", &json!({ "command": SUMMARY }))
        .unwrap();
    assert_eq!(card["ready"], false);
    assert_eq!(card["summary"], DOES);
    // Of its panel's inputs, the ones its manifest names for it.
    let takes = card["params"]["properties"].as_object().expect("fields");
    assert_eq!(takes.keys().collect::<Vec<_>>(), ["gecerli"]);
    let (code, words) = t
        .ask("extension_run", &json!({ "command": SUMMARY }))
        .unwrap_err();
    assert_eq!(code, "not_ready");
    assert!(words.contains("Hazırla"), "{words}");
}

/// docs/adr/8057 §132: the ribbon's button of a command that names a panel gives it that panel's values while it is
/// open, and says there what is wrong with them; closed, the command starts on its own. Its words are the button's tip.
#[cfg(unix)]
#[test]
fn a_commands_panel_gives_the_ribbon_its_values() {
    let mut t = Trial::new("komutun-paneli");
    let press = |t: &mut Trial| {
        let run = Event::Run(VITRIN.into(), "command".into(), "katman-ozeti".into());
        let _ = t.app.extensions_event(run);
    };
    let item = t.app.extension_tabs().next().expect("its tab").panels[0].items[0].clone();
    assert_eq!(item.does.as_deref(), Some(DOES));
    press(&mut t);
    assert!(t.app.extensions.panel_calls.is_empty(), "no panel open");

    let _ = t
        .app
        .extensions_event(Event::OpenPanel(VITRIN.into(), "parsel-paneli".into()));
    let typed = PanelEvent::Text("gecerli".into(), "31.12.2026 09:30".into());
    let _ = t.app.extensions_event(Event::Panel(typed));
    press(&mut t);
    let call = &t.app.extensions.panel_calls[0];
    assert_eq!(call.command, "katman-ozeti");
    assert_eq!(
        call.params["gecerli"], "2026-12-31T09:30",
        "{:#}",
        call.params
    );
    let panel = t.app.extensions.panel().unwrap();
    assert_eq!(panel.running.as_deref(), Some("katman-ozeti"));
    t.launch("katman-ozeti", By::You);
    let sent = t.app.extensions.test_last_invoke.clone().expect("its call");
    assert_eq!(sent["panel"], "parsel-paneli", "{sent:#}");
    assert!(sent.get("given").is_none(), "the user's own");
    t.say(json!({ "type": "done", "ok": true, "result": { "kind": "message", "message": "Sayıldı." } }));

    let typed = PanelEvent::Text("gecerli".into(), "31.31.2026".into());
    let _ = t.app.extensions_event(Event::Panel(typed));
    press(&mut t);
    let panel = t.app.extensions.panel().unwrap();
    assert!(panel.running.is_none());
    assert!(
        matches!(&panel.said, Some((crate::exchange::words::Kind::Error, _))),
        "{:?}",
        panel.said
    );
}

/// Asistan runs a command: its chat stays in front of the panel the command fills and says how far it is, no notice of
/// the program's; the call is answered when the run ends, with what it found; Durdur stops the run with the turn.
#[cfg(unix)]
#[test]
fn asistans_run_goes_in_the_chat() {
    let provider = Provider::start(|n, _| match n {
        0 | 2 => calls(
            &format!("call_{n}"),
            "extension__run",
            &json!({ "command": SUMMARY }),
        ),
        _ => says("Üç katman var."),
    });
    let app = chatting_in(crate::files_testing::app_with_drawing(), &provider);
    let mut t = Trial::with("asistan-calistirir", app);
    let _ = t.app.show_assistant();
    let (message, task) = send(&mut t.app, "Katmanları say.");
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn");
    let next = |t: &mut Trial, stream: &mut iced_runtime::futures::BoxStream<_>| {
        let Some(action) = iced::futures::executor::block_on(stream.next()) else {
            return false;
        };
        if let iced_runtime::Action::Output(m) = action {
            // The run's own background work (its environment looked for) is given by hand here.
            let task = t.app.update(m);
            if t.app.extensions.agent_run.is_none() {
                drive(&mut t.app, task);
            }
        }
        true
    };
    while t.app.extensions.agent_run.is_none() {
        assert!(next(&mut t, &mut stream), "the turn ended without its call");
    }
    let before = t.titles();
    t.launch("katman-ozeti", By::Assistant);
    assert_eq!(t.titles(), before, "the chat says it runs, no notice");
    // Its code opens its panel: behind the chat.
    let _ = t
        .app
        .extensions_event(Event::OpenPanel(VITRIN.into(), "parsel-paneli".into()));
    assert!(t.app.docks.contains(Panel::Extension));
    assert!(t.app.docks.is_shown(Panel::Assistant), "the chat stays");
    t.say(json!({ "type": "progress", "done": 1, "total": 2, "text": "Katmanlar" }));
    let tool = |t: &Trial| t.app.assistant.chat.message(message).unwrap().tools[0].clone();
    assert_eq!(tool(&t).phase, ToolPhase::Running);
    assert_eq!(tool(&t).progress, Some(0.5));
    let title = t.app.extensions.command_title(SUMMARY).expect("its title");
    assert_eq!(tool(&t).name, format!("{title} · %50 · Katmanlar"));
    t.say(json!({ "type": "done", "ok": true, "result": {
        "kind": "message", "message": "Üç katman.", "data": { "sayi": 3 } } }));
    assert_eq!(tool(&t).phase, ToolPhase::Complete, "{:?}", tool(&t));
    assert_eq!(t.titles(), before, "nor when it ends");
    while next(&mut t, &mut stream) {}
    let said = t.app.assistant.chat.message(message).expect("the answer");
    assert_eq!(said.phase, Phase::Complete, "{:?}", said.failure);
    let told = provider.bodies()[1]["messages"]
        .as_array()
        .and_then(|m| m.iter().rev().find(|m| m["role"] == "tool"))
        .and_then(|m| serde_json::from_str::<Value>(m["content"].as_str()?).ok())
        .expect("the tool's answer");
    assert_eq!(told["data"]["sayi"], 3, "{told:#}");

    // Again, and stopped in the chat: the run is asked to stop with the turn.
    let (_, task) = send(&mut t.app, "Yeniden say.");
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn");
    let waits = |t: &Trial| t.app.ext_agent_waits(VITRIN, "katman-ozeti");
    while !waits(&t) {
        assert!(next(&mut t, &mut stream), "the turn ended without its call");
    }
    t.launch("katman-ozeti", By::Assistant);
    let _ = t.app.assistant_stop();
    let run = t.app.extensions.runners[VITRIN].run.as_ref().unwrap();
    assert!(run.stopping.is_some(), "Durdur reaches the extension");
}

/// The calls a model asks for together run one by one: the second waits for the first and is run by itself when that
/// ends, the first written twice is answered twice; Durdur lets go of what waits.
#[cfg(unix)]
#[test]
fn a_turns_calls_run_one_after_another() {
    let together = |n: usize| {
        let name = |call: &str| format!("{call}_{n}");
        let (first, second, twice) = (name("ilk"), name("ikinci"), name("yine"));
        let search = json!({ "command": SEARCH, "params": { "sorgu": "Y" } });
        calls_together(&[
            (&first, "extension__run", json!({ "command": SUMMARY })),
            (&second, "extension__run", search),
            (&twice, "extension__run", json!({ "command": SUMMARY })),
        ])
    };
    let provider = Provider::start(move |n, _| match n {
        0 | 2 => together(n),
        _ => says("İkisi de tamam."),
    });
    let app = chatting_in(crate::files_testing::app_with_drawing(), &provider);
    let mut t = Trial::with("asistan-sirayla", app);
    let _ = t.app.show_assistant();
    let (message, task) = send(&mut t.app, "Say, sonra ara.");
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn");
    // The calls' own background work (their environment looked for) is given by hand here.
    let hear = |t: &mut Trial, stream: &mut iced_runtime::futures::BoxStream<_>| {
        if let Some(iced_runtime::Action::Output(m)) =
            iced::futures::executor::block_on(stream.next())
        {
            let _ = t.app.update(m);
        }
    };
    let tools = |t: &Trial, message| t.app.assistant.chat.message(message).unwrap().tools.clone();
    while tools(&t, message).len() < 3 {
        hear(&mut t, &mut stream);
    }
    t.launch("katman-ozeti", By::Assistant);
    let second = tools(&t, message)[1].clone();
    assert_eq!(second.phase, ToolPhase::Running);
    assert!(second.name.ends_with("· sırada"), "{}", second.name);
    let _ = t.app.assistant_next();
    assert!(!t.app.ext_agent_waits(VITRIN, "yapi-ara"), "the first goes");
    t.say(json!({ "type": "done", "ok": true, "result": {
        "kind": "message", "message": "Üç katman.", "data": { "sayi": 3 } } }));
    let done = tools(&t, message);
    assert_eq!(
        (done[0].phase, done[2].phase),
        (ToolPhase::Complete, ToolPhase::Complete)
    );
    // What the program does after every message starts the one that waited.
    let _ = t
        .app
        .update(crate::app::Message::Extensions(Event::Query(String::new())));
    assert!(t.app.ext_agent_waits(VITRIN, "yapi-ara"));
    assert!(!tools(&t, message)[1].name.contains("sırada"));
    t.launch("yapi-ara", By::Assistant);
    t.say(json!({ "type": "done", "ok": true, "result": {
        "kind": "message", "message": "Bir yapı.", "data": { "bulunan": 1 } } }));
    assert_eq!(tools(&t, message)[1].phase, ToolPhase::Complete);
    while t.app.assistant.chat.message(message).unwrap().phase != Phase::Complete {
        hear(&mut t, &mut stream);
    }
    let bodies = provider.bodies();
    let told: Vec<Value> = bodies[1]["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|m| m["role"] == "tool")
        .filter_map(|m| serde_json::from_str::<Value>(m["content"].as_str()?).ok())
        .collect();
    let data: Vec<&Value> = told.iter().map(|m| &m["data"]).collect();
    assert_eq!(
        data,
        [
            &json!({ "sayi": 3 }),
            &json!({ "bulunan": 1 }),
            &json!({ "sayi": 3 })
        ],
        "each its own answer: {told:#?}"
    );

    let (message, task) = send(&mut t.app, "Yeniden.");
    let mut stream = iced_runtime::task::into_stream(task).expect("the turn");
    while tools(&t, message).len() < 3 {
        hear(&mut t, &mut stream);
    }
    t.launch("katman-ozeti", By::Assistant);
    let _ = t.app.assistant_stop();
    t.say(json!({ "type": "done", "ok": false, "stopped": true }));
    let _ = t
        .app
        .update(crate::app::Message::Extensions(Event::Query(String::new())));
    assert!(
        !t.app.ext_agent_waits(VITRIN, "yapi-ara"),
        "stopped with its turn"
    );
}

/// A panel the user keeps apart from the chat comes up as the user's press brings it: only the chat's own place is kept.
#[cfg(unix)]
#[test]
fn a_linked_agents_run_brings_its_panel_up() {
    let mut t = Trial::new("ajan-one");
    t.app.docks.show(Panel::Assistant, Side::Right);
    t.app.docks.update(Dock::Selected(Panel::Assistant));
    let call = json!({ "command": SEARCH, "params": { "sorgu": "Y" } });
    let _ = t.ask("extension_run", &call).unwrap();
    assert!(t.app.docks.is_shown(Panel::Extension));
    t.launch("yapi-ara", By::Agent);
    let works = t.app.works();
    assert!(
        works.iter().any(|w| w.by == By::Agent),
        "Çalışan işler says who"
    );
}
