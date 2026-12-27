//! The context a server opened its model with (docs/adr/yapay-zeka-mcp.md, 9523 §2). One's own server, as it is
//! installed, may open a model with a context shorter than the app's first request (Ollama: 4096 tokens under 24 GB of
//! video memory) and drop what does not fit without a word; the model then answers without its instructions or its
//! tools. [`hear`] sends a request so that this does not happen: an Ollama is asked for the context the request needs
//! ([`opened`]); another server's answer is refused when the request was not read whole, by the server's own word for the
//! length or by its count of what it read.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use reqwest::Url;
use serde_json::Value;

use crate::conversation::Role;
use crate::failure::{Failure, FailureKind};
use crate::http::{self, Endpoint};
use crate::providers::ProviderKind;
use crate::run::MOST_BROKEN;
use crate::wire::{self, Call, Live, Reply, Request, Stop, ollama};

/// The shortest context the app's work goes in: its first request, a few tools' results and the answer.
pub(crate) const LEAST: u64 = 16_384;

/// The context asked for when a conversation outgrows [`LEAST`]: a middling model still goes into a card of 12 to 16 GB
/// with it. A server that opens the model with a longer one by itself is asked for that.
const LONG: u64 = 32_768;

/// The tokens left for the answer and its thinking.
const ANSWER: u64 = 3_072;

/// The characters a token carries at the very most in the app's requests (Turkish words and JSON come to two or three).
const MOST_IN_A_TOKEN: u64 = 5;

/// A request of so few characters goes into any context a server opens: nothing is asked for it.
const SHORT: u64 = 8_000;

/// How long a server is waited for when asked what it opened the model with; it answers without the model.
const PATIENCE: Duration = Duration::from_secs(3);

/// How long an Ollama is waited for to open the model.
const OPENING: Duration = Duration::from_secs(600);

/// What a turn knows of its server's context.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Context {
    /// The server was asked, once, after the turn's first answer (the model is loaded by then).
    asked: bool,
    /// The tokens the model was opened with, where the server says it.
    pub length: Option<u64>,
    /// The characters and the tokens of the request that came to the most tokens a character, by the server's count.
    counted: Option<(u64, u64)>,
}

impl Context {
    /// The tokens a request of `told` characters comes to: as the server counted before, two to five characters until
    /// then.
    fn tokens(&self, told: u64) -> u64 {
        let (chars, tokens) = self.counted.unwrap_or((5, 2));
        told.saturating_mul(tokens) / chars.max(1)
    }

    fn count(&mut self, told: u64, reply: &Reply) {
        let Some(read) = reply.usage.map(|t| t.input).filter(|n| *n >= 1_000) else {
            return;
        };
        if self
            .counted
            .is_none_or(|(chars, tokens)| read * chars > tokens * told)
        {
            self.counted = Some((told, read));
        }
    }
}

/// Sends `call` and hears its answer; refused when one's own server did not read all of it.
pub(crate) async fn hear(
    endpoint: &Endpoint,
    call: &Call<'_>,
    context: &mut Context,
    live: &mut (dyn FnMut(Live) + Send),
) -> Result<Reply, Failure> {
    let request = wire::request(call);
    let told = request.body.chars().count() as u64;
    // Its makers' own service opens its models with all they take.
    if call.profile.kind == ProviderKind::Ollama && endpoint.host != "ollama.com" {
        return opened(endpoint, call, told, context, live).await;
    }
    if !endpoint.near {
        return send(endpoint, call, request, live).await;
    }
    let reply = match send(endpoint, call, request, live).await {
        Err(f) if f.kind == FailureKind::Context => return Err(too_long(call, None)),
        heard => heard?,
    };
    if told < SHORT {
        return Ok(reply);
    }
    if !context.asked {
        context.asked = true;
        context.length = length(endpoint, call).await;
    }
    if cut(told, reply.usage.map(|t| t.input), context.length) {
        return Err(too_long(call, context.length));
    }
    Ok(reply)
}

