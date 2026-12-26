//! Renk seç (docs/adr/9507 §6): the colour index as a grid, a true colour typed, Katmana göre and Bloğa göre, for the
//! new objects, the selected ones or a layer. A picked number stays a number in the drawing and its files.

use iced::widget::{Space, button, column, container, row};
use iced::{Element, Length};
use kentos_commands::colour::{BY_BLOCK, drawn, from_index, index_of, index_words, rgb};
use kentos_domain::Slot;
use kentos_ui::theme::Tokens;
use kentos_ui::widget::{Dialog, Form, Tip};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("edit.color", |app, _id| app.open_colour())];

/// A square of the grid, and the room between two.
const CELL: f32 = 18.0;
const GAP: f32 = 2.0;

/// What the picked colour is for.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// The new objects' colour.
    Draft,
    /// The selected objects' own colour.
    Objects(Vec<Slot>),
    /// A layer's colour, or several layers' at once.
    Layers(Vec<String>),
}

/// The window while it is open.
#[derive(Debug, Clone, PartialEq)]
pub struct ColourWindow {
    pub target: Target,
    /// The typed or picked colour, as the box shows it.
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// Opens for `target`, the colour in use written in the box.
    Open(Target, Option<String>),
    Text(String),
    /// A square: its number goes to the box.
    Index(u8),
    /// Tamam: the box's colour.
    Submit,
    /// Katmana göre: no colour of its own.
    ByLayer,
    /// Bloğa göre.
    ByBlock,
    Cancel,
}

pub(crate) fn msg(event: Event) -> Message {
    Message::Colour(event)
}

/// The colour a text names: a number 1–255, `#RRGGBB`, or three parts 0–255 (`255,128,0`); else why it is none.
pub fn read(text: &str) -> Result<String, String> {
    let text = text.trim();
    let wrong = || {
        "Bir renk numarası (1–255), #RRGGBB ya da 255,128,0 gibi kırmızı, yeşil, mavi değerleri yazın."
            .to_owned()
    };
    if let Ok(n) = text.parse::<u32>() {
        return match u8::try_from(n) {
            Ok(n) if n > 0 => Ok(from_index(n)),
            _ => Err(format!(
                "Renk numarası 1 ile 255 arasında olur; {n} yazıldı."
            )),
        };
    }
    if text.starts_with('#') {
        let whole = text.len() == 7 && text.bytes().skip(1).all(|b| b.is_ascii_hexdigit());
        return if whole {
            Ok(text.to_uppercase())
        } else {
            Err(wrong())
        };
    }
    let parts: Vec<u8> = text
        .split(',')
        .filter_map(|p| p.trim().parse().ok())
        .collect();
    match (parts.as_slice(), text.split(',').count()) {
        ([r, g, b], 3) => Ok(format!("#{r:02X}{g:02X}{b:02X}")),
        _ => Err(wrong()),
    }
}

/// A colour as the box writes it: an index colour's number, a true colour's `#RRGGBB`; a theme's colour as none.
pub(super) fn written(color: &str) -> String {
    match index_of(color) {
        Some(n) => n.to_string(),
        None if color.starts_with('#') => color.to_uppercase(),
        None => String::new(),
    }
}

/// The grid's rows as CAD users know them: 10–249 with a hue a column, the full colours from dark to light above the
/// pale ones from light to dark, then the nine named ones and the greys.
fn grid() -> Vec<Vec<u8>> {
    let mut rows: Vec<Vec<u8>> = [8, 6, 4, 2, 0, 1, 3, 5, 7, 9]
        .into_iter()
        .map(|shade| (0..24).map(|hue| 10 + hue * 10 + shade).collect())
        .collect();
    rows.push((1..=9).collect());
    rows.push((250..=255).collect());
    rows
}

