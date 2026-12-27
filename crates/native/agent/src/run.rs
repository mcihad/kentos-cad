//! A turn of the chat (docs/adr/8056 §4): the user's message to the model and the model's work until it answers. On
//! the agent's runtime a turn sends the conversation (streamed), passes the text and reasoning on as they come, and when
//! the model calls tools it hands each call to the desktop ([`Event::ToolCall`]), waits for every answer
//! ([`Turn::answer`]), sends the results back and goes on — at most [`MAX_TOOL_ROUNDS`] rounds. `tool_choice` is auto
//! only and no sampling parameter is sent (the research note's traps 1, 2, 23, 26, 32). The calls of an answer reach the
//! desktop only once the answer is whole, in the model's order; nothing is run for an answer that broke off.
//!
//! The tools may change while a turn goes ([`Turn::offer`]): a call that opens more of them has them from the next
//! request on. An input that is not JSON is told the model, not the desktop, a few times ([`MOST_BROKEN`]).
//!
//! [`Event::Finished`] hands back the whole conversation, the providers' records included, for the next turn. After a
//! failure [`Turn::conversation`] gives it as far as it got, at its last whole step (never a call without its result),
//! so a retry does not lose the tool rounds already run on the drawing.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::Value;
use tokio::sync::{mpsc, watch};

use crate::context::{self, Context};
use crate::conversation::{Conversation, Message, ToolCall, ToolResult};
use crate::failure::{Failure, FailureKind, scrub};
use crate::http;
use crate::profiles::AgentProfile;
use crate::runtime;
use crate::tools::{ToolNames, ToolSpec};
use crate::wire::{Call, Live, Stop};

/// The tool rounds a turn may take; a model still calling tools after them is stopped and told why.
pub const MAX_TOOL_ROUNDS: usize = 60;

/// The answers in a row whose calls were all broken before a turn is given up: the model cannot write the input.
pub(crate) const MOST_BROKEN: usize = 3;

/// The tokens spent before a turn starts, in its conversation and on the day, that it counts on from (docs/adr/8056
/// §9): a model that calls tools again after its answer crossed one of its agent's limits is stopped there, its calls
/// told they did not run, as after [`MAX_TOOL_ROUNDS`]. An answer that ends the turn is never cut: it is whole and
/// already paid for; the next turn is refused before it starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spent {
    pub conversation: u64,
    pub today: u64,
}

/// What a turn tells the desktop, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    /// A piece of the answer's text.
    Text(String),
    /// A piece of the reasoning the provider shows.
    Reasoning(String),
    /// A piece of the input the model is writing for a tool it is about to call (the app's name of it): what it draws
    /// is on its way. The whole call comes as [`Event::ToolCall`].
    Drafting { name: String, piece: String },
    /// The model calls a tool (the app's name, the input it wrote); answer it with [`Turn::answer`].
    ToolCall {
        id: String,
        name: String,
        input: Value,
    },
    /// The tokens of one request to the model (each round has its own); `cached_tokens` of the input came from the
    /// provider's prompt cache.
    Usage {
        input_tokens: u64,
        cached_tokens: u64,
        output_tokens: u64,
    },
    /// The model answered: the conversation for the next turn.
    Finished { conversation: Conversation },
    /// The turn stopped; the message says why and what to do, `retry_after` how long the provider asks to wait.
    Failed {
        kind: FailureKind,
        message: String,
        retry_after: Option<Duration>,
    },
}

/// What the desktop tells a turn while it waits.
enum Told {
    /// A tool call's result, by the call's id.
    Answer(String, Result<Value, String>),
    /// The tools offered from the next request on.
    Tools(Vec<ToolSpec>),
}

/// A turn under way: its events, the way to answer its tool calls and to stop it. Dropping it stops the turn.
pub struct Turn {
    pub events: mpsc::UnboundedReceiver<Event>,
    told: mpsc::UnboundedSender<Told>,
    stop: watch::Sender<bool>,
    progress: Arc<Mutex<Conversation>>,
}

impl fmt::Debug for Turn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Turn")
            .field("stopped", &*self.stop.borrow())
            .finish_non_exhaustive()
    }
}

impl Turn {
    /// The result of the tool call `id`: what the tool gave, or why it failed (the model reads either).
    pub fn answer(&self, id: &str, result: Result<Value, String>) {
        let _ = self.told.send(Told::Answer(id.to_owned(), result));
    }

    /// The tools offered from the next request on, in place of those the turn began with: told before the answer of the
    /// call that opened them.
    pub fn offer(&self, tools: Vec<ToolSpec>) {
        let _ = self.told.send(Told::Tools(tools));
    }

    /// The turn's events, for a task that waits on them apart from the turn (kept to answer and stop it); a second
    /// take gets a closed channel.
    pub fn take_events(&mut self) -> mpsc::UnboundedReceiver<Event> {
        let (_, closed) = mpsc::unbounded_channel();
        std::mem::replace(&mut self.events, closed)
    }

    /// Stops the turn: a request under way is dropped, calls not answered yet are told they did not run.
    pub fn cancel(&self) {
        self.stop.send_replace(true);
    }

