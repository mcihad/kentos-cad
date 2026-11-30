//! Paylaş › Formlar (docs/adr/0884): the open cloud project's forms' deployment, for whoever publishes forms. Dört
//! göz on or off, and for each published form whether every Veri girişi uses it or only the ones ticked; Kaydet sends
//! `project.forms.deploy` with the whole deployment, and the server's answer is what the tab shows after. The tab is
//! there only on the project open in the window, whose forms the drawing holds.

use iced::widget::{Column, column, row};
use iced::{Center, Element, Fill, Task};
use kentos_cloud::ApiFailure;
use kentos_commands::{
    FormAudience, FormDeployment, PROJECT_FORMS_DEPLOY, PROJECT_FORMS_DEPLOY_VERSION,
    ProjectPermission, ProjectRole,
};
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::cloud::share::{Event, Listed, Share, msg};

/// The tab's words.
pub(crate) const TAB: &str = "Formlar";
const FOUR_EYES: &str =
    "Dört göz: gönderilmiş kaydın kararını (onay, geri gönderme) onu gönderen veremez";
const EVERYONE: &str = "Her Veri girişi kullanır";
const SAVE: &str = "Kaydet";
const SAVED: &str = "Formların dağıtımı kaydedildi.";
const LOADING: &str = "Dağıtım okunuyor…";
const NO_ENTRY: &str = "Projede Veri girişi rolünde kimse yok; kitle seçmek için önce Kişiler'den Veri girişi ekleyin.";
const LEAD: &str = "Kitlesinde olmadığı form Veri girişine kapalıdır; bütün formları ona kapalı olan katmanı görmez.";

/// The Formlar tab's state.
#[derive(Debug, Clone)]
pub struct Deploying {
    /// The deployment as the server gave it.
    pub listed: Listed<FormDeployment>,
    /// The copy being edited, sent whole.
    pub edit: FormDeployment,
    /// The open project's published forms: id and name.
    pub forms: Vec<(String, String)>,
    pub busy: bool,
}

/// What happens in the Formlar tab.
#[derive(Debug, Clone)]
pub enum FormsEvent {
    Loaded {
        id: u64,
        result: Result<FormDeployment, ApiFailure>,
    },
    FourEyes,
    /// A form used by every Veri girişi, or by the ones ticked.
    Everyone(String),
    /// A person ticked or not for a form.
    Person(String, String),
    Save,
    Saved {
        id: u64,
        result: Result<FormDeployment, ApiFailure>,
    },
}

fn fmsg(e: FormsEvent) -> Message {
    msg(Event::Forms(e))
}

impl Deploying {
    /// The edited audience of `form`, when it has one (none: every Veri girişi's).
    fn audience(&self, form: &str) -> Option<&FormAudience> {
        self.edit.audiences.iter().find(|a| a.form == form)
    }
}

impl App {
    /// The Formlar tab's state for the window over the open cloud project, when its account publishes forms and the
    /// drawing has published forms; none otherwise (no tab).
    pub(crate) fn share_forms_state(&self, project_id: &str) -> Option<Deploying> {
        let doc = self.document.as_ref()?;
        let source = doc.cloud_source()?;
        if source.info.id != project_id
            || !source
                .info
                .access
                .permissions
                .contains(&ProjectPermission::FormsPublish)
        {
            return None;
        }
        let forms: Vec<(String, String)> = doc
            .model
            .settings()
            .forms
            .iter()
            .filter(|f| !f.releases.is_empty())
            .map(|f| (f.id.clone(), f.name.clone()))
            .collect();
        (!forms.is_empty()).then(|| Deploying {
            listed: Listed::Loading,
            edit: FormDeployment::default(),
            forms,
            busy: false,
        })
    }

    /// The deployment asked for when the tab opens.
    pub(crate) fn share_forms_load(&mut self) -> Task<Message> {
        let Some(client) = self.cloud.signed_in().cloned() else {
            return Task::none();
        };
        let Some(s) = self.cloud.share.as_ref() else {
            return Task::none();
        };
        let (Some(tenant), Some(project)) = (
            crate::cloud::uuid(&s.target.tenant_id),
            crate::cloud::uuid(&s.target.project_id),
        ) else {
            return Task::none();
        };
        let id = s.id;
        Task::perform(client.form_deployment(tenant, project), move |result| {
            fmsg(FormsEvent::Loaded { id, result })
        })
    }