impl App {
    /// Renk (`edit.color`): the selected objects' colour, or the new ones' without a selection.
    pub(crate) fn open_colour(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        let (target, now) = match self.chosen_objects() {
            Some(ids) => {
                let model = self.document.as_ref().map(|d| &d.model);
                let mut colors = ids
                    .iter()
                    .filter_map(|id| Some(model?.get(*id)?.base().color.clone()));
                let first = colors.next().flatten();
                let same = colors.all(|c| c == first);
                (Target::Objects(ids), first.filter(|_| same))
            }
            None => (Target::Draft, self.draft.color_text()),
        };
        let _ = self.colour_event(Event::Open(target, now));
    }

    pub(crate) fn colour_event(&mut self, event: Event) -> iced::Task<Message> {
        match event {
            Event::Open(target, now) => {
                self.colour = Some(ColourWindow {
                    target,
                    text: now.as_deref().map(written).unwrap_or_default(),
                });
            }
            Event::Text(text) => {
                if let Some(open) = &mut self.colour {
                    open.text = text;
                }
            }
            Event::Index(n) => {
                if let Some(open) = &mut self.colour {
                    open.text = n.to_string();
                }
            }
            Event::Cancel => self.colour = None,
            Event::ByLayer => return self.take_colour(None),
            Event::ByBlock => return self.take_colour(Some(BY_BLOCK.to_owned())),
            // The window says why a text is none; it stays open.
            Event::Submit => {
                if let Some(Ok(color)) = self.colour.as_ref().map(|w| read(&w.text)) {
                    return self.take_colour(Some(color));
                }
            }
        }
        iced::Task::none()
    }

    /// The window closed with `color` (none: the layer's) given to its target, through the commands its lists use.
    fn take_colour(&mut self, color: Option<String>) -> iced::Task<Message> {
        let Some(open) = self.colour.take() else {
            return iced::Task::none();
        };
        match open.target {
            Target::Draft => {
                self.draft.color = color
                    .as_deref()
                    .and_then(kentos_interaction::DraftColor::new);
                iced::Task::none()
            }
            Target::Objects(ids) => self.update(Message::Cad(crate::cad::Event::Properties(
                crate::properties::Event::Color(ids, color),
            ))),
            Target::Layers(ids) => {
                let Some(color) = color else {
                    return iced::Task::none();
                };
                iced::Task::batch(ids.into_iter().map(|id| {
                    self.update(Message::Cad(crate::cad::Event::Layer(
                        crate::layering::Event::Color(id, color.clone()),
                    )))
                }))
            }
        }
    }

