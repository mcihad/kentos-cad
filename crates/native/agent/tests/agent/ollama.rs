//! Ollama's own chat against a double of it on this computer (docs/adr/yapay-zeka-mcp.md, 9523 §2): the double keeps a
//! model open with one context, opens it anew when it is asked for another and refuses a prompt that does not fit, as
//! the server does; a token is two and a half characters of the request.

use std::sync::{Arc, Mutex};

use kentos_agent::{
    AgentProfile, Conversation, Effort, FailureKind, ProviderKind, list_models, start_turn, try_out,
};
use serde_json::{Value, json};

use super::mock::{Mock, Recorded, Reply};
use super::*;

const MODEL: &str = "qwen3.8:8b";

/// What the server is, and what became of it.
struct Server {
    /// The context it opens a model with by itself.
    own: u64,
    /// The longest the model takes.
    most: u64,
    /// It keeps the model open itself: one of its makers' service it only passes on.
    kept: bool,
    /// It says the length of an open model: an old one does not.
    says_length: bool,
    takes_tools: bool,
    thinks: bool,
    open: Option<u64>,
    /// Each context the model was opened with, in turn.
    opened: Vec<u64>,
    answers: Vec<Vec<Value>>,
}

impl Server {
    fn open_with(&mut self, length: u64) {
        let length = length.min(self.most);
        if self.open != Some(length) {
            self.open = Some(length);
            self.opened.push(length);
        }
    }

    fn answer(&mut self, asked: &Recorded) -> Reply {
        match asked.path.as_str() {
            "/api/ps" => {
                let mut open = Vec::new();
                if let Some(n) = self.open.filter(|_| self.kept) {
                    open.push(json!({"name": MODEL, "model": MODEL}));
                    if self.says_length {
                        open[0]["context_length"] = n.into();
                    }
                }
                Reply::json(200, &[], json!({"models": open}))
            }
            "/api/tags" => Reply::json(
                200,
                &[],
                json!({"models": [{"name": MODEL}, {"name": "gemma4:latest"}]}),
            ),
            "/api/chat" => self.chat(&asked.json()),
            _ => Reply::json(404, &[], json!({"error": "yok"})),
        }
    }

    fn chat(&mut self, body: &Value) -> Reply {
        if body["model"] != MODEL {
            return Reply::json(
                404,
                &[],
                json!({"error": format!("model {} not found", body["model"])}),
            );
        }
        if body["messages"].as_array().is_some_and(Vec::is_empty) {
            self.open_with(self.own);
            return Reply::json(
                200,
                &[],
                json!({"model": MODEL, "message": {"role": "assistant", "content": ""}, "done": true, "done_reason": "load"}),
            );
        }
        if !self.thinks && body.get("think").is_some_and(|t| *t != false) {
            return Reply::json(
                400,
                &[],
                json!({"error": format!("{MODEL:?} does not support thinking")}),
            );
        }
        if !self.takes_tools && body.get("tools").is_some() {
            return Reply::json(
                400,
                &[],
                json!({"error": "registry.ollama.ai/library/kucuk:latest does not support tools"}),
            );
        }
        self.open_with(body["options"]["num_ctx"].as_u64().unwrap_or(self.own));
        let read = body.to_string().chars().count() as u64 * 2 / 5;
        if Some(read) >= self.open {
            assert_eq!(
                (&body["truncate"], &body["shift"]),
                (&json!(false), &json!(false))
            );
            return Reply::json(
                400,
                &[],
                json!({"error": "the prompt is longer than the context length currently available to the model; shorten the prompt, adjust the context length in settings, or use a model with a longer context length"}),
            );
        }
        let mut lines = self.answers.remove(0);
        // An error before the first line is a status of its own.
        if let Some(error) = lines.first().filter(|l| l.get("error").is_some()) {
            return Reply::json(500, &[], error.clone());
        }
        if let Some(last) = lines.last_mut().filter(|l| l["done"] == true) {
            last["prompt_eval_count"] = read.into();
            // One cut for its length wrote until the context was full.
            let filled = last["done_reason"] == "length";
            last["eval_count"] = if filled {
                self.open.unwrap() - read
            } else {
                12
            }
            .into();
        }
        Reply {
            headers: vec![("content-type".into(), "application/x-ndjson".into())],
            ..Reply::stream(lines.iter().map(|l| format!("{l}\n")).collect())
        }
    }
}

