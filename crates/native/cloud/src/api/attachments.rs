//! A cloud project's own attachments as the desktop works with them (docs/adr/9000 §15, docs/adr/0883): a file from
//! this computer sent as an upload and kept as the project's attachment, and an attachment's bytes checked against
//! their SHA-256. A record's photo from the field is such an attachment, named by the record (`cloud:<id>`). Beside
//! them the project's forms' deployment (docs/adr/0884), read for the share window.
//!
//! - `POST /v1/uploads`, `PUT /v1/uploads/{id}?offset=N` (in parts of at most [`PART`] bytes);
//! - `POST …/projects/{project}/attachments`, `GET …/projects/{project}/attachments/{attachment}`;
//! - `GET …/projects/{project}/forms/deployment` (written by the command `project.forms.deploy`).

use std::future::Future;

use kentos_contracts::{AttachmentCreate, AttachmentView, FormDeployment, UploadBegin, UploadView};
use reqwest::{Method, header};
use uuid::Uuid;

use super::{Cloud, Download, FILE_TIMEOUT, Inner, TIMEOUT, hex_sha256};
use crate::failure::ApiFailure;

/// The bytes one part of an upload carries (the server takes up to 32 MiB).
pub const PART: usize = 8 * 1024 * 1024;

impl Cloud {
    /// `bytes` named `name` kept as the project's attachment: an upload opened, its parts sent, then taken by the
    /// project (`note` with it). The server reads its type from the bytes and scans it before anyone sees it.
    pub fn attach_file(
        &self,
        tenant: Uuid,
        project: Uuid,
        name: String,
        bytes: Vec<u8>,
        note: Option<String>,
    ) -> impl Future<Output = Result<AttachmentView, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let begin = UploadBegin {
                name,
                size: bytes.len() as u64,
                sha256: hex_sha256(&bytes),
            };
            let url = inner.url("/v1/uploads")?;
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &begin)?;
            let open: UploadView = inner.json(b, TIMEOUT).await?;
            let mut offset = 0usize;
            while offset < bytes.len() {
                let end = (offset + PART).min(bytes.len());
                let mut url = inner.url(&format!("/v1/uploads/{}", open.id))?;
                url.query_pairs_mut()
                    .append_pair("offset", &offset.to_string());
                let b = inner
                    .request(Method::PUT, url, FILE_TIMEOUT)
                    .header(header::CONTENT_TYPE, "application/octet-stream")
                    .body(bytes[offset..end].to_vec());
                let got: UploadView = inner.json(b, FILE_TIMEOUT).await?;
                offset = usize::try_from(got.received_bytes).unwrap_or(end).max(end);
            }
            let url = inner.project_url(tenant, project, "/attachments")?;
            let create = AttachmentCreate {
                upload_id: open.id,
                note,
                revision: None,
            };
            let b = Inner::json_body(inner.request(Method::POST, url, TIMEOUT), &create)?;
            inner.json(b, TIMEOUT).await
        })
    }

    /// One attachment's bytes (`GET …/attachments/{attachment}`), checked against the SHA-256 the server tags them with.
    pub fn attachment_file(
        &self,
        tenant: Uuid,
        project: Uuid,
        attachment: Uuid,
    ) -> impl Future<Output = Result<Download, ApiFailure>> + Send + 'static {
        self.call(move |inner| async move {
            let url = inner.project_url(tenant, project, &format!("/attachments/{attachment}"))?;
            inner.download(url, None, true).await
        })
    }

    /// The project's forms' deployment (`GET …/forms/deployment`): who of the Veri girişi uses each form, and dört göz.
    pub fn form_deployment(
        &self,
        tenant: Uuid,
        project: Uuid,
    ) -> impl Future<Output = Result<FormDeployment, ApiFailure>> + Send + 'static {
        self.get(self.inner.project_url(tenant, project, "/forms/deployment"))
    }
}
