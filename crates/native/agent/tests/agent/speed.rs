//! What makes a turn fast and what the model sees (docs/adr/9520 §3, §5): the prompt cache asked for and counted, a
//! call's input told as it is written, the thinking's length in each provider's own words, a tool's picture where the
//! provider takes one, a refusal said.

use kentos_agent::{Conversation, Effort, Event, FailureKind, ProviderKind, start_turn};
use serde_json::json;

use super::mock::{Mock, Reply};
use super::*;

/// The bodies of a turn that asks for a picture once: `call` the model's call of `scene.picture`, `words` its answer.
fn with_picture(
    kind: ProviderKind,
    model: &str,
    call: Vec<String>,
    words: Vec<String>,
) -> Vec<Value> {
    let mock = Mock::start(vec![Reply::stream(call), Reply::stream(words)]);
    let mut agent = profile(kind, model, format!("{}/v1", mock.base));
    agent.effort = Some(Effort::Medium);
    let mut turn = start_turn(
        &agent,
        Some(KEY.into()),
        Conversation::new("CAD"),
        tools(),
        "Çizdiğine bak.".into(),
    );
    let events = run(&mut turn, |_, _| {
        Ok(json!({"image": {"mimeType": "image/png", "data": "iVBORw0="}, "width": 8}))
    });
    finished(&events);
    mock.requests().iter().map(|r| r.json()).collect()
}

#[test]
fn anthropic_caches_the_conversation_thinks_as_asked_and_sees_the_picture() {
    let bodies = with_picture(
        ProviderKind::Anthropic,
        "claude-opus-5-6",
        super::anthropic::tool_call_answer(),
        super::anthropic::text_answer(&["Kapı yerinde."]),
    );
    let ephemeral = json!({"type": "ephemeral"});
    for b in &bodies {
        assert_eq!(
            b["cache_control"], ephemeral,
            "the end moves with the conversation"
        );
        assert_eq!(b["system"][0]["cache_control"], ephemeral);
        assert_eq!(
            b["thinking"],
            json!({"type": "adaptive", "display": "summarized"})
        );
        assert_eq!(b["output_config"], json!({"effort": "medium"}));
        assert_eq!(b["max_tokens"], 64_000);
        // Not the provider's own address: a server between may refuse a field it does not know.
        assert!(b["tools"][0].get("eager_input_streaming").is_none());
    }
    // What was sent is a prefix of what is sent next: the cache is read, not written again.
    assert_eq!(bodies[0]["system"], bodies[1]["system"]);
    assert_eq!(bodies[0]["tools"], bodies[1]["tools"]);
    assert_eq!(bodies[0]["messages"][0], bodies[1]["messages"][0]);
    let result = &bodies[1]["messages"][2]["content"][0]["content"];
    assert_eq!(result[0], json!({"type": "text", "text": "{\"width\":8}"}));
    assert_eq!(
        result[1]["source"],
        json!({"type": "base64", "media_type": "image/png", "data": "iVBORw0="})
    );
}

#[test]
fn an_older_model_is_sent_no_thinking_it_would_refuse() {
    for model in [
        "claude-haiku-4-5",
        "claude-sonnet-4-5-20250929",
        "baska-model",
    ] {
        let mock = Mock::start(vec![Reply::stream(super::anthropic::text_answer(&[
            "Tamam.",
        ]))]);
        let mut agent = profile(ProviderKind::Anthropic, model, format!("{}/v1", mock.base));
        agent.effort = Some(Effort::High);
        assert!(!agent.takes_effort(), "{model}");
        let mut turn = start_turn(
            &agent,
            Some(KEY.into()),
            Conversation::new("CAD"),
            tools(),
            "Merhaba".into(),
        );
        finished(&run(&mut turn, no_tools));
        let body = mock.requests()[0].json();
        assert!(
            body.get("thinking").is_none() && body.get("output_config").is_none(),
            "{model}"
        );
    }
}

#[test]
fn the_responses_api_gets_a_cache_key_an_effort_and_the_picture_where_it_is_documented() {
    for (kind, model, sees) in [
        (ProviderKind::OpenAi, "gpt-6-luna", true),
        (ProviderKind::Xai, "grok-4.7", false),
    ] {
        let bodies = with_picture(
            kind,
            model,
            super::responses::tool_call_answer(),
            super::responses::text_answer(&["Kapı yerinde."]),
        );
        assert!(
            bodies[0]["prompt_cache_key"]
                .as_str()
                .is_some_and(|k| k.starts_with("kentos-"))
        );
        assert_eq!(bodies[0]["prompt_cache_key"], bodies[1]["prompt_cache_key"]);
        assert_eq!(bodies[0]["reasoning"], json!({"effort": "medium"}));
        let input = bodies[1]["input"].as_array().unwrap();
        let output = &input
            .iter()
            .find(|i| i["type"] == "function_call_output")
            .unwrap()["output"];
        if sees {
            assert_eq!(
                output[0],
                json!({"type": "input_text", "text": "{\"width\":8}"})
            );
            assert_eq!(
                output[1],
                json!({"type": "input_image", "image_url": "data:image/png;base64,iVBORw0="})
            );
        } else {
            assert_eq!(*output, json!("{\"width\":8}"));
        }
    }
}

