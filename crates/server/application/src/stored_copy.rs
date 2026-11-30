//! A stored copy (a file project's revision, a checkpoint) as its caller may take it (docs/adr/0743 §7). Whoever designs
//! forms and works on the objects takes it as it was written. Anyone else takes it cut when it carries what they may
//! not read: the fields today's forms or the copy's own forms mark `redact` (from the attributes and from the words of
//! texts and tables, `form_guard::cut_all`), and the künye's personal particulars when they do not work on the objects
//! (docs/adr/8100). A cut copy is a reading copy: its bytes are not the revision's, and the server refuses a file
//! commit by whoever would take its base cut (`refuse_cut_base`), since a save from it would drop the hidden values.

use kentos_contracts::DocumentSnapshotV2;
use kentos_forms::reach::{Caller, Reach};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt as _, AsyncSeekExt as _};

use crate::access::ProjectAccess;
use crate::error::{AppError, AppResult};
use crate::identity::Actor;

/// A stored copy as its caller takes it.
#[derive(Debug)]
pub enum Copy {
    /// As it was written, the file at its start.
    Whole(tokio::fs::File),
    /// Cut for the caller: its bytes and their SHA-256 (the copy's entity tag).
    Cut { bytes: Vec<u8>, sha256: String },
}

impl Copy {
    /// Its bytes, read whole.
    pub async fn into_bytes(self) -> std::io::Result<Vec<u8>> {
        match self {
            Copy::Whole(mut file) => {
                let mut bytes = Vec::new();
                file.read_to_end(&mut bytes).await?;
                Ok(bytes)
            }
            Copy::Cut { bytes, .. } => Ok(bytes),
        }
    }

    /// Whether it was cut for its caller.
    pub fn is_cut(&self) -> bool {
        matches!(self, Copy::Cut { .. })
    }
}

/// What a cut needs, off the async threads: today's forms read for the caller, who the caller is.
#[derive(Clone, Debug)]
pub(crate) struct Cutter {
    today: Reach,
    caller: Caller,
    actor: Actor,
    sees_particulars: bool,
}

impl Cutter {
    /// The cut of `access`, with `today` its reading of the project's forms as they are now.
    pub(crate) fn of(access: &ProjectAccess, today: Reach) -> Self {
        Self {
            today,
            caller: crate::projects::caller_of(access),
            actor: access.actor.clone(),
            sees_particulars: access.sees_particulars(),
        }
    }

    /// Whether no copy is ever cut for this caller: it designs forms and sees the particulars.
    pub(crate) fn never_cuts(&self) -> bool {
        self.caller.designs && self.sees_particulars
    }

    /// What tells this caller's cut apart from another's, for whatever is kept of it (a picture): the stamp of
    /// today's reading and whether the particulars are seen. A copy's own forms are the copy's, kept under its digest.
    pub(crate) fn stamp(&self) -> String {
        format!(
            "{};particulars={}",
            self.today.stamp(),
            self.sees_particulars
        )
    }

    /// Cuts `doc` for the caller: by today's forms and by the copy's own (a field marked in either is cut), and the
    /// particulars. Whether the copy is cut: a form marks a field this caller may not take, or the particulars went.
    pub(crate) fn cut(&self, doc: &mut DocumentSnapshotV2) -> bool {
        let mut cut = false;
        if !self.caller.designs {
            let variables = crate::form_guard::variables_for(&doc.name, &doc.settings, &self.actor);
            let own =
                crate::form_guard::reach_with(&doc.settings, &doc.layers, &variables, self.caller);
            for reach in [&self.today, &own] {
                if !reach.whole_copy_ok() {
                    let entities = std::mem::take(&mut doc.entities);
                    doc.entities = crate::form_guard::cut_all(entities, reach);
                    cut = true;
                }
            }
        }
        if !self.sees_particulars
            && (doc.settings.has_particulars()
                || doc.sheets.as_ref().is_some_and(|s| s.has_particulars()))
        {
            doc.settings.cut_particulars();
            if let Some(sheets) = doc.sheets.as_mut() {
                sheets.cut_particulars();
            }
            cut = true;
        }
        cut
    }
}

/// The stored copy in `file` as `cutter`'s caller takes it: whole, or cut and written anew.
pub(crate) async fn for_caller(cutter: Cutter, mut file: tokio::fs::File) -> AppResult<Copy> {
    if cutter.never_cuts() {
        return Ok(Copy::Whole(file));
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .map_err(AppError::Storage)?;
    file.seek(std::io::SeekFrom::Start(0))
        .await
        .map_err(AppError::Storage)?;
    match cut_bytes(cutter, bytes).await? {
        Some((bytes, sha256)) => Ok(Copy::Cut { bytes, sha256 }),
        None => Ok(Copy::Whole(file)),
    }
}

/// `bytes` cut for `cutter`'s caller and their SHA-256; `None` when nothing in them is cut.
async fn cut_bytes(cutter: Cutter, bytes: Vec<u8>) -> AppResult<Option<(Vec<u8>, String)>> {
    // The drawing and its bytes are in memory together: as many at once as uploads are verified.
    let _turn = crate::files::verifying()
        .acquire()
        .await
        .map_err(|e| AppError::Storage(std::io::Error::other(e)))?;
    tokio::task::spawn_blocking(move || {
        let mut doc = kentos_kcad::decode(&bytes)
            .map_err(|e| AppError::invalid(format!("Saklanan kopya okunamadı: {}", e.message)))?;
        if !cutter.cut(&mut doc) {
            return Ok(None);
        }
        let name = doc.name.clone();
        let bytes = kentos_kcad::encode_verified(&doc).map_err(|e| {
            AppError::invalid(format!(
                "“{name}” projesinin kesilmiş kopyası yazılamadı: {}",
                e.message
            ))
        })?;
        let sha256 = Sha256::digest(&bytes)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok(Some((bytes, sha256)))
    })
    .await
    .map_err(|e| AppError::Storage(std::io::Error::other(e)))?
}

/// Refuses a file commit by `cutter`'s caller over `base` (the revision it is based on) when the caller takes that
/// revision cut: its save would lack the values it never had, and they would be gone from the project.
pub(crate) async fn refuse_cut_base(cutter: Cutter, base: Vec<u8>, name: &str) -> AppResult<()> {
    if cutter.never_cuts() {
        return Ok(());
    }
    let _turn = crate::files::verifying()
        .acquire()
        .await
        .map_err(|e| AppError::Storage(std::io::Error::other(e)))?;
    let cut = tokio::task::spawn_blocking(move || {
        kentos_kcad::decode(&base)
            .map(|mut doc| cutter.cut(&mut doc))
            .map_err(|e| AppError::invalid(format!("Saklanan revizyon okunamadı: {}", e.message)))
    })
    .await
    .map_err(|e| AppError::Storage(std::io::Error::other(e)))??;
    if cut {
        return Err(AppError::forbidden(format!(
            "“{name}” projesinin son revizyonu size gizli alanları kesilmiş bir kopya olarak verilir; onunla kaydedilseydi \
             gizli değerler projeden silinirdi. Bu projede revizyonu formları tasarlayanlar kaydeder. Değişikliklerinizi \
             ayrı bir dosya olarak saklayın ya da proje sahibinden isteyin."
        )));
    }
    Ok(())
}
