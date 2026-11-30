//! Leaving the drawing on screen (docs/adr/0041): before the window closes,
//! another drawing or project takes its place, the account signs out or the
//! drawing goes up as a new project. What would be lost is kept first when
//! it can be: a database project's unsent work goes to its device draft
//! (docs/adr/0040) and a notice says so. Otherwise the question says what
//! would be lost, with the count: a local drawing's or a file project's
//! unsaved changes, a viewer's edits (never kept), or unsent work whose
//! draft could not be written.

use iced::Task;
use kentos_cloud::ApiFailure;

use crate::app::{App, Dialog, Message, Then};
use crate::cloud::Event;

/// Where the app goes once the drawing is left.
pub type Leave = Then;

/// What the question says, and its confirm button.
pub struct Question {
    pub title: &'static str,
    pub message: String,
    pub detail: String,
    pub confirm: &'static str,
    /// UR-001: a local drawing's “Kaydet ve …”: saved first, the leaving going on once it is saved.
    pub keep: Option<&'static str>,
}

impl Then {
    /// Whether the drawing on screen goes (another one takes its place, or the window closes).
    fn replaces(self) -> bool {
        matches!(
            self,
            Then::Open
                | Then::Close(_)
                | Then::OpenCloud { .. }
                | Then::Reopen
                | Then::NewProject
                | Then::OpenRecent
                | Then::CloseTab
        )
    }
}

impl App {
    /// Leaves for `then`: a database project's unsent work to its draft first,
    /// else the question when something would be lost, else at once.
    pub fn leave(&mut self, then: Then) -> Task<Message> {
        if self.cloud.leaving.is_some() {
            return Task::none();
        }
        // A module's program opens only its own module's cloud projects (kinds.rs, docs/adr/0802): one of
        // another module's is refused before the drawing on screen is left, and one whose type it does not
        // know yet is asked of the server first.
        if let Then::OpenCloud { tenant, project } = then
            && let Some(task) = self.cloud_open_check(tenant, project)
        {
            return task;
        }
        self.cloud.leave_failure = None;
        // The signed-in account, or the one kept for work without a connection.
        let user = self.cloud_identity().map(|(_, user)| user);
        let Some(doc) = &self.document else {
            return self.proceed(then);
        };
        let session = doc.session;
        if let Some(live) = self.cloud.live.as_mut().filter(|l| l.session == session)
            && !live.sync.all_sent()
        {
            let unsent = live.sync.pending().max(1);
            if let (Some(store), Some(user), Some(key)) = (&self.cloud.drafts, user, &live.key)
                && let Some(draft) = live.sync.draft(&doc.model, &user)
            {
                self.cloud.leaving = Some(then);
                return Task::perform(store.save_later(key.clone(), draft), move |result| {
                    crate::cloud::msg(Event::Left {
                        leave: then,
                        result: result.map(|()| unsent),
                    })
                });
            }
            // A viewer's edits are never kept; without a draft folder nothing is.
            self.dialog = Some(Dialog::Unsaved(then));
            return Task::none();
        }
        // A data layer's changes not saved to its table are asked about first (docs/adr/9103 §5).
        if then.replaces()
            && let Some(task) = self.data_edits_before_leave(then)
        {
            return task;
        }
        let Some(doc) = &self.document else {
            return self.proceed(then);
        };
        if then.replaces() && doc.dirty() && !doc.is_database() {
            self.dialog = Some(Dialog::Unsaved(then));
            return Task::none();
        }
        self.proceed(then)
    }

    /// The draft of a leaving was written, or could not be.
    pub(crate) fn left(&mut self, then: Then, result: Result<usize, ApiFailure>) -> Task<Message> {
        if self.cloud.leaving.take() != Some(then) {
            return Task::none();
        }
        match result {
            Ok(unsent) => {
                self.output(format!(
                    "Gönderilmemiş {unsent} değişiklik bu cihazda saklandı; proje yeniden açılınca gönderilecek."
                ));
                self.proceed(then)
            }
            Err(failure) => {
                self.warn(failure.message.clone());
                self.cloud.leave_failure = Some(failure.message.clone());
                self.dialog = Some(Dialog::Unsaved(then));
                Task::none()
            }
        }
    }

