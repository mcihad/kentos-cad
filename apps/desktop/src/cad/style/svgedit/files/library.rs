//! Kitaplıktan aç: the library's SVG
//! drawings as cards with their pictures, searched by name or category and narrowed to a place (Bu proje, Kitaplığım,
//! Sistem; asset_picker.rs, docs/adr/9362), in a window over the editor (the editor may itself stand over Stil
//! yöneticisi, so it keeps its own picker). A system drawing opens as the
//! user's copy.

use iced::widget::{button, row, space};
use iced::{Center, Element};
use kentos_ui::label;
use kentos_ui::style as ui_style;
use kentos_ui::theme::typography;
use kentos_ui::widget::Dialog;

use super::super::{Event as EdEvent, change, ev};
use super::{Event, FileDialog};
use crate::app::{App, Message};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Picker {
    /// The search and the place the cards are narrowed to (asset_picker.rs, docs/adr/9362).
    pub filter: crate::style::asset_picker::Filter,
}

impl App {
    pub(crate) fn svgedit_library_view(&self, picker: &Picker, width: f32) -> Element<'_, Message> {
        let current = self
            .cad
            .styles
            .svg_editor
            .as_ref()
            .and_then(|e| e.original.as_ref().map(|o| o.id.clone()));
        let items = self.asset_items(&picker.filter, true, &|_| false);
        let count = items.len();
        let list = self.asset_cards(&items, current.as_deref(), 420.0, |id| {
            ev(EdEvent::File(Event::OpenAsset(id)))
        });
        let bar = crate::style::asset_picker::filter_bar(
            &picker.filter,
            count,
            "svge:libsearch",
            |t| {
                change(move |ed| {
                    if let Some(FileDialog::Library(p)) = &mut ed.files.dialog {
                        p.filter.query = t.clone();
                    }
                })
            },
            |s| {
                change(move |ed| {
                    if let Some(FileDialog::Library(p)) = &mut ed.files.dialog {
                        p.filter.source = s;
                    }
                })
            },
        );
        Dialog::new("Kitaplıktan SVG çizimi aç")
            .on_close(crate::style::svgedit::change(|ed| ed.files.dialog = None))
            .push(bar)
            .push(list)
            .footer(
                row![
                    label::caption("Sistem çizimi açılınca kopyası Kitaplığım’a alınır.")
                        .style(ui_style::text::muted),
                    space::horizontal(),
                    button(label::body("Vazgeç"))
                        .padding(kentos_ui::theme::metrics::action())
                        .style(ui_style::button::secondary)
                        .on_press(change(|ed| ed.files.dialog = None)),
                ]
                .align_y(Center),
            )
            .width(typography::unscaled(width))
            .into()
    }
}
