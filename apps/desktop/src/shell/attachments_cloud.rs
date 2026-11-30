//! A cloud project's photos kept by the cloud (docs/adr/0770): in a database project the photos chosen for an object
//! (Öznitelikler's Ekler, a form's photos item) go to the server as the project's attachments and the object names
//! them (`cloud:<id>`); the photos shown are read back from the server, checked against their SHA-256, and decoded
//! off the UI thread like any other (attachments.rs). Documents are linked as before.

use std::path::PathBuf;

use iced::Task;
use kentos_commands::{Attachment, CLOUD_ASSET, ProjectStorage};
use kentos_domain::Slot;

use crate::app::{App, Message};
use crate::attachments::Event;

/// What a cloud photo's upload answers: the object's persistent id, and each photo's name with its attachment's id
/// or why it was not kept.
pub type Attached = (kentos_domain::Uuid, Vec<(String, Result<String, String>)>);

impl App {
    /// The open database project of the cloud and the signed-in client, when photos go to the cloud.
    fn cloud_photos_target(
        &self,
    ) -> Option<(
        kentos_cloud::Cloud,
        kentos_domain::Uuid,
        kentos_domain::Uuid,
    )> {
        let source = self.document.as_ref()?.cloud_source()?;
        if source.storage() != ProjectStorage::Database {
            return None;
        }
        let client = self.cloud.signed_in()?.clone();
        Some((client, source.tenant, source.project))
    }

    /// The `paths` chosen for `slot`: the photos (PNG, JPEG) sent to the cloud when it keeps them, the rest given
    /// back to be linked as before.
    pub(crate) fn send_photos_to_cloud(
        &mut self,
        slot: Slot,
        paths: Vec<PathBuf>,
    ) -> (Vec<PathBuf>, Task<Message>) {
        let Some((client, tenant, project)) = self.cloud_photos_target() else {
            return (paths, Task::none());
        };
        let Some(uid) = self.document.as_ref().and_then(|d| d.model.uid(slot)) else {
            return (paths, Task::none());
        };
        let (photos, rest): (Vec<PathBuf>, Vec<PathBuf>) = paths
            .into_iter()
            .partition(|p| kentos_commands::is_photo_link(&p.to_string_lossy()));
        if photos.is_empty() {
            return (rest, Task::none());
        }
        let n = photos.len();
        self.output(format!(
            "{n} fotoğraf buluta gönderiliyor; gelince kayda eklenecek."
        ));
        let send = async move {
            let mut out = Vec::new();
            for path in photos {
                let name = path.file_name().map_or_else(
                    || path.to_string_lossy().into_owned(),
                    |n| n.to_string_lossy().into_owned(),
                );
                // The server says when it is larger than it takes.
                let bytes = match std::fs::read(&path) {
                    Ok(b) => b,
                    Err(e) => {
                        out.push((name, Err(format!("okunamadı: {e}"))));
                        continue;
                    }
                };
                let kept = client
                    .attach_file(tenant, project, name.clone(), bytes, None)
                    .await
                    .map(|v| v.id)
                    .map_err(|f| f.message.clone());
                out.push((name, kept));
            }
            (uid, out)
        };
        (
            rest,
            Task::perform(send, |a| crate::attachments::msg(Event::CloudAttached(a))),
        )
    }

    /// The photos the cloud kept, added to their object after its own attachments (one step “Ekler”); the ones it
    /// did not keep are said with why.
    pub(crate) fn cloud_photos_attached(&mut self, (uid, kept): Attached) -> Task<Message> {
        let Some(slot) = self.document.as_ref().and_then(|d| d.model.slot_of(uid)) else {
            self.warn("Fotoğrafların kaydı artık çizimde yok; buluta gönderilen fotoğraflar projenin eklerinde kaldı.");
            return Task::none();
        };
        let mut list: Vec<Attachment> = self
            .attachment_views(slot)
            .into_iter()
            .map(|v| v.attachment)
            .collect();
        let mut added = 0;
        for (name, result) in kept {
            match result {
                Ok(id) => {
                    list.push(Attachment {
                        name,
                        asset: Some(format!("{CLOUD_ASSET}{id}")),
                        file: None,
                        url: None,
                        note: None,
                    });
                    added += 1;
                }
                Err(why) => self.warn(format!("“{name}” buluta gönderilemedi: {why}")),
            }
        }
        if added > 0 && self.write_attachments(slot, list) {
            self.say(
                kentos_interaction::Level::Success,
                format!("{added} fotoğraf bulutta saklandı ve kayda eklendi."),
            );
        }
        self.refresh_entry()
    }

    /// A cloud photo's bytes read from the server, checked against their SHA-256, with its `key`; none when it is no
    /// cloud photo or the cloud is not at hand (the photo then shows missing). Decoding is the caller's.
    pub(crate) fn cloud_photo_fetch(&self, key: String) -> Option<Task<(String, Option<Vec<u8>>)>> {
        let id = key.strip_prefix("asset:")?.strip_prefix(CLOUD_ASSET)?;
        let id = kentos_domain::Uuid::parse_str(id).ok()?;
        let (client, tenant, project) = self.cloud_photos_target()?;
        let fetch = async move {
            let got = client.attachment_file(tenant, project, id).await.ok();
            (key, got.map(|d| d.bytes))
        };
        Some(Task::perform(fetch, |answer| answer))
    }
}
