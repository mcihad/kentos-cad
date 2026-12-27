//! `ctx.ai` (docs/adr/9521): an extension's question put to the user's own agent through KentOS, with the extension's
//! tools, against a provider on this computer; who may ask, what is refused and in which words, Durdur; and the
//! drawing's copy an extension works on. The extension's process is a file that keeps what KentOS writes to it.

use iced::futures::{FutureExt as _, StreamExt as _};
use kentos_agent::ProviderKind;
use serde_json::{Value, json};

use super::*;
use crate::assistant::tests::{Provider, calls, chatting_in, says};
use crate::files_testing::drive;
use crate::python::host::Said;

const MAHAL: &str = "tr.ornek.mahal";

/// The Mahal example installed with `capabilities` asked for besides its own, and a run of it under way.
struct Running {
    app: App,
    root: PathBuf,
    heard: PathBuf,
    generation: u64,
}

impl Running {
    fn start(name: &str, capabilities: &[&str], prepare: impl FnOnce(App) -> App) -> Running {
        let root = temp(name);
        let mut app = prepare(crate::files_testing::app_with_drawing());
        app.extensions = Extensions::open(&root, false).0;
        app.extensions_changed();
        let asked: Vec<Value> = capabilities
            .iter()
            .map(|c| json!({ "id": c, "scope": "plugin-owned", "reason": "Deneme" }))
            .collect();
        install(
            &mut app,
            "mahal.kek",
            package("mahal", |m| {
                m["dependencies"]["extensions"] = json!([]);
                if let Some(own) = m["requestedCapabilities"].as_array_mut() {
                    own.extend(asked.clone());
                }
            }),
        );
        let source = app
            .extensions
            .registry
            .as_ref()
            .and_then(|r| r.package_dir(MAHAL))
            .expect("the package");
        let heard = root.join("duyulan.jsonl");
        let python = root.join("python");
        std::fs::write(
            &python,
            format!("#!/bin/sh\nexec cat >> '{}'\n", heard.display()),
        )
        .expect("the process");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&python, std::fs::Permissions::from_mode(0o755))
                .expect("runnable");
        }
        let launch = super::super::runner::Launch::for_test(
            python,
            source,
            "mahal.logic:init_schema",
            "Denetle",
            false,
        );
        let _ = app.extensions_event(Event::Launch(
            MAHAL.into(),
            "command".into(),
            "init-schema".into(),
            Ok(launch),
        ));
        let generation = app.extensions.runners[MAHAL].generation;
        let mut running = Running {
            app,
            root,
            heard,
            generation,
        };
        let _ = running.say(json!({ "type": "ready", "protocol": 1 }));
        running
    }

    fn say(&mut self, message: Value) -> iced::Task<crate::app::Message> {
        self.app.extensions_event(Event::Runner(
            MAHAL.into(),
            self.generation,
            Said::Message(message),
        ))
    }

    /// The code asks KentOS (`call` its id); what is left to do for it.
    fn ask(&mut self, call: u64, method: &str, params: Value) -> iced::Task<crate::app::Message> {
        self.say(json!({ "type": "call", "id": call, "method": method, "params": params }))
    }

    fn all(&self) -> String {
        std::fs::read_to_string(&self.heard).unwrap_or_default()
    }

    /// The reply to `call`, when it came by now.
    fn replied(&self, call: u64) -> Option<Value> {
        self.all()
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find(|m| m["type"] == "reply" && m["id"] == call)
    }

    fn reply(&self, call: u64) -> Value {
        for _ in 0..500 {
            if let Some(reply) = self.replied(call) {
                return reply;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("no reply to {call}: {}", self.all());
    }

    fn refusal(&mut self, call: u64, method: &str, params: Value) -> (String, String) {
        let task = self.ask(call, method, params);
        drive(&mut self.app, task);
        let reply = self.reply(call);
        assert_eq!(reply["ok"], false, "{reply}");
        let text = |key: &str| reply[key].as_str().unwrap_or_default().to_owned();
        (text("code"), text("message"))
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The question every test asks: a system text and one tool.
fn question() -> Value {
    json!({
        "system": "Yalnız araçtan gelen ölçüye göre karar ver.",
        "text": "Yatak odası en az 9 m² mi?",
        "tools": [{
            "name": "mahaller",
            "description": "Kattaki mahaller",
            "inputSchema": { "type": "object", "properties": { "kat": { "type": "string" } } },
        }],
    })
}

#[test]
fn an_extension_asks_the_users_agent_with_its_own_tools() {
    let provider = Provider::start(|n, _| match n {
        0 => calls("call_1", "mahaller", &json!({ "kat": "zemin" })),
        1 => says("Uygun: 12,4 m²."),
        _ => says("Evet, eminim."),
    });
    let mut run = Running::start("ajan-sorar", &["ai.agent"], |app| {
        chatting_in(app, &provider)
    });
    // Who would answer: a name, a model and where it runs, nothing to reach it by.
    let _ = run.ask(1, "ai.agent", json!({}));
    let agent = run.reply(1);
    assert_eq!(
        agent["result"],
        json!({ "name": "Deneme ajanı", "provider": "OpenAI uyumlu sunucu", "model": "deneme-modeli",
                "local": true, "near": true }),
        "{agent}"
    );

    // Started at once; what the model says comes with `ai.next`, when it says it.
    let task = run.ask(2, "ai.start", question());
    let turn = run.reply(2)["result"]["turn"].as_u64().expect("a turn");
    let mut events = iced_runtime::task::into_stream(task).expect("the agent's words");
    let mut step = |run: &mut Running, call: u64| -> Value {
        // The process writes down what it is told a little after it is told: the reply is looked for while the agent's
        // next word is waited for, which after a call never comes.
        for _ in 0..12_000 {
            if let Some(reply) = run.replied(call) {
                return reply["result"].clone();
            }
            match events.next().now_or_never() {
                Some(Some(iced_runtime::Action::Output(message))) => {
                    let _ = run.app.update(message);
                }
                Some(Some(_)) => {}
                Some(None) | None => std::thread::sleep(std::time::Duration::from_millis(5)),
            }
        }
        panic!("no reply to {call}: {}", run.all());
    };
    let _ = run.ask(3, "ai.next", json!({ "turn": turn }));
    let said = step(&mut run, 3);
    assert_eq!(
        said["call"],
        json!({ "id": "call_1", "name": "mahaller", "input": { "kat": "zemin" } })
    );
    assert_eq!(said["usage"]["input"], 120);
    let rooms = json!({ "mahaller": [{ "ad": "Yatak odası", "alan": 12.4 }] });
    let _ = run.ask(
        4,
        "ai.next",
        json!({ "turn": turn, "answer": { "id": "call_1", "value": rooms } }),
    );
    let said = step(&mut run, 4);
    assert_eq!(said["done"]["text"], "Uygun: 12,4 m².");

    // What the model was sent: the extension's words and tool, then the tool's answer.
    let bodies = provider.bodies();
    assert_eq!(bodies.len(), 2);
    let first = bodies[0].to_string();
    assert!(
        first.contains("Yalnız araçtan gelen ölçüye göre"),
        "{first}"
    );
    assert_eq!(bodies[0]["tools"].as_array().map(Vec::len), Some(1));
    assert_eq!(bodies[0]["tools"][0]["function"]["name"], "mahaller");
    assert!(bodies[1].to_string().contains("12.4"), "{}", bodies[1]);
    // The tokens are the agent's of the day, as the chat's are.
    let profile = run.app.assistant.agent().expect("the agent");
    assert_eq!(run.app.assistant.spent_today(&profile), 150);

    // The same conversation goes on with another message.
    let task = run.ask(
        5,
        "ai.start",
        json!({ "follow": turn, "text": "Emin misin?" }),
    );
    let next = run.reply(5)["result"]["turn"].as_u64().expect("a turn");
    assert_ne!(next, turn);
    let _ = run.ask(6, "ai.next", json!({ "turn": next }));
    drive(&mut run.app, task);
    assert_eq!(run.reply(6)["result"]["done"]["text"], "Evet, eminim.");
    let bodies = provider.bodies();
    let last = bodies[2]["messages"].as_array().expect("messages");
    assert_eq!(last.last().expect("the last")["content"], "Emin misin?");
    assert!(last.len() > 4, "the conversation before is there: {last:?}");
    assert_eq!(bodies[2]["tools"].as_array().map(Vec::len), Some(1));

    // Over: nothing kept, and the process never heard the key or the address.
    let _ = run.ask(7, "ai.stop", json!({ "turn": next }));
    assert_eq!(run.reply(7)["result"], true);
    assert!(run.app.extensions.asks.is_empty());
    let (code, _) = run.refusal(8, "ai.next", json!({ "turn": next }));
    assert_eq!(code, "invalid_input");
    let all = run.all();
    assert!(!all.contains("deneme-anahtari") && !all.contains("127.0.0.1"));
}

#[test]
fn a_question_is_refused_in_words_the_user_can_act_on() {
    // The extension did not ask for the right.
    let provider = Provider::start(|_, _| says("Hayır."));
    let mut run = Running::start("ajan-izinsiz", &[], |app| chatting_in(app, &provider));
    let (code, words) = run.refusal(1, "ai.agent", json!({}));
    assert_eq!(code, "capability");
    assert!(words.contains("ai.agent"), "{words}");
    drop(run);

    // No agent; an agent without its key; one the drawing's values are not sent to.
    let mut run = Running::start("ajan-yok", &["ai.agent"], |app| app);
    let (code, words) = run.refusal(1, "ai.agent", json!({}));
    assert_eq!(code, "no_agent");
    assert!(words.contains("Uygulama ayarları › Yapay zekâ"), "{words}");
    let store = &run.app.assistant.store;
    let agent = store
        .add(kentos_agent::AgentProfile::new(
            ProviderKind::DeepSeek,
            "Bulut ajanı",
            "deneme-modeli",
        ))
        .expect("added");
    store.set_default(&agent.id).expect("the default");
    run.app.assistant.refresh();
    if std::env::var_os("DEEPSEEK_API_KEY").is_none() {
        let (code, words) = run.refusal(2, "ai.start", question());
        assert_eq!(code, "no_key");
        assert!(words.contains("Bulut ajanı"), "{words}");
    }
    let store = &run.app.assistant.store;
    let mut withheld = agent.clone();
    withheld.withhold_values = true;
    store.update(withheld).expect("changed");
    store.remember_session_key(&agent.id, "deneme-anahtari");
    run.app.assistant.refresh();
    let (code, words) = run.refusal(3, "ai.start", question());
    assert_eq!(code, "values_withheld");
    assert!(words.contains("Bulut ajanı"), "{words}");
    drop(run);

    // Malformed questions, and more at once than a run may hold.
    let mut run = Running::start("ajan-cok", &["ai.agent"], |app| chatting_in(app, &provider));
    let (code, _) = run.refusal(1, "ai.start", json!({ "text": " " }));
    assert_eq!(code, "invalid_input");
    let (code, words) = run.refusal(
        2,
        "ai.start",
        json!({ "text": "x", "tools": [{ "name": "a" }] }),
    );
    assert_eq!(code, "invalid_input");
    assert!(words.contains("tools[0]"), "{words}");
    for call in 10..18 {
        let _ = run.ask(call, "ai.start", question());
        assert_eq!(run.reply(call)["ok"], true);
    }
    let (code, _) = run.refusal(20, "ai.start", question());
    assert_eq!(code, "busy");
    let (code, _) = run.refusal(21, "ai.boz", json!({}));
    assert_eq!(code, "not_for_extensions");
}

#[test]
fn durdur_and_a_runs_end_drop_its_questions() {
    let provider = Provider::start(|_, _| says("Geç kalan yanıt."));
    let mut run = Running::start("ajan-durdur", &["ai.agent"], |app| {
        chatting_in(app, &provider)
    });
    let _waits = run.ask(1, "ai.start", question());
    let turn = run.reply(1)["result"]["turn"].as_u64().expect("a turn");
    let _ = run.ask(2, "ai.next", json!({ "turn": turn }));
    assert!(run.replied(2).is_none(), "the model has not spoken");
    let _ = run.app.extensions_event(Event::StopRun(MAHAL.into()));
    let reply = run.reply(2);
    assert_eq!(
        (&reply["ok"], &reply["code"]),
        (&json!(false), &json!("stopped"))
    );
    assert!(run.app.extensions.asks.is_empty());
    // The code that goes on asking hears the same.
    let (code, _) = run.refusal(3, "ai.start", question());
    assert_eq!(code, "stopped");
}

#[test]
fn an_extension_takes_a_copy_of_the_drawing_to_work_on() {
    let mut run = Running::start("kopya", &[], |app| app);
    let objects = run.app.document.as_ref().expect("open").model.len();
    let revision = run.app.document.as_ref().expect("open").model.revision();
    let task = run.ask(1, "copy", json!({}));
    drive(&mut run.app, task);
    let reply = run.reply(1);
    assert_eq!(reply["ok"], true, "{reply}");
    let data = reply["result"]["data"].as_str().expect("the file");
    let bytes = kentos_codec::base64::decode(data).expect("base64");
    let copy = kentos_headless::Session::from_bytes(&bytes).expect("opens as a drawing");
    let summary = copy.summary();
    assert_eq!(summary["objects"], objects, "{summary}");
    let open = run.app.document.as_ref().expect("still open");
    assert_eq!(open.model.revision(), revision, "the drawing is untouched");
}
