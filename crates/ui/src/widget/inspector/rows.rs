//! The inspector's rows: fields, fixed, custom, category, subject, toolbar and help (inspector.rs's Inspector).

use super::*;
use iced::widget::column;

impl<'a, Message: Clone + 'a> Inspector<'a, Message> {
    /// Alan satırı; altında varsa uzun metin düzenleyicisi ve hata satırı.
    pub(super) fn field_rows(
        &self,
        id: PropertyId,
        field: &'a Field,
        value: &'a Value,
        candidates: &[(ObjectId, String)],
        pickable: bool,
        rows: &mut Vec<Element<'a, Message>>,
    ) {
        let modified = self.state.is_modified(id, value);
        let varied = self.varied.contains(&id);

        let name = if field.required && field.editable {
            format!("{} *", field.name)
        } else {
            field.name.clone()
        };

        let revert = modified.then(|| {
            tip(
                button(container(icon(Icon::Undo).size(12.0)).center(Fill))
                    .on_press(self.emit(Event::Revert(id)))
                    .padding(0)
                    .width(metrics::inline())
                    .height(metrics::inline())
                    .style(style::button::subtle),
                Tip::new("İlk değerine döndür").body(original_text(self.state, id, field)),
                Position::Left,
            )
        });
        let revert = revert.map(|revert| container(revert).padding([0, 2]).into());

        let numeric = field.editable
            && matches!(
                field.kind,
                FieldKind::Integer { .. } | FieldKind::Real { .. } | FieldKind::Range { .. }
            );
        let scrub = numeric.then(|| {
            self.scrubbed_lead(id, field, value, kind_icon(field), name.clone(), modified)
        });

        let key = self.key_cell(
            kind_icon(field),
            name,
            field.editable,
            modified,
            scrub,
            revert,
        );
        let line = SheetRow::new(
            key,
            self.editor(id, field, value, candidates, pickable),
            KeyWidth::Fixed(self.state.key_width()),
            metrics::row(),
        );

        // Sağ tık: ilk değer, boşaltma ve kopyalama.
        let on_event = self.on_event.clone();
        let copy = if varied {
            None
        } else {
            match (&field.kind, value) {
                (FieldKind::Object { .. }, Value::Object(object)) => {
                    Some(object_label(candidates, *object))
                }
                _ => Some(field.format_with_unit(value)).filter(|text| !text.is_empty()),
            }
        };
        let clearable = field.editable && !field.required && (!value.is_null() || varied);
        let line = ContextMenu::new(line, move |_| {
            let mut menu = Menu::new().header(field.name.clone());

            menu = menu
                .item(
                    "İlk değerine döndür",
                    modified.then(|| on_event(Event::Revert(id))),
                )
                .icon(Icon::Undo);
            menu = menu
                .item(
                    "Boş bırak",
                    clearable.then(|| {
                        on_event(Event::Set {
                            id,
                            value: Value::Null,
                        })
                    }),
                )
                .icon(Icon::Eraser);
            menu.separator()
                .item(
                    "Değeri kopyala",
                    copy.clone().map(|text| on_event(Event::Copy(text))),
                )
                .icon(Icon::Copy)
        });

        rows.push(
            mouse_area(line)
                .on_enter(self.emit(Event::Hover(id)))
                .into(),
        );

        if let Some(content) = self.state.editors.get(&id) {
            let on_event = self.on_event.clone();

            rows.push(block(
                column![
                    text_editor(content)
                        .on_action(move |action| on_event(Event::TextAction(id, action)))
                        .font(typography::ui())
                        .size(typography::body())
                        .height(typography::scaled(96.0))
                        .style(style::field::text_area),
                    row![
                        space::horizontal(),
                        button(container(label::body("Vazgeç")).center_y(Fill))
                            .on_press(self.emit(Event::CloseEditor { id, apply: false }))
                            .padding([0, 12])
                            .height(metrics::control())
                            .style(style::button::secondary),
                        button(container(label::strong("Uygula")).center_y(Fill))
                            .on_press(self.emit(Event::CloseEditor { id, apply: true }))
                            .padding([0, 12])
                            .height(metrics::control())
                            .style(style::button::primary),
                    ]
                    .spacing(6),
                ]
                .spacing(6),
            ));
        }

        if let Some(error) = self
            .state
            .drafts
            .get(&id)
            .and_then(|draft| draft.error.clone())
        {
            rows.push(
                column![
                    container(
                        row![
                            icon(Icon::Warning).size(12.0).tone(Tone::Danger),
                            label::caption(error).style(style::text::danger),
                        ]
                        .spacing(6)
                        .align_y(Center),
                    )
                    .padding([4.0, metrics::cell_pad()])
                    .width(Fill),
                    rule(),
                ]
                .into(),
            );
        }
    }

    pub(super) fn fixed_row(
        &self,
        name: Fragment<'a>,
        value: String,
        mono: bool,
    ) -> Element<'a, Message> {
        let shown = Elided::new(value.clone())
            .size(typography::body())
            .font(if mono {
                typography::mono()
            } else {
                typography::ui()
            })
            .width(Fill);
        let on_event = self.on_event.clone();

        let line = SheetRow::new(
            self.key_cell(Icon::Lock, name.to_string(), false, false, None, None),
            Cell::flat(container(shown).padding([0.0, metrics::cell_pad()])),
            KeyWidth::Fixed(self.state.key_width()),
            metrics::row(),
        );

        ContextMenu::new(line, move |_| {
            Menu::new()
                .item("Değeri kopyala", on_event(Event::Copy(value.clone())))
                .icon(Icon::Copy)
        })
        .into()
    }

    pub(super) fn custom_row(
        &self,
        name: String,
        glyph: Option<Icon>,
        element: Element<'a, Message>,
    ) -> Element<'a, Message> {
        SheetRow::new(
            self.key_cell(
                glyph.unwrap_or(Icon::Properties),
                name,
                true,
                false,
                None,
                None,
            ),
            if is_cell(&element) {
                element
            } else {
                Cell::padded(element).into()
            },
            KeyWidth::Fixed(self.state.key_width()),
            metrics::row(),
        )
        .into()
    }

    pub(super) fn category_row(
        &self,
        title: &str,
        count: usize,
        modified: usize,
    ) -> Element<'a, Message> {
        let collapsed = self.state.collapsed.contains(title);

        let mut says = row![].spacing(8).align_y(Center);

        if modified > 0 {
            says = says.push(label::caption(format!("{modified} değişti")).style(
                |theme: &Theme| iced::widget::text::Style {
                    color: Some(Tokens::of(theme).accent_hover),
                },
            ));
        }

        says = says.push(label::mono_caption(count.to_string()));

        column![
            button(head_face(
                title.to_owned().into(),
                Some(!collapsed),
                Some(says.into()),
            ))
            .on_press(self.emit(Event::Collapse(title.to_owned())))
            .padding(0)
            .width(Fill)
            .style(style::button::category),
            rule(),
        ]
        .into()
    }

    pub(super) fn subject_row(&self, subject: Subject<'a, Message>) -> Element<'a, Message> {
        let mut text = column![
            Elided::new(subject.title)
                .size(typography::title())
                .font(typography::ui_strong())
                .width(Fill)
        ]
        .spacing(2)
        .width(Fill);

        let mut meta = row![].spacing(6).align_y(Center);
        let mut has_meta = false;

        if let Some((color, path)) = subject.layer {
            meta = meta
                .push(crate::widget::swatch(color))
                .push(label::muted(path));
            has_meta = true;
        }

        if let Some(detail) = subject.detail {
            meta = meta.push(space::horizontal()).push(label::caption(detail));
            has_meta = true;
        }

        if has_meta {
            text = text.push(meta.width(Fill));
        }

        let mut line = row![].spacing(10).align_y(Center);

        if let Some(glyph) = subject.glyph {
            let side = typography::from_default(34.0);

            line = line.push(
                container(icon(glyph).size(18.0))
                    .width(side)
                    .height(side)
                    .center(side)
                    .style(style::container::tile),
            );
        }

        line = line.push(text);

        for (glyph, description, message) in subject.actions {
            let side = metrics::control();

            line = line.push(tip(
                button(container(icon(glyph).size(14.0)).center(Fill))
                    .on_press(message)
                    .padding(0)
                    .width(side)
                    .height(side)
                    .style(style::button::subtle),
                Tip::new(description),
                Position::Bottom,
            ));
        }

        container(line)
            .padding([10, 10])
            .width(Fill)
            .style(style::container::surface)
            .into()
    }

    pub(super) fn toolbar_row(&self, shown: usize, total: usize) -> Element<'a, Message> {
        let on_event = self.on_event.clone();
        let state = self.state;

        let mut search = InputField::new("Özellik ara", &state.filter)
            .on_input(move |filter| on_event(Event::Filter(filter)))
            .icon(Icon::Search)
            .clear(self.emit(Event::Filter(String::new())));

        if !state.filter.trim().is_empty() {
            search = search.suffix(format!("{shown}/{total}"));
        }

        let on_view = self.on_event.clone();
        let view = Segmented::new(
            [View::Categories, View::Alphabetical],
            if state.alphabetical {
                View::Alphabetical
            } else {
                View::Categories
            },
            move |view| on_view(Event::Alphabetical(view == View::Alphabetical)),
        )
        .icons([Icon::Properties, Icon::Svg(ALPHABETICAL)])
        .icon_only()
        .compact();

        let toggle = |glyph: Icon, description: &'static str, active: bool, event: Event| {
            let side = metrics::control();

            tip(
                button(container(icon(glyph).size(14.0)).center(Fill))
                    .on_press(self.emit(event))
                    .padding(0)
                    .width(side)
                    .height(side)
                    .style(style::button::tool(active)),
                Tip::new(description),
                Position::Bottom,
            )
        };

        container(
            row![
                search,
                view,
                toggle(
                    Icon::Svg(MODIFIED),
                    if state.modified_only {
                        "Bütün alanları göster"
                    } else {
                        "Yalnız değişen alanları göster"
                    },
                    state.modified_only,
                    Event::ModifiedOnly(!state.modified_only),
                ),
                toggle(
                    Icon::EyeOff,
                    if state.hide_empty {
                        "Boş alanları göster"
                    } else {
                        "Boş alanları gizle"
                    },
                    state.hide_empty,
                    Event::HideEmpty(!state.hide_empty),
                ),
            ]
            .spacing(6)
            .align_y(Center),
        )
        .padding([6, 8])
        .width(Fill)
        .style(style::container::surface)
        .into()
    }

    /// Yardım bölümü: imlecin üzerindeki alanın türü, kısıtları ve
    /// açıklaması; varsa hatalı alan sayısı.
    pub(super) fn help_section(&self) -> Element<'a, Message> {
        let errors = self
            .state
            .drafts
            .values()
            .filter(|draft| draft.error.is_some())
            .count();

        let hovered = self.state.hovered.and_then(|hovered| {
            self.entries.iter().find_map(|entry| match entry {
                Entry::Field {
                    id, field, value, ..
                } if *id == hovered => Some((*id, *field, *value)),
                _ => None,
            })
        });

        let mut content = Column::new().spacing(4);

        if errors > 0 {
            content = content.push(
                row![
                    icon(Icon::Warning).size(12.0).tone(Tone::Danger),
                    label::caption(format!(
                        "{errors} alanda geçersiz değer; düzeltilene kadar kaydedilmez."
                    ))
                    .style(style::text::danger),
                ]
                .spacing(6)
                .align_y(Center),
            );
        }

        content = match hovered {
            Some((id, field, value)) => {
                let mut flags = Vec::new();

                if field.required {
                    flags.push(("Zorunlu", false));
                }

                if !field.editable {
                    flags.push(("Salt okunur", false));
                }

                if self.state.is_modified(id, value) {
                    flags.push(("Değişti", true));
                }

                if self.varied.contains(&id) {
                    flags.push(("Çeşitli", false));
                }

                let mut title = row![label::strong(field.name.clone())]
                    .spacing(6)
                    .align_y(Center);

                for (flag, accent) in flags {
                    title = title.push(pill(flag, accent));
                }

                let mut content = content.push(title).push(label::caption(field.summary()));

                if let Some(description) = &field.description {
                    content = content.push(label::muted(description.clone()));
                }

                content
            }
            None => content.push(label::caption(
                "Bir alanın üzerine gelin: türü, kısıtları ve açıklaması burada görünür.",
            )),
        };

        container(content)
            .padding([8, 10])
            .width(Fill)
            .style(style::container::surface)
            .into()
    }
}
