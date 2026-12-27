//! Ollama's own chat (docs/adr/yapay-zeka-mcp.md, 9523 §2; the research note's §11 and §13): `POST {root}/api/chat`,
//! answered in lines of JSON. It is spoken to rather than Ollama's Chat Completions address because only here the app
//! says how long a context the model is opened with (`num_ctx`) and that a request which does not fit is refused, not
//! cut without a word (`truncate`, `shift`). A call's input is an object and comes whole; its result names the tool. A
//! model whose marks the server does not know leaves its thinking and its calls in the text ([`super::sieve`]).

use std::sync::Arc;

use serde_json::Value;

use super::sieve::{Offered, Piece, Sieve};
use super::{Call, Decoder, Live, Reply, Request, Stop, Tokens, fresh_call_id, parse_input};
use crate::conversation::{Echo, Message, Part, Reasoning, Role, ToolCall};
use crate::failure::Failure;
use crate::json::{Json, Obj};
use crate::providers::{ProviderKind, Wire};
use crate::sse::SseEvent;
use crate::tools::{ToolNames, ToolSpec, schema_for};

/// The server's address without the version its compatible address ends with: an agent may be given either.
pub(crate) fn root(base: &str) -> &str {
    base.strip_suffix("/v1").unwrap_or(base)
}

pub(crate) fn request(call: &Call<'_>) -> Request {
    let mut messages: Vec<Json> = Vec::new();
    let say = |role: &str, text: &str| Obj::new().put("role", role).put("content", text);
    let system = &call.conversation.system;
    if !system.is_empty() {
        messages.push(say("system", system).into());
    }
    for m in &call.conversation.messages {
        match m.role {
            Role::User => {
                let text = m.text();
                if !text.is_empty() {
                    messages.push(say("user", &text).into());
                }
            }
            Role::Assistant => match m.echo_for(ProviderKind::Ollama, &call.profile.model) {
                Some(echo) => messages.extend(echo.items().iter().map(|i| Json::Raw(i.clone()))),
                None => {
                    // Another provider's turn, or the app's: its text and calls, no thinking.
                    let text = m.text();
                    let calls: Vec<Json> = m
                        .tool_calls()
                        .map(|c| call_json(&c.id, &call.names.wire(&c.name), c.input.clone()))
                        .collect();
                    if text.is_empty() && calls.is_empty() {
                        continue;
                    }
                    let called = !calls.is_empty();
                    messages.push(
                        say("assistant", &text)
                            .put_some("tool_calls", called.then_some(calls))
                            .into(),
                    );
                }
            },
            Role::Tool => messages.extend(m.tool_results_iter().map(|r| {
                Json::from(
                    say("tool", &r.text(false))
                        .put("tool_name", call.names.wire(&r.name))
                        .put("tool_call_id", r.id.as_str()),
                )
            })),
        }
    }
    let tools: Vec<Json> = call
        .tools
        .iter()
        .map(|t| {
            let function = Obj::new()
                .put("name", call.names.wire(&t.name))
                .put("description", t.description.as_str())
                .put(
                    "parameters",
                    schema_for(Wire::OllamaNative, &t.input_schema),
                );
            Obj::new()
                .put("type", "function")
                .put("function", function)
                .into()
        })
        .collect();
    let offered = !tools.is_empty();
    // The shortest is none at all: a model that cannot do without thinks as little as it can.
    let think = call.profile.effort_sent().map(|level| match level {
        "low" => Json::Bool(false),
        level => level.into(),
    });
    let body = Obj::new()
        .put("model", call.profile.model.trim())
        .put("messages", messages)
        .put_some("tools", offered.then_some(tools))
        .put_some("think", think)
        .put_some(
            "options",
            call.context.map(|n| Obj::new().put("num_ctx", n)),
        )
        .put("truncate", false)
        .put("shift", false)
        .put("stream", true)
        .text();
    to(call, body)
}

/// A request that only opens the model, as long as the server opens it by itself.
pub(crate) fn opening(call: &Call<'_>) -> Request {
    let body = Obj::new()
        .put("model", call.profile.model.trim())
        .put("messages", Vec::new());
    to(call, body.text())
}

fn to(call: &Call<'_>, body: String) -> Request {
    Request {
        url: format!("{}/api/chat", root(call.base)),
        headers: Vec::new(),
        secrets: call
            .key
            .map(|k| vec![("authorization", format!("Bearer {k}"))])
            .unwrap_or_default(),
        body,
    }
}

fn call_json(id: &str, name: &str, input: impl Into<Json>) -> Json {
    let function = Obj::new().put("name", name).put("arguments", input);
    Obj::new().put("id", id).put("function", function).into()
}

/// A call as the server gave it: its id, the tool's name on the wire, its input in the model's order.
struct Called {
    id: String,
    name: String,
    input: Json,
}

/// Reads an answer's lines.
pub(crate) struct Reader {
    model: String,
    names: Arc<ToolNames>,
    who: &'static str,
    /// The tokens the model was asked to be opened with.
    context: Option<u64>,
    sieve: Sieve,
    text: String,
    thinking: String,
    calls: Vec<Called>,
    reason: Option<String>,
    usage: Option<Tokens>,
    done: bool,
}