fn line(message: Value) -> Value {
    json!({"model": MODEL, "created_at": "2026-12-27T10:00:00Z", "message": message, "done": false})
}

fn end(reason: &str) -> Value {
    json!({"model": MODEL, "message": {"role": "assistant", "content": ""}, "done": true, "done_reason": reason})
}

fn says(text: &str) -> Vec<Value> {
    vec![
        line(json!({"role": "assistant", "content": text})),
        end("stop"),
    ]
}

/// The server's own shape of a call: whole, its input an object.
fn calls_tool(name: &str, arguments: Value) -> Vec<Value> {
    vec![
        line(json!({"role": "assistant", "content": "", "tool_calls": [
            {"id": "call_x1", "function": {"index": 0, "name": name, "arguments": arguments}}]})),
        end("stop"),
    ]
}

/// A server that opens a model with `own` tokens by itself, the model taking `most`; its state and the requests.
fn server(
    own: u64,
    most: u64,
    answers: Vec<Vec<Value>>,
) -> (Mock, Arc<Mutex<Server>>, AgentProfile) {
    let state = Arc::new(Mutex::new(Server {
        own,
        most,
        kept: true,
        says_length: true,
        takes_tools: true,
        thinks: true,
        open: None,
        opened: Vec::new(),
        answers,
    }));
    let serving = Arc::clone(&state);
    let mock = Mock::answering(move |asked| serving.lock().unwrap().answer(asked));
    let agent = profile(ProviderKind::Ollama, MODEL, mock.base.clone());
    (mock, state, agent)
}

fn opened(state: &Arc<Mutex<Server>>) -> Vec<u64> {
    state.lock().unwrap().opened.clone()
}

/// The chat requests that said something, in turn.
fn asked(mock: &Mock) -> Vec<Value> {
    mock.requests()
        .iter()
        .filter(|r| r.path == "/api/chat")
        .map(Recorded::json)
        .filter(|b| b["messages"].as_array().is_some_and(|m| !m.is_empty()))
        .collect()
}

/// The app's first request is long: its instructions alone, here (some 23 000 characters).
fn long() -> Conversation {
    Conversation::new("Çizimi araçlarla oku, komutlarla yaz. ".repeat(600))
}

#[test]
fn a_model_is_opened_with_the_context_the_request_needs() {
    let (mock, state, agent) = server(
        4_096,
        262_144,
        vec![
            vec![
                line(json!({"role": "assistant", "content": "", "thinking": "Önce "})),
                line(json!({"role": "assistant", "content": "", "thinking": "ararım."})),
                line(json!({"role": "assistant", "content": "Arıyorum."})),
                line(json!({"role": "assistant", "content": "", "tool_calls": [
                {"function": {"index": 0, "name": "catalog__search", "arguments": {"query": "duvar", "limit": 3}}}]})),
                end("stop"),
            ],
            says("Buldum."),
            says("Rica ederim."),
        ],
    );
    let mut turn = start_turn(&agent, None, long(), tools(), "Duvar komutu?".into());
    let events = run(&mut turn, |name, input| {
        assert_eq!(
            (name, input),
            ("catalog.search", &json!({"query": "duvar", "limit": 3}))
        );
        Ok(json!({"commands": ["cad.wall.add"]}))
    });
    assert_eq!(
        (texts(&events), reasoning(&events)),
        ("Arıyorum.Buldum.".into(), "Önce ararım.".into())
    );
    // Opened once to see what the server does by itself, then as long as the app needs it.
    assert_eq!(opened(&state), [4_096, 16_384]);
    let sent = asked(&mock);
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0]["options"], json!({"num_ctx": 16_384}));
    assert_eq!(
        (&sent[0]["truncate"], &sent[0]["shift"], &sent[0]["stream"]),
        (&json!(false), &json!(false), &json!(true))
    );
    no_sampling(&sent[0]);
    // The call goes back as the server gave it, its input an object; its result names the tool.
    let messages = sent[1]["messages"].as_array().unwrap();
    let call = &messages[2]["tool_calls"][0];
    assert_eq!(
        (&messages[2]["content"], &messages[2]["thinking"]),
        (&json!("Arıyorum."), &json!("Önce ararım."))
    );
    assert_eq!(
        call["function"],
        json!({"name": "catalog__search", "arguments": {"query": "duvar", "limit": 3}})
    );
    assert_eq!(messages[3]["role"], "tool");
    assert_eq!(
        (&messages[3]["tool_name"], &messages[3]["tool_call_id"]),
        (&json!("catalog__search"), &call["id"])
    );
    assert_eq!(usage(&events).len(), 2);
    // The next turn finds the model open and leaves it so.
    let mut turn = start_turn(&agent, None, finished(&events), tools(), "Sağ ol.".into());
    finished(&run(&mut turn, no_tools));
    assert_eq!(opened(&state), [4_096, 16_384]);
}

