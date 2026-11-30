//! The Formlar window's events (step.rs sorts them): the forms' list, the items added to a form, the section library, comments and the kept draft.

use super::step::{Stepped, edited};
use super::*;

impl App {
    /// The forms' list and a new form.
    pub(super) fn forms_list_step(
        &mut self,
        mut w: Window,
        event: Event,
        _fields: Vec<LayerField>,
        _chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::Choose(id) => {
                if w.dirty && w.chosen.as_deref() != Some(id.as_str()) {
                    self.say(
                        Level::Warn,
                        "Formdaki değişiklikler kaydedilmedi: önce Taslağı kaydet’e ya da Vazgeç’e basın.",
                    );
                    return Stepped::Left(Task::none());
                }
                self.choose_into(&mut w, &id);
            }
            Event::NewForm => {
                // The selected record's layer before the map's active one (GIS-026): a form is made for the data the
                // user is looking at.
                let selected = self.selection.ids().first().copied();
                let layer = self.document.as_ref().map(|d| {
                    selected
                        .and_then(|s| d.model.get(s))
                        .map(|e| e.base().layer_id.clone())
                        .unwrap_or_else(|| d.model.layers().active().to_owned())
                });
                w.new_form = Some(NewForm {
                    name: String::new(),
                    layer,
                });
            }
            Event::NewName(text) => {
                if let Some(n) = w.new_form.as_mut() {
                    n.name = text;
                }
            }
            Event::NewLayer(layer) => {
                if let Some(n) = w.new_form.as_mut() {
                    n.layer = Some(layer);
                }
            }
            Event::CancelNew => w.new_form = None,
            Event::Create => {
                let Some(n) = w.new_form.clone() else {
                    return Stepped::Left(Task::none());
                };
                let Some(layer) = n.layer else {
                    self.warn("Formun katmanını seçin.");
                    return Stepped::Left(Task::none());
                };
                let name = if n.name.trim().is_empty() {
                    format!("{} formu", self.form_layer_name(&layer))
                } else {
                    n.name.clone()
                };
                if let Some(done) = self.edit_forms(FormsOp::Create {
                    id: None,
                    name,
                    layer,
                    body: None,
                }) && let Some(made) = done.form
                {
                    self.say(
                        Level::Success,
                        format!("“{}” formu katmanın alanlarından oluşturuldu.", made.name),
                    );
                    self.choose_into(&mut w, &made.id);
                }
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }

    /// An item added to the form: a tab, a group, a note, a field, a related list, a reference.
    pub(super) fn forms_items_step(
        &mut self,
        mut w: Window,
        event: Event,
        fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::SelectItem(id) => w.item = Some(id),
            Event::InspectorSection(name) => {
                if !w.toggled_sections.remove(name) {
                    w.toggled_sections.insert(name);
                }
            }
            Event::FormSettings => {
                w.item = None;
                w.previewing = false;
                w.changes = false;
                w.flow = false;
            }
            Event::AddTab => {
                let mut made = None;
                if let Some(body) = w.body.as_mut() {
                    made = Some(add_tab(body));
                    w.dirty = true;
                }
                w.item = made;
            }
            Event::AddGroup => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("grup", &taken);
                let item = FormItem::Group {
                    across: false,
                    id: id.clone(),
                    label: Some("Grup".into()),
                    columns: None,
                    visible_when: None,
                    collapsed: false,
                    items: Vec::new(),
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::AddNote => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("not", &taken);
                let item = FormItem::Note {
                    id: id.clone(),
                    text: "Açıklama".into(),
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::AddField(key) => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let name = fields
                    .iter()
                    .find(|f| f.key() == key)
                    .map_or(key.as_str(), |f| f.name.as_str());
                let id = kentos_forms::item_id_of(name, &taken);
                let mut field = FormField::new(id.clone(), key.clone());
                field.required = fields.iter().any(|f| f.key() == key && f.required);
                let item = FormItem::Field(field);
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::NewFieldName(text) => {
                w.new_field = text;
                w.column_done = None;
            }
            Event::NewFieldKind(kind) => w.new_field_kind = Some(kind),
            Event::CreateField => {
                // The layer's field made through the layer's fields (`cad.layers.edit`), then put on the form where the
                // chosen item is: the person stays in the form (docs/adr/9141).
                let name = w.new_field.trim().to_owned();
                let layer = w
                    .chosen
                    .as_deref()
                    .and_then(|id| self.project_forms().iter().find(|f| f.id == id))
                    .map(|f| f.layer.clone());
                let Some(layer) = layer else {
                    return Stepped::Left(Task::none());
                };
                if name.is_empty() {
                    self.say(Level::Warn, "Yeni alanın adını yazın.");
                    return Stepped::Left(Task::none());
                }
                if fields.iter().any(|f| f.name == name || f.key() == name) {
                    self.say(
                        Level::Warn,
                        format!("“{name}” alanı katmanda var; listeden basıp forma ekleyin."),
                    );
                    return Stepped::Left(Task::none());
                }
                let kind = w
                    .new_field_kind
                    .unwrap_or(kentos_commands::LayerFieldKind::Text);
                // A data layer's field is a column of its table (docs/adr/9318): what the table gets is asked first,
                // from the command's plan (the table, the rows empty in it); a source that cannot take it says why.
                let data_layer = self
                    .document
                    .as_ref()
                    .and_then(|d| d.model.layers().get(&layer))
                    .is_some_and(|n| n.data.is_some());
                if data_layer {
                    let field = kentos_commands::LayerField::new(&name, kind);
                    let input = kentos_commands::LayersColumns {
                        action: kentos_commands::LayerColumnsAction::Add,
                        layer: layer.clone(),
                        fields: Some(vec![field.clone()]),
                        expected_revision: None,
                    };
                    let Some(doc) = self.document.as_mut() else {
                        return Stepped::Left(Task::none());
                    };
                    match kentos_native_application::layers_columns::plan(
                        &ExecutionContext::new(&mut doc.model),
                        &input,
                    ) {
                        kentos_commands::CommandResult::Completed { output, .. } => {
                            w.column_ask = Some(crate::forms::designer::ColumnAsk {
                                layer,
                                field,
                                table: output.table,
                                rows: output.rows,
                            });
                            self.gis.forms_window = Some(w);
                        }
                        kentos_commands::CommandResult::Failed { error }
                        | kentos_commands::CommandResult::Conflict { error }
                        | kentos_commands::CommandResult::NeedsInput { error } => {
                            self.say(Level::Error, error.message);
                        }
                        _ => {}
                    }
                    return Stepped::Left(Task::none());
                }
                let mut all = fields.clone();
                all.push(kentos_commands::LayerField::new(&name, kind));
                let mut input =
                    kentos_commands::LayersEdit::new(kentos_commands::LayerEditOperation::Fields);
                input.layer = Some(layer);
                input.fields = Some(all);
                let Some(doc) = self.document.as_mut() else {
                    return Stepped::Left(Task::none());
                };
                match kentos_native_application::layers_edit::execute(
                    &mut ExecutionContext::new(&mut doc.model),
                    input,
                ) {
                    kentos_commands::CommandResult::Completed { .. } => {}
                    kentos_commands::CommandResult::Failed { error }
                    | kentos_commands::CommandResult::Conflict { error }
                    | kentos_commands::CommandResult::NeedsInput { error } => {
                        self.say(Level::Error, error.message);
                        return Stepped::Left(Task::none());
                    }
                    _ => return Stepped::Left(Task::none()),
                }
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of(&name, &taken);
                let item = FormItem::Field(FormField::new(id.clone(), name.clone()));
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
                w.new_field.clear();
                self.say(
                    Level::Success,
                    format!("“{name}” alanı katmana eklendi ve forma kondu."),
                );
            }
            Event::ConfirmColumn => {
                let Some(ask) = w.column_ask.take() else {
                    return Stepped::Left(Task::none());
                };
                let input = kentos_commands::LayersColumns {
                    action: kentos_commands::LayerColumnsAction::Add,
                    layer: ask.layer.clone(),
                    fields: Some(vec![ask.field.clone()]),
                    expected_revision: None,
                };
                let Some(doc) = self.document.as_mut() else {
                    return Stepped::Left(Task::none());
                };
                match kentos_native_application::layers_columns::execute(
                    &mut ExecutionContext::new(&mut doc.model),
                    input,
                ) {
                    kentos_commands::CommandResult::Completed { output, .. } => {
                        let name = ask.field.name.clone();
                        let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                        let id = kentos_forms::item_id_of(&name, &taken);
                        let item = FormItem::Field(FormField::new(id.clone(), name.clone()));
                        edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                        w.item = Some(id);
                        w.new_field.clear();
                        // The source changed now, the form only in its draft: said apart (docs/adr/9363).
                        let done = format!(
                            "Sütun kaynakta oluşturuldu · Form alanı taslakta: “{name}” “{}” tablosunda, var olan \
                             satırlarda boş; form yayınlanınca kayıt formunda görünür.",
                            output.table
                        );
                        w.column_done = Some(done.clone());
                        self.say(Level::Success, done);
                    }
                    kentos_commands::CommandResult::Failed { error }
                    | kentos_commands::CommandResult::Conflict { error }
                    | kentos_commands::CommandResult::NeedsInput { error } => {
                        self.say(Level::Error, error.message);
                        self.gis.forms_window = Some(w);
                        return Stepped::Left(Task::none());
                    }
                    _ => {}
                }
            }
            Event::CancelColumn => w.column_ask = None,
            Event::AddRelated => {
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of("iliskili", &taken);
                let item = FormItem::Related {
                    min: None,
                    max: None,
                    id: id.clone(),
                    label: Some("İlişkili kayıtlar".into()),
                    layer: String::new(),
                    field: String::new(),
                    visible_when: None,
                    view: kentos_commands::RelatedView::List,
                    actions: None,
                    columns: Vec::new(),
                };
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::AddReference => {
                let form_layer = self.chosen_form().map(|f| f.layer.clone());
                let relations = self
                    .document
                    .as_ref()
                    .map(|d| d.model.settings().relations.clone())
                    .unwrap_or_default();
                let held: Vec<String> = w
                    .body
                    .as_ref()
                    .map(|b| {
                        b.walk()
                            .into_iter()
                            .filter_map(|(_, i)| match i {
                                FormItem::Field(f) => Some(f.field.clone()),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let Some(r) = relations
                    .iter()
                    .find(|r| Some(&r.child) == form_layer.as_ref() && !held.contains(&r.field))
                    .or_else(|| {
                        relations
                            .iter()
                            .find(|r| Some(&r.child) == form_layer.as_ref())
                    })
                    .cloned()
                else {
                    self.warn("Bu formun katmanını alt katman sayan bir ilişki yok; önce İlişkiler penceresinden bir ilişki kurun.");
                    return Stepped::Left(Task::none());
                };
                let label = self
                    .layer_fields_of(&r.parent)
                    .iter()
                    .find(|f| f.kind == kentos_commands::LayerFieldKind::Text)
                    .map(|f| f.key().to_owned());
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                let id = kentos_forms::item_id_of(&r.field, &taken);
                let mut field = FormField::new(id.clone(), r.field.clone());
                field.label = Some(r.name.clone());
                field.lookup = Some(kentos_commands::FormLookup {
                    layer: r.parent.clone(),
                    key: kentos_commands::LOOKUP_UID.into(),
                    label,
                    ..kentos_commands::FormLookup::default()
                });
                let item = FormItem::Field(field);
                edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                w.item = Some(id);
            }
            Event::RelatedFrom(relation) => {
                let r = self.document.as_ref().and_then(|d| {
                    d.model
                        .settings()
                        .relations
                        .iter()
                        .find(|r| r.id == relation)
                        .cloned()
                });
                if let (Some(id), Some(r)) = (chosen_item.clone(), r) {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Related {
                            layer,
                            field,
                            label,
                            ..
                        }) = find_mut(&mut b.items, &id)
                        {
                            *layer = r.child.clone();
                            *field = r.field.clone();
                            if label.as_deref().is_none_or(|l| l == "İlişkili kayıtlar") {
                                *label = Some(r.name.clone());
                            }
                        }
                    });
                }
            }
            Event::Palette(p) => w.palette = p,
            Event::DropPublish => {}
            // Değer listeleri from the designer comes back to it as it was (docs/adr/9322).
            Event::OpenDomains => {
                self.gis.forms_window = Some(w);
                return Stepped::Left(self.open_domains_for(None));
            }
            Event::NewDomainForField => {
                let target = self.chosen_list_field(&w, &fields);
                self.gis.forms_window = Some(w);
                return Stepped::Left(self.open_domains_for(target));
            }
            Event::LinkDomain(domain) => {
                let Some((layer, field, _, _)) = self.chosen_list_field(&w, &fields) else {
                    return Stepped::Left(Task::none());
                };
                // The layer field linked through the same command as Alanlar's Projenin listesi; the draft's list from
                // another layer dropped, the field's list now the project's.
                if let Err(why) = self.link_field_domain(&layer, &field, &domain) {
                    self.warn(why);
                    return Stepped::Left(Task::none());
                }
                if let Some(id) = chosen_item.clone() {
                    edited(&mut w, &|b| {
                        if let Some(FormItem::Field(f)) = find_mut(&mut b.items, &id) {
                            f.lookup = None;
                        }
                    });
                }
            }
            Event::PropertiesScrolled(y) => w.properties_offset = y,
            Event::AddRelationItem(relation) => {
                let form_layer = self.chosen_form().map(|f| f.layer.clone());
                let r = self.document.as_ref().and_then(|d| {
                    d.model
                        .settings()
                        .relations
                        .iter()
                        .find(|r| r.id == relation)
                        .cloned()
                });
                let Some(r) = r else {
                    return Stepped::Left(Task::none());
                };
                let taken = w.body.as_ref().map(|b| ids(&b.items)).unwrap_or_default();
                if Some(&r.parent) == form_layer.as_ref() {
                    let id = kentos_forms::item_id_of(&r.id, &taken);
                    let item = FormItem::Related {
                        min: None,
                        max: None,
                        id: id.clone(),
                        label: Some(r.name.clone()),
                        layer: r.child.clone(),
                        field: r.field.clone(),
                        visible_when: None,
                        view: kentos_commands::RelatedView::List,
                        actions: None,
                        columns: Vec::new(),
                    };
                    edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                    w.item = Some(id);
                } else if Some(&r.child) == form_layer.as_ref() {
                    let label = self
                        .layer_fields_of(&r.parent)
                        .iter()
                        .find(|f| f.kind == kentos_commands::LayerFieldKind::Text)
                        .map(|f| f.key().to_owned());
                    let id = kentos_forms::item_id_of(&r.field, &taken);
                    let mut field = FormField::new(id.clone(), r.field.clone());
                    field.label = Some(r.name.clone());
                    field.lookup = Some(kentos_commands::FormLookup {
                        layer: r.parent.clone(),
                        key: kentos_commands::LOOKUP_UID.into(),
                        label,
                        ..kentos_commands::FormLookup::default()
                    });
                    let item = FormItem::Field(field);
                    edited(&mut w, &|b| place(b, chosen_item.as_deref(), item.clone()));
                    w.item = Some(id);
                }
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }

    /// The section library, the comments and the draft kept on this device.
    pub(super) fn forms_sections_step(
        &mut self,
        mut w: Window,
        event: Event,
        fields: Vec<LayerField>,
        chosen_item: Option<String>,
    ) -> Stepped {
        match event {
            Event::SectionName(text) => w.section_name = text,
            Event::SaveSection => {
                let item = chosen_item
                    .as_deref()
                    .and_then(|id| w.body.as_ref().and_then(|b| find(&b.items, id)))
                    .cloned();
                let Some(item) = item else {
                    self.warn("Bölüm kitaplığına koymak için bir öğe seçin.");
                    self.gis.forms_window = Some(w);
                    return Stepped::Left(Task::none());
                };
                let name = if w.section_name.trim().is_empty() {
                    crate::forms::designer_view::item_words(&item)
                } else {
                    w.section_name.trim().to_owned()
                };
                let saved = self.form_moment().0.unwrap_or_default();
                match self
                    .gis
                    .form_files
                    .save_section(&name, &item, &fields, saved)
                {
                    Ok(v) => {
                        self.say(
                            Level::Success,
                            format!("“{name}” bölüm kitaplığına {v}. sürüm olarak kondu."),
                        );
                        w.section_name.clear();
                        w.palette = Palette::Sections;
                    }
                    Err(why) => self.warn(format!("Bölüm kaydedilemedi: {why}")),
                }
            }
            Event::InsertSection(i) => {
                let section = self.gis.form_files.sections().into_iter().nth(i);
                if let (Some(s), Some(body)) = (section, w.body.as_ref()) {
                    let missing: Vec<String> = crate::forms::library::bindings(&s, &fields)
                        .into_iter()
                        .filter(|(_, to)| to.is_none())
                        .map(|(from, _)| from)
                        .collect();
                    match pasted(body, s.item.clone(), &s.fields, &fields) {
                        Ok(item) => {
                            let id = item.id().to_owned();
                            let tab = matches!(item, FormItem::Tab { .. });
                            edited(&mut w, &|b| {
                                if tab {
                                    b.items.push(item.clone());
                                } else {
                                    place(b, chosen_item.as_deref(), item.clone());
                                }
                            });
                            w.item = Some(id);
                            if missing.is_empty() {
                                self.say(
                                    Level::Success,
                                    format!(
                                        "“{}” ({}. sürüm) eklendi; alanları bağlandı.",
                                        s.name, s.version
                                    ),
                                );
                            } else {
                                self.say(
                                    Level::Warn,
                                    format!(
                                        "“{}” ({}. sürüm) eklendi; katmanda olmayan alanlar: {}. Ön denetim onları gösterir.",
                                        s.name,
                                        s.version,
                                        missing.join(", ")
                                    ),
                                );
                            }
                        }
                        Err(why) => self.warn(why),
                    }
                }
            }
            Event::CommentText(text) => w.comment_text = text,
            Event::AddComment => {
                let Some(form) = w.chosen.clone() else {
                    return Stepped::Left(Task::none());
                };
                if w.comment_text.trim().is_empty() {
                    self.gis.forms_window = Some(w);
                    return Stepped::Left(Task::none());
                }
                let (at, author) = self.form_moment();
                let item = chosen_item.clone().filter(|id| {
                    self.chosen_form()
                        .is_some_and(|f| find(&f.draft.items, id).is_some())
                });
                let text = std::mem::take(&mut w.comment_text);
                self.gis.forms_window = Some(w);
                if self
                    .edit_forms(FormsOp::Comment {
                        id: form,
                        item,
                        text,
                        author,
                        at,
                    })
                    .is_some()
                {
                    self.say(Level::Success, "Yorum forma eklendi.");
                }
                return Stepped::Left(Task::none());
            }
            Event::ResolveComment(comment, resolved) => {
                let Some(form) = w.chosen.clone() else {
                    return Stepped::Left(Task::none());
                };
                self.gis.forms_window = Some(w);
                self.edit_forms(FormsOp::Resolve {
                    id: form,
                    comment,
                    resolved,
                });
                return Stepped::Left(Task::none());
            }
            Event::RestoreDraft => {
                if let Some(k) = w.kept.take() {
                    w.undo.push(w.body.clone().unwrap_or_default());
                    w.body = Some(k.body);
                    w.name = k.name;
                    w.dirty = true;
                    self.say(
                        Level::Info,
                        "Bu cihazda kalan taslak geri yüklendi; kaydetmek için Taslağı kaydet’e basın.",
                    );
                }
            }
            Event::DropKept => {
                if let (Some(_), Some(form)) = (w.kept.take(), w.chosen.as_deref()) {
                    self.drop_form_draft(form);
                }
            }
            _ => return Stepped::Other(w),
        }
        Stepped::Kept(w)
    }
}
