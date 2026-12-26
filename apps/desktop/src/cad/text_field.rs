//! The text field over the drawing,
//! for two things:
//!
//! - Yazı: the tool asks for it where the text will start
//!   (`ViewChange::Text`); what is typed goes back to the tool
//!   (`Tool::text_typed`);
//! - a double click on a text, a dimension or a leader (its note, docs/adr/0146
//!   §7), no command running, edits its value in place; the drawn text is hidden meanwhile;
//! - a double click on an insert with attributes opens Öznitelik düzenle (attribute_edit.rs);
//! - a double click on a zoning sign bound to its object (docs/adr/9383) selects that object and shows Öznitelikler.
//!
//! Enter keeps what is typed (trimmed), Esc drops it. As the web's blur, a
//! press on the drawing or a command from the ribbon or a menu keeps it
//! first: a click elsewhere with Yazı running keeps this text and opens the
//! next field there. The field follows the drawing when the view pans or
//! zooms. It is not turned with the text: Iced's text box does not rotate.

use std::time::{Duration, Instant};

use iced::widget::{column, container, pin};
use iced::{Element, Fill, Task};
use kentos_commands::Entity;
use kentos_domain::Slot;
use kentos_interaction::{TextField, Vec2, dimension_layout};
use kentos_ui::label;
use kentos_ui::theme::Tokens;

use crate::app::{App, Message};

/// The field's widget id: focused when it opens.
pub const ID: &str = "cizim-yazi-alani";

/// Two presses on the same object closer than this are a double click.
const DOUBLE_CLICK: Duration = Duration::from_millis(450);

/// An open field.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    /// Where its text starts (a new text, a text), or a dimension's value's centre.
    pub at: Vec2,
    /// The text's height, metres: the field's type size follows it.
    pub height: f64,
    /// Where `at` is on the text: shares along its width (0 left, ½ centre, 1
    /// right) and of its height over its baseline (its alignment, docs/adr/0145).
    pub along: f64,
    pub up: f64,
    pub text: String,
    pub placeholder: String,
    pub hint: &'static str,
    /// The text or dimension being edited; none for Yazı's new text.
    pub editing: Option<Slot>,
    /// Enter in the empty field answers the tool with an empty text (Kılavuz,
    /// docs/adr/0146 §7); otherwise an empty field's Enter is as Esc.
    pub empty: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Input(String),
    /// Enter.
    Keep,
}

impl App {
    /// Yazı asked for a field where its text will start: it stands where the
    /// text will by its alignment (docs/adr/0145), and Artır's next number
    /// comes in it, chosen, so typing replaces it and Enter keeps it.
    pub(crate) fn open_text_field(&mut self, field: TextField) {
        let (along, up) = field.align.map_or((0.0, 0.0), |a| (a.along(), a.up()));
        let text = field.initial.unwrap_or_default();
        self.text_field_select = !text.is_empty();
        self.cad.text_field = Some(Open {
            at: field.at,
            height: field.height,
            along,
            up,
            text,
            placeholder: field.placeholder.unwrap_or("Yazıyı yazın").to_owned(),
            hint: field.hint.unwrap_or("Enter: ekle · Esc: vazgeç"),
            editing: None,
            empty: field.empty,
        });
        self.text_field_focus = true;
    }

    /// Whether a press at `world` is the second of a double click on the object the last one selected.
    pub(crate) fn pressed_again(&self, world: Vec2) -> bool {
        let tolerance = self.draft.pick_aperture / self.viewport.camera.scale;
        self.last_click.is_some_and(|(last, at, place)| {
            at.elapsed() <= DOUBLE_CLICK
                && kentos_num::hypot(place.x - world.x, place.y - world.y) <= tolerance
                && self.spatial.pick(world, tolerance) == Some(last)
        })
    }

    /// A left press on the drawing with no command running: a second one on the same object soon after opens its
    /// editor (docs/adr/9506): a text's and a dimension's field, a table's window, or [`App::edit_object`]'s.
    pub(crate) fn maybe_edit(&mut self, world: Vec2) -> Task<Message> {
        if self.document.is_none() {
            return Task::none();
        }
        let tolerance = self.draft.pick_aperture / self.viewport.camera.scale;
        let Some(slot) = self.spatial.pick(world, tolerance) else {
            self.last_click = None;
            return Task::none();
        };
        let double = self.pressed_again(world);
        self.last_click = Some((slot, Instant::now(), world));
        if double {
            return self.edit_words(slot);
        }
        Task::none()
    }

