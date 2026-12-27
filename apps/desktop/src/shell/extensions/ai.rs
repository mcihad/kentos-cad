//! An extension asks the user's own AI agent (`ctx.ai`, the `ai.agent` capability; docs/adr/9521): the one chosen in
//! Uygulama ayarları › Yapay zekâ, whichever it is (a provider's, the office's own server, one on this computer). The
//! extension gives the words and its own tools; KentOS keeps the key, the address, the organisation's policy and the
//! day's token limit, and gives the extension none of them.
//!
//! - `ai.agent`: which agent would answer (its name, provider, model, where it runs), or why none.
//! - `ai.start` `{system, text, tools}`: a conversation begun, or taken up again with another message (`follow`); its
//!   number, at once.
//! - `ai.next` `{turn, answer?}`: what the model says next: a tool of the extension's it calls, its answer, or why it
//!   failed. The reply waits for the model, as a dialog's waits for the user; the answer to the last call goes with it.
//! - `ai.stop` `{turn}`: the conversation is over; a request under way is dropped.
//!
//! How many calls, what a wrong call is told and when to ask again are the SDK's (`kentos.ext_ai`): the desktop only
//! carries. The run's end, Durdur and the process's end drop its conversations.

use std::collections::VecDeque;

use iced::Task;
use iced::futures::stream;
use kentos_agent::{Conversation, FailureKind, Spent, ToolSpec, Turn};
use kentos_extensions::manifest::Capability;
use kentos_headless::HeadlessError;
use serde_json::{Value, json};

use super::{Event, msg};
use crate::app::App;

/// The conversations one run holds at once.
const MOST_AT_ONCE: usize = 8;
/// The tools offered in one conversation.
const MOST_TOOLS: usize = 32;

/// A conversation of an extension's run with the user's agent.
pub(crate) struct Asking {
    ext: String,
    /// The agent's id: its tokens are counted on the day's ledger.
    agent: String,
    /// The turn under way; none once it ended.
    turn: Option<Turn>,
    /// The conversation as the ended turn left it, for a message that follows.
    kept: Option<Conversation>,
    /// The extension's tools, offered again with a message that follows.
    tools: Vec<ToolSpec>,
    /// `ai.next` waiting for the model: the call's id in the extension's process.
    waiting: Option<Value>,
    /// What the model said that was not asked for yet.
    heard: VecDeque<Value>,
    input: u64,
    cached: u64,
    output: u64,
    /// The tokens of the conversation, the turns before included, for the agent's own limit.
    spent: u64,
}

impl std::fmt::Debug for Asking {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Asking")
            .field("ext", &self.ext)
            .field("running", &self.turn.is_some())
            .field("waiting", &self.waiting.is_some())
            .finish_non_exhaustive()
    }
}

impl Asking {
    /// The tokens since they were last told, and starts counting again: each is told once.
    fn usage(&mut self) -> Value {
        let said = json!({ "input": self.input, "cached": self.cached, "output": self.output });
        (self.input, self.cached, self.output) = (0, 0, 0);
        said
    }
}

fn refused(code: &'static str, message: impl Into<String>) -> HeadlessError {
    HeadlessError::new(code, message)
}

/// A failure's kind as the SDK names it.
fn kind_id(kind: FailureKind) -> &'static str {
    match kind {
        FailureKind::Auth => "auth",
        FailureKind::RateLimit => "rateLimit",
        FailureKind::Overloaded => "overloaded",
        FailureKind::BadRequest => "badRequest",
        FailureKind::Network => "network",
        FailureKind::Stream => "stream",
        FailureKind::Cancelled => "cancelled",
        FailureKind::Budget => "budget",
        FailureKind::Context => "contextCut",
    }
}

/// The tools of an `ai.start`: `[{name, description, inputSchema}]`.
fn tools_of(params: &Value) -> Result<Vec<ToolSpec>, HeadlessError> {
    let given = params
        .get("tools")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if given.len() > MOST_TOOLS {
        return Err(refused(
            "invalid_input",
            format!("Bir soruda en çok {MOST_TOOLS} araç verilir."),
        ));
    }
    given
        .iter()
        .enumerate()
        .map(|(i, tool)| {
            let text = |key: &str| tool.get(key).and_then(Value::as_str).unwrap_or_default();
            if text("name").is_empty() || !tool["inputSchema"].is_object() {
                return Err(refused(
                    "invalid_input",
                    format!("tools[{i}]: name ve inputSchema gerekir."),
                ));
            }
            Ok(ToolSpec::new(
                text("name"),
                text("description"),
                tool["inputSchema"].clone(),
            ))
        })
        .collect()
}

fn unknown_turn() -> HeadlessError {
    refused("invalid_input", "Bu numarada bir konuşma yok ya da bitti.")
}