    /// The window over everything else while it is open.
    pub(crate) fn colour_view(&self) -> Option<Element<'_, Message>> {
        let open = self.colour.as_ref()?;
        let read = read(&open.text);
        let chosen = read.as_ref().ok().and_then(|c| index_of(c));
        let for_what = match &open.target {
            Target::Draft => "Yeni nesnelerin rengi.".to_owned(),
            Target::Objects(ids) => format!("Seçili {} nesnenin kendi rengi.", ids.len()),
            Target::Layers(ids) => match ids.as_slice() {
                [id] => {
                    let name = self
                        .document
                        .as_ref()
                        .and_then(|d| d.model.layers().get(id))
                        .map_or_else(|| id.clone(), |n| n.name.clone());
                    format!("“{name}” katmanının rengi.")
                }
                _ => format!("Seçili {} katmanın rengi.", ids.len()),
            },
        };
        let squares = grid()
            .into_iter()
            .fold(column![].spacing(GAP), |all, line| {
                all.push(
                    line.into_iter()
                        .fold(row![].spacing(GAP), |r, n| r.push(self.square(n, chosen))),
                )
            });
        let shown = read.as_ref().map_or_else(
            |_| String::new(),
            |c| match index_of(c) {
                Some(n) => {
                    let [r, g, b] = rgb(n);
                    let words = index_words(c).unwrap_or_default();
                    format!("{words} ({n}) · {r},{g},{b}")
                }
                None => format!("Gerçek renk · {c}"),
            },
        );
        let swatch = container(Space::new())
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .style({
                let fill = read.as_ref().ok().map(|c| self.drawing_color(drawn(c)));
                move |theme: &iced::Theme| container::Style {
                    background: fill.map(Into::into),
                    border: iced::border::rounded(3.0)
                        .width(1.0)
                        .color(Tokens::of(theme).border_strong()),
                    ..container::Style::default()
                }
            });
        let input = kentos_ui::widget::text_field("30 ya da #FF8000", &open.text)
            .on_input(|t| msg(Event::Text(t)))
            .on_submit(msg(Event::Submit));
        let form = Form::new()
            .field("Renk", input)
            .help("Renk numarası (1–255), #RRGGBB ya da 255,128,0.")
            .error(
                read.as_ref()
                    .err()
                    .filter(|_| !open.text.trim().is_empty())
                    .cloned(),
            );
        let action = |text: &'static str, event: Option<Event>, primary: bool| {
            button(label::body(text))
                .on_press_maybe(event.map(msg))
                .padding(kentos_ui::theme::metrics::action())
                .style(if primary {
                    style::button::primary
                } else {
                    style::button::secondary
                })
        };
        let mut dialog = Dialog::new("Renk seç").push(
            column![
                label::muted(for_what),
                squares,
                row![swatch, label::body(shown)]
                    .spacing(10)
                    .align_y(iced::Center),
                form
            ]
            .spacing(12),
        );
        // A layer has a colour of its own: neither is one for it.
        if !matches!(open.target, Target::Layers(_)) {
            dialog = dialog
                .action(action("Katmana göre", Some(Event::ByLayer), false))
                .action(action("Bloğa göre", Some(Event::ByBlock), false));
        }
        Some(
            dialog
                .action(action("Vazgeç", Some(Event::Cancel), false))
                .action(action("Tamam", read.is_ok().then_some(Event::Submit), true))
                .width(24.0 * (CELL + GAP) + 40.0)
                .modal(msg(Event::Cancel)),
        )
    }

    /// One colour of the index: its number and parts on its tip, a ring round the chosen one.
    fn square(&self, n: u8, chosen: Option<u8>) -> Element<'_, Message> {
        let fill = self.drawing_color(&from_index(n));
        let on = chosen == Some(n);
        let face = button(Space::new())
            .width(Length::Fixed(CELL))
            .height(Length::Fixed(CELL))
            .padding(0)
            .on_press(msg(Event::Index(n)))
            .style(move |theme: &iced::Theme, status| {
                let tokens = Tokens::of(theme);
                let (color, width) = match (on, status) {
                    (true, _) => (tokens.accent, 2.0),
                    (_, button::Status::Hovered) => (tokens.text, 1.0),
                    _ => (tokens.border, 1.0),
                };
                button::Style {
                    background: Some(fill.into()),
                    border: iced::border::rounded(2.0).width(width).color(color),
                    ..button::Style::default()
                }
            });
        let [r, g, b] = rgb(n);
        kentos_ui::widget::tip(
            face,
            Tip::new(index_words(&from_index(n)).unwrap_or_default())
                .body(format!("Numara {n} · {r},{g},{b}")),
            iced::widget::tooltip::Position::Bottom,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_colour_is_a_number_or_a_true_colour() {
        assert_eq!(read("30").as_deref(), Ok("aci:30"));
        assert_eq!(read(" 7 ").as_deref(), Ok("ink"));
        assert_eq!(read("#ff8000").as_deref(), Ok("#FF8000"));
        assert_eq!(read("255, 128,0").as_deref(), Ok("#FF8000"));
        for no in [
            "",
            "0",
            "256",
            "-3",
            "#F80",
            "1,2",
            "1,2,300",
            "1,2,3,x",
            "kırmızı",
        ] {
            assert!(read(no).is_err(), "{no}");
        }
        assert_eq!(written("aci:30"), "30");
        assert_eq!(written("ink"), "7");
        assert_eq!(written("fg"), "");
    }

    #[test]
    fn the_grid_has_every_index_colour_once() {
        let mut all: Vec<u8> = grid().into_iter().flatten().collect();
        all.sort_unstable();
        assert_eq!(all, (1..=255).collect::<Vec<u8>>());
    }
}