    /// The object opened for editing (a double click, Metni düzenle): a text, a dimension's or a leader's words in
    /// place, a table in its window, any other in its own editor.
    pub(crate) fn edit_words(&mut self, slot: Slot) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let Some(entity) = doc.model.get(slot) else {
            return Task::none();
        };
        // A zoning sign bound to its object (İmar sembolü, docs/adr/9383): the object's values in Öznitelikler, where a
        // change is the object's and every sign bound to it follows in the same step.
        if let (Entity::Point(_), Some(of)) = (entity, entity.base().look.symbol_of) {
            self.last_click = None;
            let target = doc
                .model
                .slot_of(kentos_domain::Uuid::from_bytes(of.0))
                .filter(|s| doc.model.get(*s).is_some());
            match target {
                Some(target) => {
                    self.selection.set([target]);
                    self.docks.show(
                        crate::app::Panel::Properties,
                        kentos_ui::widget::docking::Side::Right,
                    );
                    self.say(
                        kentos_interaction::Level::Info,
                        "İmar sembolünün bağlı nesnesi seçildi: değerlerini Özellikler'de değiştirin; bağlı bütün semboller aynı adımda değişir.",
                    );
                }
                None => self.warn(
                    "İmar sembolünün bağlı olduğu nesne çizimde yok; sembolü silin ya da İmar sembolü ile yeniden koyun.",
                ),
            }
            return Task::none();
        }
        // A table opens in Tabloyu düzenle (tables/editor.rs, docs/adr/0184 §5).
        if matches!(entity, Entity::Table(_)) {
            self.last_click = None;
            let _ = self.open_table_editor(slot);
            return Task::none();
        }
        // An insert's attributes open in Öznitelik düzenle (attribute_edit.rs, docs/adr/9510); one without any has the
        // block's own editor.
        if matches!(entity, Entity::Insert(_)) {
            self.last_click = None;
            if self.open_attribute_edit(slot) {
                return Task::none();
            }
            return self.edit_object(slot);
        }
        if !matches!(
            entity,
            Entity::Text(_) | Entity::Dimension(_) | Entity::Leader(_)
        ) {
            self.last_click = None;
            return self.edit_object(slot);
        }
        if doc.model.layers().is_locked(&entity.base().layer_id) {
            self.warn("Kilitli katmandaki yazı düzenlenemez.");
            return Task::none();
        }
        self.last_click = None;
        // A multi-line text opens in the paragraph editor (paragraph_editor.rs, docs/adr/0182 §4).
        if let Entity::Text(t) = entity
            && crate::paragraph_editor::is_paragraph(t)
        {
            let t = t.clone();
            self.edit_paragraph(slot, &t);
            return Task::none();
        }
        let format = kentos_interaction::Format::of(doc.settings());
        let open = match entity {
            Entity::Text(t) => Open {
                at: Vec2::new(t.p.x, t.p.y),
                height: t.height,
                along: t.align.map_or(0.0, |a| a.along()),
                up: t.align.map_or(0.0, |a| a.up()),
                text: t.text.clone(),
                placeholder: String::new(),
                hint: "Enter: kaydet · Esc: vazgeç",
                editing: Some(slot),
                empty: false,
            },
            // A leader's note past its landing; one without a note gets one
            // typed where it will stand (docs/adr/0146 §7).
            Entity::Leader(l) => {
                let Some((at, align)) = kentos_interaction::leader::note_place(entity) else {
                    return Task::none();
                };
                Open {
                    at,
                    height: l.height,
                    along: align.along(),
                    up: align.up(),
                    text: l.text.clone().unwrap_or_default(),
                    placeholder: "Notu yazın".to_owned(),
                    hint: "Enter: kaydet · Esc: vazgeç",
                    editing: Some(slot),
                    empty: false,
                }
            }
            Entity::Dimension(d) => {
                let Some(layout) = dimension_layout(entity) else {
                    return Task::none();
                };
                Open {
                    at: layout.text_at,
                    height: d.height,
                    along: 0.5,
                    up: 0.0,
                    text: d.text.clone().unwrap_or_default(),
                    // The measured value as drawn, shown when the text is cleared.
                    placeholder: crate::exchange::dimension_text(
                        &format,
                        layout.prefix,
                        layout.unit,
                        layout.value,
                        &d.look,
                    ),
                    hint: "Enter: kaydet · Esc: vazgeç",
                    editing: Some(slot),
                    empty: false,
                }
            }
            _ => return Task::none(),
        };
        self.cad.text_field = Some(open);
        self.text_field_focus = true;
        self.text_field_select = true;
        // The press is the editor's: its release selects nothing.
        self.with_tool(|s, cx| s.pointer_cancel(cx));
        Task::none()
    }

    /// The editor of an object with no words to type over the drawing: a polyline's and a NURBS curve's Eğriyi
    /// düzenle, a hatch's Taramayı düzenle, a plain block's editor; every other object's, a block's with attributes
    /// too, Öznitelikler.
    fn edit_object(&mut self, slot: kentos_domain::Slot) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let Some(entity) = doc.model.get(slot) else {
            return Task::none();
        };
        let command = match entity {
            _ if doc.model.layers().is_locked(&entity.base().layer_id) => None,
            Entity::Polyline(_) | Entity::Nurbs(_) => Some("tool.curveEdit"),
            Entity::Hatch(_) => Some("tool.hatchEdit"),
            Entity::Insert(i)
                if doc
                    .model
                    .block(i.block)
                    .is_some_and(|b| b.attributes.is_empty()) =>
            {
                Some("block.edit")
            }
            _ => None,
        };
        // The press is the editor's: its release selects nothing.
        self.with_tool(|s, cx| s.pointer_cancel(cx));
        self.selection.set([slot]);
        match command.filter(|id| self.offers(id)) {
            Some(id) => self.run(id),
            None => {
                self.docks.show(
                    crate::app::Panel::Properties,
                    kentos_ui::widget::docking::Side::Right,
                );
                Task::none()
            }
        }
    }

    pub(crate) fn text_field_event(&mut self, event: Event) {
        match event {
            Event::Input(text) => {
                let draft = self
                    .cad
                    .text_field
                    .as_ref()
                    .is_some_and(|o| o.editing.is_none());
                if let Some(open) = &mut self.cad.text_field {
                    open.text = text.clone();
                }
                // The tool that asked for the field sees what is typed (docs/adr/0770 §3).
                if draft {
                    self.with_tool(|s, cx| s.text_draft(&text, cx));
                }
            }
            Event::Keep => self.close_field(true, true),
        }
    }

    /// Closes the field: `keep`, what is typed goes where it belongs;
    /// otherwise nothing changes.
    pub(crate) fn close_text_field(&mut self, keep: bool) {
        self.close_field(keep, false);
    }

    /// `close_text_field`, `enter` when Enter closed it: an empty field's
    /// Enter answers a tool that takes it (Kılavuz) with an empty text.
    fn close_field(&mut self, keep: bool, enter: bool) {
        let Some(open) = self.cad.text_field.take() else {
            return;
        };
        self.text_field_release = true;
        let value = open.text.trim().to_owned();
        match open.editing {
            None => {
                let typed = if keep && !value.is_empty() {
                    Some(value.as_str())
                } else if keep && enter && open.empty {
                    Some("")
                } else {
                    None
                };
                self.with_tool(|s, cx| s.text_typed(typed, cx));
            }
            Some(slot) if keep => {
                let Some(doc) = &mut self.document else {
                    return;
                };
                let changed = match doc.model.get(slot) {
                    Some(Entity::Text(t)) if !value.is_empty() && value != t.text => {
                        let mut t = t.clone();
                        t.text = value;
                        Some(Entity::Text(t))
                    }
                    Some(Entity::Dimension(d)) if value != d.text.clone().unwrap_or_default() => {
                        let mut d = d.clone();
                        d.text = (!value.is_empty()).then_some(value);
                        Some(Entity::Dimension(d))
                    }
                    // A leader's note; emptied, the arrow alone (docs/adr/0146 §7).
                    Some(Entity::Leader(l)) if value != l.text.clone().unwrap_or_default() => {
                        let mut l = l.clone();
                        l.text = (!value.is_empty()).then_some(value);
                        Some(Entity::Leader(l))
                    }
                    _ => None,
                };
                // Written as Öznitelikler writes it (`cad.entities.edit`, the step
                // “Değiştir”, docs/adr/0066); a cleared dimension text shows its value again.
                let said = changed.map_or_else(Vec::new, |entity| {
                    kentos_interaction::properties::set_geometry(&mut doc.model, slot, &entity)
                });
                for text in said {
                    self.warn(text);
                }
            }
            Some(_) => {}
        }
    }

    /// The field over the drawing, at its text; `None` when closed.
    pub(crate) fn text_field_view(&self) -> Option<Element<'_, Message>> {
        let open = self.cad.text_field.as_ref()?;
        let camera = &self.viewport.camera;
        let [x, y] = camera.world_to_screen(open.at);
        // The web's size: the text's height on screen, 13 to 48 px.
        let size = (open.height * camera.scale).clamp(13.0, 48.0) as f32;
        let chars = open
            .text
            .chars()
            .count()
            .max(open.placeholder.chars().count())
            .max(8);
        let width = (chars as f32 * size * 0.62 + 24.0).max(160.0);
        let input = kentos_ui::widget::text_field(&open.placeholder, &open.text)
            .id(ID)
            .on_input(|text| Message::Cad(crate::cad::Event::TextField(Event::Input(text))))
            .on_submit(Message::Cad(crate::cad::Event::TextField(Event::Keep)))
            .size(size)
            .width(width);
        let hint =
            container(label::caption(open.hint))
                .padding([2, 6])
                .style(|theme: &iced::Theme| container::Style {
                    background: Some(Tokens::of(theme).surface.into()),
                    ..container::Style::default()
                });
        // Its baseline at the text's, moved by
        // where the point is on the text: a dimension's value and a centred
        // text centred on it, a text's middle or top over its baseline.
        let field_height = size * 1.25 + 4.0;
        let left = x as f32 - width * open.along as f32;
        let mut top = y as f32 - field_height * 0.85 + size * open.up as f32;
        // Yazı draws the text to come as it will stand (UR2-005): the field goes under it, out of its way, at a size
        // that reads; the drawn text, not the field, shows how much room it takes.
        if open.editing.is_none() && self.session.tool_id() == "text" {
            let real = (open.height * camera.scale) as f32;
            top = y as f32 + real * (open.up as f32 + 0.3) + 6.0;
        }
        Some(
            pin(column![input, hint].spacing(2))
                .x(left.max(0.0))
                .y(top.max(0.0))
                .width(Fill)
                .height(Fill)
                .into(),
        )
    }

    /// Tasks a field that opened or closed asks for: the keyboard to it, its
    /// text chosen (an edit), or the keyboard back to the drawing.
    pub(crate) fn text_field_tasks(&mut self) -> Task<Message> {
        let mut tasks = Vec::new();
        if std::mem::take(&mut self.text_field_focus) {
            tasks.push(iced::widget::operation::focus(ID));
        }
        if std::mem::take(&mut self.text_field_select) {
            tasks.push(iced::widget::operation::select_all(ID));
        }
        if std::mem::take(&mut self.text_field_release) && self.cad.text_field.is_none() {
            tasks.push(crate::input::release_keyboard());
        }
        Task::batch(tasks)
    }
}

