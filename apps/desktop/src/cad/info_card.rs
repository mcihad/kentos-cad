//! The Bilgi tool's card (docs/adr/0225 §5):
//! the object `App::info_card` names, beside the drawing's point it was
//! clicked at and following the view, never outside the drawing. Its layer's
//! card's title, rows and text; the object's photos (a click opens the
//! viewer) and other attachments; its layer's actions as buttons. A broken
//! template's error is said under the title. × closes it, as Esc and a click
//! on nothing do. The card's body is the Bilgi kartı window's preview too.
//! Seç puts the object in the drawing's selection (docs/adr/9341); Bilgi itself never changes the selection.

use iced::widget::text::Wrapping;
use iced::widget::{Column, Row, button, column, container, row};
use iced::{Center, Element, Fill, Length, Padding, Point, Vector};
use kentos_domain::Slot;
use kentos_expression::template::TargetKind;
use kentos_ui::icon::icon;
use kentos_ui::theme::typography;
use kentos_ui::widget::{Pairs, beside};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::attachments::{self, AttachmentView};
use crate::icons::from_web;
use crate::object_info::{ObjectAction, ObjectCard};
use crate::photo_view::{self, Fit};

/// The card's width, as the web's.
const WIDTH: f32 = 300.0;
const GAP: Vector = Vector::new(14.0, 14.0);

#[derive(Debug, Clone)]
pub enum Event {
    Close,
    /// One of the object's attachments, opened (a photo in the viewer).
    Attachment(Slot, usize),
    /// One of its layer's actions, by its place in the list.
    Action(Slot, usize),
    /// An action's target to the system's clipboard (Öznitelikler's Kopyala).
    Copy(String),
    /// Sonraki: the next of the objects under the click (docs/adr/9145).
    Next,
    /// Seç: the card's object chosen (docs/adr/9341).
    Choose,
}

/// The words of the hits under a click: how many, and which is shown.
pub(crate) fn hits_words(shown: usize, count: usize) -> String {
    format!("Bu noktada {count} nesne · {shown}/{count}")
}

fn msg(e: Event) -> Message {
    Message::Cad(crate::cad::Event::InfoCard(e))
}

/// The card's body: the title with the close button,
/// the error, the rows, the text, the attachments of an object and the actions.
pub(crate) fn card_body<'a>(
    app: &'a App,
    card: &ObjectCard,
    (slot, views): (Slot, Vec<AttachmentView>),
    actions: &[ObjectAction],
) -> Element<'a, Message> {
    let size = typography::caption();
    let mut head = Row::new().spacing(8).push(
        container(label::strong(card.title.clone()).wrapping(Wrapping::WordOrGlyph)).width(Fill),
    );
    head = head.push(
        button(icon(from_web(Some("close"))).size(14.0))
            .on_press(msg(Event::Close))
            .padding(kentos_ui::theme::metrics::icon_small(14.0))
            .style(style::button::ghost),
    );
    let mut body = Column::new().spacing(8).push(head);
    if let Some((line, waits)) = &card.source {
        let l = label::caption(line.clone()).wrapping(Wrapping::WordOrGlyph);
        body = body.push(if *waits {
            l.style(style::text::warning)
        } else {
            l.style(style::text::muted)
        });
    }
    if let Some(error) = &card.error {
        body = body.push(label::caption(error.clone()).style(style::text::warning));
    }
    if !card.rows.is_empty() {
        let rows = card.rows.iter().fold(
            Pairs::new().spacing_x(10.0).spacing_y(2.0),
            |rows, (k, v)| {
                // A value never written, muted as the table draws it (docs/adr/9188).
                let null = v == crate::object_info::NULL;
                let value = label::body(if v.is_empty() {
                    "—".to_owned()
                } else {
                    v.clone()
                })
                .size(size)
                .wrapping(Wrapping::WordOrGlyph);
                let value = if null {
                    value.style(style::text::muted)
                } else {
                    value
                };
                rows.push(label::caption(k.clone()).wrapping(Wrapping::None), value)
            },
        );
        body = body.push(rows);
    }
    if let Some(text) = &card.text {
        body = body.push(
            label::body(text.clone())
                .size(size)
                .wrapping(Wrapping::WordOrGlyph),
        );
    }
    if card.attachments {
        let (photos, others): (Vec<_>, Vec<_>) = views.into_iter().partition(|v| v.key.is_some());
        if !photos.is_empty() {
            let mut strip = Row::new().spacing(6);
            for v in photos {
                strip = strip.push(
                    button(photo_view::photo(
                        app.photo_picture(v.key.as_deref()),
                        84.0,
                        63.0,
                        Fit::Cover,
                    ))
                    .on_press(msg(Event::Attachment(slot, v.index)))
                    .padding(0)
                    .style(style::button::ghost),
                );
            }
            body = body.push(
                iced::widget::scrollable(strip).direction(
                    iced::widget::scrollable::Direction::Horizontal(
                        iced::widget::scrollable::Scrollbar::new()
                            .width(4)
                            .scroller_width(4),
                    ),
                ),
            );
        }
        for v in others {
            body = body.push(
                button(
                    row![
                        icon(from_web(Some(attachments::kind_icon(v.kind)))).size(14.0),
                        label::body(v.attachment.name.clone()).size(size),
                    ]
                    .spacing(6)
                    .align_y(Center),
                )
                .on_press(msg(Event::Attachment(slot, v.index)))
                .padding([2, 6])
                .style(style::button::ghost),
            );
        }
    }
    // The object's own action (docs/adr/9341).
    body = body.push(
        button(label::caption("Seç"))
            .on_press(msg(Event::Choose))
            .padding(kentos_ui::theme::metrics::action_small())
            .style(style::button::secondary),
    );
    if card.actions && !actions.is_empty() {
        let slot = app.info_card.map(|(s, _)| s);
        let mut buttons = Row::new().spacing(6);
        for (i, a) in actions.iter().enumerate() {
            let glyph = if a.kind == TargetKind::File {
                "document"
            } else {
                "externalOpen"
            };
            let on = match (slot, a.error.is_none()) {
                (Some(slot), true) => Some(msg(Event::Action(slot, i))),
                _ => None,
            };
            let face = row![
                icon(from_web(Some(glyph))).size(14.0),
                label::body(a.name.clone()).size(size)
            ]
            .spacing(6)
            .align_y(Center);
            buttons = buttons.push(
                button(face)
                    .on_press_maybe(on)
                    .padding(kentos_ui::theme::metrics::action_small())
                    .style(style::button::secondary),
            );
        }
        body = body.push(
            iced::widget::scrollable(buttons).direction(
                iced::widget::scrollable::Direction::Horizontal(
                    iced::widget::scrollable::Scrollbar::new()
                        .width(4)
                        .scroller_width(4),
                ),
            ),
        );
    }
    body.into()
}