/// Sends a request and hears its answer. A call one's own server could not read as its model wrote it is asked for
/// again: the server does not say what was written, so the model cannot be told of it, and it costs nothing there. It
/// says so with an error, or not at all: a call the model did not close is left out, and the answer comes empty.
async fn send(
    endpoint: &Endpoint,
    call: &Call<'_>,
    request: Request,
    live: &mut (dyn FnMut(Live) + Send),
) -> Result<Reply, Failure> {
    let who = call.preset.name;
    let mut asked = 1;
    loop {
        let mut said = false;
        let mut hears = |l: Live| {
            said |= matches!(l, Live::Text(_));
            live(l);
        };
        let decoder = wire::decoder(call);
        let sent = request.clone();
        let heard = http::stream(endpoint, sent, decoder, who, call.key, &mut hears).await;
        let unread = match &heard {
            Ok(reply) => !call.tools.is_empty() && says_nothing(reply),
            Err(f) => f.unread_call,
        };
        if !unread || !endpoint.near {
            return heard;
        }
        if asked == MOST_BROKEN {
            return Err(Failure::unread_calls(who));
        }
        asked += 1;
        // Its words now are another answer's.
        if said {
            live(Live::Text("\n\n".to_owned()));
        }
    }
}

/// An answer that came to its end with neither words nor calls: thinking alone, if anything.
fn says_nothing(reply: &Reply) -> bool {
    reply.stop == Stop::Done
        && reply.message.text().trim().is_empty()
        && reply.message.tool_calls().next().is_none()
}

/// The failure of a request that did not go into the context: one too short for the app, or a conversation grown too
/// long for it.
fn too_long(call: &Call<'_>, length: Option<u64>) -> Failure {
    let mut said = call.conversation.messages.iter();
    let begun = said.any(|m| m.role == Role::Assistant);
    let (kind, who) = (call.preset.kind, call.preset.name);
    if begun || length.is_some_and(|n| n >= LEAST) {
        Failure::own_context_full(kind, who, length)
    } else {
        Failure::context_short(kind, who, length)
    }
}

/// Sends to an Ollama with the context the request needs. The server opens a model anew for another length, so it is
/// asked for the one it has open when that is enough, whoever opened it; else for its own when it opens the model by
/// itself long enough (a card with room), or the app's. A model it does not keep open itself (one of its makers'
/// service, by its name) is asked for nothing.
async fn opened(
    endpoint: &Endpoint,
    call: &Call<'_>,
    told: u64,
    context: &mut Context,
    live: &mut (dyn FnMut(Live) + Send),
) -> Result<Reply, Failure> {
    let mut open = length(endpoint, call).await.max(known(endpoint, call));
    if open.is_none() {
        open = own_length(endpoint, call).await?;
    }
    let Some(open) = open else {
        return send(endpoint, call, wire::request(call), live).await;
    };
    let needed = context.tokens(told) + ANSWER;
    let mut asked = open.max(if needed <= LEAST { LEAST } else { LONG });
    loop {
        let sent = Call {
            context: Some(asked),
            ..*call
        };
        let reply = match send(endpoint, &sent, wire::request(&sent), live).await {
            // Longer than reckoned, and nothing said yet.
            Err(f) if f.kind == FailureKind::Context && asked < LONG => {
                asked = LONG;
                continue;
            }
            Err(f) if f.kind == FailureKind::Context => {
                // The model itself may take less than it was asked to be opened with.
                let open = length(endpoint, call).await;
                return Err(too_long(call, open.or(Some(asked))));
            }
            heard => heard?,
        };
        context.length = Some(asked);
        context.count(told, &reply);
        // A server too old to know `truncate` cuts all the same.
        let halved = cut(told, reply.usage.map(|t| t.input), Some(asked));
        if !halved && reply.stop != Stop::ContextFull {
            return Ok(reply);
        }
        if asked >= LONG {
            return Err(too_long(call, Some(asked)));
        }
        // The answer left no room, most often by its thinking: asked again while none of its words were read.
        remember(endpoint, call, LONG);
        if !reply.message.text().is_empty() {
            return Err(Failure::answer_too_long(call.preset.name, asked));
        }
        asked = LONG;
    }
}