#[test]
fn a_server_with_room_opens_the_model_as_it_does_by_itself() {
    let (mock, state, agent) = server(32_768, 262_144, vec![says("Merhaba.")]);
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    finished(&run(&mut turn, no_tools));
    assert_eq!(opened(&state), [32_768]);
    assert_eq!(asked(&mock)[0]["options"]["num_ctx"], 32_768);
    // Closed meanwhile, it is not opened to see again.
    state.lock().unwrap().open = None;
    state.lock().unwrap().answers.push(says("Merhaba."));
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    finished(&run(&mut turn, no_tools));
    assert_eq!(opened(&state), [32_768, 32_768]);
}

#[test]
fn a_conversation_that_grows_is_asked_a_longer_context_and_told_when_it_is_full() {
    let search = || calls_tool("catalog__search", json!({"query": "duvar"}));
    let (mock, state, agent) = server(4_096, 262_144, vec![search(), search(), says("Buldum.")]);
    let mut turn = start_turn(&agent, None, long(), tools(), "Duvar?".into());
    let events = run(&mut turn, |_, _| Ok(json!("Uzun bir sonuç. ".repeat(700))));
    finished(&events);
    assert_eq!(opened(&state), [4_096, 16_384, 32_768]);
    let lengths: Vec<Value> = asked(&mock)
        .iter()
        .map(|b| b["options"]["num_ctx"].clone())
        .collect();
    assert_eq!(lengths, [json!(16_384), json!(32_768), json!(32_768)]);
    // Past the longest the app asks for: refused by the server, and said with what to do.
    let mut turn = start_turn(
        &agent,
        None,
        finished(&events),
        tools(),
        "Sonuç. ".repeat(6_000),
    );
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        why.contains("32.768 token") && why.contains("Yeni bir sohbet başlatın"),
        "{why}"
    );
}

#[test]
fn a_model_with_a_shorter_context_than_the_app_needs_is_told_apart() {
    let (_mock, state, agent) = server(4_096, 8_192, Vec::new());
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        why.contains("8.192 token; KentOS'a en az 16.384 gerekir")
            && why.contains("Bağlamı daha uzun bir model seçin."),
        "{why}"
    );
    assert_eq!(opened(&state), [4_096, 8_192]);
    // A model that is not there: the server's word, before any work.
    let absent = AgentProfile {
        model: "yok:1b".into(),
        ..agent
    };
    let mut turn = start_turn(&absent, None, long(), tools(), "Merhaba".into());
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::BadRequest);
    assert!(why.contains("bulamadı (404)"), "{why}");
}

