//! The cloud API over HTTP (docs/adr/0040): the routes the web's
//! `HttpCloudApi` uses, for the desktop.
//!
//! - **Signing in** with a local account's login and password. The server's
//!   session token is kept in memory only, never written to a file or a log
//!   (TODOS.md SYNC-13), and goes with every request as the session cookie
//!   together with `x-kentos-client: desktop` (apps/api/src/http/auth.rs).
//!   A 401 forgets it: the account signs in again.
//! - **Plain http only to this computer:** anywhere else the session would
//!   cross the network readable, so a server elsewhere needs https.
//! - Every call returns a future that runs on the cloud's own runtime
//!   (runtime.rs) and can be awaited on any executor; dropping it cancels
//!   the request. Failures are [`ApiFailure`], with the server's message.

use std::fmt;
use std::future::Future;
use std::net::IpAddr;
use std::sync::{Arc, RwLock};
use std::time::Duration;

use kentos_contracts::{
    ApiError, AuthConfig, BlockList, CatalogSort, CatalogView, CommandEnvelope, EventPage,
    FeaturePage, FileRevisions, FileUpload, FileUploadBegin, Health, LoginRequest, Me,
    ProjectAccessList, ProjectCheckpoints, ProjectCreate, ProjectDetails, ProjectInfo,
    ProjectInvitations, ProjectPage, ProjectType, ServerJob, ServerJobCreate, ServerJobList,
    ShareCandidates,
};
use reqwest::header::{self, HeaderMap};
use reqwest::{Method, RequestBuilder, Response, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::failure::ApiFailure;
use crate::runtime::run;

// A cloud project's own attachments: a record's photo from the field (docs/adr/0883).
mod attachments;
// E-signing a dossier's files from the desktop (docs/adr/9002 §7).
mod esign;
mod extension_catalog;
// The cloud portal's dossiers (docs/adr/9000 §5–8, docs/adr/9001).
mod portal;

pub use portal::DossierQuery;

/// How long an ordinary request may take.
const TIMEOUT: Duration = Duration::from_secs(30);
/// A health check's patience.
const HEALTH_TIMEOUT: Duration = Duration::from_secs(4);
/// How long a file's bytes may take either way (the server's upload limit, docs/adr/0031).
pub const FILE_TIMEOUT: Duration = Duration::from_secs(600);
/// Tries of a download in a row without progress, before its failure is given back.
pub const DOWNLOAD_TRIES: u32 = 5;
/// What the desktop says it is (the server's `x-kentos-client`).
pub const CLIENT: &str = "desktop";
const CLIENT_HEADER: &str = "x-kentos-client";
const SESSION_COOKIE: &str = "kentos_session";

/// Where a long transfer stands: bytes done, and all of them when known (0 when not).
pub type Progress = Arc<dyn Fn(u64, u64) + Send + Sync>;

/// The session token: sent with requests, never shown.
#[derive(Clone, PartialEq, Eq)]
struct Token(String);

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(gizli)")
    }
}

struct Inner {
    /// The server's address without a trailing slash (a path prefix is kept).
    base: String,
    http: reqwest::Client,
    session: RwLock<Option<Token>>,
    /// The program the requests say they come from (the server's `x-kentos-client`).
    client: &'static str,
}

impl fmt::Debug for Inner {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cloud")
            .field("base", &self.base)
            .field("signed_in", &self.token().is_some())
            .finish()
    }
}

/// A connection to one KentOS server, signed in or not. Cheap to clone:
/// the clones share the connection pool and the session.
#[derive(Clone, Debug)]
pub struct Cloud {
    inner: Arc<Inner>,
}

/// One page of a view of the account's catalog (`GET /v1/me/catalog`, docs/adr/0028).
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogQuery {
    pub view: CatalogView,
    /// The workspace of the `organization` view; for the others, keeps the list to it.
    pub tenant: Option<Uuid>,
    /// Words that must all be in the name, description or tags.
    pub text: Option<String>,
    pub project_type: Option<ProjectType>,
    pub sort: Option<CatalogSort>,
    pub limit: Option<u32>,
    /// The `next` of the page before.
    pub after: Option<String>,
}

impl CatalogQuery {
    pub fn new(view: CatalogView) -> Self {
        Self {
            view,
            tenant: None,
            text: None,
            project_type: None,
            sort: None,
            limit: None,
            after: None,
        }
    }
}

/// A `.kcad` file from the server, checked against the SHA-256 it came with.
#[derive(Clone, Debug, PartialEq)]
pub struct Download {
    pub bytes: Vec<u8>,
    pub sha256: String,
    /// The revision it is (`x-kentos-revision`): a file project's revision,
    /// or the data revision of a database project's snapshot.
    pub revision: Option<String>,
    /// A snapshot's event cursor of the same moment (docs/adr/0033).
    pub event_cursor: Option<String>,
    /// A stored copy cut for this account (`x-kentos-cut`, docs/adr/0743 §7): the fields forms keep from it and the
    /// künye's particulars it may not read are out. A reading copy: its bytes are not the revision's, and a save
    /// from it would drop what it lacks, so it opens read-only.
    pub cut: bool,
}

