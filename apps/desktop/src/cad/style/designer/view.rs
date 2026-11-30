//! How Sembol tasarımcısı looks (the web's `SymbolDesigner` and its
//! `sdes__*` rules): the layer list on the left with Katman ekle, the
//! list's tools and the drawing order's note; the preview in the middle
//! under its bar (the sample object, the scale, 1:1); the chosen layer's
//! form on the right; name, category, what the window said, Vazgeç and
//! Kaydet (Uygula for a layer style's symbol) at the foot. The window has the
//! web's size (1320 × 860 at most, 92 % of the window's height) and stands
//! over the window that opened it.

use iced::Center;
use iced::mouse::ScrollDelta;
use iced::widget::{
    button, column, container, mouse_area, responsive, row, scrollable, space, stack,
};
use iced::{Border, Color, Element, Fill, Length, Theme};
use kentos_native_style::designer::{
    self as model, LayerPath, label as layer_label, texts, type_of,
};
use kentos_native_style::library::ItemKind;
use kentos_native_style::preview::Geometry;
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Dialog, Segmented, horizontal_divider, overlay, vertical_divider};
use serde_json::Value;

use super::foot::{footer, question};
use super::list::layer_list;
use super::parts::Env;
use super::{Designer, Event, ev, form};
use crate::app::{App, Dialog as Under, Message};
use crate::style::fields::{self, ColorEnv};
use crate::style::strip;
use crate::style::thumbs::Look;
use kentos_ui::icon::Icon;

/// The window's size, the web's pixels at the default text size.
const WIDTH: f32 = 1320.0;
const HEIGHT: f32 = 860.0;
/// The list's and the form's columns; on a narrow window they give way to the preview.
const LEFT: f32 = 270.0;
const RIGHT: f32 = 360.0;

/// A sample object of the preview's bar, named as the web's segmented control names it.
#[derive(Clone, Copy, PartialEq)]
struct Sample(Geometry, &'static str);

impl std::fmt::Display for Sample {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.1)
    }
}

