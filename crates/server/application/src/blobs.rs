//! The object store of file projects (docs/adr/0031, ADR 0012: content in
//! an object store, catalog and permissions in PostgreSQL). It is a folder of
//! the server (`KENTOS_BLOB_DIR`), or that folder and an S3-compatible bucket
//! (docs/adr/0885, TODOS.md SYNC-03) behind the same calls: then the folder is
//! where uploads arrive and objects are written first, and every kept object
//! (a revision, a checkpoint, an attachment, a job's file, a dossier's file, a
//! package, a picture) lives in the bucket; `open` and `fetch_local` bring one
//! down into the folder's `.cache` when a file is wanted.
//!
//! - An upload is written to `uploads/{tenant}/{project}/{upload}`, hashed
//!   while it arrives and cut off past its declared size. It is temporary:
//!   a file there older than two upload lifetimes belongs to no one and is
//!   removed whatever the database says.
//! - A committed revision is renamed to
//!   `revisions/{tenant}/{project}/{revision}-{sha256}` and never changes;
//!   the folder goes when the project is removed for good.
//! - A database project's checkpoint is written to
//!   `checkpoints/{tenant}/{project}/{checkpoint}-{sha256}` (docs/adr/0034)
//!   and never changes either.
//!
//! Keys are built here from ids and numbers only, so a key never leaves the
//! store's folder. Writes are flushed to disk before they are reported.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

// The bucket's calls (docs/adr/0885).
#[path = "blobs/remote.rs"]
mod remote;
use remote::Remote;
pub use remote::{S3Config, prefix_ok};

/// The folder the store keeps its objects in, and the bucket that keeps the kept ones when there is one.
#[derive(Clone, Debug)]
pub struct Blobs {
    root: PathBuf,
    remote: Option<Remote>,
}

/// Whether `key` is a kept object (not an upload arriving, not a package being written): what the bucket holds.
fn is_kept(key: &str) -> bool {
    !key.starts_with("uploads/") && !key.starts_with("extension-packages/staging/")
}

/// The folder a bucket's objects are brought down into, under the store's folder: no key has a `.` (`path`).
const CACHE: &str = ".cache";

/// Why an upload's bytes were not kept.
#[derive(Debug)]
pub enum WriteError {
    /// More bytes came than the upload declared.
    TooLarge {
        declared: u64,
    },
    /// The request's body broke off (the client went away, a proxy cut it).
    Interrupted(String),
    Io(io::Error),
}

impl From<io::Error> for WriteError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

/// Whether a write failed because the store had no room left (docs/adr/0739 §3): the disk is full (`ENOSPC`), a
/// quota is used up (`EDQUOT`) or a file may grow no more (`EFBIG`). The same request succeeds once room is made.
pub fn is_full(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded | io::ErrorKind::FileTooLarge
    ) || matches!(e.raw_os_error(), Some(28 | 122 | 27))
}