    /// The conversation as far as the turn got, at its last whole step: the user's message once taken, every tool
    /// round with its results. After `Finished`, the same as its conversation.
    pub fn conversation(&self) -> Conversation {
        self.progress
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.stop.send_replace(true);
    }
}

/// Starts a turn of `profile`'s agent with `key`: `user_text` after `conversation` (empty: the conversation already
/// ends with the user's message or the tools' results, a retry), `tools` offered to the model. Returns at once; the
/// turn runs on the agent's runtime.
pub fn start_turn(
    profile: &AgentProfile,
    key: Option<String>,
    conversation: Conversation,
    tools: Vec<ToolSpec>,
    user_text: String,
) -> Turn {
    start_turn_counting(
        profile,
        key,
        conversation,
        tools,
        user_text,
        Spent::default(),
    )
}

/// [`start_turn`] counting its tokens on from what its conversation and the day already `spent`, under the agent's
/// limits.
pub fn start_turn_counting(
    profile: &AgentProfile,
    key: Option<String>,
    conversation: Conversation,
    tools: Vec<ToolSpec>,
    user_text: String,
    spent: Spent,
) -> Turn {
    let (events_tx, events) = mpsc::unbounded_channel();
    let (told_tx, told) = mpsc::unbounded_channel();
    let (stop_tx, stop) = watch::channel(false);
    let progress = Arc::new(Mutex::new(conversation.clone()));
    let job = Job {
        profile: profile.clone(),
        key: key.map(|k| k.trim().to_owned()).filter(|k| !k.is_empty()),
        tools,
        events: events_tx.clone(),
        told,
        stop,
        progress: Arc::clone(&progress),
        spent,
    };
    match runtime::handle() {
        Ok(rt) => {
            rt.spawn(job.run(conversation, user_text));
        }
        Err(f) => {
            let _ = events_tx.send(Event::Failed {
                kind: f.kind,
                message: f.message,
                retry_after: None,
            });
        }
    }
    Turn {
        events,
        told: told_tx,
        stop: stop_tx,
        progress,
    }
}

/// A turn's work on the runtime.
struct Job {
    profile: AgentProfile,
    key: Option<String>,
    tools: Vec<ToolSpec>,
    events: mpsc::UnboundedSender<Event>,
    told: mpsc::UnboundedReceiver<Told>,
    stop: watch::Receiver<bool>,
    progress: Arc<Mutex<Conversation>>,
    spent: Spent,
}

/// What a call not answered when the turn stopped is told.
const NOT_RUN: &str = "Kullanıcı durdurdu; araç çalıştırılmadı.";

impl Job {
    async fn run(mut self, conversation: Conversation, user_text: String) {
        if let Err(f) = self.drive(conversation, user_text).await {
            let _ = self.events.send(Event::Failed {
                kind: f.kind,
                message: scrub(&f.message, self.key.as_deref()),
                retry_after: f.retry_after,
            });
        }
    }

    fn keep(&self, conversation: &Conversation) {
        *self.progress.lock().unwrap_or_else(PoisonError::into_inner) = conversation.clone();
    }

