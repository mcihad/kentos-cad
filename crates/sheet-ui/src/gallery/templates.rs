//! A gallery card acted on and a template used, deleted or kept (gallery.rs's Designer).

use super::*;

impl Designer {
    /// Does what the gallery offers for the chosen card.
    pub(super) fn act(&mut self, a: TemplateAction) -> Vec<Effect> {
        let Some((id, source, name)) = self
            .picked_card()
            .map(|c| (c.id.to_owned(), c.source, c.template.meta.name.clone()))
        else {
            return Vec::new();
        };
        if a.label(source).is_none() {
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
                let said = match source {
                    CardSource::Device => format!(
                        "“{name}” paftada açıldı. Değişiklikleri Şablon olarak kaydet → “Bu şablonu güncelle” ile geri yazın."
                    ),
                    CardSource::System => format!(
                        "“{name}” paftada açıldı. Şablon olarak kaydet ile kendi şablonunuz olarak saklayın; sistem şablonu değişmez."
                    ),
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
                t.meta.author = self.ctx.project.user.clone();
                let saved = t.meta.name.clone();
                if !self.keep_template(&new, t) {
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
            TemplateAction::Delete => {
                if let Some(g) = &mut self.gallery {
                    g.asking = Some(Asking::Delete { id, name });
                }
                Vec::new()
            }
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
        // Its questions first: the gallery stays under them.
        let label = format!("Şablondan pafta: {}", t.meta.name);
        self.ask_then_use(&t, choice, label)
    }

    /// Sil, answered.
    pub(super) fn delete_template(&mut self, id: &str) -> Vec<Effect> {
        let Some(name) = self.kept(id).map(|r| r.template.meta.name.clone()) else {
            return Vec::new();
        };
        if let Some(store) = &self.store
            && let Err(e) = store.remove_template(id)
        {
            return vec![Effect::Say(Say::Error, format!("Şablon silinemedi: {e}"))];
        }
        self.user_templates.retain(|x| x.id != id);
        if let Some(g) = &mut self.gallery {
            g.selected = None;
            g.thumbs.remove(id);
        }
        vec![Effect::Say(
            Say::Success,
            format!("“{name}” bu cihazdan silindi."),
        )]
    }

    /// A new id for a template of this device: a UUIDv7.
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

    /// Keeps a template under `id` (in the store, when there is one); false when it could not be written.
    pub(crate) fn keep_template(&mut self, id: &str, t: Template) -> bool {
        if let Some(store) = &self.store
            && let Err(e) = store.save_template(id, &t)
        {
            self.error = Some(format!("Şablon kaydedilemedi: {e}"));
            return false;
        }
        self.user_templates.retain(|x| x.id != id);
        self.user_templates.push(StoredTemplate {
            id: id.to_owned(),
            saved: 0,
            template: t,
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

    /// The same, the viewports placed as Yeni pafta's extent chose (docs/adr/9147); none: at the drawing area's centre,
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
        // The template's own sheet name; one the book has already takes “ 2”, “ 3” … so two sheets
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