impl App {
    /// Sembol tasarımcısı over the window that opened it.
    pub(crate) fn designer_view(&self) -> Element<'_, Message> {
        let Some(d) = &self.cad.styles.designer else {
            return space().into();
        };
        let mut layers: Vec<Element<'_, Message>> = Vec::new();
        match d.under {
            Some(u)
                if u == Under::Own(crate::dialogs::Shown(
                    &crate::style::manager::STYLE_MANAGER,
                )) && self.cad.styles.manager.is_some() =>
            {
                layers.push(self.style_manager_view());
            }
            Some(u)
                if u == Under::Own(crate::dialogs::Shown(
                    &crate::style::layer_style::LAYER_STYLE,
                )) && self.cad.styles.layer_style.is_some() =>
            {
                layers.push(self.layer_style_view());
            }
            _ => {}
        }
        layers.push(
            responsive(move |room| {
                let width = typography::from_default(WIDTH).min(room.width - 60.0);
                let height = typography::from_default(HEIGHT).min(room.height * 0.92);
                overlay::modal(self.designer_window(d, width, height), ev(Event::Close))
            })
            .into(),
        );
        if let Some((key, filter)) = &d.picker {
            layers.push(overlay::modal(
                self.designer_picker(d, key, filter),
                ev(Event::PickerClose),
            ));
        }
        if d.asking {
            layers.push(overlay::modal(question(d), ev(Event::Stay)));
        }
        stack(layers).into()
    }

    /// Kitaplıktan seç… (docs/adr/9362): the library's drawings and pictures as cards, narrowed by name and place; the
    /// field's drawing marked.
    fn designer_picker<'a>(
        &'a self,
        d: &'a Designer,
        key: &str,
        filter: &'a crate::style::asset_picker::Filter,
    ) -> Element<'a, Message> {
        let layer = model::layer_at(&d.draft.symbol, d.selected)
            .cloned()
            .unwrap_or_default();
        let current = layer.get(key).and_then(Value::as_str).map(str::to_owned);
        let used = current.clone();
        let items = self.asset_items(filter, false, &|id| used.as_deref() == Some(id));
        let count = items.len();
        let list = self.asset_cards(&items, current.as_deref(), 380.0, |id| {
            ev(Event::PickerChose(id))
        });
        let narrowed = filter.clone();
        let bar = crate::style::asset_picker::filter_bar(
            filter,
            count,
            "designer:assetsearch",
            {
                let f = narrowed.clone();
                move |t| {
                    ev(Event::PickerFilter(crate::style::asset_picker::Filter {
                        query: t,
                        ..f.clone()
                    }))
                }
            },
            move |s| {
                ev(Event::PickerFilter(crate::style::asset_picker::Filter {
                    source: s,
                    ..narrowed.clone()
                }))
            },
        );
        kentos_ui::widget::Dialog::new("Kitaplıktan çizim seç")
            .on_close(ev(Event::PickerClose))
            .push(bar)
            .push(list)
            .footer(
                row![
                    label::caption("Çizime basın: sembolün bu katmanı onu kullanır.")
                        .style(style::text::muted),
                    space::horizontal(),
                    button(label::body("Vazgeç"))
                        .padding(kentos_ui::theme::metrics::action())
                        .style(style::button::secondary)
                        .on_press(ev(Event::PickerClose)),
                ]
                .align_y(Center),
            )
            .width(typography::from_default(760.0))
            .into()
    }

    fn designer_window<'a>(
        &'a self,
        d: &'a Designer,
        width: f32,
        height: f32,
    ) -> Element<'a, Message> {
        let left_w = typography::from_default(LEFT).min(width * 0.24).floor();
        let right_w = typography::from_default(RIGHT).min(width * 0.32).floor();
        // The dialog's padding, the frame's border and the two dividers.
        let center_w = width - 36.0 - left_w - right_w - 4.0;
        let cols = row![
            container(layer_list(d))
                .width(Length::Fixed(left_w))
                .height(Fill)
                .padding(12)
                .style(style::container::header),
            vertical_divider(),
            self.preview(d, center_w),
            vertical_divider(),
            container(
                scrollable(container(self.props(d)).padding([12, 14]))
                    .direction(style::field::body_scrollbar())
                    .height(Fill)
            )
            .width(Length::Fixed(right_w))
            .height(Fill)
            .style(style::container::header),
        ]
        .height(Fill);
        let frame = container(cols)
            .height(Fill)
            .clip(true)
            .style(|t: &Theme| container::Style {
                border: Border {
                    color: Tokens::of(t).border,
                    width: 1.0,
                    radius: kentos_ui::theme::shape::radius(4.0).into(),
                },
                ..container::Style::default()
            });
        Dialog::new(d.title())
            .on_close(ev(Event::Close))
            .push(frame)
            .footer(footer(d))
            .width(typography::unscaled(width))
            .max_height(typography::unscaled(height))
            .into()
    }

    /// The middle: the preview's bar over the picture of the symbol on its sample. The bar has two
    /// ends (style/strip.rs): the draft's history and the sample objects from the left, the scale at
    /// the right; on a narrow middle the samples take a line of their own under it.
    fn preview<'a>(&'a self, d: &'a Designer, width: f32) -> Element<'a, Message> {
        let samples: Vec<Sample> = model::geometries(d.kind())
            .iter()
            .map(|(g, l)| Sample(*g, l))
            .collect();
        let fits = bar_width(&samples) <= width;
        let chooser: Element<'a, Message> = if samples.len() > 1 {
            let chosen = samples
                .iter()
                .copied()
                .find(|s| s.0 == d.sample)
                .unwrap_or(samples[0]);
            Segmented::new(samples, chosen, |s| ev(Event::Sample(s.0))).into()
        } else {
            container(label::caption(texts::ONE_POINT).style(style::text::muted))
                .center_y(kentos_ui::theme::metrics::inline())
                .padding([0, 6])
                .into()
        };
        let mut history = vec![
            strip::icon_button(
                Icon::Undo,
                "Geri al (Ctrl+Z)",
                d.can_undo().then(|| ev(Event::Undo)),
            ),
            strip::icon_button(
                Icon::Redo,
                "Yinele (Ctrl+Y)",
                d.can_redo().then(|| ev(Event::Redo)),
            ),
        ];
        let below = if fits {
            history.push(strip::divider());
            history.push(chooser);
            None
        } else {
            Some(chooser)
        };
        // The scale's controls: −, the scale, +, 1:1.
        let px = d.px_per_mm;
        let zoom = vec![
            strip::icon_button(
                Icon::ZoomOut,
                "Uzaklaş (tekerlek aşağı)",
                (px > model::zoom::MIN).then(|| ev(Event::Zoom(1.0 / model::zoom::STEP))),
            ),
            strip::readout(
                model::zoom_text(px),
                "Kâğıt milimetresinin ekrandaki boyu",
                96.0,
            ),
            strip::icon_button(
                Icon::ZoomIn,
                "Yakınlaş (tekerlek yukarı)",
                (px < model::zoom::MAX).then(|| ev(Event::Zoom(model::zoom::STEP))),
            ),
            strip::divider(),
            strip::text_button("1:1", "Gerçek boyut (96 dpi)", Some(ev(Event::RealSize))),
        ];
        let palette = self.style_palette();
        let images = self.cad.styles.images.clone();
        let library = &self.cad.styles.library;
        let symbol = &d.draft.symbol;
        let (sample, thumbs) = (d.sample, &d.thumbs);
        let picture = responsive(move |size| {
            let look = Look {
                palette: &palette,
                library,
                images: &images,
            };
            let w = (size.width - 2.0).max(8.0).floor();
            let h = (size.height - 2.0).max(8.0).floor();
            container(thumbs.picture(symbol, Some(sample), (w, h), Some(px), &look))
                .padding(1)
                .style(|t: &Theme| container::Style {
                    border: Border {
                        color: Tokens::of(t).border,
                        width: 1.0,
                        radius: kentos_ui::theme::shape::radius(3.0).into(),
                    },
                    ..container::Style::default()
                })
                .into()
        });
        let stage = mouse_area(container(picture).padding(16).width(Fill).height(Fill)).on_scroll(
            |delta| {
                let dy = match delta {
                    ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. } => y,
                };
                ev(Event::Wheel(dy))
            },
        );
        let mut bar = column![strip::ends(history, zoom)];
        if let Some(c) = below {
            bar = bar.push(strip::surface(c));
        }
        container(column![bar, strip::rule(), stage])
            .width(Fill)
            .height(Fill)
            .style(style::container::field)
            .into()
    }

    /// The right: the chosen layer's name (and the layer whose marker it is in) over its form.
    fn props<'a>(&'a self, d: &'a Designer) -> Element<'a, Message> {
        let Some(layer) = d.layer() else {
            return label::caption(texts::PICK_LAYER)
                .style(style::text::muted)
                .into();
        };
        let owner = match d.selected {
            LayerPath::Child(i, _) => d.draft.symbol.get("layers").and_then(|l| l.get(i)),
            LayerPath::Top(_) => None,
        };
        let parent = owner.map(|p| {
            if type_of(p) == "geometryGenerator" {
                texts::in_generator(layer_label(type_of(p)))
            } else {
                texts::in_marker(layer_label(type_of(p)))
            }
        });
        let mut title =
            row![label::body(layer_label(type_of(layer))).font(typography::ui_strong())]
                .spacing(8)
                .align_y(iced::alignment::Vertical::Bottom);
        if let Some(p) = parent {
            title = title.push(label::caption(p).style(style::text::muted));
        }
        // A marker's layers are markers; a generator's symbol's layers its class (docs/adr/0226 §1).
        let context = match owner {
            Some(p) if type_of(p) == "geometryGenerator" => p
                .get("symbol")
                .and_then(|s| s.get("type"))
                .and_then(Value::as_str)
                .unwrap_or("marker"),
            Some(_) => "marker",
            None => d.kind(),
        };
        let lib = &self.cad.styles.library;
        // The program's own library (KentOS Mimari's without MPYY, module_surfaces.rs); the drawing the layer has
        // stays listed.
        let hidden = self.library_hidden();
        let used = |id: &str| {
            layer
                .as_object()
                .is_some_and(|o| o.values().any(|v| v.as_str() == Some(id)))
        };
        let assets: Vec<(String, String, bool)> = lib
            .items(None)
            .into_iter()
            .filter(|(i, _)| i.kind() == ItemKind::Asset)
            .filter(|(i, source)| {
                crate::module_surfaces::library_shows(hidden, *source, &i.path()) || used(i.id())
            })
            .map(|(i, source)| {
                let whose = match source {
                    kentos_native_style::Source::System => "",
                    kentos_native_style::Source::User => " (Kitaplığım)",
                    kentos_native_style::Source::Project => " (Proje)",
                };
                (
                    i.id().to_owned(),
                    format!("{}{whose}", i.name()),
                    i.format() == Some("svg"),
                )
            })
            .collect();
        let palette = self.style_palette();
        let layer_fields = self.symbol_layer_fields();
        let env = Env {
            at: d.selected,
            layer,
            context,
            typed: &d.typed,
            colors: ColorEnv {
                palette: &palette,
                recent: symbol_colors(&d.draft.symbol, &palette),
            },
            assets: &assets,
            step: d.step,
            effects: kentos_native_style::designer::effects::takes_effects(d.selected),
            fields: &layer_fields,
            builder: self.document.is_some(),
        };
        let mut body = column![title, horizontal_divider(), form::form(&env)]
            .spacing(10)
            .width(Fill);
        if owner.is_some() {
            body = body.push(fields::hint(texts::EFFECTS_INSIDE));
        }
        body.into()
    }
}

