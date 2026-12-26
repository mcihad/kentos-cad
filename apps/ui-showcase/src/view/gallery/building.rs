//! Yapı sayfası: gösterge kartları ve 3B yapının kat seçicisi.

use iced::widget::{column, container, row};
use iced::{Element, Fill};

use kentos_ui::label;
use kentos_ui::theme::typography;
use kentos_ui::widget::mesh::{self, Camera};
use kentos_ui::widget::stat_card::{Better, Delta};
use kentos_ui::widget::{FloorPicker, Severity, StatCard};

use super::entry;
use crate::app::Showcase;
use crate::gallery::Demo;
use crate::message::Message;

impl Showcase {
    pub(super) fn building_page(&self) -> Vec<Element<'_, Message>> {
        vec![
            entry(
                "Gösterge kartı",
                "kentos_ui::widget::StatCard",
                "Bir sonucun değeri, birimi, önceki duruma göre değişimi ve eğilimi. \
                 Değişimin rengi yönünden değil anlamından gelir: maliyet için artış \
                 kötü, kullanım alanı için iyidir; ok ve işaretli değer her zaman \
                 yazar. Tıklanabilen kart seçilir (ör. ilgili metrajı aç).",
                self.demo_cards(),
                Some(
                    "StatCard::new(\"Beton\", \"1.284\")\n    \
                     .unit(\"m³\")\n    \
                     .delta(Delta::new(8.2, \"+8,2 %\").better(Better::Down))\n    \
                     .note(\"önceki revizyona göre\")\n    \
                     .trend(&concrete_by_revision)",
                ),
            ),
            entry(
                "Kat seçici",
                "kentos_ui::widget::FloorPicker",
                "3B yapı modelinde bir katı ayırmak için. Katlar yapının kesiti gibi üst üste \
                 durur, zemin çizgisinin altında bodrumlar; her katın kotu sağda. Kesit karesi \
                 katın rengini taşıyabilir (burada katın kullanımı); renk tek başına \
                 anlam taşımasın diye not da yazar. Seçilen kat yandaki önizlemede \
                 vurgulanır; seçili katı yeniden tıklamak ya da Tümü bütün katlara döner.",
                self.demo_floors(),
                Some(
                    "FloorPicker::new(&floors, self.floor, Message::FloorChosen)\n    \
                     .ground(2)       // zemin kat; altındakiler bodrum\n    \
                     .title(\"Katlar\")\n\n\
                     Floor::new(\"Z\", 0.0).note(\"Dükkân\").tone(shop)",
                ),
            ),
        ]
    }

    fn demo_cards(&self) -> Element<'_, Message> {
        let chosen = self.gallery.card;
        let card = |index: usize, card: StatCard<'static, Message>| {
            card.on_press(Message::Gallery(Demo::CardChosen(index)))
                .selected(chosen == index)
                .width(Fill)
        };

        row![
            card(
                0,
                StatCard::new("Beton", "1.284")
                    .unit("m³")
                    .delta(Delta::new(8.2, "+8,2 %").better(Better::Down))
                    .note("önceki revizyona göre")
                    .trend(&[
                        310.0, 520.0, 760.0, 940.0, 1_080.0, 1_190.0, 1_250.0, 1_284.0
                    ]),
            ),
            card(
                1,
                StatCard::new("Donatı", "153")
                    .unit("ton")
                    .delta(Delta::new(12.0, "+12").better(Better::Down))
                    .note("önceki revizyona göre")
                    .trend(&[20.0, 48.0, 81.0, 110.0, 131.0, 144.0, 150.0, 153.0])
                    .status(Severity::Warning, "Metrajın 4 kalemi elle yazılmış."),
            ),
            card(
                2,
                StatCard::new("Isıtma ihtiyacı", "42")
                    .unit("kWh/m²")
                    .delta(Delta::new(-3.0, "−3").better(Better::Down))
                    .note("yeni yalıtımla")
                    .trend(&[58.0, 55.0, 51.0, 49.0, 47.0, 45.0, 43.0, 42.0]),
            ),
            card(
                3,
                StatCard::new("Emsal kullanımı", "%68")
                    .unit("kalan 412 m²")
                    .delta(Delta::new(-5.0, "−%5").better(Better::Down))
                    .note("önceki revizyona göre")
                    .trend(&[41.0, 55.0, 63.0, 71.0, 74.0, 72.0, 70.0, 68.0]),
            ),
        ]
        .spacing(10)
        .into()
    }

    fn demo_floors(&self) -> Element<'_, Message> {
        let gallery = &self.gallery;
        let floors = &gallery.floors;
        let mesh = gallery
            .building_floors
            .get(gallery.floor.map_or(0, |floor| floor + 1))
            .cloned();

        let preview: Element<'_, Message> = match mesh {
            Some(mesh) => container(mesh::detail(
                mesh,
                Camera {
                    yaw: -32.0,
                    pitch: 22.0,
                },
            ))
            .height(typography::scaled(330.0))
            .style(|theme: &iced::Theme| iced::widget::container::Style {
                background: Some(kentos_ui::theme::Tokens::of(theme).field.into()),
                border: iced::Border {
                    radius: kentos_ui::theme::shape::md().into(),
                    ..iced::Border::default()
                },
                ..iced::widget::container::Style::default()
            })
            .into(),
            None => label::muted("Yapının ağı yok.").into(),
        };

        row![
            container(
                FloorPicker::new(floors, gallery.floor, |floor| {
                    Message::Gallery(Demo::FloorChosen(floor))
                })
                .ground(2)
                .title("Katlar")
            )
            .width(typography::scaled(280.0)),
            column![
                preview,
                label::caption("Seçilen kat önizlemede vurgulanır; sürükleyerek döndürün."),
            ]
            .spacing(6)
            .width(Fill),
        ]
        .spacing(20)
        .into()
    }
}