impl App {
    /// The card over the drawing, when the Bilgi tool shows an object's.
    pub(crate) fn info_card_view(&self) -> Option<Element<'_, Message>> {
        let (slot, at) = self.info_card?;
        let card = self.slot_card(slot)?;
        let actions = if card.actions {
            self.slot_actions(slot)
        } else {
            Vec::new()
        };
        let views = self.attachment_views(slot);
        let body = card_body(self, &card, (slot, views), &actions);
        // Overlapping objects under the click: how many, which, and the next (docs/adr/9145).
        let body = self.with_place(body);
        let [x, y] = self.viewport.camera.world_to_screen(at);
        let framed = container(column![body])
            .width(Length::Fixed(typography::from_default(WIDTH)))
            .padding(Padding::from([10, 12]))
            .style(style::container::popover);
        Some(beside(
            iced::widget::mouse_area(framed).interaction(iced::mouse::Interaction::Idle),
            Point::new(x.round() as f32, y.round() as f32),
            GAP,
        ))
    }

    /// Where the card is among the click's objects (docs/adr/9145): its place from 0 and how many there are; none when it
    /// is none of them.
    pub(crate) fn info_place(&self) -> Option<(usize, usize)> {
        let (slot, _) = self.info_card?;
        let hits = &self.info_hits;
        hits.iter()
            .position(|s| *s == slot)
            .map(|i| (i, hits.len()))
    }

    /// `body` with the card's place under it and Sonraki, when the click has more than it (docs/adr/9145).
    fn with_place<'a>(&self, body: Element<'a, Message>) -> Element<'a, Message> {
        let Some((i, total)) = self.info_place().filter(|(_, t)| *t > 1) else {
            return body;
        };
        column![
            body,
            row![
                container(label::caption(hits_words(i + 1, total))).width(Fill),
                button(label::caption("Sonraki"))
                    .on_press(msg(Event::Next))
                    .padding(kentos_ui::theme::metrics::action_small())
                    .style(style::button::secondary),
            ]
            .spacing(8)
            .align_y(Center),
        ]
        .spacing(8)
        .into()
    }

    pub(crate) fn info_card_event(&mut self, e: Event) -> iced::Task<Message> {
        match e {
            Event::Choose => {
                if let Some((slot, _)) = self.info_card {
                    self.selection.set([slot]);
                }
            }
            Event::Next => {
                // The next of the objects still in the drawing, round to the first.
                let (Some((i, total)), Some((_, at))) = (self.info_place(), self.info_card) else {
                    return iced::Task::none();
                };
                let next = (1..total)
                    .map(|k| self.info_hits[(i + k) % total])
                    .find(|slot| {
                        self.document
                            .as_ref()
                            .is_some_and(|d| d.model.get(*slot).is_some())
                    });
                if let Some(slot) = next {
                    self.info_card = Some((slot, at));
                    self.with_tool(|s, cx| s.info_shown(slot, cx));
                }
            }
            Event::Close => {
                self.info_card = None;
                self.info_hits.clear();
            }
            Event::Attachment(slot, index) => {
                return self.attachment_event(attachments::Event::Open(slot, index));
            }
            Event::Action(slot, index) => {
                if let Some(a) = self.slot_actions(slot).get(index).cloned() {
                    self.run_action(&a);
                }
            }
            Event::Copy(text) => {
                self.say(
                    kentos_interaction::Level::Info,
                    "Eylemin hedefi panoya kopyalandı.",
                );
                return iced::clipboard::write(text);
            }
        }
        iced::Task::none()
    }

    /// After every message: the card goes with the Bilgi tool and with its object.
    pub(crate) fn follow_info_card(&mut self) {
        let Some((slot, _)) = self.info_card else {
            return;
        };
        let gone = self
            .document
            .as_ref()
            .is_none_or(|d| d.model.get(slot).is_none());
        if gone || self.session.tool_id() != kentos_interaction::identify::ID {
            self.info_card = None;
        }
    }
}

#[cfg(test)]
#[path = "info_card_tests.rs"]
mod info_card_tests;