#[cfg(test)]
mod tests {
    use iced::Point;
    use kentos_commands::Entity;

    use super::Event;
    use crate::app::{App, Message};
    use crate::files_testing::app_with_drawing;
    use crate::viewport;

    fn press(app: &mut App, at: Point) {
        let _ = app.update(Message::Viewport(viewport::Event::Pressed(at)));
    }

    fn texts(app: &App) -> Vec<String> {
        app.document
            .as_ref()
            .expect("open")
            .model
            .entities()
            .filter_map(|e| match e {
                Entity::Text(t) => Some(t.text.clone()),
                _ => None,
            })
            .collect()
    }

    /// Yazı's height and angle, asked before the first field: the ones shown are kept.
    pub(super) fn keep_height_and_angle(app: &mut App) {
        for _ in 0..2 {
            let _ = app.update(Message::Run("tool.confirm"));
        }
    }

    #[test]
    fn opening_a_drawing_discards_inline_editors_and_their_late_keep() {
        for paragraph in [false, true] {
            let mut app = app_with_drawing();
            let _ = app.update(Message::Run("tool.text"));
            press(&mut app, Point::new(300.0, 200.0));
            keep_height_and_angle(&mut app);
            let mut inline = app.cad.text_field.clone().expect("a text field");
            let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
                "Kalır".into(),
            ))));
            let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
            app.leave_tool();
            let (slot, text) = app
                .document
                .as_ref()
                .unwrap()
                .model
                .entities()
                .find_map(|e| match e {
                    Entity::Text(t) if t.text == "Kalır" => {
                        Some((kentos_domain::Slot(t.base.id), t.clone()))
                    }
                    _ => None,
                })
                .expect("the new text");
            let original_texts = texts(&app);
            let next = crate::document::Document::from_v2(
                app.document.as_ref().unwrap().model.to_snapshot_v2(),
                None,
            )
            .expect("another document with the same object ids");
            if paragraph {
                app.edit_paragraph(slot, &text);
                app.cad.paragraph.as_mut().unwrap().text = "Gitmez".into();
            } else {
                inline.editing = Some(slot);
                inline.text = "Gitmez".into();
                app.cad.text_field = Some(inline);
            }
            let _ = app.update(Message::Opened(Some(Ok(Box::new(next)))));
            assert!(app.cad.text_field.is_none() && app.cad.paragraph.is_none());
            let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
            let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
            let _ = app.update(Message::Cad(crate::cad::Event::Paragraph(
                crate::paragraph_editor::Event::Keep,
            )));
            assert_eq!(texts(&app), original_texts);
            assert_eq!(
                app.document.as_ref().unwrap().model.to_snapshot_v2(),
                before
            );
        }
    }

    #[test]
    fn yazi_opens_the_field_where_it_is_clicked_and_enter_adds_the_text() {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run("tool.text"));
        press(&mut app, Point::new(300.0, 200.0));
        assert!(app.cad.text_field.is_none(), "the height is asked first");
        keep_height_and_angle(&mut app);
        let open = app.cad.text_field.clone().expect("the field opened");
        assert!(open.editing.is_none() && open.text.is_empty());
        assert_eq!(open.placeholder, "Yazıyı yazın");
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Çınar".into(),
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        assert!(app.cad.text_field.is_none());
        assert!(texts(&app).contains(&"Çınar".to_owned()));
        assert!(app.session.is_running(), "the tool waits for the next text");
    }

    /// UR2-005: while `ADA 27` is typed, the drawing shows it where and as it will be placed (the project's paper
    /// height, angle, alignment), the field under it; Enter writes the same text at the same place and size.
    #[test]
    fn yazi_draws_the_typed_text_as_it_will_stand_and_writes_it_so() {
        let mut app = app_with_drawing();
        let mut snapshot = crate::files_testing::offscreen(iced::Size::new(1440.0, 900.0));
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let _ = app.update(Message::Run("tool.text"));
        // Beside the parcel, as the report's text stood beside its lines.
        let area = app.viewport.bounds;
        press(&mut app, Point::new(area.width * 0.30, area.height * 0.45));
        keep_height_and_angle(&mut app);
        let open = app.cad.text_field.clone().expect("the field opened");
        assert!(
            app.session
                .preview(&app.format())
                .is_none_or(|p| p.texts.is_empty()),
            "nothing typed, nothing drawn"
        );
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "ADA 27".into(),
        ))));
        let preview = app.session.preview(&app.format()).expect("a preview");
        let [ghost] = preview.texts.as_slice() else {
            panic!("one text to come: {:?}", preview.texts)
        };
        assert_eq!(
            (ghost.text.as_str(), ghost.p, ghost.height),
            ("ADA 27", open.at, open.height)
        );
        snapshot.settle(&mut app, App::view, &mut update);
        crate::files_testing::evidence(&mut snapshot, &app, "ur2-005", "1-yazarken");
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        let doc = &app.document.as_ref().unwrap().model;
        let written = doc
            .entities()
            .find_map(|e| match e {
                Entity::Text(t) if t.text == "ADA 27" => Some((t.p, t.height, t.rotation)),
                _ => None,
            })
            .expect("the text written");
        assert_eq!(
            (written.0.x, written.0.y),
            (ghost.p.x, ghost.p.y),
            "where it was drawn"
        );
        assert_eq!(
            (written.1, written.2),
            (ghost.height, ghost.rotation),
            "as large and as turned as it was drawn"
        );
        snapshot.settle(&mut app, App::view, &mut update);
        crate::files_testing::evidence(&mut snapshot, &app, "ur2-005", "2-enter-sonrasi");
    }

    #[test]
    fn esc_drops_the_text_and_a_click_elsewhere_keeps_it_and_opens_the_next() {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run("tool.text"));
        let before = texts(&app).len();
        press(&mut app, Point::new(300.0, 200.0));
        keep_height_and_angle(&mut app);
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Gitmez".into(),
        ))));
        app.close_text_field(false);
        assert_eq!(texts(&app).len(), before);
        press(&mut app, Point::new(300.0, 200.0));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Kalır".into(),
        ))));
        // The web's blur: the press keeps this text, then opens a field there.
        press(&mut app, Point::new(400.0, 260.0));
        assert!(texts(&app).contains(&"Kalır".to_owned()));
        assert!(app.cad.text_field.is_some(), "the next field is open");
    }

    #[test]
    fn a_double_click_edits_a_text_and_a_locked_one_is_said() {
        let mut app = app_with_drawing();
        let model = &app.document.as_ref().expect("open").model;
        let (slot, layer, at) = model
            .entities()
            .find_map(|e| match e {
                Entity::Text(t) => Some((
                    kentos_domain::Slot(t.base.id),
                    t.base.layer_id.clone(),
                    kentos_interaction::Vec2::new(t.p.x, t.p.y),
                )),
                _ => None,
            })
            .expect("the sample has a text");
        // Its layer shown, so it can be picked.
        let doc = app.document.as_mut().expect("open");
        if !doc.model.layers().is_visible(&layer) {
            doc.model.toggle_layer_visible(&layer);
        }
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        let _ = app.maybe_edit(at);
        let _ = app.maybe_edit(at);
        let open = app
            .cad
            .text_field
            .clone()
            .expect("the field opened on the text");
        assert_eq!(open.editing, Some(slot));
        assert_eq!(open.hint, "Enter: kaydet · Esc: vazgeç");
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Çınar caddesi".into(),
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        assert!(texts(&app).contains(&"Çınar caddesi".to_owned()));
        let model = &mut app.document.as_mut().expect("open").model;
        assert_eq!(model.undo().as_deref(), Some("Değiştir"));
        model.toggle_layer_locked(&layer);
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        let _ = app.maybe_edit(at);
        let _ = app.maybe_edit(at);
        assert!(app.cad.text_field.is_none());
        assert_eq!(
            crate::files_testing::last_said(&app),
            "Kilitli katmandaki yazı düzenlenemez."
        );
    }

    /// The sample with a leader on `cizim` (shown) away from its other
    /// objects: the tip, a vertex up and to the right, the note “Mevcut bina”.
    fn with_leader(app: &mut App) -> kentos_domain::Slot {
        let at = |x: f64, y: f64| kentos_commands::Vec2 { x, y };
        let doc = app.document.as_mut().expect("open");
        if !doc.model.layers().is_visible("cizim") {
            doc.model.toggle_layer_visible("cizim");
        }
        let slot = doc
            .model
            .add(Entity::Leader(kentos_commands::LeaderEntity {
                tip: None,
                leader_style: None,
                blocks: Vec::new(),
                arms: Vec::new(),
                annotative: None,
                base: kentos_commands::EntityBase {
                    look: Default::default(),
                    id: 0,
                    layer_id: "cizim".to_owned(),
                    color: None,
                    attrs: Default::default(),
                    label: None,
                    symbol: None,
                    line_weight: None,
                    attachments: Vec::new(),
                },
                pts: vec![at(486_600.0, 4_420_150.0), at(486_606.0, 4_420_155.0)],
                text: Some("Mevcut bina".into()),
                height: 2.0,
                rotation: 0.0,
                arrow: None,
                arrow_size: None,
                mask: false,
                z: None,
            }))
            .expect("a slot");
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        slot
    }

    fn note_of(app: &App, slot: kentos_domain::Slot) -> Option<String> {
        match app.document.as_ref().expect("open").model.get(slot) {
            Some(Entity::Leader(l)) => l.text.clone(),
            other => panic!("a leader: {other:?}"),
        }
    }

    #[test]
    fn a_double_click_on_a_leader_s_note_edits_it_and_emptied_the_arrow_is_alone() {
        let mut app = app_with_drawing();
        let slot = with_leader(&mut app);
        // Its note past the landing, 2h + h/2 to the right of its last vertex.
        let note = kentos_interaction::Vec2::new(486_611.0, 4_420_155.0);
        let inside = kentos_interaction::Vec2::new(486_614.0, 4_420_155.0);
        let _ = app.maybe_edit(inside);
        let _ = app.maybe_edit(inside);
        let open = app
            .cad
            .text_field
            .clone()
            .expect("the field opened on the note");
        assert_eq!(open.editing, Some(slot));
        assert_eq!((open.at, open.along, open.up), (note, 0.0, 0.5));
        assert_eq!((open.text.as_str(), open.height), ("Mevcut bina", 2.0));
        assert_eq!(open.placeholder, "Notu yazın");
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Bina A ".into(),
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        assert_eq!(note_of(&app, slot).as_deref(), Some("Bina A"), "trimmed");
        assert_eq!(
            app.document.as_mut().expect("open").model.undo().as_deref(),
            Some("Değiştir")
        );
        assert_eq!(note_of(&app, slot).as_deref(), Some("Mevcut bina"));
        // Emptied: the arrow alone, its line still opens a field where the note will stand.
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        let _ = app.maybe_edit(inside);
        let _ = app.maybe_edit(inside);
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "  ".into(),
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        assert_eq!(note_of(&app, slot), None);
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        let on_line = kentos_interaction::Vec2::new(486_603.0, 4_420_152.5);
        let _ = app.maybe_edit(on_line);
        let _ = app.maybe_edit(on_line);
        let open = app
            .cad
            .text_field
            .clone()
            .expect("the field opened on the line");
        assert_eq!(
            (open.editing, open.at, open.text.as_str()),
            (Some(slot), note, "")
        );
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Input(
            "Depo".into(),
        ))));
        let _ = app.update(Message::Cad(crate::cad::Event::TextField(Event::Keep)));
        assert_eq!(note_of(&app, slot).as_deref(), Some("Depo"));
    }
}