    async fn drive(
        &mut self,
        mut conversation: Conversation,
        user_text: String,
    ) -> Result<(), Failure> {
        let preset = self.profile.preset();
        let who = preset.name;
        if preset.needs_key && self.key.is_none() {
            return Err(Failure::no_key(&self.profile.name, preset.key_env));
        }
        let endpoint = http::endpoint(&self.profile)?;
        if !user_text.trim().is_empty() {
            conversation.push_user(user_text);
        } else if !conversation.awaits_reply() {
            return Err(Failure::bad_request(
                "Gönderilecek bir ileti yok; bir şey yazıp yeniden deneyin.",
            ));
        }
        self.keep(&conversation);
        let mut round = 0;
        let mut broken = 0;
        let mut context = Context::default();
        loop {
            let names = Arc::new(ToolNames::new(
                self.tools
                    .iter()
                    .map(|t| t.name.as_str())
                    .chain(conversation.tool_names()),
            ));
            let call = Call {
                profile: &self.profile,
                preset,
                base: &endpoint.base,
                key: self.key.as_deref(),
                conversation: &conversation,
                tools: &self.tools,
                names: &names,
                context: None,
            };
            let events = self.events.clone();
            let app_names = Arc::clone(&names);
            let mut live = move |l: Live| {
                let _ = events.send(match l {
                    Live::Text(t) => Event::Text(t),
                    Live::Reasoning(r) => Event::Reasoning(r),
                    Live::Drafting(name, piece) => Event::Drafting {
                        name: app_names.app(&name),
                        piece,
                    },
                });
            };
            let reply = tokio::select! {
                biased;
                () = stopped(&mut self.stop) => return Err(Failure::cancelled()),
                reply = context::hear(&endpoint, &call, &mut context, &mut live) => reply?,
            };
            if let Some(t) = reply.usage {
                let _ = self.events.send(Event::Usage {
                    input_tokens: t.input,
                    cached_tokens: t.cached,
                    output_tokens: t.output,
                });
                let tokens = t.input.saturating_add(t.output);
                self.spent.conversation = self.spent.conversation.saturating_add(tokens);
                self.spent.today = self.spent.today.saturating_add(tokens);
            }
            if reply.stop == Stop::ContextFull {
                return Err(Failure::context_full());
            }
            if reply.stop == Stop::Refused {
                return Err(Failure::bad_request(format!(
                    "{who} bu isteği güvenlik denetimine takıldığı için yanıtlamadı. İsteği başka sözlerle yazın ya da \
                     başka bir ajan seçin."
                )));
            }
            let calls: Vec<ToolCall> = reply.message.tool_calls().cloned().collect();
            let unread = reply.broken;
            conversation.messages.push(reply.message);
            if calls.is_empty() {
                self.keep(&conversation);
                let _ = self.events.send(Event::Finished { conversation });
                return Ok(());
            }
            if let Some(why) =
                crate::usage::over_budget(&self.profile, self.spent.conversation, self.spent.today)
            {
                self.refuse(
                    &mut conversation,
                    &calls,
                    "Kullanıcının token sınırına ulaşıldı; araç çalıştırılmadı.",
                );
                return Err(Failure::budget(&why));
            }
            if round == MAX_TOOL_ROUNDS {
                self.refuse(
                    &mut conversation,
                    &calls,
                    &format!(
                        "Araç turu sınırına ({MAX_TOOL_ROUNDS}) ulaşıldı; araç çalıştırılmadı."
                    ),
                );
                return Err(Failure::bad_request(format!(
                    "Ajan {MAX_TOOL_ROUNDS} araç turunda işi bitiremedi ve durduruldu. “Yeniden dene” \
                     kaldığı yerden sürdürür; işi daha küçük adımlara da bölebilirsiniz."
                )));
            }
            broken = if !unread.is_empty() && unread.len() == calls.len() {
                broken + 1
            } else {
                0
            };
            if broken == MOST_BROKEN {
                self.refuse(
                    &mut conversation,
                    &calls,
                    "Girdi geçerli JSON değildi; araç çalıştırılmadı.",
                );
                return Err(Failure::unread_calls(who));
            }
            let read = |c: &&ToolCall| unread.iter().all(|(id, _)| *id != c.id);
            for c in calls.iter().filter(read) {
                let _ = self.events.send(Event::ToolCall {
                    id: c.id.clone(),
                    name: c.name.clone(),
                    input: c.input.clone(),
                });
            }
            let (results, stopped) = self.collect(&calls, &unread).await;
            conversation.messages.push(Message::tool_results(results));
            self.keep(&conversation);
            if stopped {
                return Err(Failure::cancelled());
            }
            round += 1;
        }
    }

    /// The calls of the model's last answer told they did not run, and why: no call stays without its result.
    fn refuse(&self, conversation: &mut Conversation, calls: &[ToolCall], why: &str) {
        let results = calls
            .iter()
            .map(|c| ToolResult::from_answer(c, Err(why.to_owned())))
            .collect();
        conversation.messages.push(Message::tool_results(results));
        self.keep(conversation);
    }

    /// Waits for every call's answer, in any order; the turn stopped, the calls not answered are told they did not
    /// run. A call whose input was not JSON (`unread`, with what was written) is answered here. The results in the calls'
    /// order, and whether the turn stopped.
    async fn collect(
        &mut self,
        calls: &[ToolCall],
        unread: &[(String, String)],
    ) -> (Vec<ToolResult>, bool) {
        let mut got: HashMap<String, Result<Value, String>> = unread
            .iter()
            .map(|(id, wrote)| (id.clone(), Err(not_json(wrote))))
            .collect();
        let mut stop = false;
        while got.len() < calls.len() {
            tokio::select! {
                biased;
                () = stopped(&mut self.stop) => {
                    stop = true;
                    break;
                }
                told = self.told.recv() => match told {
                    Some(Told::Tools(tools)) => self.tools = tools,
                    Some(Told::Answer(id, result)) => {
                        if calls.iter().any(|c| c.id == id) {
                            got.entry(id).or_insert(result);
                        }
                    }
                    None => {
                        stop = true;
                        break;
                    }
                },
            }
        }
        let results = calls
            .iter()
            .map(|c| {
                ToolResult::from_answer(
                    c,
                    got.remove(&c.id).unwrap_or_else(|| Err(NOT_RUN.to_owned())),
                )
            })
            .collect();
        (results, stop)
    }
}

/// What a model is told of an input that is not JSON: the beginning of what it wrote, and what to do.
fn not_json(wrote: &str) -> String {
    let start: String = wrote.chars().take(300).collect();
    format!(
        "Girdi geçerli JSON değil, araç çalıştırılmadı. Yazdığın: {start}\nAynı aracı, girdisi tam ve geçerli bir JSON \
         nesnesi olacak biçimde yeniden çağır."
    )
}

/// Ends when the turn is stopped or dropped.
async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|s| *s).await;
}
