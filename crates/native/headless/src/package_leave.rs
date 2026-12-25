//! What a package leaves out (`leaveOut`, docs/adr/0596 §3), each entry checked against the drawing, and the temporary
//! folder its open files are made in.

use std::collections::BTreeSet;
use std::path::PathBuf;

use kentos_commands::{CommandError, codes};
use kentos_domain::{Document, Uuid};

use crate::file_commands::Refused;

fn refuse(code: &str, message: impl Into<String>, path: &str) -> Refused {
    Box::new(CommandError {
        code: code.to_owned(),
        message: message.into(),
        path: Some(path.to_owned()),
        ..Default::default()
    })
}

/// What `leaveOut` names, each checked against the drawing.
#[derive(Default)]
pub(crate) struct Leave {
    /// Objects' lasting ids.
    pub objects: BTreeSet<String>,
    /// External references' names.
    pub xrefs: BTreeSet<String>,
}

impl Leave {
    /// The entries read; one that names no object or external reference is refused at its place.
    pub(crate) fn read(doc: &Document, entries: &[String]) -> Result<Self, Refused> {
        let mut out = Leave::default();
        for (i, entry) in entries.iter().enumerate() {
            if let Some(name) = entry.strip_prefix("xref:") {
                if !doc
                    .blocks()
                    .iter()
                    .any(|b| b.xref.is_some() && b.name == name)
                {
                    return Err(refuse(
                        codes::INVALID_INPUT,
                        format!(
                            "“{name}” adlı bir dış başvuru yok; dışarıda bırakılacak dış başvuruyu adıyla (xref:ad) verin."
                        ),
                        &format!("leaveOut[{i}]"),
                    ));
                }
                out.xrefs.insert(name.to_owned());
            } else if Uuid::parse_str(entry)
                .ok()
                .and_then(|u| doc.slot_of(u))
                .is_some()
            {
                out.objects.insert(entry.clone());
            } else {
                return Err(refuse(
                    codes::INVALID_INPUT,
                    format!(
                        "“{entry}” bir nesnenin kalıcı kimliği ya da bir dış başvuru (xref:ad) değil; dışarıda yalnız \
                         bunlar bırakılır."
                    ),
                    &format!("leaveOut[{i}]"),
                ));
            }
        }
        Ok(out)
    }
}

/// The folder a plan's open files are made in, removed with them when the plan goes.
pub(crate) struct Scratch(pub PathBuf);

impl Scratch {
    pub(crate) fn new() -> Result<Self, Refused> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "kentos-paket-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| {
            refuse(
                codes::FILE_UNWRITABLE,
                format!("{} açılamadı: {e}", dir.display()),
                "path",
            )
        })?;
        Ok(Scratch(dir))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
