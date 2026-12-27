//! An agent on one's own server that speaks Chat Completions (docs/adr/yapay-zeka-mcp.md, 9523; Ollama's own chat is in
//! `ollama.rs`): a context too short for the app's request, a model that writes its thinking and its calls in words or an
//! input that is not JSON, tools opened in the middle of a turn, and the settings window's trial.

use kentos_agent::{Conversation, Event, FailureKind, ProviderKind, ToolSpec, start_turn, try_out};
use serde_json::{Value, json};

use super::mock::{Mock, Reply};
use super::*;

fn chunk(delta: Value, finish: Option<&str>) -> Value {
    json!({"choices": [{"index": 0, "delta": delta, "finish_reason": finish}]})
}

/// An answer's chunks and the tokens the server says it read.
fn answer(deltas: &[Value], finish: &str, read: u64) -> Reply {
    let mut chunks: Vec<Value> = deltas.iter().map(|d| chunk(d.clone(), None)).collect();
    chunks.push(chunk(json!({}), Some(finish)));
    chunks.push(json!({"choices": [], "usage": {"prompt_tokens": read, "completion_tokens": 12}}));
    Reply::stream(data(&chunks, true))
}

/// An answer that calls one tool.
fn asks_for(name: &str, arguments: &str, read: u64) -> Reply {
    answer(
        &[
            json!({"tool_calls": [{"index": 0, "id": "c1", "function": {"name": name, "arguments": arguments}}]}),
        ],
        "tool_calls",
        read,
    )
}

/// The server's list of models: `length` tokens for the model of these tests.
fn listed(length: u64) -> Reply {
    Reply::json(
        200,
        &[],
        json!({"object": "list", "data": [{"id": "qwen3.8:8b", "max_model_len": length}]}),
    )
}

fn compatible(mock: &Mock) -> kentos_agent::AgentProfile {
    profile(
        ProviderKind::OpenAiCompatible,
        "qwen3.8:8b",
        format!("{}/v1", mock.base),
    )
}

/// The app's first request is long: its instructions alone, here.
fn long() -> Conversation {
    Conversation::new("Çizimi araçlarla oku, komutlarla yaz. ".repeat(600))
}