impl App {
    /// An `ai.…` request of `ext`'s running code: answered now, or, `ai.next` waiting for the model, later (`None`).
    pub(crate) fn ext_ai(
        &mut self,
        ext: &str,
        call: &Value,
        method: &str,
        params: &Value,
    ) -> Result<Option<Value>, HeadlessError> {
        let running = self
            .extensions
            .runners
            .get(ext)
            .and_then(|r| r.run.as_ref())
            .is_some_and(|run| run.stopping.is_none());
        if !running {
            return Err(refused("stopped", "Çalıştırma durduruldu."));
        }
        let granted = self
            .extensions
            .registry
            .as_ref()
            .and_then(|r| r.grant(ext))
            .is_some_and(|g| g.capabilities.contains(&Capability::AiAgent));
        if !granted {
            return Err(refused(
                "capability",
                "Eklenti yapay zekâ ajanını kullanma izni (ai.agent) istemedi; ona soramaz.",
            ));
        }
        match method {
            "ai.agent" => self.ext_ai_agent().map(Some),
            "ai.start" => self.ext_ai_start(ext, params).map(Some),
            "ai.next" => self.ext_ai_next(ext, call, params),
            "ai.stop" => {
                if let Some(turn) = params.get("turn").and_then(Value::as_u64)
                    && self
                        .extensions
                        .asks
                        .get(&turn)
                        .is_some_and(|a| a.ext == ext)
                {
                    self.ext_ai_drop(turn);
                }
                Ok(Some(Value::Bool(true)))
            }
            _ => Err(refused(
                "not_for_extensions",
                format!("“{method}” diye bir istek yok."),
            )),
        }
    }

    /// The agent that would answer an extension, or why none may: the organisation's policy and the user's own choice of
    /// what it is sent hold here as in the Asistan (what an extension writes to it cannot be cut as a tool's answer is).
    fn ext_ai_profile(&self) -> Result<kentos_agent::AgentProfile, HeadlessError> {
        let Some(profile) = self.assistant.agent() else {
            return Err(refused(
                "no_agent",
                "Henüz bir yapay zekâ ajanı yok: Uygulama ayarları › Yapay zekâ'dan bir ajan ekleyin (bir sağlayıcının \
                 API anahtarı ya da kurumun kendi model sunucusu).",
            ));
        };
        if let Some(why) = self.assistant.refusal(&profile) {
            return Err(refused("agent_refused", why));
        }
        if self.assistant.withheld_from(&profile) {
            return Err(refused(
                "values_withheld",
                format!(
                    "“{}” ajanına öznitelik değerleri gönderilmiyor; eklentinin soruları çizimin yazılarını ve \
                     değerlerini taşıdığı için bu ajana sorulmaz. Uygulama ayarları › Yapay zekâ'da bu seçimi \
                     değiştirin ya da bu bilgisayardaki bir sunucuyu seçin.",
                    profile.name
                ),
            ));
        }
        if self.assistant.key_of(&profile).is_none() && profile.preset().needs_key {
            return Err(refused(
                "no_key",
                format!(
                    "“{}” için API anahtarı yok: Uygulama ayarları › Yapay zekâ'dan anahtarı yazın.",
                    profile.name
                ),
            ));
        }
        Ok(profile)
    }

    fn ext_ai_agent(&self) -> Result<Value, HeadlessError> {
        let profile = self.ext_ai_profile()?;
        Ok(json!({
            "name": profile.name,
            "provider": profile.preset().name,
            "model": profile.model,
            "local": profile.on_this_computer(),
            "near": profile.on_own_network(),
        }))
    }

    fn ext_ai_start(&mut self, ext: &str, params: &Value) -> Result<Value, HeadlessError> {
        let text = |key: &str| {
            params
                .get(key)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned()
        };
        let follow = params.get("follow").and_then(Value::as_u64);
        let (conversation, tools, spent) = match follow {
            Some(turn) => {
                let before = self
                    .extensions
                    .asks
                    .get(&turn)
                    .filter(|a| a.ext == ext && a.turn.is_none())
                    .ok_or_else(unknown_turn)?;
                let conversation = before.kept.clone().ok_or_else(unknown_turn)?;
                (conversation, before.tools.clone(), before.spent)
            }
            None => (Conversation::new(text("system")), tools_of(params)?, 0),
        };
        let held = self
            .extensions
            .asks
            .values()
            .filter(|a| a.ext == ext)
            .count();
        if follow.is_none() && held >= MOST_AT_ONCE {
            return Err(refused(
                "busy",
                format!(
                    "Aynı anda en çok {MOST_AT_ONCE} soru sorulur: birinin bitmesini bekleyin."
                ),
            ));
        }
        if follow.is_none() && text("text").trim().is_empty() {
            return Err(refused("invalid_input", "Sorulacak bir metin yok (text)."));
        }
        let profile = self.ext_ai_profile()?;
        let today = self.assistant.spent_today(&profile);
        if let Some(why) = kentos_agent::over_budget(&profile, spent, today) {
            return Err(refused("token_limit", why));
        }
        let key = self.assistant.key_of(&profile);
        let mut turn = kentos_agent::start_turn_counting(
            &profile,
            key,
            conversation.for_profile(&profile),
            tools.clone(),
            text("text"),
            Spent {
                conversation: spent,
                today,
            },
        );
        let events = turn.take_events();
        self.extensions.ask_counter += 1;
        let number = self.extensions.ask_counter;
        if let Some(before) = follow {
            self.extensions.asks.remove(&before);
        }
        self.extensions.asks.insert(
            number,
            Asking {
                ext: ext.to_owned(),
                agent: profile.id.clone(),
                turn: Some(turn),
                kept: None,
                tools,
                waiting: None,
                heard: VecDeque::new(),
                input: 0,
                cached: 0,
                output: 0,
                spent,
            },
        );
        let heard = stream::unfold(events, |mut events| async move {
            events.recv().await.map(|e| (e, events))
        });
        self.extensions
            .later
            .push(Task::run(heard, move |event| msg(Event::Ai(number, event))));
        Ok(json!({ "turn": number }))
    }

