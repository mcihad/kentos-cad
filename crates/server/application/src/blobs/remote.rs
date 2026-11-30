//! The kept objects in an S3-compatible bucket (docs/adr/0885): the calls the object store makes of it, each an
//! `io::Error` when it fails (a missing object `NotFound`, as a missing file is), so the store's callers see one kind
//! of failure whichever holds the bytes. Objects go up in parts and come down in a stream: a file of gigabytes is never
//! held in memory whole.

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use futures_util::StreamExt;
use object_store::aws::AmazonS3Builder;
use object_store::path::Path as Key;
use object_store::prefix::PrefixStore;
use object_store::{ObjectStore, ObjectStoreExt, PutPayload, WriteMultipart};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Where the kept objects are: an S3-compatible bucket (a cloud provider's, or one the organisation runs). The key
/// pair is given or, when it is not, taken as the provider's tools take it (`AWS_ACCESS_KEY_ID` and
/// `AWS_SECRET_ACCESS_KEY` of the process, or the machine's role).
#[derive(Clone, PartialEq, Eq)]
pub struct S3Config {
    pub bucket: String,
    /// The service's address (`https://s3.example.com`); none: the provider's own, by its region.
    pub endpoint: Option<String>,
    /// `us-east-1` when none is given.
    pub region: Option<String>,
    /// Plain `http://` to the endpoint (a service on this computer); never for one on the network.
    pub allow_http: bool,
    pub access_key_id: Option<String>,
    pub secret_access_key: Option<String>,
    /// The part of the bucket this server's objects are under (`kentos/uretim`): servers sharing a bucket keep apart.
    /// Parts of letters, digits and `-`, joined by `/`.
    pub prefix: Option<String>,
}

/// Whether `prefix` is parts of letters, digits and `-` joined by `/` (a key's own rule).
pub fn prefix_ok(prefix: &str) -> bool {
    !prefix.is_empty()
        && prefix
            .split('/')
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
}

impl std::fmt::Debug for S3Config {
    // The secret is never written: a configuration is logged when the server starts.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("S3Config")
            .field("bucket", &self.bucket)
            .field("endpoint", &self.endpoint)
            .field("region", &self.region)
            .field("allow_http", &self.allow_http)
            .field("prefix", &self.prefix)
            .field("access_key_id", &self.access_key_id)
            .field(
                "secret_access_key",
                &self.secret_access_key.as_ref().map(|_| "…"),
            )
            .finish()
    }
}

/// The bucket and its client.
#[derive(Clone, Debug)]
pub(super) struct Remote {
    store: Arc<dyn ObjectStore>,
    bucket: String,
    /// The biggest object one copy request copies here ([`COPY_MAX`]; a test makes it small).
    pub(super) copy_max: u64,
}

/// The size of a part an object goes up in, at least: S3 takes parts of 5 MiB and more, but the last.
const PART: usize = 8 * 1024 * 1024;
/// The parts one object goes up in, at most: S3 takes 10 000; a big file's parts are made bigger to stay under.
const PARTS: u64 = 9_000;
/// The biggest object one copy request copies (S3: 5 GB); a bigger one is brought down and sent up again.
const COPY_MAX: u64 = 5_000_000_000;

fn failed(e: object_store::Error) -> io::Error {
    match e {
        object_store::Error::NotFound { .. } => {
            io::Error::new(io::ErrorKind::NotFound, e.to_string())
        }
        other => io::Error::other(format!("Nesne deposu (S3): {other}")),
    }
}

/// An object as the bucket lists it.
pub(super) struct Listed {
    pub key: String,
    pub modified: SystemTime,
}