#[test]
fn each_provider_reads_the_effort_in_its_own_words() {
    for (kind, model, field, said) in [
        (
            ProviderKind::DeepSeek,
            "deepseek-v4-pro",
            "/reasoning_effort",
            Some("high"),
        ),
        (
            ProviderKind::Kimi,
            "kimi-k3",
            "/reasoning_effort",
            Some("high"),
        ),
        (
            ProviderKind::Glm,
            "glm-5.3",
            "/reasoning_effort",
            Some("high"),
        ),
        (
            ProviderKind::Mistral,
            "mistral-large-4",
            "/reasoning_effort",
            Some("medium"),
        ),
        (
            ProviderKind::OpenRouter,
            "a/b",
            "/reasoning/effort",
            Some("medium"),
        ),
        (ProviderKind::Qwen, "qwen4-max", "/reasoning_effort", None),
        (ProviderKind::LmStudio, "qwen3", "/reasoning_effort", None),
    ] {
        let mock = Mock::start(vec![Reply::stream(super::chat::text_answer("Tamam."))]);
        let mut agent = profile(kind, model, format!("{}/v1", mock.base));
        agent.effort = Some(Effort::Medium);
        let mut turn = start_turn(
            &agent,
            Some(KEY.into()),
            Conversation::new("CAD"),
            tools(),
            "Merhaba".into(),
        );
        finished(&run(&mut turn, no_tools));
        let body = mock.requests()[0].json();
        assert_eq!(
            body.pointer(field).and_then(Value::as_str),
            said,
            "{kind:?}"
        );
        assert_eq!(
            body.get("prompt_cache_key").is_some(),
            kind == ProviderKind::Mistral,
            "{kind:?}"
        );
    }
}

#[test]
fn a_calls_input_is_told_as_it_is_written_and_the_cached_tokens_are_counted() {
    let mut call = super::anthropic::tool_call_answer();
    call[0] = call[0].replace(
        "\"input_tokens\":25",
        "\"input_tokens\":25,\"cache_read_input_tokens\":9000,\"cache_creation_input_tokens\":100",
    );
    assert!(call[0].contains("cache_read"), "{}", call[0]);
    let mock = Mock::start(vec![
        Reply::stream(call),
        Reply::stream(super::anthropic::text_answer(&["Tamam."])),
    ]);
    let agent = profile(
        ProviderKind::Anthropic,
        "claude-opus-5-6",
        format!("{}/v1", mock.base),
    );
    let mut turn = start_turn(
        &agent,
        Some(KEY.into()),
        Conversation::new("CAD"),
        tools(),
        "Çiz".into(),
    );
    let events = run(&mut turn, |_, _| Ok(json!({})));
    let written: String = events
        .iter()
        .filter_map(|e| match e {
            Event::Drafting { name, piece } => {
                assert_eq!(name, "cad.run", "the app's name");
                Some(piece.as_str())
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        serde_json::from_str::<Value>(&written).unwrap()["command"],
        "cad.lines.create"
    );
    assert!(events.iter().any(|e| matches!(
        e,
        Event::Usage {
            input_tokens: 9_125,
            cached_tokens: 9_000,
            ..
        }
    )));
}

#[test]
fn a_refused_request_says_so() {
    let mut said = super::anthropic::text_answer(&[]);
    for piece in &mut said {
        *piece = piece.replace("end_turn", "refusal");
    }
    let mock = Mock::start(vec![Reply::stream(said)]);
    let agent = profile(
        ProviderKind::Anthropic,
        "claude-opus-5-6",
        format!("{}/v1", mock.base),
    );
    let mut turn = start_turn(
        &agent,
        Some(KEY.into()),
        Conversation::new("CAD"),
        tools(),
        "…".into(),
    );
    let (kind, why, _) = failed(&run(&mut turn, no_tools));
    assert_eq!(kind, FailureKind::BadRequest);
    assert!(why.contains("güvenlik"), "{why}");
}