    fn ext_ai_next(
        &mut self,
        ext: &str,
        call: &Value,
        params: &Value,
    ) -> Result<Option<Value>, HeadlessError> {
        let asking = params
            .get("turn")
            .and_then(Value::as_u64)
            .and_then(|turn| self.extensions.asks.get_mut(&turn))
            .filter(|a| a.ext == ext)
            .ok_or_else(unknown_turn)?;
        if let Some(answer) = params.get("answer").filter(|a| !a.is_null())
            && let Some(turn) = &asking.turn
        {
            let id = answer.get("id").and_then(Value::as_str).unwrap_or_default();
            let result = match answer.get("error").and_then(Value::as_str) {
                Some(why) => Err(why.to_owned()),
                None => Ok(answer.get("value").cloned().unwrap_or(Value::Null)),
            };
            turn.answer(id, result);
        }
        if let Some(said) = asking.heard.pop_front() {
            return Ok(Some(said));
        }
        if asking.turn.is_none() {
            return Err(unknown_turn());
        }
        asking.waiting = Some(call.clone());
        Ok(None)
    }

    /// What the model said in conversation `number`: kept, and given to the code waiting for it.
    pub(crate) fn ext_ai_heard(&mut self, number: u64, event: kentos_agent::Event) {
        use kentos_agent::Event as Heard;
        let Some(asking) = self.extensions.asks.get_mut(&number) else {
            return;
        };
        match event {
            Heard::Text(_) | Heard::Reasoning(_) | Heard::Drafting { .. } => return,
            Heard::Usage {
                input_tokens,
                cached_tokens,
                output_tokens,
            } => {
                asking.input += input_tokens;
                asking.cached += cached_tokens;
                asking.output += output_tokens;
                let tokens = input_tokens.saturating_add(output_tokens);
                asking.spent = asking.spent.saturating_add(tokens);
                let agent = asking.agent.clone();
                self.assistant.count_tokens(&agent, tokens);
                return;
            }
            Heard::ToolCall { id, name, input } => {
                let usage = asking.usage();
                asking.heard.push_back(
                    json!({ "call": { "id": id, "name": name, "input": input }, "usage": usage }),
                );
            }
            Heard::Finished { conversation } => {
                let text = conversation.last_answer().unwrap_or_default();
                asking.kept = Some(conversation);
                asking.turn = None;
                let usage = asking.usage();
                asking
                    .heard
                    .push_back(json!({ "done": { "text": text }, "usage": usage }));
            }
            Heard::Failed {
                kind,
                message,
                retry_after,
            } => {
                asking.kept = asking.turn.take().map(|t| t.conversation());
                let usage = asking.usage();
                asking.heard.push_back(json!({
                    "failed": {
                        "kind": kind_id(kind),
                        "message": message,
                        "retryAfter": retry_after.map(|d| d.as_secs_f64()),
                    },
                    "usage": usage,
                }));
            }
        }
        if let Some(call) = asking.waiting.take() {
            match asking.heard.pop_front() {
                Some(said) => {
                    let ext = asking.ext.clone();
                    if let Some(runner) = self.extensions.runners.get(&ext) {
                        runner.send(
                            &json!({ "type": "reply", "id": call, "ok": true, "result": said }),
                        );
                    }
                }
                None => asking.waiting = Some(call),
            }
        }
    }

    /// The run of `ext` ended or was stopped: its conversations dropped (a request under way with them), the code still
    /// waiting told so.
    pub(crate) fn ext_ai_close_for(&mut self, ext: &str) {
        let ended: Vec<u64> = self
            .extensions
            .asks
            .iter()
            .filter(|(_, a)| a.ext == ext)
            .map(|(n, _)| *n)
            .collect();
        for number in ended {
            self.ext_ai_drop(number);
        }
    }

    /// Conversation `number` over, its request under way dropped; another thread of the code may still wait for its
    /// next words: told so.
    fn ext_ai_drop(&mut self, number: u64) {
        let Some(asking) = self.extensions.asks.remove(&number) else {
            return;
        };
        if let (Some(call), Some(runner)) =
            (asking.waiting, self.extensions.runners.get(&asking.ext))
        {
            runner.send(&json!({
                "type": "reply", "id": call, "ok": false, "code": "stopped",
                "message": "Soru bırakıldı.",
            }));
        }
    }
}