impl Remote {
    pub(super) fn new(config: &S3Config) -> io::Result<Self> {
        let mut b = AmazonS3Builder::from_env()
            .with_bucket_name(&config.bucket)
            .with_region(config.region.as_deref().unwrap_or("us-east-1"))
            .with_allow_http(config.allow_http);
        if let Some(e) = &config.endpoint {
            b = b.with_endpoint(e);
        }
        if let (Some(id), Some(secret)) = (&config.access_key_id, &config.secret_access_key) {
            b = b.with_access_key_id(id).with_secret_access_key(secret);
        }
        let store = b.build().map_err(failed)?;
        let (store, bucket): (Arc<dyn ObjectStore>, String) = match config.prefix.as_deref() {
            Some(p) if !prefix_ok(p) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!(
                        "kovanın öneki geçersiz: “{p}” (harf, rakam ve - ile / ayrılmış parçalar)"
                    ),
                ));
            }
            Some(p) => (
                Arc::new(PrefixStore::new(store, p)),
                format!("{}/{p}", config.bucket),
            ),
            None => (Arc::new(store), config.bucket.clone()),
        };
        Ok(Self {
            store,
            bucket,
            copy_max: COPY_MAX,
        })
    }

    /// Whether the bucket takes, gives and removes an object with this key pair: a small one written, read and removed.
    /// Asking for a missing key is no test: a bucket that is not there answers it as a missing object does.
    pub(super) async fn reach(&self) -> io::Result<()> {
        let key = Key::from(format!("kentos-yoklama/{}", uuid::Uuid::now_v7()));
        let said = |e: object_store::Error| io::Error::other(format!("Nesne deposu (S3): {e}"));
        self.store
            .put(&key, PutPayload::from_static(b"yoklama"))
            .await
            .map_err(said)?;
        self.store.head(&key).await.map_err(said)?;
        self.store.delete(&key).await.map_err(said)
    }

    /// The bucket's name, for the words of a report.
    pub(super) fn bucket(&self) -> &str {
        &self.bucket
    }

    /// The file at `path` kept as `key`, sent in parts.
    pub(super) async fn put_file(&self, key: &str, path: &Path) -> io::Result<()> {
        let mut file = tokio::fs::File::open(path).await?;
        let len = file.metadata().await?.len();
        let part = (len.div_ceil(PARTS) as usize).max(PART);
        let upload = self
            .store
            .put_multipart(&Key::from(key))
            .await
            .map_err(failed)?;
        let mut w = WriteMultipart::new_with_chunk_size(upload, part);
        let mut buf = vec![0u8; PART];
        loop {
            let n = file.read(&mut buf).await?;
            if n == 0 {
                break;
            }
            // At most a few parts on their way at once: the memory a big file takes stays bounded.
            w.wait_for_capacity(4).await.map_err(failed)?;
            w.write(&buf[..n]);
        }
        w.finish().await.map_err(failed)?;
        Ok(())
    }

    /// `key`'s bytes written to `path` (beside it first, then renamed into place: a broken download leaves nothing).
    pub(super) async fn get_to_file(&self, key: &str, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            tokio::fs::create_dir_all(dir).await?;
        }
        let part = path.with_extension(format!("part-{}", uuid::Uuid::now_v7()));
        let fetched = async {
            let mut stream = self
                .store
                .get(&Key::from(key))
                .await
                .map_err(failed)?
                .into_stream();
            let mut out = tokio::fs::File::create(&part).await?;
            while let Some(chunk) = stream.next().await {
                out.write_all(&chunk.map_err(failed)?).await?;
            }
            out.flush().await?;
            out.sync_all().await?;
            tokio::fs::rename(&part, path).await
        }
        .await;
        if fetched.is_err() {
            let _ = tokio::fs::remove_file(&part).await;
        }
        fetched
    }

    /// `key`'s bytes, whole.
    pub(super) async fn bytes(&self, key: &str) -> io::Result<Vec<u8>> {
        let got = self.store.get(&Key::from(key)).await.map_err(failed)?;
        Ok(got.bytes().await.map_err(failed)?.to_vec())
    }

    /// `key`'s bytes read in a stream, each part given to `each`.
    pub(super) async fn each_part(
        &self,
        key: &str,
        mut each: impl FnMut(&[u8]),
    ) -> io::Result<u64> {
        let mut stream = self
            .store
            .get(&Key::from(key))
            .await
            .map_err(failed)?
            .into_stream();
        let mut n = 0u64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(failed)?;
            n += chunk.len() as u64;
            each(&chunk);
        }
        Ok(n)
    }

    /// `key`'s size; none when there is no such object.
    pub(super) async fn size(&self, key: &str) -> io::Result<Option<u64>> {
        match self.store.head(&Key::from(key)).await {
            Ok(m) => Ok(Some(m.size)),
            Err(object_store::Error::NotFound { .. }) => Ok(None),
            Err(e) => Err(failed(e)),
        }
    }

    /// Removes `key`; one that is not there is removed already.
    pub(super) async fn delete(&self, key: &str) -> io::Result<()> {
        match self.store.delete(&Key::from(key)).await {
            Ok(()) | Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(e) => Err(failed(e)),
        }
    }

    /// The same bytes under `to` too, by one copy request: `from` is at most `copy_max` bytes.
    pub(super) async fn copy(&self, from: &str, to: &str) -> io::Result<()> {
        self.store
            .copy(&Key::from(from), &Key::from(to))
            .await
            .map_err(failed)
    }

    /// The objects whose keys start with `prefix/` (every one for an empty prefix).
    pub(super) async fn list(&self, prefix: &str) -> io::Result<Vec<Listed>> {
        let mut out = Vec::new();
        let prefix = (!prefix.is_empty()).then(|| Key::from(prefix));
        let mut stream = self.store.list(prefix.as_ref());
        while let Some(meta) = stream.next().await {
            let meta = meta.map_err(failed)?;
            out.push(Listed {
                key: meta.location.to_string(),
                modified: SystemTime::from(meta.last_modified),
            });
        }
        Ok(out)
    }
}