/// What each server opens a model with by itself, or what an answer of it did not fit in: by its address and the
/// model's name, kept while the program runs (a model is opened only once to learn it).
static KNOWN: Mutex<Option<HashMap<(String, String), u64>>> = Mutex::new(None);

fn known(endpoint: &Endpoint, call: &Call<'_>) -> Option<u64> {
    let known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let name = (endpoint.base.clone(), call.profile.model.clone());
    known.as_ref()?.get(&name).copied()
}

fn remember(endpoint: &Endpoint, call: &Call<'_>, length: u64) {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let name = (endpoint.base.clone(), call.profile.model.clone());
    let longest = known.get_or_insert_default().entry(name).or_default();
    *longest = length.max(*longest);
}

/// The context an Ollama that has the model closed opens it with by itself: opened once to see. None when it does not
/// keep it open.
async fn own_length(endpoint: &Endpoint, call: &Call<'_>) -> Result<Option<u64>, Failure> {
    http::probe(
        endpoint,
        ollama::opening(call),
        call.preset.name,
        call.key,
        OPENING,
    )
    .await?;
    let own = length(endpoint, call).await;
    if let Some(own) = own {
        remember(endpoint, call, own);
    }
    Ok(own)
}

/// Whether a request of `told` characters was not read whole: the model was opened with fewer tokens than it can be
/// written in, or the server's count fills the context to its end, or half of it (what an Ollama keeps of a prompt it
/// cuts) with too few tokens for the request. Where the server does not say the length, its count alone; one under a
/// thousand says nothing, it may be of what the server had not kept from the request before.
fn cut(told: u64, read: Option<u64>, length: Option<u64>) -> bool {
    let thin = |most: u64| read.is_some_and(|read| read >= 1_000 && read * most < told);
    let Some(n) = length else {
        return thin(MOST_IN_A_TOKEN);
    };
    let half = n / 2..=n / 2 + 8;
    told > n * MOST_IN_A_TOKEN
        || read.is_some_and(|read| read + 8 >= n || (half.contains(&read) && thin(4)))
}

/// The context the server has the model open with, as the server says it; none when it says nothing in time or the
/// model is not open.
async fn length(endpoint: &Endpoint, call: &Call<'_>) -> Option<u64> {
    tokio::time::timeout(PATIENCE, said_length(endpoint, call))
        .await
        .ok()
        .flatten()
}

async fn said_length(endpoint: &Endpoint, call: &Call<'_>) -> Option<u64> {
    let base = endpoint.base.as_str();
    let root = ollama::root(base);
    let model = call.profile.model.trim();
    match call.profile.kind {
        ProviderKind::Ollama => running(
            &ask(endpoint, call, &format!("{root}/api/ps")).await?,
            model,
        ),
        ProviderKind::LmStudio => loaded(
            &ask(endpoint, call, &format!("{root}/api/v1/models")).await?,
            model,
        ),
        ProviderKind::OpenAiCompatible => {
            let list = ask(endpoint, call, &format!("{base}/models")).await?;
            if let Some(n) = listed(&list, model) {
                return Some(n);
            }
            // An Ollama entered as a compatible server.
            running(
                &ask(endpoint, call, &format!("{root}/api/ps")).await?,
                model,
            )
            .filter(|n| *n > 0)
        }
        _ => None,
    }
}

async fn ask(endpoint: &Endpoint, call: &Call<'_>, url: &str) -> Option<Value> {
    let secrets: Vec<_> = call
        .key
        .map(|k| ("authorization", format!("Bearer {k}")))
        .into_iter()
        .collect();
    let url = Url::parse(url).ok()?;
    http::get_json(endpoint, url, &[], &secrets, call.preset.name, call.key)
        .await
        .ok()
}

/// Ollama's running models (`/api/ps`): `context_length`; nought from a server too old to say it.
fn running(said: &Value, model: &str) -> Option<u64> {
    let named = |m: &&Value| {
        ["name", "model"].iter().any(|field| {
            m[*field]
                .as_str()
                .is_some_and(|n| n == model || n.strip_suffix(":latest") == Some(model))
        })
    };
    let open = said["models"].as_array()?.iter().find(named)?;
    Some(open["context_length"].as_u64().unwrap_or(0))
}

