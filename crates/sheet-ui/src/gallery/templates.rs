//! A gallery card acted on and a template used, uploaded, deleted or kept (gallery.rs's Designer).

use super::*;

impl Designer {
    /// Does what the gallery offers for the chosen card (the web's `templateAction`).
    pub(super) fn act(&mut self, a: TemplateAction) -> Vec<Effect> {
        let Some((id, source, role, name)) = self.picked_card().map(|c| {
            (
                c.id.to_owned(),
                c.source,
                c.role,
                c.template.meta.name.clone(),
            )
        }) else {
            return Vec::new();
        };
        let view = library::action(source, role, self.library.can(), a);
        // Paylaş… opens even when it cannot share yet: its window says why (design §13).
        if a == TemplateAction::Share {
            return if view.shown {
                self.open_share(&id)
            } else {
                Vec::new()
            };
        }
        if !view.shown {
            return Vec::new();
        }
        if let Some(reason) = view.reason {
            if let Some(g) = &mut self.gallery {
                g.note = Some(reason);
            }
            return Vec::new();
        }
        match a {
            TemplateAction::Use => self.use_card(&id, true),
            TemplateAction::Edit => {
                let Some(t) = self.picked().cloned() else {
                    return Vec::new();
                };
                if !self.use_template_as(&t, None, &format!("Şablonu düzenle: {name}")) {
                    return Vec::new();
                }
                self.gallery = None;
                let own = matches!(source, CardSource::Device | CardSource::Cloud)
                    || (source == CardSource::Shared && role == Some(TemplateRole::Editor))
                    || (source == CardSource::Organisation
                        && matches!(role, Some(TemplateRole::Owner | TemplateRole::Admin)));
                let said = if own {
                    format!(
                        "“{name}” paftada açıldı. Değişiklikleri Şablon olarak kaydet → “Bu şablonu güncelle” ile geri yazın."
                    )
                } else {
                    format!(
                        "“{name}” paftada açıldı. Şablon olarak kaydet ile kendi şablonunuz olarak saklayın; {} değişmez.",
                        match source {
                            CardSource::System => "sistem şablonu",
                            CardSource::Organisation => "kurumun şablonu",
                            _ => "paylaşılan şablon",
                        }
                    )
                };
                vec![Effect::ShowSheet, Effect::Say(Say::Info, said)]
            }
            TemplateAction::Duplicate => {
                let Some(mut t) = self.picked().cloned() else {
                    return Vec::new();
                };
                let new = self.new_template_id();
                let today = self.today();
                t.meta.id = new.clone();
                t.meta.revision = 1;
                t.meta.name = format!("{name} (kopya)");
                t.meta.created = today.clone();
                t.meta.updated = today;
                t.meta.author = self.author();
                let saved = t.meta.name.clone();
                if !self.keep_template(&new, t, None) {
                    return Vec::new();
                }
                // The copy is shown: it is the one to rename or change.
                if let Some(g) = &mut self.gallery {
                    g.source = Source::Mine;
                    g.selected = Some(new);
                }
                vec![Effect::Say(
                    Say::Success,
                    format!("“{saved}” şablonlarınıza eklendi (Benim, bu cihazda)."),
                )]
            }
            TemplateAction::Sync => {
                if source == CardSource::Device {
                    self.upload_template(&id)
                } else {
                    vec![Effect::Library(LibraryRequest::Sync)]
                }
            }
            TemplateAction::Delete => {
                let organisation = self.picked_card().and_then(|c| c.org).map(str::to_owned);
                if let Some(g) = &mut self.gallery {
                    g.asking = Some(Asking::Delete {
                        id,
                        name,
                        cloud: matches!(source, CardSource::Cloud | CardSource::Organisation),
                        organisation,
                    });
                }
                Vec::new()
            }
            TemplateAction::Publish => {
                // Its changes here go up first: the organisation gets the cloud's newest revision.
                let waiting = self.picked_card().is_some_and(|c| {
                    c.badges
                        .iter()
                        .any(|b| matches!(b, Badge::Unsynced | Badge::Syncing))
                });
                if waiting {
                    if let Some(g) = &mut self.gallery {
                        g.note = Some(library::texts::PUBLISH_WAIT_SYNC);
                    }
                    return vec![Effect::Library(LibraryRequest::Sync)];
                }
                self.open_publish(&id)
            }
            TemplateAction::Share => Vec::new(),
        }
    }