impl Blobs {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            remote: None,
        }
    }

    /// The folder `root` for uploads and writes, and `bucket` for the kept objects (docs/adr/0885).
    pub fn with_s3(root: impl Into<PathBuf>, bucket: &S3Config) -> io::Result<Self> {
        Ok(Self {
            root: root.into(),
            remote: Some(Remote::new(bucket)?),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Whether the bucket answers (a store without one: always); asked when the server starts, so a wrong address or
    /// key is said then, not at the first save.
    pub async fn reachable(&self) -> io::Result<()> {
        match &self.remote {
            Some(r) => r.reach().await,
            None => Ok(()),
        }
    }

    /// The biggest object the bucket copies by one request, made `bytes`: a test's way to copy a big object without
    /// writing gigabytes.
    #[doc(hidden)]
    pub fn copying_at_most(mut self, bytes: u64) -> Self {
        if let Some(r) = self.remote.as_mut() {
            r.copy_max = bytes;
        }
        self
    }

    /// Whether the kept objects are in a bucket.
    pub fn is_remote(&self) -> bool {
        self.remote.is_some()
    }

    /// Where the kept objects are, in words: the folder, or the bucket.
    pub fn place(&self) -> String {
        match &self.remote {
            Some(r) => format!("S3 kovası “{}”", r.bucket()),
            None => format!("klasör {}", self.root.display()),
        }
    }

    /// The bucket, when `key` is a kept object and there is one.
    fn kept(&self, key: &str) -> Option<&Remote> {
        self.remote.as_ref().filter(|_| is_kept(key))
    }

    /// Where a kept object of the bucket is brought down to.
    fn cached(&self, key: &str) -> io::Result<PathBuf> {
        self.path(key).map(|_| self.root.join(CACHE).join(key))
    }

    /// Every key the bucket holds (none without a bucket): what a check of a restored server lists beside the rows.
    pub async fn bucket_keys(&self) -> io::Result<Vec<String>> {
        let Some(r) = &self.remote else {
            return Ok(Vec::new());
        };
        Ok(r.list("").await?.into_iter().map(|o| o.key).collect())
    }

    /// `key`'s bytes written to the file `to` (a backup's copy): brought down from the bucket, or copied from the
    /// folder. Flushed to the disk.
    pub async fn fetch_to(&self, key: &str, to: &Path) -> io::Result<()> {
        let from = self.path(key)?;
        if let Some(r) = self.kept(key) {
            return r.get_to_file(key, to).await;
        }
        if let Some(dir) = to.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        tokio::fs::copy(&from, to).await?;
        tokio::fs::File::open(to).await?.sync_all().await
    }

    /// A file of the object `key` on this computer, for a process that reads it in place: the store's own file, or
    /// the bucket's object brought down into the folder's cache (once; it never changes).
    pub async fn fetch_local(&self, key: &str) -> io::Result<PathBuf> {
        let Some(r) = self.kept(key) else {
            return self.path(key);
        };
        let at = self.cached(key)?;
        if !tokio::fs::try_exists(&at).await? {
            r.get_to_file(key, &at).await?;
        }
        Ok(at)
    }

    pub fn upload_key(tenant: Uuid, project: Uuid, upload: Uuid) -> String {
        format!("uploads/{tenant}/{project}/{upload}")
    }

    pub fn revision_key(tenant: Uuid, project: Uuid, revision: i64, sha256: &str) -> String {
        format!("revisions/{tenant}/{project}/{revision:010}-{sha256}")
    }

    /// A database project's checkpoint (docs/adr/0034): its snapshot's object.
    pub fn checkpoint_key(tenant: Uuid, project: Uuid, checkpoint: Uuid, sha256: &str) -> String {
        format!("checkpoints/{tenant}/{project}/{checkpoint}-{sha256}")
    }

    /// A server job's staged artifact (docs/adr/0542).
    pub fn job_key(tenant: Uuid, project: Uuid, job: Uuid, sha256: &str) -> String {
        format!("jobs/{tenant}/{project}/{job}-{sha256}")
    }

    /// A file staged for a server job (docs/adr/0561 §1).
    pub fn job_input_key(tenant: Uuid, project: Uuid, input: Uuid, sha256: &str) -> String {
        format!("job-inputs/{tenant}/{project}/{input}-{sha256}")
    }

    /// A portal dossier's file (docs/adr/9000 §7): written once and never changed; removed with its dossier's draft.
    pub fn dossier_key(dossier: Uuid, file: Uuid) -> String {
        format!("dossiers/{dossier}/{file}")
    }

    /// An extension package's bytes (docs/adr/8059 §13), by the hex of its content digest: written once, never
    /// changed, shared by every release of that content.
    pub fn extension_package_key(digest_hex: &str) -> String {
        format!("extension-packages/sha256-{digest_hex}")
    }

    /// Where a package's bytes are written before they take their key.
    pub fn extension_package_staging_key(write: Uuid) -> String {
        format!("extension-packages/staging/{write}")
    }

    /// Where the object store keeps an object, for a process that reads it in place (a staged file is gigabytes at
    /// most: it is linked into a worker's folder, not read into memory).
    pub fn local_path(&self, key: &str) -> io::Result<PathBuf> {
        self.path(key)
    }

    fn path(&self, key: &str) -> io::Result<PathBuf> {
        // Keys are made above from ids, numbers and hex; anything else is a bug, never a path.
        let safe = !key.is_empty()
            && key.split('/').all(|part| {
                !part.is_empty()
                    && part != "."
                    && part != ".."
                    && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            });
        if !safe {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("geçersiz nesne anahtarı: {key}"),
            ));
        }
        Ok(self.root.join(key))
    }

    /// Starts writing an object; at most `declared` bytes are accepted. A kept object goes to the bucket when it is
    /// finished, written here first.
    pub async fn create(&self, key: &str, declared: u64) -> io::Result<BlobWriter> {
        let path = self.path(key)?;
        let upload = self.kept(key).map(|r| (r.clone(), key.to_owned()));
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let file = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .await?;
        Ok(BlobWriter {
            file,
            path,
            hasher: Sha256::new(),
            written: 0,
            declared,
            upload,
        })
    }

    /// How many bytes an object has (0 when there is none yet): an upload in parts so far.
    pub async fn len(&self, key: &str) -> io::Result<u64> {
        if let Some(r) = self.kept(key) {
            return Ok(r.size(key).await?.unwrap_or(0));
        }
        match tokio::fs::metadata(self.path(key)?).await {
            Ok(m) => Ok(m.len()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(0),
            Err(e) => Err(e),
        }
    }

    /// Adds `bytes` at the end of an object (made when there is none), flushed
    /// to the disk; returns its new length. The caller holds the upload's row
    /// lock, so two parts never interleave (upload_parts.rs). A part is kept
    /// whole or not at all: one that fails half written (a full disk) is cut
    /// off again, so the upload resumes at the length it had (docs/adr/0739 §3).
    pub async fn append(&self, key: &str, bytes: &[u8]) -> io::Result<u64> {
        let path = self.path(key)?;
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let mut file = tokio::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&path)
            .await?;
        let before = file.metadata().await?.len();
        // `flush` before `sync_data`: tokio's file writes on a blocking thread and says that write's failure (a full
        // disk) to the next write or flush only; `sync_data` waits for it and drops it.
        let written = async {
            file.write_all(bytes).await?;
            file.flush().await?;
            file.sync_data().await
        }
        .await;
        if let Err(e) = written {
            let _ = file.set_len(before).await;
            let _ = file.sync_data().await;
            return Err(e);
        }
        Ok(file.metadata().await?.len())
    }

    /// An object's SHA-256 (lowercase hex), read in parts.
    pub async fn sha256(&self, key: &str) -> io::Result<String> {
        self.measure(key).await.map(|(_, sha)| sha)
    }

    /// An object's size and SHA-256 (lowercase hex), read in parts (from the bucket in a stream).
    pub async fn measure(&self, key: &str) -> io::Result<(u64, String)> {
        use tokio::io::AsyncReadExt as _;
        let path = self.path(key)?;
        let mut hasher = Sha256::new();
        let size = match self.kept(key) {
            Some(r) => r.each_part(key, |part| hasher.update(part)).await?,
            None => {
                let mut file = tokio::fs::File::open(path).await?;
                let mut buf = vec![0u8; 1 << 20];
                let mut size = 0u64;
                loop {
                    let n = file.read(&mut buf).await?;
                    if n == 0 {
                        break;
                    }
                    hasher.update(&buf[..n]);
                    size += n as u64;
                }
                size
            }
        };
        let hex = hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        Ok((size, hex))
    }

    /// Reads an object whole.
    pub async fn read(&self, key: &str) -> io::Result<Vec<u8>> {
        let path = self.path(key)?;
        match self.kept(key) {
            Some(r) => r.bytes(key).await,
            None => tokio::fs::read(path).await,
        }
    }

    /// Opens an object for streaming it out. A bucket's object is brought down into a file of its own first, which
    /// goes as soon as it is open (the open file stays readable).
    pub async fn open(&self, key: &str) -> io::Result<tokio::fs::File> {
        let path = self.path(key)?;
        let Some(r) = self.kept(key) else {
            return tokio::fs::File::open(path).await;
        };
        let at = self
            .root
            .join(CACHE)
            .join("open")
            .join(uuid::Uuid::now_v7().to_string());
        r.get_to_file(key, &at).await?;
        let file = tokio::fs::File::open(&at).await;
        let _ = tokio::fs::remove_file(&at).await;
        file
    }

    /// Gives an object its final key: a rename in the same folder tree, then
    /// the new folder flushed, so the name survives a crash. An object
    /// already at its new key (moved by a commit that did not finish; a
    /// revision's key is its content's hash) is promoted already; one at
    /// neither key is `NotFound`.
    pub async fn promote(&self, from: &str, to: &str) -> io::Result<()> {
        if self.remote.is_some() && (is_kept(from) || is_kept(to)) {
            return self.promote_remote(from, to).await;
        }
        let (from, to) = (self.path(from)?, self.path(to)?);
        if let Some(dir) = to.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        if let Err(e) = tokio::fs::rename(&from, &to).await
            && (e.kind() != io::ErrorKind::NotFound || !tokio::fs::try_exists(&to).await?)
        {
            return Err(e);
        }
        if let Some(dir) = to.parent() {
            let dir = dir.to_path_buf();
            tokio::task::spawn_blocking(move || std::fs::File::open(dir)?.sync_all())
                .await
                .map_err(io::Error::other)??;
        }
        Ok(())
    }

    /// Gives an object a second key (a copied project's revision, a job's
    /// artifact taken from an earlier job): the same bytes under both, and
    /// neither ever changes. A hard link where the file system allows it,
    /// else a copy written beside and renamed into place; the new folder is
    /// flushed either way. An object already at `to` is kept: a revision's
    /// key carries its content's hash.
    ///
    /// The new key's change time is now (docs/adr/0739 §2): a link shares the
    /// old object's, and the cleanup takes an object still for an hour whose
    /// row is not written yet (it is, a moment after this) for an orphan.
    pub async fn share(&self, from: &str, to: &str) -> io::Result<()> {
        if let Some(r) = self.kept(to) {
            self.path(to)?;
            if r.size(to).await?.is_some() {
                return Ok(());
            }
            return match self.kept(from) {
                Some(_) => self.copy_kept(r, from, to).await,
                None => r.put_file(to, &self.path(from)?).await,
            };
        }
        let (from, to) = (self.path(from)?, self.path(to)?);
        let Some(dir) = to.parent().map(Path::to_path_buf) else {
            return Err(io::Error::other("nesne anahtarının klasörü yok"));
        };
        tokio::fs::create_dir_all(&dir).await?;
        match tokio::fs::hard_link(&from, &to).await {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(_) => {
                // A copy written beside, kept whole or not at all (a full disk leaves no half of it).
                let part = to.with_extension("part");
                let copied = async {
                    tokio::fs::copy(&from, &part).await?;
                    tokio::fs::File::open(&part).await?.sync_all().await?;
                    tokio::fs::rename(&part, &to).await
                }
                .await;
                if let Err(e) = copied {
                    let _ = tokio::fs::remove_file(&part).await;
                    return Err(e);
                }
            }
        }
        tokio::task::spawn_blocking(move || {
            std::fs::File::open(&to)?.set_modified(SystemTime::now())?;
            std::fs::File::open(dir)?.sync_all()
        })
        .await
        .map_err(io::Error::other)??;
        Ok(())
    }

    /// `promote` where the bucket holds one side: a written file goes up (and goes here), a kept object moves in the
    /// bucket (a copy, then the old key goes), one coming back to an upload comes down. As for a folder, an object
    /// already at its new key is promoted already; one at neither is `NotFound`.
    async fn promote_remote(&self, from: &str, to: &str) -> io::Result<()> {
        let Some(r) = self.remote.as_ref() else {
            return Err(io::Error::other("nesne deposunun kovası yok"));
        };
        let (here, there) = (self.path(from)?, self.path(to)?);
        match (is_kept(from), is_kept(to)) {
            (false, true) => {
                if tokio::fs::try_exists(&here).await? {
                    r.put_file(to, &here).await?;
                    tokio::fs::remove_file(&here).await
                } else if r.size(to).await?.is_some() {
                    Ok(())
                } else {
                    Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        format!("nesne yok: {from}"),
                    ))
                }
            }
            (true, true) => match r.size(from).await? {
                Some(_) => {
                    self.copy_kept(r, from, to).await?;
                    r.delete(from).await
                }
                None if r.size(to).await?.is_some() => Ok(()),
                None => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("nesne yok: {from}"),
                )),
            },
            (true, false) => match r.size(from).await? {
                Some(_) => {
                    r.get_to_file(from, &there).await?;
                    r.delete(from).await
                }
                None if tokio::fs::try_exists(&there).await? => Ok(()),
                None => Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("nesne yok: {from}"),
                )),
            },
            (false, false) => Err(io::Error::other("iki yerel anahtar kovaya gitmez")),
        }
    }

    /// A kept object's bytes under a second key of the bucket: one copy request, or, past what one copies, brought
    /// down into the folder and sent up again.
    async fn copy_kept(&self, r: &Remote, from: &str, to: &str) -> io::Result<()> {
        let size = r
            .size(from)
            .await?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, format!("nesne yok: {from}")))?;
        if size <= r.copy_max {
            return r.copy(from, to).await;
        }
        let at = self
            .root
            .join(CACHE)
            .join("open")
            .join(uuid::Uuid::now_v7().to_string());
        r.get_to_file(from, &at).await?;
        let sent = r.put_file(to, &at).await;
        let _ = tokio::fs::remove_file(&at).await;
        sent
    }

    /// Removes an object; one that is not there is already removed.
    pub async fn remove(&self, key: &str) -> io::Result<()> {
        if let Some(r) = self.kept(key) {
            r.delete(key).await?;
            let _ = tokio::fs::remove_file(self.cached(key)?).await;
        }
        match tokio::fs::remove_file(self.path(key)?).await {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Removes a project's revision objects numbered above `newest`, except
    /// `keep`: nothing committed them, a commit moved them and did not
    /// finish. The caller holds the project's lock, so no commit of it is
    /// under way. Returns how many went.
    pub async fn remove_revisions_after(
        &self,
        tenant: Uuid,
        project: Uuid,
        newest: i64,
        keep: &str,
    ) -> io::Result<usize> {
        let dir = self
            .root
            .join("revisions")
            .join(tenant.to_string())
            .join(project.to_string());
        let keep_key = keep;
        let keep = self.path(keep)?;
        let mut removed = 0;
        if let Some(r) = &self.remote {
            for o in r.list(&format!("revisions/{tenant}/{project}")).await? {
                let number = o
                    .key
                    .rsplit('/')
                    .next()
                    .and_then(|n| n.split_once('-'))
                    .and_then(|(n, _)| n.parse::<i64>().ok());
                if number.is_some_and(|n| n > newest) && o.key != keep_key {
                    r.delete(&o.key).await?;
                    removed += 1;
                }
            }
        }
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(removed),
            entries => entries?,
        };
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let number = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.split_once('-'))
                .and_then(|(n, _)| n.parse::<i64>().ok());
            if number.is_some_and(|n| n > newest) && path != keep {
                match tokio::fs::remove_file(&path).await {
                    Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                    _ => removed += 1,
                }
            }
        }
        Ok(removed)
    }

    /// Removes everything of a project removed for good.
    pub async fn remove_project(&self, tenant: Uuid, project: Uuid) -> io::Result<()> {
        for kind in [
            "uploads",
            "revisions",
            "checkpoints",
            "jobs",
            "attachments",
            "previews",
        ] {
            let dir = self
                .root
                .join(kind)
                .join(tenant.to_string())
                .join(project.to_string());
            match tokio::fs::remove_dir_all(&dir).await {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
            if let Some(r) = self.kept(&format!("{kind}/x")) {
                for o in r.list(&format!("{kind}/{tenant}/{project}")).await? {
                    r.delete(&o.key).await?;
                }
                let cached = self
                    .root
                    .join(CACHE)
                    .join(kind)
                    .join(tenant.to_string())
                    .join(project.to_string());
                let _ = tokio::fs::remove_dir_all(cached).await;
            }
        }
        Ok(())
    }

    /// The projects that have revisions or checkpoints in the store, as
    /// (tenant, project), whose folder has not changed for `settled`: a
    /// copy's folder is made just before its project's row is committed
    /// (docs/adr/0031), so a fresh folder may belong to a project that exists
    /// a moment later.
    pub async fn projects(&self, settled: Duration) -> io::Result<Vec<(Uuid, Uuid)>> {
        let mut found = Vec::new();
        let now = SystemTime::now();
        for kind in [
            "revisions",
            "checkpoints",
            "jobs",
            "attachments",
            "previews",
        ] {
            // The bucket's: a project's newest object is its folder's change (docs/adr/0885).
            if let Some(r) = self.kept(&format!("{kind}/x")) {
                let mut newest: Vec<((Uuid, Uuid), SystemTime)> = Vec::new();
                for o in r.list(kind).await? {
                    let mut parts = o.key.split('/').skip(1);
                    let (Some(t), Some(p)) = (parts.next(), parts.next()) else {
                        continue;
                    };
                    let (Ok(t), Ok(p)) = (Uuid::parse_str(t), Uuid::parse_str(p)) else {
                        continue;
                    };
                    match newest.iter_mut().find(|(k, _)| *k == (t, p)) {
                        Some((_, at)) => *at = (*at).max(o.modified),
                        None => newest.push(((t, p), o.modified)),
                    }
                }
                for (k, at) in newest {
                    let still = now.duration_since(at).is_ok_and(|d| d >= settled);
                    if still && !found.contains(&k) {
                        found.push(k);
                    }
                }
            }
            let Ok(mut tenants) = tokio::fs::read_dir(self.root.join(kind)).await else {
                continue;
            };
            while let Some(t) = tenants.next_entry().await? {
                let Some(tenant) = uuid_name(&t.path()) else {
                    continue;
                };
                let mut projects = tokio::fs::read_dir(t.path()).await?;
                while let Some(p) = projects.next_entry().await? {
                    let still = age(&p.metadata().await?, now).is_some_and(|d| d >= settled);
                    if let (Some(project), true) = (uuid_name(&p.path()), still)
                        && !found.contains(&(tenant, project))
                    {
                        found.push((tenant, project));
                    }
                }
            }
        }
        Ok(found)
    }

    /// The checkpoint objects unchanged for `settled`, as (checkpoint id,
    /// key): a snapshot's object is written a moment before its row is
    /// committed, and one whose row never was belongs to nothing.
    pub async fn checkpoint_objects(&self, settled: Duration) -> io::Result<Vec<(Uuid, String)>> {
        self.objects_in("checkpoints", settled).await
    }

    /// The server jobs' artifacts unchanged for `settled`, as (job id, key): an artifact is written before its job is
    /// finished, and one whose finish never came (a lost lease, a cancel, a refused commit) belongs to nothing.
    pub async fn job_objects(&self, settled: Duration) -> io::Result<Vec<(Uuid, String)>> {
        self.objects_in("jobs", settled).await
    }

    /// The staged files unchanged for `settled`, as (staged file id, key): one whose row is gone belongs to nothing.
    pub async fn job_input_objects(&self, settled: Duration) -> io::Result<Vec<(Uuid, String)>> {
        self.objects_in("job-inputs", settled).await
    }

    async fn objects_in(&self, kind: &str, settled: Duration) -> io::Result<Vec<(Uuid, String)>> {
        let mut found = Vec::new();
        let now = SystemTime::now();
        if let Some(r) = self.kept(&format!("{kind}/x")) {
            for o in r.list(kind).await? {
                let name = o.key.rsplit('/').next().unwrap_or_default();
                let id = name
                    .split_once('-')
                    .and_then(|_| name.get(..36))
                    .and_then(|id| Uuid::parse_str(id).ok());
                let still = now.duration_since(o.modified).is_ok_and(|d| d >= settled);
                if let (Some(id), true) = (id, still) {
                    found.push((id, o.key.clone()));
                }
            }
        }
        let Ok(mut tenants) = tokio::fs::read_dir(self.root.join(kind)).await else {
            return Ok(found);
        };
        while let Some(t) = tenants.next_entry().await? {
            let Some(tenant) = uuid_name(&t.path()) else {
                continue;
            };
            let mut projects = tokio::fs::read_dir(t.path()).await?;
            while let Some(p) = projects.next_entry().await? {
                let Some(project) = uuid_name(&p.path()) else {
                    continue;
                };
                let mut objects = tokio::fs::read_dir(p.path()).await?;
                while let Some(o) = objects.next_entry().await? {
                    let name = o.file_name().to_string_lossy().into_owned();
                    let id = name
                        .split_once('-')
                        .and_then(|_| name.get(..36))
                        .and_then(|id| Uuid::parse_str(id).ok());
                    let still = age(&o.metadata().await?, now).is_some_and(|d| d >= settled);
                    if let (Some(id), true) = (id, still) {
                        found.push((id, format!("{kind}/{tenant}/{project}/{name}")));
                    }
                }
            }
        }
        Ok(found)
    }

    /// Removes upload files older than `age`: an upload lives
    /// `UPLOAD_LIFETIME_HOURS` (its row goes then), so a file much older than
    /// that is no one's. Returns how many went.
    pub async fn sweep_uploads(&self, age: Duration) -> io::Result<usize> {
        let root = self.root.join("uploads");
        // A bucket's object brought down for one reading, left by a crash between its download and its opening.
        let opened = self.root.join(CACHE).join("open");
        tokio::task::spawn_blocking(move || Ok(sweep(&root, age)? + sweep(&opened, age)?))
            .await
            .map_err(io::Error::other)?
    }
}