#[test]
fn an_answer_that_fills_the_context_is_asked_again_with_a_longer_one() {
    let thinks = || {
        vec![
            line(json!({"role": "assistant", "content": "", "thinking": "Uzun uzun… "})),
            end("length"),
        ]
    };
    let (_mock, state, agent) = server(4_096, 262_144, vec![thinks(), says("Merhaba.")]);
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    let events = run(&mut turn, no_tools);
    finished(&events);
    assert_eq!(
        (texts(&events), reasoning(&events)),
        ("Merhaba.".into(), "Uzun uzun… ".into())
    );
    assert_eq!(opened(&state), [4_096, 16_384, 32_768]);
    // Some of the answer was read: said, and the next try has the longer one.
    let speaks = vec![
        line(json!({"role": "assistant", "content": "Mer"})),
        end("length"),
    ];
    let (_mock, state, agent) = server(4_096, 262_144, vec![speaks, says("Merhaba.")]);
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        why.contains("16.384 token") && why.contains("Yeniden deneyin"),
        "{why}"
    );
    let mut turn = start_turn(&agent, None, turn.conversation(), tools(), String::new());
    finished(&run(&mut turn, no_tools));
    assert_eq!(opened(&state), [4_096, 16_384, 32_768]);
    // Not even the longest was enough.
    state.lock().unwrap().answers.push(thinks());
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(why.contains("32.768 token) doldu"), "{why}");
}

#[test]
fn an_answer_that_breaks_off_is_a_failure() {
    let (_mock, state, agent) = server(32_768, 262_144, Vec::new());
    let begun = || line(json!({"role": "assistant", "content": "Yar"}));
    for (lines, said) in [
        (vec![begun()], "yarıda kesildi"),
        (
            vec![
                begun(),
                json!({"error": "llama runner process has terminated"}),
            ],
            "llama runner process",
        ),
    ] {
        state.lock().unwrap().answers.push(lines);
        let mut turn = start_turn(
            &agent,
            None,
            Conversation::default(),
            Vec::new(),
            "Merhaba".into(),
        );
        let (kind, why, _) = failed(&run(&mut turn, no_tools));
        assert_eq!(kind, FailureKind::Stream);
        assert!(why.contains(said), "{why}");
    }
}

#[test]
fn a_model_that_calls_no_tools_is_told_apart() {
    let (_mock, state, agent) = server(4_096, 262_144, Vec::new());
    state.lock().unwrap().takes_tools = false;
    let mut turn = start_turn(&agent, None, long(), tools(), "Katmanları say.".into());
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::BadRequest);
    assert!(why.contains("araç çağıramıyor"), "{why}");
}

#[test]
fn a_call_the_server_could_not_read_is_asked_for_again() {
    // The server reads the call its model wrote: one it cannot ends the answer with an error.
    let unread = |before: Vec<Value>| {
        let mut lines = before;
        lines.push(
            json!({"error": "failed to parse JSON: invalid character '}' after top-level value"}),
        );
        lines
    };
    let begun = || line(json!({"role": "assistant", "content": "Arıyorum."}));
    let (mock, state, agent) = server(
        32_768,
        262_144,
        vec![
            unread(vec![begun()]),
            unread(Vec::new()),
            calls_tool("catalog__search", json!({"query": "duvar"})),
            says("Buldum."),
        ],
    );
    let ask = || {
        let begun = Conversation::default();
        let mut turn = start_turn(&agent, None, begun, tools(), "Duvar komutu?".into());
        let called = std::cell::Cell::new(0);
        let events = run(&mut turn, |_, _| {
            called.set(called.get() + 1);
            Ok(json!({"commands": ["cad.wall.add"]}))
        });
        (events, called.get())
    };
    let (events, called) = ask();
    assert_eq!(
        (texts(&events).as_str(), called),
        ("Arıyorum.\n\nBuldum.", 1)
    );
    finished(&events);
    let sent = asked(&mock);
    assert_eq!(sent.len(), 4);
    assert!(sent[0] == sent[1] && sent[1] == sent[2], "the same request");
    // One that never closed its call: the server leaves it out and says nothing of it.
    let empty = || {
        let thought = json!({"role": "assistant", "content": "", "thinking": "Ararım."});
        vec![line(thought), end("stop")]
    };
    state.lock().unwrap().answers = vec![empty(), says("Buldum.")];
    let (events, _) = ask();
    assert_eq!(texts(&events), "Buldum.");
    assert_eq!(finished(&events).messages.len(), 2, "one answer is kept");
    // A model that cannot write it is not asked for ever.
    for answers in [
        (0..4).map(|_| unread(vec![begun()])).collect(),
        (0..4).map(|_| empty()).collect::<Vec<_>>(),
    ] {
        let before = asked(&mock).len();
        state.lock().unwrap().answers = answers;
        let (kind, why, _) = failed(&ask().0);
        assert_eq!(kind, FailureKind::BadRequest);
        assert!(why.contains("3 kez okunabilen"), "{why}");
        assert_eq!(asked(&mock).len() - before, 3);
    }
}