impl Download {
    /// Whether it is the file a list gives as `listed` (its SHA-256). A cut copy is checked against the server's
    /// tag for it alone: its bytes are its own.
    pub fn is_listed(&self, listed: &str) -> bool {
        self.cut || self.sha256 == listed
    }
}

/// An enum of the contracts as its query text (`mine`, `updated` …).
fn query_text<T: Serialize>(value: &T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(s)) => s,
        _ => String::new(),
    }
}

/// The session token in a login answer's cookies.
fn session_of(headers: &HeaderMap) -> Option<Token> {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find_map(|cookie| {
            let (name, value) = cookie.split(';').next()?.split_once('=')?;
            let value = value.trim();
            (name.trim() == SESSION_COOKIE && !value.is_empty()).then(|| Token(value.to_string()))
        })
}

/// The server's address, checked: http or https with a host and nothing
/// after the path; plain http only to this computer.
fn server_address(server: &str) -> Result<String, ApiFailure> {
    let bad =
        |why: &str| ApiFailure::local(format!("Sunucu adresi kullanılamaz ({server}): {why}"));
    let url = Url::parse(server.trim()).map_err(|e| bad(&e.to_string()))?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err(bad("adreste kullanıcı adı ya da parola olmamalı"));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(bad("adres ? ya da # içermemeli"));
    }
    let Some(host) = url.host_str() else {
        return Err(bad("sunucunun adı yok"));
    };
    let bare = host.trim_start_matches('[').trim_end_matches(']');
    let local = bare.eq_ignore_ascii_case("localhost")
        || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
    match url.scheme() {
        "https" => {}
        "http" if local => {}
        "http" => {
            return Err(bad(
                "şifresiz http yalnız bu bilgisayardaki sunucuya kullanılır; oturumunuz ağda okunabilirdi. https ile girin",
            ));
        }
        other => return Err(bad(&format!("{other} değil, http ya da https olmalı"))),
    }
    Ok(url.as_str().trim_end_matches('/').to_string())
}

impl Inner {
    fn token(&self) -> Option<Token> {
        self.session.read().ok().and_then(|s| s.clone())
    }

    fn set_token(&self, token: Option<Token>) {
        if let Ok(mut s) = self.session.write() {
            *s = token;
        }
    }

    fn url(&self, path: &str) -> Result<Url, ApiFailure> {
        Url::parse(&format!("{}{path}", self.base))
            .map_err(|e| ApiFailure::local(format!("İstek adresi kurulamadı ({path}): {e}")))
    }

    fn project_url(&self, tenant: Uuid, project: Uuid, rest: &str) -> Result<Url, ApiFailure> {
        self.url(&format!("/v1/tenants/{tenant}/projects/{project}{rest}"))
    }

    /// A request with the desktop's headers and, when signed in, the session.
    fn request(&self, method: Method, url: Url, timeout: Duration) -> RequestBuilder {
        let b = self
            .http
            .request(method, url)
            .timeout(timeout)
            .header(header::ACCEPT, "application/json")
            .header(CLIENT_HEADER, self.client);
        match self.token() {
            Some(Token(t)) => b.header(header::COOKIE, format!("{SESSION_COOKIE}={t}")),
            None => b,
        }
    }

    /// A capability check precedes the write; an old server must never accept a
    /// create and quietly drop recipes it does not understand.
    async fn require_dimension_sets(&self) -> Result<(), ApiFailure> {
        let b = self.request(Method::GET, self.url("/v1/health")?, HEALTH_TIMEOUT);
        match self.json::<Health>(b, HEALTH_TIMEOUT).await {
            Ok(health)
                if health
                    .project_changes_versions
                    .contains(&kentos_contracts::PROJECT_CHANGES_DIMENSION_SETS_VERSION) =>
            {
                Ok(())
            }
            Ok(_) => Err(dimension_sets_unavailable()),
            Err(error) if error.status == 404 => Err(dimension_sets_unavailable()),
            Err(error) => Err(error),
        }
    }

    fn json_body<B: Serialize>(b: RequestBuilder, body: &B) -> Result<RequestBuilder, ApiFailure> {
        let bytes = serde_json::to_vec(body)
            .map_err(|e| ApiFailure::local(format!("İstek yazılamadı: {e}")))?;
        Ok(b.header(header::CONTENT_TYPE, "application/json")
            .body(bytes))
    }