/// LM Studio's models (`/api/v1/models`): `loaded_instances[].config.context_length`, the shortest when there are more.
fn loaded(said: &Value, model: &str) -> Option<u64> {
    let of = |m: &Value| {
        m["loaded_instances"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };
    said["models"]
        .as_array()?
        .iter()
        .find(|m| m["key"] == model || of(m).iter().any(|i| i["id"] == model))
        .map(of)?
        .iter()
        .filter_map(|i| i["config"]["context_length"].as_u64())
        .min()
}

/// The list of a compatible server (`/v1/models`): `max_model_len` (vLLM), `meta.n_ctx` (llama.cpp's server).
fn listed(said: &Value, model: &str) -> Option<u64> {
    let list = said["data"].as_array()?;
    let m = list
        .iter()
        .find(|m| m["id"] == model)
        .or_else(|| list.first().filter(|_| list.len() == 1))?;
    m["max_model_len"]
        .as_u64()
        .or_else(|| m["meta"]["n_ctx"].as_u64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_request_longer_than_the_context_or_filling_it_was_cut() {
        // The server says its length: its word stands, whatever it counts.
        assert!(cut(24_000, Some(4_096), Some(4_096)));
        assert!(
            cut(24_000, None, Some(4_096)),
            "it cannot be written in so few"
        );
        assert!(!cut(24_000, Some(9_000), Some(16_384)));
        assert!(
            cut(24_000, Some(4_098), Some(8_192)),
            "half of the context is what an Ollama keeps of a prompt it cuts"
        );
        assert!(
            !cut(10_000, Some(4_098), Some(8_192)),
            "a request of that length"
        );
        assert!(
            !cut(40_000, Some(1_500), Some(32_768)),
            "a count of what was not kept from before is no cut"
        );
        // It says none: only its count.
        assert!(cut(24_000, Some(4_096), None));
        assert!(!cut(24_000, Some(9_000), None));
        assert!(!cut(24_000, Some(240), None));
        assert!(!cut(24_000, None, None));
    }

    #[test]
    fn each_server_says_its_length_its_own_way() {
        let ps = json!({"models": [
            {"name": "gemma4:latest", "model": "gemma4:latest", "context_length": 131072},
            {"name": "qwen3.8:8b", "model": "qwen3.8:8b", "context_length": 4096}
        ]});
        assert_eq!(running(&ps, "qwen3.8:8b"), Some(4096));
        assert_eq!(running(&ps, "gemma4"), Some(131_072));
        assert_eq!(running(&ps, "baska"), None);
        let old = json!({"models": [{"name": "gemma4:latest", "model": "gemma4:latest"}]});
        assert_eq!(running(&old, "gemma4"), Some(0));
        let lm = json!({"models": [
            {"type": "llm", "key": "google/gemma-4-26b-a4b", "max_context_length": 262144, "loaded_instances": [
                {"id": "google/gemma-4-26b-a4b", "config": {"context_length": 8192}},
                {"id": "google/gemma-4-26b-a4b:2", "config": {"context_length": 4096}}
            ]},
            {"type": "llm", "key": "deepseek-r1", "loaded_instances": [], "max_context_length": 131072}
        ]});
        assert_eq!(loaded(&lm, "google/gemma-4-26b-a4b"), Some(4096));
        assert_eq!(loaded(&lm, "deepseek-r1"), None, "it is not loaded");
        let vllm =
            json!({"object": "list", "data": [{"id": "Qwen/Qwen3.8-14B", "max_model_len": 32768}]});
        assert_eq!(listed(&vllm, "Qwen/Qwen3.8-14B"), Some(32_768));
        assert_eq!(
            listed(&vllm, "qwen"),
            Some(32_768),
            "the only one it serves"
        );
        let llama =
            json!({"data": [{"id": "qwen.gguf", "meta": {"n_ctx": 4096, "n_ctx_train": 262144}}]});
        assert_eq!(listed(&llama, "qwen.gguf"), Some(4096));
        assert_eq!(
            listed(&json!({"data": [{"id": "a"}, {"id": "b"}]}), "c"),
            None
        );
    }
}
