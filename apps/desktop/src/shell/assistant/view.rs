//! The Asistan panel (docs/adr/8056 §4): the agent the chat talks to, the chat, and the header's Yeni sohbet and
//! Yapay zekâ ayarları. With no agent set up yet the panel says how to add one.

use iced::widget::{button, column, container, row, tooltip};
use iced::{Element, Fill};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::widget::ai::AiConversation;
use kentos_ui::widget::{Choice, Select, Tip, tip};
use kentos_ui::{label, style};

use super::drawn::EFFORTS;
use super::{Event, msg};
use crate::app::{App, Message};
use crate::exchange::words;

/// What an empty chat offers, sent as it is: for a drawing with nothing in it, with objects selected, and with objects.
const FOR_EMPTY: [&str; 3] = [
    "10 × 8 m bir 2+1 daire planı çiz: duvarlar, kapılar, pencereler, mahal adları ve dış ölçülerle.",
    "6 × 4 m bir oda çiz: bir kapı, iki pencere, mahal adı ve ölçüleriyle.",
    "Mimari plan için katmanları aç: duvar, kapı, pencere, mahal, ölçü, yazı, mobilya.",
];
const FOR_SELECTION: [&str; 3] = [
    "Seçtiğim nesneler neler? Ölçüleriyle söyle.",
    "Seçtiğim nesneleri ölçülendir.",
    "Seçtiklerimin yanına aynısını çiz.",
];
const FOR_DRAWN: [&str; 3] = [
    "Bu çizimde neler var? Kısaca özetle.",
    "Mahalleri alanlarıyla listele.",
    "Çizimi denetle; eksikleri önem sırasıyla söyle.",
];

impl App {
    /// The panel's header: Yeni sohbet and Yapay zekâ ayarları.
    pub(crate) fn assistant_actions(&self) -> Element<'_, Message> {
        let action = |glyph: Icon, title: &'static str, body: &'static str, event: Event| {
            tip(
                button(icon(glyph).size(14.0))
                    .on_press(msg(event))
                    .padding(kentos_ui::theme::metrics::icon_small(14.0))
                    .style(style::button::ghost),
                Tip::new(title).body(body),
                tooltip::Position::Bottom,
            )
        };
        let (tall, tall_says) = if self.assistant_is_tall() {
            ("Küçült", "Öteki panelleri yeniden açar.")
        } else {
            (
                "Büyüt",
                "Sohbet sütunun tamamını alır; öteki paneller başlıklarına daralır.",
            )
        };
        row![
            action(Icon::Maximize, tall, tall_says, Event::Tall),
            action(
                Icon::DocumentNew,
                "Yeni sohbet",
                "Sohbeti ve ajana söyleneni unutur; çizimde yapılanlar kalır.",
                Event::New
            ),
            action(
                Icon::Properties,
                "Yapay zekâ ayarları",
                "Ajanlar, modeller ve API anahtarları (Uygulama ayarları › Yapay zekâ).",
                Event::Settings
            ),
        ]
        .spacing(2)
        .into()
    }

    /// The panel's body.
    pub(crate) fn assistant_view(&self) -> Element<'_, Message> {
        let a = &self.assistant;
        let agents = a.store.list();
        let Some(agent) = a.agent() else {
            let first = column![
                label::strong("Kendi yapay zekâ ajanınız"),
                label::caption(
                    "Asistan, çizimi sizin seçtiğiniz bir yapay zekâ sağlayıcısıyla (Anthropic, OpenAI, Gemini, \
                     DeepSeek, Kimi, GLM, Qwen, Mistral, xAI, OpenRouter ya da bu bilgisayardaki bir sunucu) ve \
                     kendi API anahtarınızla okur ve çizer. Yeni çizdiği hemen ekrana gelir ve tek adımda \
                     geri alınır; sileceğini ya da değiştireceğini önce onayınıza sunar."
                )
                .style(style::text::muted),
                words::primary("Ajan ekle", Some(msg(Event::Settings))),
            ]
            .spacing(10);
            return container(first).padding(14).width(Fill).into();
        };
        let mut body = column![].spacing(6).height(Fill);
        let mut choices = row![].spacing(6).align_y(iced::Center);
        let effort = agent.takes_effort();
        if agents.len() > 1 {
            let chosen = agents.iter().position(|p| p.id == agent.id);
            let picker = Select::new(
                agents.iter().map(|p| {
                    Choice::new(p.name.clone()).detail(format!("{} · {}", p.preset().name, p.model))
                }),
                chosen,
                |i| msg(Event::Choose(i)),
            )
            .searchable(false);
            choices = choices.push(container(picker).width(Fill));
        } else if effort {
            choices = choices.push(
                label::caption("Düşünme")
                    .style(style::text::muted)
                    .width(Fill),
            );
        }
        if effort {
            let picker = Select::new(
                EFFORTS.iter().map(|(_, words)| Choice::new(*words)),
                EFFORTS.iter().position(|(e, _)| *e == agent.effort),
                |i| msg(Event::Effort(i)),
            )
            .searchable(false);
            choices = choices.push(tip(
                container(picker).width(118),
                Tip::new("Düşünme").body(
                    "Hızlı: kısa düşünür, çabuk çizer. Derin: uzun düşünür, karışık işlerde daha özenlidir. \
                     Kendi ayarı: sağlayıcının varsayılanı.",
                ),
                tooltip::Position::Bottom,
            ));
        }
        if effort || agents.len() > 1 {
            body = body.push(container(choices).padding([6, 8]).width(Fill));
        }
        // Said where the chat is: the agent's answers about the drawing leave its values out (docs/adr/8057 §103).
        if a.withholds_values() {
            body = body.push(
                container(
                    label::caption(
                        "Öznitelik değerleri bu ajana gönderilmiyor; yanıtlarında ‹gizli› yazar.",
                    )
                    .style(style::text::muted),
                )
                .padding([4, 10]),
            );
        }
        let mut chat = AiConversation::new(&a.chat, |e| msg(Event::Chat(e)))
            .title(&a.shown.0)
            .model(&a.shown.1)
            .output_id("asistan-sohbet");
        let waiting = a.waiting();
        if waiting > 1 {
            chat = chat.strip(
                format!("{waiting} işlem onayınızı bekliyor"),
                vec![
                    (Icon::Close, "Hepsini reddet", msg(Event::AnswerAll(false))),
                    (Icon::Check, "Hepsini onayla", msg(Event::AnswerAll(true))),
                ],
            );
        } else if let Some(wrote) = &a.wrote {
            let mut actions = vec![(Icon::ZoomExtents, "Göster", msg(Event::Show))];
            if self.assistant_can_undo(wrote) {
                actions.push((Icon::Undo, "Geri al", msg(Event::Undo)));
            }
            chat = chat.strip(wrote.words(), actions);
        }
        let empty = self.document.as_ref().is_none_or(|d| d.model.is_empty());
        let offered = if empty {
            FOR_EMPTY
        } else if self.selection.ids().is_empty() {
            FOR_DRAWN
        } else {
            FOR_SELECTION
        };
        for text in offered {
            chat = chat.suggestion(text, msg(Event::Suggest(text)));
        }
        body.push(chat).into()
    }
}