/// Pictures for the owner: Yazı's field with a text typed, and a text of the
/// sample being edited in place; `.run/shots/yazi-kutusu-*`.
/// `cargo test -p kentos-desktop text_field::screens -- --ignored --nocapture`
#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::Snapshot;

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for name in ["yeni", "duzenle"] {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                // The sample's texts are on its hidden Çizim layer: shown.
                if let Some(doc) = app.document.as_mut()
                    && !doc.model.layers().is_visible("cizim")
                {
                    doc.model.toggle_layer_visible("cizim");
                }
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                app.spatial
                    .sync(&app.document.as_ref().expect("open").model);
                match name {
                    "yeni" => {
                        let _ = app.update(Message::Run("tool.text"));
                        let area = app.viewport.bounds;
                        let at = iced::Point::new(area.width * 0.6, area.height * 0.3);
                        let _ = app.update(Message::Viewport(crate::viewport::Event::Pressed(at)));
                        tests::keep_height_and_angle(&mut app);
                        let _ = app.update(Message::Cad(crate::cad::Event::TextField(
                            Event::Input("Ada 101 Parsel 7".into()),
                        )));
                    }
                    _ => {
                        let at = app
                            .document
                            .as_ref()
                            .and_then(|d| {
                                d.model.entities().find_map(|e| match e {
                                    Entity::Text(t) => Some(Vec2::new(t.p.x, t.p.y)),
                                    _ => None,
                                })
                            })
                            .expect("a text");
                        let _ = app.maybe_edit(at);
                        let _ = app.maybe_edit(at);
                    }
                }
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("yazi-kutusu-{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
