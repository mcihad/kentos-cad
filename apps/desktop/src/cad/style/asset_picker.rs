//! The library's drawings and pictures as cards with their pictures (docs/adr/9362): searched by name or category,
//! narrowed to where they are kept (Bu proje, Kitaplığım, Sistem), one chosen by its picture. The SVG editor's
//! Kitaplıktan aç and the symbol designer's Çizim › Kitaplıktan seç… show the same cards, so a drawing saved a moment
//! ago is chosen by its look without its name being known.

use iced::widget::{Column, Row, button, column, container, row, scrollable, space};
use iced::{Center, Element, Fill, Length};
use kentos_native_style::library::{ItemKind, Source};
use kentos_ui::label;
use kentos_ui::style as ui_style;
use kentos_ui::theme::typography;

use crate::app::{App, Message};
use crate::style::manager::details::symbol_of_item;
use crate::style::thumbs::Look;

/// What the cards are narrowed to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub query: String,
    /// One place only; none, every place.
    pub source: Option<Source>,
}

/// Cards on a row, and the picture's side.
const PER_ROW: usize = 5;
const PICTURE: (f32, f32) = (72.0, 72.0);

/// The places in the order the chips show them, the project's first: what was made for this drawing is nearest.
const PLACES: [Source; 3] = [Source::Project, Source::User, Source::System];

/// A place's name on its chip and under a card.
pub fn place_word(s: Source) -> &'static str {
    match s {
        Source::Project => "Bu proje",
        Source::User => "Kitaplığım",
        Source::System => "Sistem",
    }
}

impl App {
    /// The library's assets the cards list: SVG drawings only (`svg_only`) or every drawing and picture, the program's
    /// hidden parts left out unless `keep` names one (a drawing a layer already uses), narrowed by `filter`; the
    /// project's first, then Kitaplığım's, then the system's, each by name.
    pub(crate) fn asset_items(
        &self,
        filter: &Filter,
        svg_only: bool,
        keep: &dyn Fn(&str) -> bool,
    ) -> Vec<(&kentos_native_style::library::Item, Source)> {
        let lib = &self.cad.styles.library;
        let q = kentos_expression::js::text::lower_tr(kentos_processing::text::trim_white(
            &filter.query,
        ));
        let hidden = self.library_hidden();
        let mut items: Vec<_> = lib
            .items(None)
            .into_iter()
            .filter(|(item, _)| item.kind() == ItemKind::Asset)
            .filter(|(item, _)| !svg_only || item.format() == Some("svg"))
            .filter(|(item, source)| {
                crate::module_surfaces::library_shows(hidden, *source, &item.path())
                    || keep(item.id())
            })
            .filter(|(_, source)| filter.source.is_none_or(|s| s == *source))
            .filter(|(item, _)| {
                q.is_empty()
                    || kentos_expression::js::text::lower_tr(item.name()).contains(&q)
                    || item
                        .path()
                        .iter()
                        .any(|p| kentos_expression::js::text::lower_tr(p).contains(&q))
            })
            .collect();
        let rank = |s: Source| PLACES.iter().position(|p| *p == s).unwrap_or(PLACES.len());
        items.sort_by(|(a, sa), (b, sb)| {
            rank(*sa).cmp(&rank(*sb)).then_with(|| {
                kentos_expression::js::text::lower_tr(a.name())
                    .cmp(&kentos_expression::js::text::lower_tr(b.name()))
            })
        });
        items
    }

    /// The cards of `items`, `chosen` marked; pressing one sends `pick` with its id. In a scrolling box `height` high,
    /// or the word for none.
    pub(crate) fn asset_cards<'a>(
        &'a self,
        items: &[(&kentos_native_style::library::Item, Source)],
        chosen: Option<&str>,
        height: f32,
        pick: impl Fn(String) -> Message,
    ) -> Element<'a, Message> {
        let lib = &self.cad.styles.library;
        let palette = self.style_palette();
        let look = Look {
            palette: &palette,
            library: lib,
            images: &self.cad.styles.images,
        };
        if items.is_empty() {
            return container(
                label::body("Aranan ad ya da yerde çizim yok.").style(ui_style::text::muted),
            )
            .center_x(Fill)
            .padding(30)
            .into();
        }
        let mut grid = Column::new().spacing(10);
        for chunk in items.chunks(PER_ROW) {
            let mut line = Row::new().spacing(10);
            for (item, source) in chunk {
                let card = column![
                    self.cad.styles.thumbs.picture(
                        &symbol_of_item(item, lib),
                        None,
                        PICTURE,
                        None,
                        &look,
                    ),
                    container(
                        label::caption(item.name().to_owned())
                            .align_x(iced::alignment::Horizontal::Center)
                            .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
                    )
                    .center_x(Fill)
                    .height(Length::Fixed(typography::scaled(32.0)))
                    .clip(true),
                    label::caption(place_word(*source)).style(ui_style::text::muted),
                ]
                .spacing(4)
                .align_x(Center);
                line = line.push(
                    button(container(card).padding(6).width(Fill))
                        .width(Length::FillPortion(1))
                        .style(ui_style::button::tool(chosen == Some(item.id())))
                        .on_press(pick(item.id().to_owned())),
                );
            }
            for _ in chunk.len()..PER_ROW {
                line = line.push(space().width(Length::FillPortion(1)));
            }
            grid = grid.push(line);
        }
        scrollable(grid)
            .height(Length::Fixed(typography::scaled(height)))
            .direction(ui_style::field::body_scrollbar())
            .into()
    }
}

/// The search field, the places' chips (Hepsi, Bu proje, Kitaplığım, Sistem) and how many there are.
pub(crate) fn filter_bar<'a>(
    filter: &Filter,
    count: usize,
    search_id: &'static str,
    on_query: impl Fn(String) -> Message + 'a,
    on_source: impl Fn(Option<Source>) -> Message + 'a,
) -> Element<'a, Message> {
    let search = kentos_ui::widget::text_field("Ad ya da kategori ara", &filter.query)
        .id(iced::widget::Id::from(search_id))
        .on_input(on_query)
        .style(ui_style::field::validated(false));
    let chip = |text: &'static str, s: Option<Source>| {
        button(label::caption(text))
            .padding(kentos_ui::theme::metrics::action_small())
            .style(ui_style::button::chip(filter.source == s))
            .on_press(on_source(s))
    };
    let mut chips = row![chip("Hepsi", None)].spacing(6).align_y(Center);
    for p in PLACES {
        chips = chips.push(chip(place_word(p), Some(p)));
    }
    row![
        container(search).width(Fill),
        chips,
        label::caption(format!("{count} çizim")).style(ui_style::text::muted)
    ]
    .spacing(10)
    .align_y(Center)
    .into()
}