    /// Sends it; an error status becomes the server's failure. A 401 on a
    /// request made with the session forgets the session.
    async fn send(&self, b: RequestBuilder, waited: Duration) -> Result<Response, ApiFailure> {
        let res = b
            .send()
            .await
            .map_err(|e| ApiFailure::unreachable(&e, waited))?;
        if res.status().is_success() {
            return Ok(res);
        }
        let failure = Self::failure(res).await;
        if failure.status == 401 {
            self.set_token(None);
        }
        Err(failure)
    }

    async fn failure(res: Response) -> ApiFailure {
        let status = res.status().as_u16();
        let retry_header = res
            .headers()
            .get(header::RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.trim().parse().ok());
        match res.bytes().await {
            Ok(body) => match serde_json::from_slice::<ApiError>(&body) {
                Ok(error) => ApiFailure::answered(status, error, retry_header),
                Err(_) => ApiFailure::status_only(status),
            },
            Err(_) => ApiFailure::status_only(status),
        }
    }

    async fn json<T: DeserializeOwned>(
        &self,
        b: RequestBuilder,
        waited: Duration,
    ) -> Result<T, ApiFailure> {
        let res = self.send(b, waited).await?;
        let status = res.status().as_u16();
        let body = res
            .bytes()
            .await
            .map_err(|e| ApiFailure::unreachable(&e, waited))?;
        serde_json::from_slice(&body).map_err(|e| ApiFailure::unreadable(status, "JSON", e))
    }

    /// A `.kcad` file read in parts, checked against its entity tag (SHA-256).
    /// A `.kcad` file read in parts, checked against its entity tag (SHA-256).
    /// A download cut short is tried again, up to [`DOWNLOAD_TRIES`] times in a
    /// row without progress; when the file never changes (`resumable`: a
    /// revision) it goes on from where it stopped (`Range`, docs/adr/0045),
    /// otherwise it starts over. A resumed answer that is not the rest of the
    /// same file (another entity tag, another start) starts over too.
    async fn download(
        &self,
        url: Url,
        progress: Option<Progress>,
        resumable: bool,
    ) -> Result<Download, ApiFailure> {
        let mut bytes: Vec<u8> = Vec::new();
        let mut tag: Option<String> = None;
        let (mut revision, mut event_cursor, mut total) = (None, None, 0u64);
        let mut cut = false;
        let mut tries = 1u32;
        loop {
            let from = bytes.len() as u64;
            let mut b = self.request(Method::GET, url.clone(), FILE_TIMEOUT);
            if resumable && from > 0 {
                b = b.header(header::RANGE, format!("bytes={from}-"));
            }
            let mut res = match self.send(b, FILE_TIMEOUT).await {
                Ok(res) => res,
                Err(f) if f.transient() && tries < DOWNLOAD_TRIES => {
                    tokio::time::sleep(f.backoff(tries)).await;
                    tries += 1;
                    continue;
                }
                Err(f) => return Err(f),
            };
            let text = |name: &str| {
                res.headers()
                    .get(name)
                    .and_then(|v| v.to_str().ok())
                    .map(|v| v.trim().to_string())
            };
            let this_tag = text("etag").map(|t| t.trim_matches('"').to_string());
            if res.status() == reqwest::StatusCode::PARTIAL_CONTENT {
                let start = text("content-range").and_then(|r| {
                    r.strip_prefix("bytes ")?
                        .split_once('-')?
                        .0
                        .trim()
                        .parse::<u64>()
                        .ok()
                });
                if this_tag != tag || start != Some(from) {
                    // Not the rest of the same file: start over.
                    bytes.clear();
                    tag = None;
                    continue;
                }
            } else {
                bytes.clear();
                tag = this_tag;
                revision = text("x-kentos-revision");
                event_cursor = text("x-kentos-event-cursor");
                cut = text("x-kentos-cut").as_deref() == Some("1");
                total = res.content_length().unwrap_or(0);
                bytes.reserve(usize::try_from(total).unwrap_or(0).min(1 << 28));
            }
            let cut = loop {
                match res.chunk().await {
                    Ok(Some(part)) => {
                        bytes.extend_from_slice(&part);
                        tries = 1;
                        if let Some(p) = &progress {
                            p(bytes.len() as u64, total);
                        }
                    }
                    Ok(None) => break None,
                    Err(e) => break Some(ApiFailure::unreachable(&e, FILE_TIMEOUT)),
                }
            };
            match cut {
                None => break,
                Some(_) if tries < DOWNLOAD_TRIES => {
                    tokio::time::sleep(Duration::from_millis(500 << tries.min(5))).await;
                    tries += 1;
                    if !resumable {
                        bytes.clear();
                    }
                }
                Some(f) => return Err(f),
            }
        }
        let sha256 = hex_sha256(&bytes);
        match tag {
            Some(tag) if tag == sha256 => Ok(Download {
                bytes,
                sha256,
                revision,
                event_cursor,
                cut,
            }),
            Some(tag) => Err(ApiFailure::local(format!(
                "İndirilen dosya bozuk geldi (SHA-256 {sha256}, sunucunun bildirdiği {tag}); yeniden indirin."
            ))
            .with_code("corrupt")),
            None => Err(ApiFailure::unreadable(
                200,
                "dosya",
                "SHA-256'sı (ETag) bildirilmemiş",
            )),
        }
    }
}