/// The width the preview's bar takes on one line: the history's two buttons and divider, the samples'
/// segmented control, the scale's buttons and text, their gaps and the bar's padding.
fn bar_width(samples: &[Sample]) -> f32 {
    let body = typography::body();
    let text = |s: &str| typography::text_width(s, body);
    let square = kentos_ui::theme::metrics::inline() + 4.0;
    let segments: f32 = if samples.len() > 1 {
        samples.iter().map(|s| text(s.1) + 24.0 + 1.0).sum::<f32>() + 2.0
    } else {
        typography::text_width(texts::ONE_POINT, typography::caption()) + 12.0
    };
    // The strip's ↶ ↷ and divider, −, + (square), the scale's box, a divider and 1:1 (style/strip.rs).
    let history = 2.0 * square + 7.0;
    let zoom = 2.0 * square + text("1:1") + 14.0 + 7.0 + typography::scaled(96.0);
    history + segments + zoom + 2.0 * 6.0 + 8.0 + 16.0
}

/// The symbol's own colours, each once: offered under the colour picker.
fn symbol_colors(symbol: &Value, palette: &kentos_native_style::StylePalette) -> Vec<Color> {
    fn walk(v: &Value, palette: &kentos_native_style::StylePalette, out: &mut Vec<Color>) {
        match v {
            Value::Object(o) => {
                for (k, x) in o {
                    if matches!(k.as_str(), "color" | "fill" | "stroke" | "fallback")
                        && let Some(c) = x.as_str().and_then(|s| fields::resolved(s, palette))
                        && !out.iter().any(|y| y.into_rgba8() == c.into_rgba8())
                    {
                        out.push(c);
                    } else {
                        walk(x, palette, out);
                    }
                }
            }
            Value::Array(a) => a.iter().for_each(|x| walk(x, palette, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    walk(symbol, palette, &mut out);
    out.truncate(20);
    out
}