    /// Goes on to `then`, the drawing left: its view kept for when it is opened again.
    pub(crate) fn proceed(&mut self, then: Then) -> Task<Message> {
        self.remember_view();
        match then {
            Then::Open => self.open(),
            Then::Close(window) => {
                // The project's copy is written whole before the program ends.
                self.close_cloud_project();
                self.recovery.finish();
                // The windows of their own go with the main window, then the program (windows/, docs/adr/8060).
                self.close_every_window(window)
            }
            Then::SignOut => self.sign_out(),
            Then::OpenCloud { tenant, project } => self.start_cloud_open(tenant, project),
            Then::Upload(storage) => {
                self.open_upload(storage);
                Task::none()
            }
            Then::Reopen => self.reopen(),
            Then::NewProject => self.new_project_ready(),
            Then::OpenRecent => self.open_recent_ready(),
            Then::CloseTab => {
                self.close_tab_now();
                Task::none()
            }
        }
    }

    /// Vazgeç on the question: the window it came from comes back.
    pub(crate) fn unsaved_declined(&mut self, then: Then) {
        self.cloud.leave_failure = None;
        // Aç's file chosen: the drawing stays, the file is not opened later by another Aç.
        self.open_after_leave = None;
        match then {
            Then::OpenCloud { .. } if self.cloud.catalog.is_some() => {
                self.show(&crate::cloud::catalog::CATALOG);
            }
            // A project a dossier's file became (portal/steps.rs): Portal dosyaları comes back, offering it again.
            Then::OpenCloud { .. } if self.cloud.portal.is_some() => {
                self.dialog = Some(Dialog::Portal);
            }
            Then::Reopen if self.cloud.file_conflict.is_some() => {
                self.ask_file(crate::cloud::revisions::Via::Conflict);
            }
            Then::NewProject => self.new_project_declined(),
            Then::OpenRecent => self.opening_recent = None,
            _ => {}
        }
    }