/// How long ago something last changed (none when the clock or the file system cannot say).
fn age(meta: &std::fs::Metadata, now: SystemTime) -> Option<Duration> {
    meta.modified()
        .ok()
        .and_then(|m| now.duration_since(m).ok())
}

fn uuid_name(path: &Path) -> Option<Uuid> {
    path.file_name()?
        .to_str()
        .and_then(|n| Uuid::parse_str(n).ok())
}

fn sweep(dir: &Path, age: Duration) -> io::Result<usize> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(0);
    };
    let now = SystemTime::now();
    let mut removed = 0;
    for entry in entries {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            removed += sweep(&entry.path(), age)?;
            // An emptied folder goes too; one still in use stays (removing it fails).
            let _ = std::fs::remove_dir(entry.path());
        } else if meta
            .modified()
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .is_some_and(|d| d >= age)
        {
            std::fs::remove_file(entry.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

/// An object being written: hashed as it goes, cut off past its declared size.
pub struct BlobWriter {
    file: tokio::fs::File,
    path: PathBuf,
    hasher: Sha256,
    written: u64,
    declared: u64,
    /// The bucket and key the object goes to when finished (docs/adr/0885).
    upload: Option<(Remote, String)>,
}

impl BlobWriter {
    pub async fn write(&mut self, chunk: &[u8]) -> Result<(), WriteError> {
        self.written += chunk.len() as u64;
        if self.written > self.declared {
            return Err(WriteError::TooLarge {
                declared: self.declared,
            });
        }
        self.hasher.update(chunk);
        self.file.write_all(chunk).await?;
        Ok(())
    }

    /// Flushes the bytes to disk; returns how many there were and their SHA-256 (hex). An object that cannot be
    /// flushed (a full disk can say so only here) is removed: nothing half written stays.
    pub async fn finish(mut self) -> io::Result<(u64, String)> {
        let flushed = async {
            self.file.flush().await?;
            self.file.sync_all().await
        }
        .await;
        if let Err(e) = flushed {
            let _ = tokio::fs::remove_file(&self.path).await;
            return Err(e);
        }
        // A kept object goes to the bucket now; written here, it is no one's after.
        if let Some((r, key)) = &self.upload {
            let sent = r.put_file(key, &self.path).await;
            let _ = tokio::fs::remove_file(&self.path).await;
            sent?;
        }
        let digest = self.hasher.finalize();
        let hex = digest.iter().map(|b| format!("{b:02x}")).collect();
        Ok((self.written, hex))
    }

    /// Where the object is, for removing a failed one.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (Blobs, PathBuf) {
        let dir = std::env::temp_dir().join(format!("kentos-blobs-{}", Uuid::now_v7()));
        (Blobs::new(&dir), dir)
    }

    /// A key given to an old object is new to the cleanup (docs/adr/0739 §2): the link shares the object's change time,
    /// which `share` makes now, so the cleanup's “still for an hour” rule cannot take it before its row is written.
    #[tokio::test]
    async fn a_shared_key_is_fresh_to_the_cleanup() {
        let (blobs, dir) = store();
        let (t, p) = (Uuid::now_v7(), Uuid::now_v7());
        let old = Blobs::job_key(t, p, Uuid::now_v7(), &"a".repeat(64));
        let mut w = blobs.create(&old, 3).await.unwrap();
        w.write(b"abc").await.unwrap();
        w.finish().await.unwrap();
        let hours_ago = SystemTime::now() - Duration::from_secs(2 * 3600);
        std::fs::File::open(blobs.path(&old).unwrap())
            .unwrap()
            .set_modified(hours_ago)
            .unwrap();
        let settled = Duration::from_secs(3600);
        assert_eq!(blobs.job_objects(settled).await.unwrap().len(), 1);
        let new = Blobs::job_key(t, p, Uuid::now_v7(), &"a".repeat(64));
        blobs.share(&old, &new).await.unwrap();
        let still: Vec<String> = blobs
            .job_objects(settled)
            .await
            .unwrap()
            .into_iter()
            .map(|(_, k)| k)
            .collect();
        assert!(!still.contains(&new), "{still:?}");
        assert_eq!(blobs.read(&new).await.unwrap(), b"abc");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A write the disk refuses is said as a full disk (docs/adr/0739 §3), not lost in tokio's background write: Linux's
    /// `/dev/full` answers every write with ENOSPC. An object whose key leads there is appended to, then written whole.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_refused_write_says_the_disk_is_full() {
        let (blobs, dir) = store();
        let key = "uploads/dolu";
        let path = blobs.path(key).unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("/dev/full", &path).unwrap();
        let e = blobs.append(key, &[7u8; 70_000]).await.unwrap_err();
        assert!(is_full(&e), "{e:?}");
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink("/dev/full", &path).unwrap();
        let mut w = blobs.create(key, 70_000).await.unwrap();
        // The writer may take the bytes into tokio's buffer; the disk's refusal comes at the latest at the finish.
        match w.write(&[7u8; 70_000]).await {
            Err(WriteError::Io(e)) => assert!(is_full(&e), "{e:?}"),
            Err(other) => panic!("{other:?}"),
            Ok(()) => {
                let e = w.finish().await.unwrap_err();
                assert!(is_full(&e), "{e:?}");
            }
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn an_object_is_hashed_cut_off_promoted_and_removed() {
        let (blobs, dir) = store();
        let (t, p, u) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let key = Blobs::upload_key(t, p, u);
        let mut w = blobs.create(&key, 3).await.unwrap();
        w.write(b"abc").await.unwrap();
        let (size, sha) = w.finish().await.unwrap();
        assert_eq!(
            (size, sha.as_str()),
            (
                3,
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
            )
        );
        let mut w = blobs.create(&key, 2).await.unwrap();
        assert!(matches!(
            w.write(b"abc").await,
            Err(WriteError::TooLarge { declared: 2 })
        ));
        let final_key = Blobs::revision_key(t, p, 1, &sha);
        let mut w = blobs.create(&key, 3).await.unwrap();
        w.write(b"abc").await.unwrap();
        w.finish().await.unwrap();
        blobs.promote(&key, &final_key).await.unwrap();
        assert_eq!(blobs.read(&final_key).await.unwrap(), b"abc");
        // Again (a commit that moved it and did not finish): already there. From neither key: missing.
        blobs.promote(&key, &final_key).await.unwrap();
        let nowhere = Blobs::revision_key(t, p, 2, &sha);
        assert_eq!(
            blobs.promote(&key, &nowhere).await.unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert_eq!(blobs.projects(Duration::ZERO).await.unwrap(), vec![(t, p)]);
        // A folder that changed within the hour is left alone.
        assert!(
            blobs
                .projects(Duration::from_secs(3600))
                .await
                .unwrap()
                .is_empty()
        );
        // Objects above the newest committed revision go, but for the one kept.
        for (n, content) in [(2, "b"), (3, "c")] {
            let mut w = blobs
                .create(&Blobs::revision_key(t, p, n, content), 1)
                .await
                .unwrap();
            w.write(content.as_bytes()).await.unwrap();
            w.finish().await.unwrap();
        }
        let kept = Blobs::revision_key(t, p, 3, "c");
        assert_eq!(
            blobs.remove_revisions_after(t, p, 1, &kept).await.unwrap(),
            1
        );
        assert_eq!(blobs.read(&final_key).await.unwrap(), b"abc");
        assert_eq!(blobs.read(&kept).await.unwrap(), b"c");
        assert!(
            blobs
                .read(&Blobs::revision_key(t, p, 2, "b"))
                .await
                .is_err()
        );
        blobs.remove_project(t, p).await.unwrap();
        assert!(blobs.read(&final_key).await.is_err());
        blobs.remove(&final_key).await.unwrap();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn keys_never_leave_the_folder() {
        let (blobs, _) = store();
        for bad in ["../x", "uploads/../../etc", "", "a//b", "a/./b", "a b"] {
            assert!(blobs.read(bad).await.is_err(), "{bad}");
            assert!(blobs.create(bad, 1).await.is_err(), "{bad}");
        }
    }

    #[tokio::test]
    async fn old_upload_files_are_swept() {
        let (blobs, dir) = store();
        let key = Blobs::upload_key(Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let mut w = blobs.create(&key, 1).await.unwrap();
        w.write(b"x").await.unwrap();
        w.finish().await.unwrap();
        assert_eq!(
            blobs
                .sweep_uploads(Duration::from_secs(3600))
                .await
                .unwrap(),
            0
        );
        assert_eq!(blobs.sweep_uploads(Duration::ZERO).await.unwrap(), 1);
        assert!(blobs.read(&key).await.is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