    pub(crate) fn share_forms_event(&mut self, e: FormsEvent) -> Task<Message> {
        let client = self.cloud.signed_in().cloned();
        let Some(s) = self.cloud.share.as_mut() else {
            return Task::none();
        };
        let window = s.id;
        let Some(d) = s.deploying.as_mut() else {
            return Task::none();
        };
        match e {
            FormsEvent::Loaded { id, result } | FormsEvent::Saved { id, result }
                if id == window =>
            {
                let saved = d.busy;
                d.busy = false;
                match result {
                    Ok(got) => {
                        d.edit = got.clone();
                        d.listed = Listed::Ready(got);
                        if saved {
                            s.status = Some(crate::cloud::catalog::Said::info(SAVED.to_owned()));
                        }
                    }
                    Err(f) => {
                        let words = format!("Formların dağıtımı: {}", f.message);
                        if saved {
                            s.status = Some(crate::cloud::catalog::Said::error(words));
                        } else {
                            d.listed = Listed::Failed(words);
                        }
                    }
                }
                Task::none()
            }
            FormsEvent::Loaded { .. } | FormsEvent::Saved { .. } => Task::none(),
            FormsEvent::FourEyes => {
                d.edit.four_eyes = !d.edit.four_eyes;
                Task::none()
            }
            FormsEvent::Everyone(form) => {
                if let Some(at) = d.edit.audiences.iter().position(|a| a.form == form) {
                    d.edit.audiences.remove(at);
                } else {
                    d.edit.audiences.push(FormAudience {
                        form,
                        users: Vec::new(),
                    });
                }
                Task::none()
            }
            FormsEvent::Person(form, user) => {
                if let Some(a) = d.edit.audiences.iter_mut().find(|a| a.form == form) {
                    if let Some(at) = a.users.iter().position(|u| *u == user) {
                        a.users.remove(at);
                    } else {
                        a.users.push(user);
                    }
                }
                Task::none()
            }
            FormsEvent::Save => {
                let Some(client) = client else {
                    return Task::none();
                };
                let input = serde_json::to_value(&d.edit).expect("a deployment serializes");
                let Some(envelope) = crate::cloud::share::command(
                    s,
                    PROJECT_FORMS_DEPLOY,
                    PROJECT_FORMS_DEPLOY_VERSION,
                    input,
                ) else {
                    return Task::none();
                };
                if let Some(d) = s.deploying.as_mut() {
                    d.busy = true;
                }
                Task::perform(client.command::<FormDeployment>(envelope), move |result| {
                    fmsg(FormsEvent::Saved { id: window, result })
                })
            }
        }
    }

    /// Formlar's panel: dört göz, each form's audience, Kaydet.
    pub(crate) fn share_forms_panel<'a>(&'a self, s: &'a Share) -> Element<'a, Message> {
        let Some(d) = &s.deploying else {
            return Column::new().into();
        };
        match &d.listed {
            Listed::Loading => return label::caption(LOADING).into(),
            Listed::Failed(words) => {
                return label::caption(words.as_str())
                    .style(style::text::danger)
                    .into();
            }
            Listed::Ready(_) => {}
        }
        let entry: Vec<(&str, &str)> = s
            .access
            .iter()
            .flat_map(|l| l.people.iter())
            .filter(|p| p.role == Some(ProjectRole::Entry))
            .map(|p| (p.user_id.as_str(), p.display_name.as_str()))
            .collect();
        let check = |on: bool, words: String, press: Message| -> Element<'a, Message> {
            let face = row![
                check_box(
                    if on { Check::Checked } else { Check::Unchecked },
                    Some(press.clone())
                ),
                label::body(words)
            ]
            .spacing(8)
            .align_y(Center);
            iced::widget::button(face)
                .on_press_maybe((!d.busy).then_some(press))
                .padding([3, 0])
                .style(style::button::ghost)
                .into()
        };
        let mut body = Column::new().spacing(10).width(Fill);
        body = body.push(label::caption(LEAD));
        body = body.push(check(
            d.edit.four_eyes,
            FOUR_EYES.to_owned(),
            fmsg(FormsEvent::FourEyes),
        ));
        for (id, name) in &d.forms {
            let audience = d.audience(id);
            let mut form = column![
                label::body(name.as_str()).font(kentos_ui::theme::typography::ui_strong()),
                check(
                    audience.is_none(),
                    EVERYONE.to_owned(),
                    fmsg(FormsEvent::Everyone(id.clone()))
                ),
            ]
            .spacing(4);
            if let Some(a) = audience {
                if entry.is_empty() {
                    form = form.push(label::caption(NO_ENTRY));
                }
                for (user, person) in &entry {
                    form = form.push(
                        iced::widget::container(check(
                            a.users.iter().any(|u| u == user),
                            (*person).to_owned(),
                            fmsg(FormsEvent::Person(id.clone(), (*user).to_owned())),
                        ))
                        .padding(iced::Padding::default().left(24)),
                    );
                }
            }
            body = body.push(form);
        }
        body = body.push(
            row![
                iced::widget::Space::new().width(Fill),
                crate::cloud::view::primary(
                    SAVE,
                    (!d.busy && d.listed != Listed::Ready(d.edit.clone()))
                        .then(|| fmsg(FormsEvent::Save))
                ),
            ]
            .align_y(Center),
        );
        body.into()
    }
}