#[test]
fn an_answer_to_a_request_the_server_cut_is_refused_with_what_to_do() {
    // 22 800 characters and the tools; the server opened the model with 4096 tokens and read as many.
    let mock = Mock::start(vec![
        answer(&[json!({"content": "Merhaba!"})], "stop", 4096),
        listed(4096),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        long(),
        tools(),
        "Katmanları say.".into(),
    );
    let (kind, message, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        message.contains("4.096 token") && message.contains("--max-model-len 16384"),
        "{message}"
    );
    assert_eq!(mock.requests()[1].path, "/v1/models");
    // An Ollama entered as such a server keeps half of the context of a prompt it cuts, and says the length elsewhere.
    let mock = Mock::start(vec![
        answer(&[json!({"content": "Merhaba!"})], "stop", 4_098),
        Reply::json(200, &[], json!({"data": [{"id": "qwen3.8:8b"}]})),
        Reply::json(
            200,
            &[],
            json!({"models": [{"name": "qwen3.8:8b", "context_length": 8_192}]}),
        ),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        long(),
        tools(),
        "Katmanları say.".into(),
    );
    let (kind, message, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        message.contains("8.192 token") && message.contains("Ollama'yı sağlayıcı listesinden"),
        "{message}"
    );
    assert_eq!(mock.requests()[2].path, "/api/ps");
    // Opened long enough, the same count of a shorter request is no cut; the length is asked once in a turn.
    let mock = Mock::start(vec![
        asks_for("catalog__search", "{\"query\": \"duvar\"}", 9_000),
        listed(16_384),
        answer(&[json!({"content": "Buldum."})], "stop", 9_100),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        long(),
        tools(),
        "Duvar komutu?".into(),
    );
    let events = run(&mut turn, |_, _| Ok(json!({"commands": []})));
    assert!(
        matches!(events.last(), Some(Event::Finished { .. })),
        "{events:?}"
    );
    assert_eq!(mock.requests().len(), 3);
    // A conversation that filled the context is told so, not that the server was set up wrong.
    let mock = Mock::start(vec![
        asks_for("catalog__search", "{\"query\": \"duvar\"}", 9_000),
        listed(16_384),
        answer(&[json!({"content": "Buldum."})], "stop", 16_384),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        long(),
        tools(),
        "Duvar komutu?".into(),
    );
    let (kind, message, _) = failed(&run(&mut turn, |_, _| Ok(json!({"commands": []}))));
    assert_eq!(kind, FailureKind::Context);
    assert!(
        message.contains("doldu") && message.contains("Yeni bir sohbet"),
        "{message}"
    );
}

#[test]
fn a_server_that_refuses_a_long_request_or_the_tools_is_read() {
    for (status, said) in [
        (
            400,
            json!({"error": {"code": 400, "type": "exceed_context_size_error",
            "message": "request (9120 tokens) exceeds the available context size (4096 tokens), try increasing it"}}),
        ),
        (
            400,
            json!({"object": "error", "type": "BadRequestError", "message":
            "This model's maximum context length is 4096 tokens. However, your request has 9120 input tokens."}),
        ),
    ] {
        let mock = Mock::start(vec![Reply::json(status, &[], said)]);
        let a = profile(
            ProviderKind::OpenAiCompatible,
            "Qwen/Qwen3.8-14B",
            format!("{}/v1", mock.base),
        );
        let mut turn = start_turn(&a, None, long(), tools(), "Katmanları say.".into());
        let (kind, message, _) = failed(&run(&mut turn, no_tools));
        assert_eq!(kind, FailureKind::Context);
        assert!(message.contains("--max-model-len 16384"), "{message}");
    }
    let said =
        "\"auto\" tool choice requires --enable-auto-tool-choice and --tool-call-parser to be set";
    let mock = Mock::start(vec![Reply::json(
        400,
        &[],
        json!({"error": {"message": said}}),
    )]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        long(),
        tools(),
        "Katmanları say.".into(),
    );
    let (kind, message, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::BadRequest);
    assert!(message.contains("araç çağıramıyor"), "{message}");
}

#[test]
fn thinking_and_a_call_left_in_the_text_are_thinking_and_a_call() {
    let mock = Mock::start(vec![
        answer(
            &[
                json!({"content": "<thi"}),
                json!({"content": "nk>Önce ararım.</think>\n\nArıyorum.\n<tool_"}),
                json!({"content": "call>\n{\"name\": \"catalog__search\", \"arguments\": {\"query\": \"duvar\"}}\n</tool_call>"}),
            ],
            "stop",
            300,
        ),
        answer(&[json!({"content": "Buldum."})], "stop", 400),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        Conversation::new("CAD"),
        tools(),
        "Duvar?".into(),
    );
    let events = run(&mut turn, |name, input| {
        assert_eq!(
            (name, input),
            ("catalog.search", &json!({"query": "duvar"}))
        );
        Ok(json!({"commands": ["cad.wall.add"]}))
    });
    assert_eq!(texts(&events), "Arıyorum.\nBuldum.");
    assert_eq!(reasoning(&events), "Önce ararım.");
    // The next request holds the call as a call, with its result.
    let sent = mock.requests()[1].json();
    let messages = sent["messages"].as_array().unwrap();
    assert_eq!(messages[2]["content"], "Arıyorum.\n");
    assert_eq!(
        messages[2]["tool_calls"][0]["function"]["name"],
        "catalog__search"
    );
    assert_eq!(
        messages[3]["tool_call_id"],
        messages[2]["tool_calls"][0]["id"]
    );
}

#[test]
fn an_input_that_is_not_json_is_told_the_model_a_few_times() {
    let broken = "{\"query\": \"duvar\", ";
    let mock = Mock::start(vec![
        asks_for("catalog__search", broken, 300),
        // One bracket too many is passed over.
        asks_for("catalog__search", "{\"query\": \"duvar\"}}", 400),
        answer(&[json!({"content": "Buldum."})], "stop", 500),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        Conversation::new("CAD"),
        tools(),
        "Duvar?".into(),
    );
    let events = run(&mut turn, |_, input| {
        assert_eq!(
            input,
            &json!({"query": "duvar"}),
            "only the call that reads reaches the desktop"
        );
        Ok(json!({"commands": []}))
    });
    assert!(
        matches!(events.last(), Some(Event::Finished { .. })),
        "{events:?}"
    );
    let sent = mock.requests()[1].json();
    let messages = sent["messages"].as_array().unwrap();
    assert_eq!(messages[2]["tool_calls"][0]["function"]["arguments"], "{}");
    assert!(
        messages[3]["content"]
            .as_str()
            .unwrap()
            .contains("geçerli JSON değil"),
        "{}",
        messages[3]
    );
    // A model that cannot write it is not asked for ever.
    let mock = Mock::start(
        (0..3)
            .map(|_| asks_for("catalog__search", broken, 300))
            .collect(),
    );
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        Conversation::new("CAD"),
        tools(),
        "Duvar?".into(),
    );
    let (kind, message, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::BadRequest);
    assert!(
        message.contains("3 kez okunabilen") && message.contains("daha güçlü bir model"),
        "{message}"
    );
}

#[test]
fn tools_opened_by_a_call_are_offered_from_the_next_request_on() {
    let mock = Mock::start(vec![
        asks_for("catalog__search", "{\"query\": \"eklenti\"}", 300),
        asks_for("extension__sdk", "{}", 400),
        answer(&[json!({"content": "Okudum."})], "stop", 500),
    ]);
    let mut turn = start_turn(
        &compatible(&mock),
        None,
        Conversation::new("CAD"),
        tools(),
        "Eklenti yaz.".into(),
    );
    let until = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let mut called = Vec::new();
    loop {
        match next(&mut turn, until) {
            Event::ToolCall { id, name, .. } => {
                if name == "catalog.search" {
                    let mut more = tools();
                    more.push(ToolSpec::new(
                        "extension.sdk",
                        "Eklenti SDK'sı",
                        json!({"type": "object"}),
                    ));
                    turn.offer(more);
                }
                called.push(name);
                turn.answer(&id, Ok(json!({"ok": true})));
            }
            Event::Finished { .. } => break,
            Event::Failed { message, .. } => panic!("{message}"),
            _ => {}
        }
    }
    assert_eq!(called, ["catalog.search", "extension.sdk"]);
    let offered = |at: usize| {
        mock.requests()[at].json()["tools"]
            .as_array()
            .unwrap()
            .len()
    };
    assert_eq!((offered(0), offered(1), offered(2)), (2, 3, 3));
}

#[test]
fn the_settings_trial_asks_the_apps_whole_request_of_ones_own_server() {
    let ask = |mock: &Mock| {
        block_on(try_out(
            &compatible(mock),
            None,
            "Çizimi araçlarla oku. ".repeat(900),
            tools(),
            "catalog.search",
        ))
    };
    let mock = Mock::start(vec![
        asks_for("catalog__search", "{\"query\": \"deneme\"}", 8_000),
        listed(32_768),
    ]);
    let said = ask(&mock).unwrap();
    assert!(
        said.contains("aracı çağırdı") && said.contains("32.768"),
        "{said}"
    );
    let sent = mock.requests()[0].json();
    assert_eq!(sent["tools"].as_array().unwrap().len(), 2);
    assert!(
        sent["messages"][1]["content"]
            .as_str()
            .unwrap()
            .contains("catalog__search")
    );
    // It answers in words: said, with what to choose.
    let mock = Mock::start(vec![
        answer(
            &[json!({"content": "Merhaba, nasıl yardımcı olabilirim?"})],
            "stop",
            8_000,
        ),
        listed(32_768),
    ]);
    let f = ask(&mock).unwrap_err();
    assert!(f.message.contains("aracı çağırmadı"), "{}", f.message);
    // The context is too short.
    let mock = Mock::start(vec![
        asks_for("catalog__search", "{\"query\": \"deneme\"}", 4_096),
        listed(4_096),
    ]);
    assert_eq!(ask(&mock).unwrap_err().kind, FailureKind::Context);
}