impl Reader {
    pub(crate) fn new(
        model: String,
        names: Arc<ToolNames>,
        who: &'static str,
        tools: &[ToolSpec],
        context: Option<u64>,
    ) -> Reader {
        Reader {
            sieve: Sieve::new(Offered::new(tools, &names)),
            model,
            names,
            who,
            context,
            text: String::new(),
            thinking: String::new(),
            calls: Vec::new(),
            reason: None,
            usage: None,
            done: false,
        }
    }

    fn think(&mut self, piece: &str, live: &mut Vec<Live>) {
        if !piece.is_empty() {
            self.thinking.push_str(piece);
            live.push(Live::Reasoning(piece.to_owned()));
        }
    }

    fn sorted(&mut self, pieces: Vec<Piece>, live: &mut Vec<Live>) {
        for piece in pieces {
            match piece {
                Piece::Text(text) => {
                    self.text.push_str(&text);
                    live.push(Live::Text(text));
                }
                Piece::Thinking(text) => self.think(&text, live),
                Piece::Call(name, input) => self.calls.push(Called {
                    id: String::new(),
                    name,
                    input: input.into(),
                }),
            }
        }
    }
}

impl Decoder for Reader {
    fn event(&mut self, event: &SseEvent, live: &mut Vec<Live>) -> Result<(), Failure> {
        let Ok(line) = serde_json::from_str::<Json>(&event.data) else {
            return Ok(());
        };
        if let Some(error) = line.get("error") {
            let said = error.get("message").unwrap_or(error);
            let said = said.as_str().map_or_else(|| said.text(), str::to_owned);
            return Err(Failure::in_stream(self.who, &said, None));
        }
        if let Some(message) = line.get("message") {
            let said = |field: &str| {
                message
                    .get(field)
                    .and_then(Json::as_str)
                    .unwrap_or_default()
            };
            self.think(said("thinking"), live);
            let mut pieces = Vec::new();
            self.sieve.take(said("content"), &mut pieces);
            self.sorted(pieces, live);
            for call in message.get("tool_calls").map_or(&[][..], Json::items) {
                let Some(function) = call.get("function") else {
                    continue;
                };
                let word = |of: &Json, field: &str| {
                    of.get(field)
                        .and_then(Json::as_str)
                        .unwrap_or_default()
                        .to_owned()
                };
                self.calls.push(Called {
                    id: word(call, "id"),
                    name: word(function, "name"),
                    input: function.get("arguments").cloned().unwrap_or(Json::Null),
                });
            }
        }
        if line.get("done") == Some(&Json::Bool(true)) {
            self.done = true;
            let count = |field: &str| line.get(field).and_then(Json::as_u64).unwrap_or(0);
            self.usage = Some(Tokens {
                input: count("prompt_eval_count"),
                cached: count("prompt_eval_cached_count"),
                output: count("eval_count"),
            })
            .filter(|t| t.input > 0);
            self.reason = line
                .get("done_reason")
                .and_then(Json::as_str)
                .map(str::to_owned);
            let mut pieces = Vec::new();
            self.sieve.end(&mut pieces);
            self.sorted(pieces, live);
        }
        Ok(())
    }

    fn done(&self) -> bool {
        self.done
    }

    fn finish(self: Box<Self>) -> Result<Reply, Failure> {
        if !self.done {
            return Err(Failure::cut(self.who));
        }
        // No budget is given for the answer: one that ends for its length filled the context.
        let filled = self
            .usage
            .zip(self.context)
            .is_some_and(|(t, n)| t.input + t.output + 8 >= n);
        let stop = match self.reason.as_deref() {
            Some("length") if filled => Stop::ContextFull,
            Some("length") => Stop::Length,
            _ => Stop::Done,
        };
        let mut parts = Vec::new();
        if !self.thinking.is_empty() {
            parts.push(Part::Reasoning(Reasoning {
                provider: ProviderKind::Ollama,
                model: self.model.clone(),
                text: self.thinking.clone(),
            }));
        }
        if !self.text.is_empty() {
            parts.push(Part::Text(self.text.clone()));
        }
        let mut wire_calls = Vec::new();
        let mut broken = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for call in self.calls {
            let id = if call.id.is_empty() || !seen.insert(call.id.clone()) {
                fresh_call_id()
            } else {
                call.id
            };
            let empty = || Value::Object(serde_json::Map::new());
            // An object; its text from a server that hands the model's own over.
            let read = match &call.input {
                Json::Null => Some(empty()),
                Json::String(text) => parse_input(text),
                input => parse_input(&input.text()),
            };
            let (input, sent) = match read {
                Some(input) if matches!(call.input, Json::Object(_)) => (input, call.input),
                Some(input) => (input.clone(), input.into()),
                None => {
                    broken.push((id.clone(), call.input.text()));
                    (empty(), empty().into())
                }
            };
            wire_calls.push(call_json(&id, &call.name, sent));
            parts.push(Part::ToolCall(ToolCall {
                id,
                name: self.names.app(&call.name),
                input,
            }));
        }
        let echo = Obj::new()
            .put("role", "assistant")
            .put("content", self.text)
            .put_some(
                "thinking",
                (!self.thinking.is_empty()).then_some(self.thinking),
            )
            .put_some("tool_calls", (!wire_calls.is_empty()).then_some(wire_calls))
            .text();
        let echo = Echo::new(ProviderKind::Ollama, &self.model, vec![echo]);
        Ok(Reply {
            message: Message::from_provider(parts, echo),
            stop,
            usage: self.usage,
            broken,
        })
    }
}
