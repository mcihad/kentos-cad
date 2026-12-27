//! The drawing open in the KentOS desktop (docs/adr/0137): `desktop.attach`
//! connects to the desktop's agents' link (a Unix socket the user opens in
//! the Python tab) and gives a handle every drawing tool takes; their
//! requests go to the desktop, which answers on the drawing on the screen.
//!
//! The handle holds the drawing it was given (`document`, docs/adr/0351 §3): every request names it, so the user
//! bringing another drawing in front does not move the agent to it; a drawing closed is `document_closed`.
//!
//! The link is `masaustu.sock` in the user's runtime folder.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
#[cfg(unix)]
use std::time::Duration;

use serde_json::{Value, json};

/// The link's folder, as the desktop makes it: `$XDG_RUNTIME_DIR/kentos-cad`, else under the temporary folder in
/// this user's own folder.
fn folder() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .map_or_else(
            || std::env::temp_dir().join(format!("kentos-cad-{}", user_id())),
            |d| d.join("kentos-cad"),
        )
}

/// Where the desktop's link is: `KENTOS_DESKTOP` when it is set, else in the link's folder.
pub fn default_path() -> PathBuf {
    std::env::var_os("KENTOS_DESKTOP")
        .filter(|v| !v.is_empty())
        .map_or_else(|| folder().join("masaustu.sock"), PathBuf::from)
}

#[cfg(unix)]
fn user_id() -> u32 {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata("/proc/self").map_or(0, |m| m.uid())
}

#[cfg(not(unix))]
fn user_id() -> u32 {
    0
}

/// A connection to the desktop.
pub struct Desktop {
    #[cfg(unix)]
    reader: BufReader<std::os::unix::net::UnixStream>,
    #[cfg(unix)]
    writer: std::os::unix::net::UnixStream,
    next: u64,
    pub path: PathBuf,
    /// The drawing this handle works on, as the desktop's `hello` numbers it.
    pub document: Option<u64>,
}

impl Desktop {
    /// Connects to the link at `path`: a refusal says where to open it.
    #[cfg(unix)]
    pub fn connect(path: PathBuf) -> Result<Self, (String, String)> {
        let stream = std::os::unix::net::UnixStream::connect(&path).map_err(|e| {
            (
                "no_desktop".to_owned(),
                format!(
                    "{} açılamadı ({e}): KentOS masaüstünde Python sekmesinden “Ajanlara aç” ile bağlantıyı açın.",
                    path.display()
                ),
            )
        })?;
        // A desktop busy past this answers late: the call says so instead of hanging.
        let _ = stream.set_read_timeout(Some(Duration::from_secs(60)));
        let writer = stream
            .try_clone()
            .map_err(|e| ("no_desktop".to_owned(), format!("bağlantı kurulamadı: {e}")))?;
        Ok(Self {
            reader: BufReader::new(stream),
            writer,
            next: 0,
            path,
            document: None,
        })
    }

    #[cfg(not(unix))]
    pub fn connect(_path: PathBuf) -> Result<Self, (String, String)> {
        Err((
            "no_desktop".to_owned(),
            "Masaüstü bağlantısı bu işletim sisteminde henüz yok.".to_owned(),
        ))
    }

    /// Asks the desktop; its answer, or its refusal's code and message.
    #[cfg(unix)]
    pub fn ask(&mut self, method: &str, params: Value) -> Result<Value, (String, String)> {
        self.next += 1;
        let id = self.next;
        let gone = |e: std::io::Error| {
            (
                "desktop_gone".to_owned(),
                format!("Masaüstü bağlantısı kesildi ({e}); desktop.attach ile yeniden bağlanın."),
            )
        };
        let mut params = params;
        if let (Some(d), Some(fields)) = (self.document, params.as_object_mut()) {
            fields.entry("document").or_insert(json!(d));
        }
        let line = json!({ "id": id, "method": method, "params": params }).to_string();
        self.writer
            .write_all(line.as_bytes())
            .and_then(|()| self.writer.write_all(b"\n"))
            .and_then(|()| self.writer.flush())
            .map_err(gone)?;
        loop {
            let mut answer = String::new();
            let read = self.reader.read_line(&mut answer).map_err(gone)?;
            if read == 0 {
                return Err(gone(std::io::Error::from(
                    std::io::ErrorKind::UnexpectedEof,
                )));
            }
            let Ok(answer) = serde_json::from_str::<Value>(&answer) else {
                continue;
            };
            if answer.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            return if answer.get("ok") == Some(&json!(true)) {
                Ok(answer.get("result").cloned().unwrap_or(Value::Null))
            } else {
                Err((
                    answer
                        .get("code")
                        .and_then(Value::as_str)
                        .unwrap_or("desktop")
                        .to_owned(),
                    answer
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                ))
            };
        }
    }

    #[cfg(not(unix))]
    pub fn ask(&mut self, _method: &str, _params: Value) -> Result<Value, (String, String)> {
        Err((
            "no_desktop".to_owned(),
            "Masaüstü bağlantısı yok.".to_owned(),
        ))
    }
}

/// A desktop's drawing as the agents' tools' host (docs/adr/8056 §2): each request goes over the link; the desktop
/// answers it as an agent may see it and refuses what the program does not offer (docs/adr/8056 §1).
impl kentos_headless::agent_tools::Host for Desktop {
    fn request(
        &mut self,
        method: &str,
        params: &Value,
    ) -> Result<Value, kentos_headless::HeadlessError> {
        self.ask(method, params.clone())
            .map_err(|(code, message)| kentos_headless::HeadlessError::new(stable(&code), message))
    }
}

/// A desktop's refusal code as a host's stable one; another is the desktop's own (`desktop_refused`).
fn stable(code: &str) -> &'static str {
    const KNOWN: &[&str] = &[
        "not_offered",
        "busy",
        "closed",
        "no_document",
        "document_closed",
        "invalid_request",
        "invalid_input",
        "unknown_method",
        "unknown_command",
        "unknown_object",
        "values_withheld",
        // An extension's audit rules and commands (the desktop's extensions/audit_agents.rs, agent_runs.rs).
        "unknown_extension",
        "unknown_rule",
        "not_ready",
        "not_in_front",
        "stale_report",
        "unknown_finding",
        "not_written",
    ];
    KNOWN
        .iter()
        .find(|k| **k == code)
        .copied()
        .unwrap_or("desktop_refused")
}