#[test]
fn how_long_the_model_thinks_is_the_agents_choice() {
    for (effort, sent) in [
        (None, None),
        (Some(Effort::Low), Some(json!(false))),
        (Some(Effort::Medium), Some(json!("medium"))),
        (Some(Effort::High), Some(json!("high"))),
    ] {
        let (mock, state, mut agent) = server(32_768, 262_144, vec![says("Merhaba.")]);
        agent.effort = effort;
        assert!(agent.takes_effort());
        let ask = || {
            let begun = Conversation::default();
            let mut turn = start_turn(&agent, None, begun, tools(), "Merhaba".into());
            run(&mut turn, no_tools)
        };
        finished(&ask());
        assert_eq!(asked(&mock)[0].get("think"), sent.as_ref(), "{effort:?}");
        // A model that does not think is told apart; the shortest goes with every model.
        state.lock().unwrap().thinks = false;
        state.lock().unwrap().answers.push(says("Merhaba."));
        let events = ask();
        if sent.is_some_and(|s| s != json!(false)) {
            let (kind, why, _) = failed(&events);
            assert_eq!(kind, FailureKind::BadRequest);
            assert!(why.contains("“Kendi ayarı”"), "{why}");
        } else {
            finished(&events);
        }
    }
}

#[test]
fn an_old_server_and_a_model_kept_elsewhere_are_asked_what_they_take() {
    // It does not say how long the model is open: asked for what the app needs.
    let (mock, state, agent) = server(4_096, 262_144, vec![says("Merhaba.")]);
    state.lock().unwrap().says_length = false;
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    finished(&run(&mut turn, no_tools));
    assert_eq!(asked(&mock)[0]["options"]["num_ctx"], 16_384);
    // A model of its makers' service is never open here, and has all it takes there.
    let (mock, state, agent) = server(131_072, 262_144, vec![says("Merhaba.")]);
    state.lock().unwrap().kept = false;
    let mut turn = start_turn(&agent, None, long(), tools(), "Merhaba".into());
    finished(&run(&mut turn, no_tools));
    assert!(asked(&mock)[0].get("options").is_none());
}

#[test]
fn what_the_server_leaves_in_the_text_is_told_apart_here_too() {
    let (mock, _, agent) = server(
        32_768,
        262_144,
        vec![
            vec![
                line(
                    json!({"role": "assistant", "content": "<think>Bakayım.</think>\n\n<tool_call>\n{\"name\": \"catalog__se"}),
                ),
                line(
                    json!({"role": "assistant", "content": "arch\", \"arguments\": {\"query\": \"kapı\"}}\n</tool_call>"}),
                ),
                end("stop"),
            ],
            says("Buldum."),
        ],
    );
    let mut turn = start_turn(
        &agent,
        None,
        Conversation::new("CAD"),
        tools(),
        "Kapı?".into(),
    );
    let events = run(&mut turn, |name, input| {
        assert_eq!((name, input), ("catalog.search", &json!({"query": "kapı"})));
        Ok(json!({"commands": []}))
    });
    assert_eq!(
        (texts(&events), reasoning(&events)),
        ("Buldum.".into(), "Bakayım.".into())
    );
    assert_eq!(
        asked(&mock)[1]["messages"][2]["tool_calls"][0]["function"]["arguments"],
        json!({"query": "kapı"})
    );
}