/// Lowercase hex SHA-256 of `bytes`.
pub fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn dimension_sets_unavailable() -> ApiFailure {
    ApiFailure::new(426, "server_feature_unavailable",
        "Sunucu mimari ölçü dizilerini saklamayı desteklemiyor. Yerel çiziminiz korundu; buluta kaydetmek için sunucuyu güncelleyin.")
        .with_path("dimensionSets")
}

fn envelope_needs_dimension_sets(envelope: &CommandEnvelope) -> bool {
    match envelope.command_name.as_str() {
        kentos_contracts::PROJECT_CHANGES => envelope
            .input
            .get("project")
            .and_then(|p| p.get("dimensionSets"))
            .is_some(),
        kentos_contracts::PROJECT_CREATE => envelope
            .input
            .get("dimensionSets")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|sets| !sets.is_empty()),
        _ => false,
    }
}

impl Cloud {
    /// A connection to the server at `server` (`https://kentos.kurum.gov.tr`,
    /// `http://127.0.0.1:8787`), not signed in. Nothing is sent yet.
    pub fn new(server: &str) -> Result<Self, ApiFailure> {
        Self::for_program(server, CLIENT)
    }

    /// The same for another program than the desktop, named in every request
    /// (`mcp`: the MCP server, docs/adr/0134; the server knows its programs).
    pub fn for_program(server: &str, client: &'static str) -> Result<Self, ApiFailure> {
        let base = server_address(server)?;
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            // A redirect would take the session to an address nobody chose.
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("KentOS-CAD/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| ApiFailure::local(format!("Bulut bağlantısı kurulamadı: {e}")))?;
        Ok(Self {
            inner: Arc::new(Inner {
                base,
                http,
                session: RwLock::new(None),
                client,
            }),
        })
    }

    /// The server's address as it is used.
    pub fn server(&self) -> &str {
        &self.inner.base
    }

    /// Whether a session is held (the server may still have ended it).
    pub fn signed_in(&self) -> bool {
        self.inner.token().is_some()
    }

    fn call<T, F>(
        &self,
        work: impl FnOnce(Arc<Inner>) -> F,
    ) -> impl Future<Output = Result<T, ApiFailure>> + Send + 'static
    where
        T: Send + 'static,
        F: Future<Output = Result<T, ApiFailure>> + Send + 'static,
    {
        run(work(self.inner.clone()))
    }

    fn get<T: DeserializeOwned + Send + 'static>(
        &self,
        url: Result<Url, ApiFailure>,
    ) -> impl Future<Output = Result<T, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let b = inner.request(Method::GET, url?, TIMEOUT);
            inner.json(b, TIMEOUT).await
        })
    }

    /// Whether the server answers and which build and contracts it speaks
    /// (`GET /v1/health`), within a few seconds.
    pub fn health(&self) -> impl Future<Output = Result<Health, ApiFailure>> + Send + 'static {
        let url = self.inner.url("/v1/health");
        self.call(move |inner| async move {
            let b = inner.request(Method::GET, url?, HEALTH_TIMEOUT);
            inner.json(b, HEALTH_TIMEOUT).await
        })
    }

    pub(crate) fn require_dimension_sets(
        &self,
    ) -> impl Future<Output = Result<(), ApiFailure>> + Send + 'static {
        self.call(move |inner| async move { inner.require_dimension_sets().await })
    }

    /// How this server signs people in (`GET /v1/auth/config`).
    pub fn auth_config(
        &self,
    ) -> impl Future<Output = Result<AuthConfig, ApiFailure>> + Send + 'static {
        self.get(self.inner.url("/v1/auth/config"))
    }

    /// Signs in with a local account; the session is kept for the requests after.
    pub fn sign_in(
        &self,
        login: &str,
        password: &str,
    ) -> impl Future<Output = Result<Me, ApiFailure>> + Send + 'static {
        let body = LoginRequest {
            login: login.trim().to_string(),
            password: password.to_string(),
        };
        self.call(move |inner| async move {
            let url = inner.url("/v1/auth/login")?;
            // Without the old session: a wrong password must not sign the account out.
            let b = inner
                .http
                .post(url)
                .timeout(TIMEOUT)
                .header(header::ACCEPT, "application/json")
                .header(CLIENT_HEADER, inner.client);
            let res = Inner::json_body(b, &body)?
                .send()
                .await
                .map_err(|e| ApiFailure::unreachable(&e, TIMEOUT))?;
            if !res.status().is_success() {
                return Err(Inner::failure(res).await);
            }
            let token = session_of(res.headers()).ok_or_else(|| {
                ApiFailure::unreadable(200, "giriş", "sunucu oturum çerezi göndermedi")
            })?;
            let status = res.status().as_u16();
            let body = res
                .bytes()
                .await
                .map_err(|e| ApiFailure::unreachable(&e, TIMEOUT))?;
            let me: Me = serde_json::from_slice(&body)
                .map_err(|e| ApiFailure::unreadable(status, "hesap", e))?;
            inner.set_token(Some(token));
            Ok(me)
        })
    }

    /// Signs out: the session is forgotten here at once, and ended on the
    /// server when it answers (otherwise it ends by itself when it expires).
    pub fn sign_out(&self) -> impl Future<Output = Result<(), ApiFailure>> + Send + 'static {
        let token = self.inner.token();
        self.inner.set_token(None);
        self.call(move |inner| async move {
            let Some(Token(t)) = token else {
                return Ok(());
            };
            let b = inner
                .http
                .post(inner.url("/v1/auth/logout")?)
                .timeout(TIMEOUT)
                .header(CLIENT_HEADER, inner.client)
                .header(header::COOKIE, format!("{SESSION_COOKIE}={t}"));
            let res = b
                .send()
                .await
                .map_err(|e| ApiFailure::unreachable(&e, TIMEOUT))?;
            if res.status().is_success() {
                Ok(())
            } else {
                Err(Inner::failure(res).await)
            }
        })
    }

    /// `GET` of a path of this server with a query, read as JSON (the sheet
    /// template library's routes, `sheet_templates.rs`); `timeout` when a long
    /// poll may hold the answer.
    pub(crate) fn get_at<T: DeserializeOwned + Send + 'static>(
        &self,
        path: &str,
        query: Vec<(&'static str, String)>,
        timeout: Option<Duration>,
    ) -> impl Future<Output = Result<T, ApiFailure>> + Send + 'static + use<T> {
        let url = self.inner.url(path).map(|mut url| {
            if !query.is_empty() {
                let mut q = url.query_pairs_mut();
                for (k, v) in &query {
                    q.append_pair(k, v);
                }
            }
            url
        });
        let timeout = timeout.unwrap_or(TIMEOUT);
        let inner = self.inner.clone();
        run(async move {
            let b = inner.request(Method::GET, url?, timeout);
            inner.json(b, timeout).await
        })
    }

    /// The signed-in account and its workspaces (`GET /v1/me`).
    pub fn me(&self) -> impl Future<Output = Result<Me, ApiFailure>> + Send + 'static {
        self.get(self.inner.url("/v1/me"))
    }

    /// One page of a catalog view (`GET /v1/me/catalog`).
    pub fn catalog(
        &self,
        query: &CatalogQuery,
    ) -> impl Future<Output = Result<ProjectPage, ApiFailure>> + Send + 'static {
        let url = self.inner.url("/v1/me/catalog").map(|mut url| {
            {
                let mut q = url.query_pairs_mut();
                q.append_pair("view", &query_text(&query.view));
                if let Some(t) = query.tenant {
                    q.append_pair("tenant", &t.to_string());
                }
                if let Some(text) = query
                    .text
                    .as_deref()
                    .map(str::trim)
                    .filter(|t| !t.is_empty())
                {
                    q.append_pair("q", text);
                }
                if let Some(t) = &query.project_type {
                    q.append_pair("type", &query_text(t));
                }
                if let Some(s) = &query.sort {
                    q.append_pair("sort", &query_text(s));
                }
                if let Some(l) = query.limit {
                    q.append_pair("limit", &l.to_string());
                }
                if let Some(a) = &query.after {
                    q.append_pair("after", a);
                }
            }
            url
        });
        self.get(url)
    }

    /// One project's catalog entry with what is worked out on asking: its
    /// objects, layers and extent (`GET …/projects/{project}/details`, docs/adr/0028).
    pub fn details(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ProjectDetails, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/details"))
    }

    /// Who can use a project, with the role each has and where it comes from
    /// (`GET …/projects/{project}/access`, `project.share`; docs/adr/0015).
    pub fn access(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ProjectAccessList, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/access"))
    }

    /// The people a project can be shared with whose name or e-mail matches
    /// `query`, among those the account may share with
    /// (`GET …/projects/{project}/access/candidates?q=`, docs/adr/0024).
    pub fn candidates(
        &self,
        tenant: Uuid,
        project: Uuid,
        query: &str,
    ) -> impl Future<Output = Result<ShareCandidates, ApiFailure>> + Send + 'static {
        let url = self
            .inner
            .project_url(tenant, project, "/access/candidates")
            .map(|mut url| {
                url.query_pairs_mut().append_pair("q", query);
                url
            });
        self.get(url)
    }

    /// A project's invitations: the waiting ones and those of the last 30
    /// days (`GET …/projects/{project}/invitations`, docs/adr/0035).
    pub fn invitations(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ProjectInvitations, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/invitations"))
    }

    /// What opening a project needs before its objects (`GET …/projects/{project}`).
    pub fn project(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ProjectInfo, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, ""))
    }

    /// A page of a database project's objects in id order (`GET …/features`).
    pub fn features(
        &self,
        tenant: Uuid,
        project: Uuid,
        after: Option<&str>,
        limit: u32,
    ) -> impl Future<Output = Result<FeaturePage, ApiFailure>> + Send + 'static {
        let url = self
            .inner
            .project_url(tenant, project, "/features")
            .map(|mut url| {
                {
                    let mut q = url.query_pairs_mut();
                    q.append_pair("limit", &limit.to_string());
                    if let Some(a) = after {
                        q.append_pair("after", a);
                    }
                }
                url
            });
        self.get(url)
    }

    /// Some objects of a database project by id (`GET …/features?ids=`).
    pub fn features_by_id(
        &self,
        tenant: Uuid,
        project: Uuid,
        ids: &[Uuid],
    ) -> impl Future<Output = Result<FeaturePage, ApiFailure>> + Send + 'static {
        let list = ids
            .iter()
            .map(Uuid::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let url = self
            .inner
            .project_url(tenant, project, "/features")
            .map(|mut url| {
                url.query_pairs_mut().append_pair("ids", &list);
                url
            });
        self.get(url)
    }

    /// A database project's block definitions with their versions (`GET …/blocks`, docs/adr/0144 §5).
    pub fn blocks(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<BlockList, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/blocks"))
    }

    /// A product command on the project the envelope names; the answer is the
    /// command's own output (`CommitResult` of `project.changes`, …).
    pub fn command<O: DeserializeOwned + Send + 'static>(
        &self,
        envelope: CommandEnvelope,
    ) -> impl Future<Output = Result<O, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            if envelope_needs_dimension_sets(&envelope) {
                inner.require_dimension_sets().await?;
            }
            let tenant = Uuid::parse_str(&envelope.tenant_id)
                .map_err(|_| ApiFailure::local("Komutun kurum kimliği geçersiz."))?;
            let project = Uuid::parse_str(&envelope.project_id)
                .map_err(|_| ApiFailure::local("Komutun proje kimliği geçersiz."))?;
            let url = inner.project_url(tenant, project, "/commands")?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &envelope)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// A product command with no project yet (`project.create`, the envelope's
    /// project empty) in the envelope's organisation (`POST /v1/tenants/{tenant}/commands`).
    pub fn tenant_command<O: DeserializeOwned + Send + 'static>(
        &self,
        envelope: CommandEnvelope,
    ) -> impl Future<Output = Result<O, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            if envelope_needs_dimension_sets(&envelope) {
                inner.require_dimension_sets().await?;
            }
            let tenant = Uuid::parse_str(&envelope.tenant_id)
                .map_err(|_| ApiFailure::local("Komutun kurum kimliği geçersiz."))?;
            let url = inner.url(&format!("/v1/tenants/{tenant}/commands"))?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &envelope)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// A new project in `tenant` (`POST …/projects`); `key` makes a retry
    /// answer with the same project instead of making a second one.
    pub fn create_project(
        &self,
        tenant: Uuid,
        input: ProjectCreate,
        key: Uuid,
    ) -> impl Future<Output = Result<ProjectInfo, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            if !input.dimension_sets.is_empty() {
                inner.require_dimension_sets().await?;
            }
            let url = inner.url(&format!("/v1/tenants/{tenant}/projects"))?;
            let b = inner
                .request(Method::POST, url, TIMEOUT)
                .header("idempotency-key", key.to_string());
            inner.json(Inner::json_body(b, &input)?, TIMEOUT).await
        })
    }

    /// The committed events after `after` (`GET …/events`).
    pub fn events(
        &self,
        tenant: Uuid,
        project: Uuid,
        after: &str,
    ) -> impl Future<Output = Result<EventPage, ApiFailure>> + Send + 'static {
        let url = self
            .inner
            .project_url(tenant, project, "/events")
            .map(|mut url| {
                url.query_pairs_mut().append_pair("after", after);
                url
            });
        self.get(url)
    }

    /// The committed events after `after`, waiting up to `wait` for one when
    /// none is new (a long poll, docs/adr/0044): the answer comes as soon as
    /// a commit lands, or empty when the wait ends.
    pub fn events_waiting(
        &self,
        tenant: Uuid,
        project: Uuid,
        after: &str,
        wait: Duration,
    ) -> impl Future<Output = Result<EventPage, ApiFailure>> + Send + 'static {
        let url = self
            .inner
            .project_url(tenant, project, "/events")
            .map(|mut url| {
                url.query_pairs_mut()
                    .append_pair("after", after)
                    .append_pair("wait", &wait.as_secs().max(1).to_string());
                url
            });
        // The request may take the whole wait, and a little more.
        let timeout = wait + Duration::from_secs(10);
        self.call(move |inner| async move {
            let b = inner.request(Method::GET, url?, timeout);
            inner.json(b, timeout).await
        })
    }

    /// A file project's revisions, newest first (`GET …/files`).
    pub fn file_revisions(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<FileRevisions, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/files"))
    }

    /// One revision of a file project (`GET …/files/{n}`), checked against its SHA-256.
    pub fn download_revision(
        &self,
        tenant: Uuid,
        project: Uuid,
        revision: u64,
        progress: Option<Progress>,
    ) -> impl Future<Output = Result<Download, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/files/{revision}"))?;
            inner.download(url, progress, true).await
        })
    }

    /// A database project as one `.kcad` file of one moment (`GET …/snapshot`, docs/adr/0033).
    pub fn snapshot(
        &self,
        tenant: Uuid,
        project: Uuid,
        progress: Option<Progress>,
    ) -> impl Future<Output = Result<Download, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, "/snapshot")?;
            // Made anew at every request: nothing to go on with.
            inner.download(url, progress, false).await
        })
    }

    /// A project's named checkpoints, newest first (`GET …/checkpoints`, docs/adr/0034).
    pub fn checkpoints(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ProjectCheckpoints, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/checkpoints"))
    }

    /// A checkpoint's `.kcad` (`GET …/checkpoints/{checkpoint}`), checked against its SHA-256.
    pub fn checkpoint_file(
        &self,
        tenant: Uuid,
        project: Uuid,
        checkpoint: Uuid,
        progress: Option<Progress>,
    ) -> impl Future<Output = Result<Download, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/checkpoints/{checkpoint}"))?;
            inner.download(url, progress, true).await
        })
    }

    /// A project's server jobs, newest first (`GET …/jobs`, docs/adr/0542, 0547).
    pub fn server_jobs(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<ServerJobList, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/jobs"))
    }

    /// One server job (`GET …/jobs/{job}`).
    pub fn server_job(
        &self,
        tenant: Uuid,
        project: Uuid,
        job: Uuid,
    ) -> impl Future<Output = Result<ServerJob, ApiFailure>> + Send + 'static {
        self.get(
            self.inner
                .project_url(tenant, project, &format!("/jobs/{job}")),
        )
    }

    /// Asks the server for a job (`POST …/jobs`): the same request id sent again gives the same job, so a request
    /// whose answer was lost is sent again with its id and never makes a second job.
    pub fn create_server_job(
        &self,
        tenant: Uuid,
        project: Uuid,
        asked: ServerJobCreate,
    ) -> impl Future<Output = Result<ServerJob, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, "/jobs")?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &asked)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// Stops a job (`POST …/jobs/{job}/cancel`): a queued one at once, a running one at its worker's next beat.
    pub fn cancel_server_job(
        &self,
        tenant: Uuid,
        project: Uuid,
        job: Uuid,
    ) -> impl Future<Output = Result<ServerJob, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/jobs/{job}/cancel"))?;
            let b = Inner::json_body(
                inner.request(Method::POST, url, TIMEOUT),
                &serde_json::json!({}),
            )?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// A succeeded export's file (`GET …/jobs/{job}/artifact`), checked against its SHA-256. It never changes, so a
    /// download cut short goes on from where it stopped (`Range`, docs/adr/0045, 0547).
    pub fn server_job_artifact(
        &self,
        tenant: Uuid,
        project: Uuid,
        job: Uuid,
        progress: Option<Progress>,
    ) -> impl Future<Output = Result<Download, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/jobs/{job}/artifact"))?;
            inner.download(url, progress, true).await
        })
    }

    /// Opens a file staged for a server job (`POST …/job-inputs`, docs/adr/0561 §1): its name, size and SHA-256.
    pub fn begin_job_input(
        &self,
        tenant: Uuid,
        project: Uuid,
        begin: kentos_contracts::JobInputBegin,
    ) -> impl Future<Output = Result<kentos_contracts::JobInput, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, "/job-inputs")?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &begin)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// The staged file's bytes (`PUT …/job-inputs/{input}`), one body; every try of the same file shares them
    /// without a copy. The server keeps them only when their size and SHA-256 are the declared ones.
    pub fn send_job_input(
        &self,
        tenant: Uuid,
        project: Uuid,
        input: Uuid,
        bytes: bytes::Bytes,
    ) -> impl Future<Output = Result<kentos_contracts::JobInput, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/job-inputs/{input}"))?;
            let b = inner
                .request(Method::PUT, url, FILE_TIMEOUT)
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(bytes);
            inner.json(b, FILE_TIMEOUT).await
        })
    }

    /// Opens an upload for a file of this size and SHA-256 (`POST …/uploads`).
    pub fn begin_upload(
        &self,
        tenant: Uuid,
        project: Uuid,
        begin: FileUploadBegin,
    ) -> impl Future<Output = Result<FileUpload, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, "/uploads")?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &begin)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// The upload's bytes (`PUT …/uploads/{upload}`); every try of the same
    /// upload shares them without a copy.
    pub fn send_upload(
        &self,
        tenant: Uuid,
        project: Uuid,
        upload: Uuid,
        bytes: bytes::Bytes,
    ) -> impl Future<Output = Result<FileUpload, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/uploads/{upload}"))?;
            let b = inner
                .request(Method::PUT, url, FILE_TIMEOUT)
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(bytes);
            inner.json(b, FILE_TIMEOUT).await
        })
    }

    /// One part of an upload's bytes, going on at `offset` (`PUT …/uploads/{upload}?offset=`,
    /// docs/adr/0045): the answer says how many bytes arrived, and whether the file is complete.
    pub fn send_part(
        &self,
        tenant: Uuid,
        project: Uuid,
        upload: Uuid,
        offset: u64,
        bytes: bytes::Bytes,
    ) -> impl Future<Output = Result<FileUpload, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let mut url = inner.project_url(tenant, project, &format!("/uploads/{upload}"))?;
            url.query_pairs_mut()
                .append_pair("offset", &offset.to_string());
            let b = inner
                .request(Method::PUT, url, FILE_TIMEOUT)
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(bytes);
            inner.json(b, FILE_TIMEOUT).await
        })
    }

    /// How an upload stands (`GET …/uploads/{upload}`): whether its bytes
    /// arrived, asked after the answer to them was lost.
    pub fn upload_status(
        &self,
        tenant: Uuid,
        project: Uuid,
        upload: Uuid,
    ) -> impl Future<Output = Result<FileUpload, ApiFailure>> + Send + 'static {
        self.get(
            self.inner
                .project_url(tenant, project, &format!("/uploads/{upload}")),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn plain_http_goes_only_to_this_computer() {
        assert_eq!(
            server_address("http://127.0.0.1:8787/").unwrap(),
            "http://127.0.0.1:8787"
        );
        assert_eq!(
            server_address("http://localhost:8787").unwrap(),
            "http://localhost:8787"
        );
        assert_eq!(
            server_address("http://[::1]:8787").unwrap(),
            "http://[::1]:8787"
        );
        assert_eq!(
            server_address(" https://kentos.kurum.gov.tr/cad/ ").unwrap(),
            "https://kentos.kurum.gov.tr/cad"
        );
        for refused in [
            "http://192.168.1.10:8787",
            "http://kentos.kurum.gov.tr",
            "ftp://kentos.kurum.gov.tr",
            "https://ayse:parola@kentos.kurum.gov.tr",
            "https://kentos.kurum.gov.tr/?x=1",
            "kentos.kurum.gov.tr",
        ] {
            let e = server_address(refused).unwrap_err();
            assert_eq!(e.code, "local", "{refused}");
            assert!(!e.transient(), "{refused}");
        }
    }

    #[test]
    fn the_session_is_read_from_the_login_answer_and_never_shown() {
        let mut h = HeaderMap::new();
        h.append(
            header::SET_COOKIE,
            HeaderValue::from_static("baska=1; Path=/"),
        );
        h.append(
            header::SET_COOKIE,
            HeaderValue::from_static(
                "kentos_session=abc123; Path=/; HttpOnly; SameSite=Strict; Max-Age=3600",
            ),
        );
        let token = session_of(&h).unwrap();
        assert_eq!(token, Token("abc123".into()));
        assert_eq!(format!("{token:?}"), "Token(gizli)");
        // An emptied cookie (signing out) is no session.
        let mut cleared = HeaderMap::new();
        cleared.append(
            header::SET_COOKIE,
            HeaderValue::from_static("kentos_session=; Max-Age=0"),
        );
        assert_eq!(session_of(&cleared), None);
        // The connection's debug text says whether it is signed in, never the token.
        let cloud = Cloud::new("http://127.0.0.1:1").unwrap();
        cloud.inner.set_token(Some(Token("gizli-belirteç".into())));
        let shown = format!("{cloud:?}");
        assert!(
            shown.contains("signed_in: true") && !shown.contains("belirteç"),
            "{shown}"
        );
    }

    #[test]
    fn catalog_queries_carry_only_what_is_asked() {
        assert_eq!(query_text(&CatalogView::Organization), "organization");
        assert_eq!(query_text(&CatalogSort::Updated), "updated");
    }
}