    /// Kullan: a sheet from the chosen card on the paper chosen; asks first when the project lacks what it needs.
    pub(super) fn use_card(&mut self, id: &str, ask: bool) -> Vec<Effect> {
        let Some(t) = self
            .picked_card()
            .filter(|c| c.id == id)
            .map(|c| c.template.clone())
        else {
            return Vec::new();
        };
        let needs: Vec<String> = self
            .gallery
            .as_ref()
            .and_then(|g| g.thumbs.get(id))
            .map(|th| {
                th.needs
                    .iter()
                    .map(|f| format!("{} {}", f.message, f.fix))
                    .collect()
            })
            .unwrap_or_default();
        if ask && !needs.is_empty() {
            if let Some(g) = &mut self.gallery {
                g.asking = Some(Asking::Needs {
                    id: id.to_owned(),
                    name: t.meta.name.clone(),
                    needs,
                });
            }
            return Vec::new();
        }
        // The template's own paper needs no relayout.
        let choice = self
            .gallery
            .as_ref()
            .and_then(|g| g.use_paper)
            .filter(|c| t.meta.papers.first() != Some(c));
        // Its questions first (the web's `useTemplate`): the gallery stays under them.
        let label = format!("Şablondan pafta: {}", t.meta.name);
        self.ask_then_use(&t, choice, label)
    }

    /// “Buluta eşitle”: a template of this device is marked to go up to the account's library; the host syncs.
    pub(crate) fn upload_template(&mut self, id: &str) -> Vec<Effect> {
        let Some(account) = self.library.account.clone() else {
            return vec![Effect::Say(Say::Warn, library::texts::SIGN_IN.to_owned())];
        };
        let Some(r) = self.user_templates.iter().find(|r| r.id == id).cloned() else {
            return Vec::new();
        };
        let name = r.template.meta.name.clone();
        if r.cloud.is_none()
            && !self.keep_template(
                id,
                r.template,
                Some(DeviceCloudState::to_upload(&account.id)),
            )
        {
            return Vec::new();
        }
        vec![Effect::Library(LibraryRequest::Upload {
            id: id.to_owned(),
            name,
        })]
    }

    /// Sil, answered: one of this device at once; one of the library everywhere, when the cloud hears of it.
    pub(super) fn delete_template(&mut self, id: &str) -> Vec<Effect> {
        let Some(r) = self.user_templates.iter().find(|r| r.id == id).cloned() else {
            return Vec::new();
        };
        let name = r.template.meta.name.clone();
        if r.cloud.as_ref().is_some_and(|c| {
            !(c.role == TemplateRole::Owner
                || (c.organization.is_some() && c.role == TemplateRole::Admin))
        }) {
            return vec![Effect::Say(Say::Warn, library::texts::NOT_OWNER.to_owned())];
        }
        if let Some(store) = self.store.clone() {
            let done = match &r.cloud {
                Some(c) if c.revision > 0 => {
                    let gone = DeviceCloudState {
                        deleted: true,
                        ..c.clone()
                    };
                    store.save_template(id, &r.template, Some(&gone))
                }
                _ => store.remove_template(id),
            };
            if let Err(e) = done {
                return vec![Effect::Say(Say::Error, format!("Şablon silinemedi: {e}"))];
            }
        } else {
            self.user_templates.retain(|x| x.id != id);
        }
        if let Some(g) = &mut self.gallery {
            g.selected = None;
            g.thumbs.remove(id);
        }
        let mut out = self.library_changed();
        if r.cloud.is_some() {
            out.push(Effect::Say(Say::Success, library::texts::deleted(&name)));
            out.push(Effect::Library(LibraryRequest::Sync));
        } else {
            out.push(Effect::Say(
                Say::Success,
                format!("“{name}” bu cihazdan silindi."),
            ));
        }
        out
    }

    /// A new id for a template of this device: a UUIDv7, as the web's (the cloud gives its own later).
    pub(crate) fn new_template_id(&self) -> String {
        uuid::Uuid::now_v7().to_string()
    }

    /// Today, as a template's dates write it.
    pub(crate) fn today(&self) -> String {
        if self.ctx.project.date.is_empty() {
            crate::text::today()
        } else {
            self.ctx.project.date.clone()
        }
    }