#[test]
fn another_providers_turn_goes_to_the_server_in_its_own_shape() {
    use kentos_agent::{Message, Part, ToolCall, ToolResult};
    let call = ToolCall {
        id: "toolu_1".into(),
        name: "cad.run".into(),
        input: json!({"command": "cad.layers.list"}),
    };
    let mut earlier = Conversation::new("CAD");
    earlier.push_user("Katmanları say.");
    earlier.messages.push(Message::assistant(vec![
        Part::Text("Sayıyorum.".into()),
        Part::ToolCall(call.clone()),
    ]));
    earlier
        .messages
        .push(Message::tool_results(vec![ToolResult::from_answer(
            &call,
            Ok(json!({"count": 3})),
        )]));
    let (mock, _, agent) = server(32_768, 262_144, vec![says("Üç.")]);
    let mut turn = start_turn(&agent, None, earlier, tools(), "Kaç?".into());
    finished(&run(&mut turn, no_tools));
    let sent = &asked(&mock)[0]["messages"];
    assert_eq!(sent[2]["content"], "Sayıyorum.");
    assert_eq!(
        sent[2]["tool_calls"][0]["function"],
        json!({"name": "cad__run", "arguments": {"command": "cad.layers.list"}})
    );
    assert_eq!(
        (&sent[3]["role"], &sent[3]["tool_name"], &sent[3]["content"]),
        (&json!("tool"), &json!("cad__run"), &json!("{\"count\":3}"))
    );
}

#[test]
fn an_address_is_taken_with_or_without_its_version() {
    for version in ["", "/v1", "/v1/"] {
        let (mock, _, agent) = server(32_768, 262_144, vec![says("Merhaba.")]);
        let agent = AgentProfile {
            base_url: Some(format!("{}{version}", mock.base)),
            ..agent
        };
        assert_eq!(
            block_on(list_models(&agent, None)).unwrap(),
            [MODEL, "gemma4:latest"],
            "{version}"
        );
        let mut turn = start_turn(
            &agent,
            None,
            Conversation::default(),
            tools(),
            "Merhaba".into(),
        );
        finished(&run(&mut turn, no_tools));
        assert!(
            mock.requests()
                .iter()
                .all(|r| r.header("authorization").is_none()),
            "no key, no header"
        );
    }
}

#[test]
fn the_settings_trial_opens_the_model_and_wants_a_call() {
    let trial = |agent: &AgentProfile| {
        block_on(try_out(
            agent,
            None,
            "Çizimi araçlarla oku. ".repeat(900),
            tools(),
            "catalog.search",
        ))
    };
    let (mock, _, agent) = server(
        4_096,
        262_144,
        vec![
            calls_tool("catalog__search", json!({"query": "deneme"})),
            says("Merhaba!"),
        ],
    );
    let said = trial(&agent).unwrap();
    assert!(
        said.contains("istenen aracı çağırdı") && said.contains("16.384 token"),
        "{said}"
    );
    assert_eq!(asked(&mock)[0]["tools"].as_array().unwrap().len(), 2);
    let why = trial(&agent).unwrap_err().message;
    assert!(why.contains("aracı çağırmadı"), "{why}");
}

#[test]
fn stopping_it_mid_answer_stops_the_turn() {
    let mock = Mock::answering(|asked| match asked.path.as_str() {
        "/api/ps" => Reply::json(
            200,
            &[],
            json!({"models": [{"name": MODEL, "model": MODEL, "context_length": 32_768}]}),
        ),
        _ => Reply {
            headers: vec![("content-type".into(), "application/x-ndjson".into())],
            ..Reply::hang(vec![format!(
                "{}\n",
                line(json!({"role": "assistant", "content": "Başlıyorum"}))
            )])
        },
    });
    let agent = profile(ProviderKind::Ollama, MODEL, mock.base.clone());
    cancel_after_first_text(start_turn(
        &agent,
        None,
        Conversation::default(),
        tools(),
        "Merhaba".into(),
    ));
}