    /// What the question asks before `then` (the drawing on screen decides).
    pub(crate) fn unsaved_question(&self, then: Then) -> Question {
        let name = self.document.as_ref().map_or("", |d| d.name()).to_owned();
        // Closing with drawings set aside in their tabs unsaved (docs/adr/9347): every one named; the one on screen with
        // them when it has changes too.
        if let (Then::Close(_), false) = (then, self.doc_tabs.unsaved().is_empty()) {
            // By the names their tabs show (two of one project name told apart by their files).
            let mut docs: Vec<&crate::document::Document> =
                self.doc_tabs.parked.iter().map(|p| &p.document).collect();
            docs.extend(self.document.as_ref());
            let titles = crate::doc_tabs::tab_titles(&docs);
            let names: Vec<String> = docs
                .iter()
                .zip(&titles)
                .filter(|(d, _)| d.dirty() && !d.is_database())
                .map(|(_, t)| format!("“{t}”"))
                .collect();
            return Question {
                title: "Kaydedilmemiş değişiklikler var",
                message: format!("{} çizimde kaydedilmemiş değişiklik var: {}.", names.len(), names.join(", ")),
                detail: "Kaydetmeden çık hepsinin değişikliklerini bırakır. Saklamak için Vazgeç'e basıp her sekmede Kaydet'i \
                         kullanın; sonra pencereyi yeniden kapatın."
                    .to_owned(),
                confirm: "Kaydetmeden çık",
                keep: None,
            };
        }
        let action = match then {
            Then::Close(_) => "çıkarsanız",
            Then::SignOut => "oturumu kapatırsanız",
            Then::Upload(_) => "yüklerseniz bu projeye",
            Then::NewProject => "yeni proje açarsanız",
            Then::CloseTab => "çizimi kapatırsanız",
            _ => "başka bir çizim açarsanız",
        };
        let unsent = self
            .cloud
            .live
            .as_ref()
            .filter(|l| {
                self.document
                    .as_ref()
                    .is_some_and(|d| d.session == l.session)
            })
            .filter(|l| !l.sync.all_sent())
            .map(|l| l.sync.pending().max(1));
        if let Some(n) = unsent {
            let detail = match &self.cloud.leave_failure {
                Some(why) => format!(
                    "Bu cihaza da yedeklenemediler ({why}). {} kaybolurlar. Vazgeçip bağlantıyı bekleyin ya da Farklı kaydet ile yerel bir dosyaya kaydedin.",
                    capital(action)
                ),
                None if self.cloud.drafts.is_none() => format!(
                    "Bu bilgisayarda taslak klasörü yok; {action} kaybolurlar. Vazgeçip gönderilmelerini bekleyin ya da Farklı kaydet ile yerel bir dosyaya kaydedin."
                ),
                None => format!(
                    "Bu projede yalnız görüntüleme yetkiniz var: değişiklikleriniz buluta gönderilmez, bu cihazda da saklanmaz; {action} kaybolurlar. Saklamak için Farklı kaydet ile yerel bir dosyaya kaydedin."
                ),
            };
            return Question {
                title: "Gönderilmemiş değişiklikler var",
                message: format!("“{name}” projesinde buluta gönderilmemiş {n} değişiklik var."),
                detail,
                confirm: match then {
                    Then::Close(_) => "Göndermeden çık",
                    Then::SignOut => "Göndermeden oturumu kapat",
                    Then::Upload(_) => "Göndermeden yükle",
                    Then::Reopen => "Göndermeden yeniden aç",
                    Then::Open | Then::OpenCloud { .. } | Then::OpenRecent => "Göndermeden aç",
                    Then::NewProject => "Göndermeden yeni proje aç",
                    Then::CloseTab => "Göndermeden kapat",
                },
                keep: None,
            };
        }
        let cloud = self.document.as_ref().and_then(|d| d.cloud_source());
        let (message, detail) = match (cloud, then) {
            (Some(_), Then::Reopen) => (
                format!("“{name}” projesinde kaydedilmemiş değişiklikleriniz var."),
                "Sunucudaki son revizyon açılınca bu değişiklikler bırakılır. Saklamak için Vazgeç'e basıp Ayrı proje olarak kaydet'i seçin.".to_owned(),
            ),
            (Some(_), _) => (
                format!("“{name}” bulut projesinde kaydedilmemiş değişiklikler var."),
                crate::keys::shown("Kaydet (Ctrl+S) onları projenin yeni revizyonu olarak kaydeder; önce kaydetmek için Vazgeç'e basın."),
            ),
            (None, _) => (
                format!("“{name}” çiziminde kaydedilmemiş değişiklikler var."),
                "Kaydet ile çizim önce kaydedilir, sonra devam edilir; kaydedilemezse ya da kayıt yeri seçilmezse çizim açık kalır.".to_owned(),
            ),
        };
        // UR-001: a local drawing is saved first when asked; a cloud project saves with its own Kaydet.
        let keep = cloud.is_none().then_some(match then {
            Then::Close(_) => "Kaydet ve çık",
            Then::CloseTab => "Kaydet ve kapat",
            Then::NewProject => "Kaydet ve yeni proje aç",
            Then::SignOut => "Kaydet ve oturumu kapat",
            Then::Upload(_) => "Kaydet ve yükle",
            _ => "Kaydet ve aç",
        });
        Question {
            title: "Kaydedilmemiş değişiklikler var",
            message,
            detail,
            keep,
            confirm: match then {
                Then::Close(_) => "Kaydetmeden çık",
                Then::Reopen => "Değişiklikleri bırak ve aç",
                Then::NewProject => "Kaydetmeden yeni proje aç",
                Then::CloseTab => "Kaydetmeden kapat",
                _ => "Kaydetmeden aç",
            },
        }
    }
}

/// The first letter in upper case (Turkish: i → İ).
fn capital(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some('i') => format!("İ{}", chars.as_str()),
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
