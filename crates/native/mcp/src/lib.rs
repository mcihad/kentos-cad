//! KentOS's MCP server (docs/adr/0133): the drawing commands of the command
//! catalog, a drawing's queries and its DWG and DXF files as tools an AI agent
//! calls over stdio, on the headless command host (`kentos-headless`).
//!
//! - [`Server::handle`] answers one JSON-RPC message: MCP 2026-07-28's
//!   per-request `_meta` (stateless, `server/discover`) and, for older
//!   clients, the `initialize` handshake of 2025-11-25 and before.
//! - Drawings are named by handles a tool gives (`drawing.new`,
//!   `drawing.open`) and every later call passes: the protocol keeps no
//!   session.
//! - A command's refusal is a tool result with `isError`, its code and the
//!   field it is about, so the model can correct itself; an unknown tool or
//!   a malformed request is a JSON-RPC error.
//! - `desktop.attach` gives a handle on the drawing open in the KentOS
//!   desktop, through the link the user opens there (`desktop`, docs/adr/0137);
//!   KentOS Mimari's is named by `program`.
//! - `kentos://extensions/installed` is the user's installed extensions and what
//!   they add (`extensions`); a client watching it
//!   hears when it changes ([`Server::notices`]: `subscriptions/listen` of
//!   2026-07-28, `resources/subscribe` before).
//! - `kentos://sdk/ai-kek-pack` is what an agent writing an extension reads
//!   first: the SDK's guide, signatures, capabilities, contributions and a
//!   working example (docs/adr/8057 §20); `kentos://sdk/llms.txt` is the
//!   same as one Markdown file (§77).
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

mod desktop;
mod extensions;
mod prompts;
mod server;
mod tools;

pub use server::{LEGACY, MODERN, NAME, Profile, Server};