    /// Who writes a template: the signed-in account, else the computer's user.
    pub(crate) fn author(&self) -> String {
        self.library
            .account
            .as_ref()
            .map_or_else(|| self.ctx.project.user.clone(), |a| a.name.clone())
    }

    /// Keeps a template under `id` (in the store, when there is one); false when it could not be written.
    pub(crate) fn keep_template(
        &mut self,
        id: &str,
        t: Template,
        cloud: Option<DeviceCloudState>,
    ) -> bool {
        if let Some(store) = &self.store
            && let Err(e) = store.save_template(id, &t, cloud.as_ref())
        {
            self.error = Some(format!("Şablon kaydedilemedi: {e}"));
            return false;
        }
        self.user_templates.retain(|x| x.id != id);
        self.user_templates.push(StoredTemplate {
            id: id.to_owned(),
            saved: 0,
            template: t,
            cloud,
        });
        self.user_templates.sort_by(|a, b| {
            a.template
                .meta
                .name
                .cmp(&b.template.meta.name)
                .then_with(|| a.id.cmp(&b.id))
        });
        true
    }

    /// A new sheet from a template, in front; on `paper` when given (its items follow their constraints).
    pub fn use_template(&mut self, t: &Template, paper: Option<PaperChoice>) -> bool {
        let label = format!("Şablondan pafta: {}", t.meta.name);
        self.use_template_as(t, paper, &label)
    }

    /// The same, as one undo step named `label`.
    pub(crate) fn use_template_as(
        &mut self,
        t: &Template,
        paper: Option<PaperChoice>,
        label: &str,
    ) -> bool {
        self.use_template_with(t, paper, label, Vec::new())
    }

    /// The same with the answers to its questions (none: its own values).
    pub(crate) fn use_template_with(
        &mut self,
        t: &Template,
        paper: Option<PaperChoice>,
        label: &str,
        values: Vec<kentos_sheet::template::VariableValue>,
    ) -> bool {
        self.use_template_placed(t, paper, label, values, None)
    }

    /// The same, the maps placed as Yeni pafta's extent chose (docs/adr/9147); none: at the drawing area's centre,
    /// at the project's plot scale.
    pub(crate) fn use_template_placed(
        &mut self,
        t: &Template,
        paper: Option<PaperChoice>,
        label: &str,
        values: Vec<kentos_sheet::template::VariableValue>,
        place: Option<crate::new_extent::Placement>,
    ) -> bool {
        let ids = InstanceIds {
            sheet: self.new_id("pafta"),
            master: t.master.as_ref().map(|_| self.new_id("ana")),
            items: t.sheet.items.iter().map(|_| self.new_id("o")).collect(),
            master_items: t
                .master
                .iter()
                .flat_map(|m| m.items.iter())
                .map(|_| self.new_id("ao"))
                .collect(),
        };
        // The template's own sheet name, as the web's; one the book has already takes “ 2”, “ 3” … so two sheets
        // of one template are told apart.
        let taken: std::collections::BTreeSet<&str> =
            self.book.sheets.iter().map(|s| s.name.as_str()).collect();
        let name = taken.contains(t.sheet.name.as_str()).then(|| {
            (2..)
                .map(|n| format!("{} {n}", t.sheet.name))
                .find(|c| !taken.contains(c.as_str()))
                .unwrap_or_else(|| t.sheet.name.clone())
        });
        let options = InstanceOptions {
            paper,
            name,
            center: place.map_or(self.ctx.center, |p| p.center),
            scale: place.map_or(self.ctx.capabilities.plot_scale, |p| p.scale),
            values,
        };
        let made = match kentos_sheet::create::from_template(t, &ids, &options, None) {
            Ok(made) => made,
            Err(e) => {
                self.error = Some(e.message);
                return false;
            }
        };
        for a in &made.pictures {
            if let Some(bytes) = kentos_sheet::template::base64_decode(&a.data) {
                self.add_asset_bytes(&a.meta.sha256, bytes);
            }
        }
        let id = made.sheet;
        let ops = made.ops;
        if self.commit_as(ops, Some(label)) {
            self.open = Some(id);
            self.selection.clear();
            self.view = crate::view_math::View::default();
            self.refresh();
            true
        } else {
            false
        }
    }
}
