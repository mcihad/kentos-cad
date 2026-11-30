//! Çizgi kalınlığı's “Diğer…” (usage review G30-27, docs/adr/9369): a weight typed in millimetres, 0 to 100, for the
//! new objects (the ribbon's Kalınlık), the selected objects (Öznitelikler) or a layer (the layer menu). A weight a DXF
//! file cannot hold is said with the one a DXF export writes; the drawing keeps the typed one.

use iced::Element;
use iced::widget::{button, column};
use kentos_commands::line_weights::{dxf_nearest, valid_line_weight};
use kentos_domain::Slot;
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::widget::{Dialog, Form};

use crate::app::{App, Message};

/// What the typed weight is for.
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// The new objects' weight (the ribbon's Kalınlık).
    Draft,
    /// The selected objects' own weight (Öznitelikler).
    Objects(Vec<Slot>),
    /// A layer's weight (the layer menu).
    Layer(String),
}

/// The window while it is open.
#[derive(Debug, Clone, PartialEq)]
pub struct WeightAsk {
    pub target: Target,
    /// The typed text, as typed.
    pub text: String,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// Opens for `target`, the weight in use written in the box.
    Open(Target, Option<f64>),
    Text(String),
    Submit,
    Cancel,
}

/// The typed weight, or why it is not one.
pub fn read(text: &str) -> Result<f64, String> {
    match crate::numbers::field_number_named(text, "Kalınlık")? {
        None => Err("Kalınlığı milimetre olarak yazın (örneğin 1.25).".to_owned()),
        Some(w) if !valid_line_weight(w) => Err(format!(
            "Kalınlık 0 ile 100 mm arasında olmalı; {} yazıldı.",
            text.trim()
        )),
        Some(w) => Ok(w),
    }
}

/// What a DXF export does with the weight: nothing to say for one of its 24, else the one it writes.
pub fn dxf_note(weight: f64) -> Option<String> {
    let (hundredths, differs) = dxf_nearest(weight)?;
    differs.then(|| {
        format!(
            "DXF dosyası yalnız 24 kalınlık tanır: dışa aktarılınca {} yazılır. Çizim ve pafta {} ile kalır.",
            crate::ribbon_panels::weight_text(f64::from(hundredths) / 100.0),
            crate::ribbon_panels::weight_text(weight)
        )
    })
}

impl App {
    pub(crate) fn weight_ask_event(&mut self, event: Event) -> iced::Task<Message> {
        match event {
            Event::Open(target, current) => {
                self.weight_ask = Some(WeightAsk {
                    target,
                    text: current
                        .map_or_else(String::new, |w| kentos_interaction::fixed(w, 2).to_string()),
                });
            }
            Event::Text(text) => {
                if let Some(ask) = &mut self.weight_ask {
                    ask.text = text;
                }
            }
            Event::Cancel => self.weight_ask = None,
            Event::Submit => {
                let Some(ask) = &self.weight_ask else {
                    return iced::Task::none();
                };
                let Ok(weight) = read(&ask.text) else {
                    // The window says why; it stays open.
                    return iced::Task::none();
                };
                let Some(ask) = self.weight_ask.take() else {
                    return iced::Task::none();
                };
                match ask.target {
                    Target::Draft => self.draft.line_weight = Some(weight),
                    // As the list's own choice would: the same events, the same commands.
                    Target::Objects(ids) => {
                        return self.update(Message::Cad(crate::cad::Event::Properties(
                            crate::properties::Event::Weight(ids, Some(weight)),
                        )));
                    }
                    Target::Layer(id) => {
                        return self.update(Message::Cad(crate::cad::Event::Layer(
                            crate::layering::Event::LineWeight(id, weight),
                        )));
                    }
                }
            }
        }
        iced::Task::none()
    }

    /// The window over everything else while it is open.
    pub(crate) fn weight_ask_view(&self) -> Option<Element<'_, Message>> {
        let ask = self.weight_ask.as_ref()?;
        let msg = Message::WeightAsk;
        let read = read(&ask.text);
        let for_what = match &ask.target {
            Target::Draft => "Yeni nesnelerin çizgi kalınlığı.".to_owned(),
            Target::Objects(ids) => format!("Seçili {} nesnenin kendi çizgi kalınlığı.", ids.len()),
            Target::Layer(id) => {
                let name = self
                    .document
                    .as_ref()
                    .and_then(|d| d.model.layers().get(id))
                    .map_or_else(|| id.clone(), |n| n.name.clone());
                format!("“{name}” katmanının çizgi kalınlığı.")
            }
        };
        let input = kentos_ui::widget::text_field("1.25", &ask.text)
            .on_input(move |t| msg(Event::Text(t)))
            .on_submit(msg(Event::Submit));
        let note = read.as_ref().ok().and_then(|w| dxf_note(*w));
        let form = Form::new()
            .field("Kalınlık (mm)", input)
            .help("Kâğıttaki genişlik, 0 ile 100 mm arası.")
            .warning(note)
            .error(
                read.as_ref()
                    .err()
                    .filter(|_| !ask.text.trim().is_empty())
                    .cloned(),
            );
        let ok = button(label::body("Tamam"))
            .on_press_maybe(read.is_ok().then(|| msg(Event::Submit)))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::primary);
        let cancel = button(label::body("Vazgeç"))
            .on_press(msg(Event::Cancel))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::secondary);
        Some(
            Dialog::new("Çizgi kalınlığı")
                .push(column![label::muted(for_what), form].spacing(12))
                .action(cancel)
                .action(ok)
                .width(420.0)
                .modal(msg(Event::Cancel)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_weight_is_read_and_said_against_dxf() {
        assert_eq!(read("1,25"), Ok(1.25));
        assert_eq!(read(" 2 "), Ok(2.0));
        assert!(read("").is_err());
        assert!(read("x").is_err());
        assert!(read("100.5").is_err());
        assert_eq!(dxf_note(1.4), None);
        assert_eq!(
            dxf_note(1.25).as_deref(),
            Some(
                "DXF dosyası yalnız 24 kalınlık tanır: dışa aktarılınca 1.20 mm yazılır. Çizim ve pafta 1.25 mm ile kalır."
            )
        );
    }
}
