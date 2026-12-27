//! The tools of extension writing, offered once they are wanted (docs/adr/yapay-zeka-mcp.md, 9523 §1).

use kentos_headless::agent_tools::AUTHORING;
use kentos_ui::widget::ai::ToolPhase;
use serde_json::{Value, json};

use super::authoring::OPENS;
use super::tests::{Provider, calls, chatting, says, send};
use super::{Event, msg};
use crate::files_testing::drive;

fn wire(tool: &str) -> String {
    tool.replace('.', "__")
}

/// The names of the tools the `n`th request offered.
fn offered(provider: &Provider, n: usize) -> Vec<String> {
    provider.bodies()[n]["tools"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["function"]["name"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_chat_begins_without_the_tools_of_extension_writing_and_opens_them_when_called() {
    let provider = Provider::start(|n, _: &Value| match n {
        0 => calls("c1", &wire(OPENS), &json!({})),
        _ => says("Tamam."),
    });
    let mut app = chatting(&provider);
    let (message, task) = send(&mut app, "Kapıları sayan bir eklenti yaz.");
    drive(&mut app, task);
    let first = offered(&provider, 0);
    assert!(first.contains(&wire(OPENS)), "{first:?}");
    assert!(
        AUTHORING.iter().all(|t| !first.contains(&wire(t))),
        "{first:?}"
    );
    // The turn has them from its next request on (the workshop's need an extension folder, which this app has not).
    let next = offered(&provider, 1);
    let reads = [
        "extension.sdk",
        "extension.blueprint",
        "extension.verify",
        "extension.report",
    ];
    assert!(reads.iter().all(|t| next.contains(&wire(t))), "{next:?}");
    assert!(!next.contains(&wire(OPENS)), "{next:?}");
    let told = provider.bodies()[1]["messages"]
        .as_array()
        .and_then(|m| m.iter().rev().find(|m| m["role"] == "tool").cloned())
        .and_then(|m| m["content"].as_str().map(str::to_owned))
        .expect("the call's answer");
    assert!(told.contains("extension.blueprint ile"), "{told}");
    let shown = app.assistant.chat.message(message).expect("the answer");
    assert_eq!(shown.tools[0].name, super::authoring::TITLE);
    assert_eq!(shown.tools[0].phase, ToolPhase::Complete);
    // The chat keeps them; a new one begins without.
    let (_, task) = send(&mut app, "Devam et.");
    drive(&mut app, task);
    assert!(offered(&provider, 2).contains(&wire("extension.sdk")));
    let task = app.update(msg(Event::New));
    drive(&mut app, task);
    let (_, task) = send(&mut app, "Merhaba.");
    drive(&mut app, task);
    assert_eq!(offered(&provider, 3), first);
}

/// What a chat's first request says before the user's word: a small model's context has to hold it with the work
/// (docs/adr/yapay-zeka-mcp.md, 9523 §1). Grown over this, something is said that few chats want.
#[test]
fn the_first_request_stays_small() {
    let provider = Provider::start(|_, _: &Value| says("Merhaba."));
    let mut app = chatting(&provider);
    let (_, task) = send(&mut app, "Merhaba.");
    drive(&mut app, task);
    let size = provider.bodies()[0].to_string().len();
    assert!(size < 27_000, "{size} bytes");
}
