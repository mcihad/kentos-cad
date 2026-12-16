//! Plan analizi's step list (plan/imar.md §3.3, docs/adr/9255 §26): at the panel's head, where the plan stands, a row a
//! step, each with the tool that does it: the boundary, the roads, the blocks and their uses, the building conditions,
//! the parcels and EK-2's standards. Done is a check, under way a warning, not begun a circle. It shows on an empty
//! drawing too: there it is the way in. The counts are `zoning_steps::read`'s; the standards the analysis'.

use iced::widget::{Space, button, column, container, row};
use iced::{Center, Element, Fill};
use kentos_commands::ZoningAnalyzed;
use kentos_native_application::zoning_steps;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;

use crate::app::{App, Message};

/// How far a step is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Done,
    Under,
    None,
}

/// A step's row: its state, its words, and its tools' buttons (label, command).
fn step<'a>(
    state: State,
    words: String,
    tools: &[(&'static str, &'static str)],
) -> Element<'a, Message> {
    let (glyph, tone) = match state {
        State::Done => (Icon::Check, Tone::Success),
        State::Under => (Icon::Warning, Tone::Warning),
        State::None => (Icon::Circle, Tone::Muted),
    };
    let mut line = row![
        icon(glyph).size(13.0).tone(tone),
        label::caption(words).width(Fill),
    ]
    .spacing(6)
    .align_y(Center);
    for (name, command) in tools {
        line = line.push(
            button(label::caption(*name))
                .style(kentos_ui::style::button::subtle)
                .padding([2, 6])
                .on_press(Message::Run(command)),
        );
    }
    line.into()
}

/// The step list of the drawing open, the standards from `analysis` when there is one.
pub(crate) fn view<'a>(app: &'a App, analysis: Option<&ZoningAnalyzed>) -> Element<'a, Message> {
    let Some(doc) = app.document.as_ref() else {
        return Space::new().into();
    };
    let f = app.format();
    let s = zoning_steps::read(&doc.model);
    let mut list = column![].spacing(4);
    list = list.push(match s.boundary {
        Some(area) => step(State::Done, format!("Sınır · {}", f.area(area)), &[]),
        None => step(
            State::None,
            "Plan sınırı yok".into(),
            &[("Sınır çiz", "tool.planPart")],
        ),
    });
    list = list.push(if s.roads > 0 {
        step(
            State::Done,
            format!("Yol · {} eksen", s.roads),
            &[("Yol", "tool.planRoadAxis")],
        )
    } else {
        step(
            State::None,
            "Yol yok".into(),
            &[
                ("Yol", "tool.planRoadAxis"),
                ("Izgara", "tool.planRoadGrid"),
            ],
        )
    });
    list = list.push(match (s.areas, s.unassigned) {
        (0, _) => step(State::None, "Ada yok: yollar adaları bırakır".into(), &[]),
        (n, 0) => step(
            State::Done,
            format!("Ada · {n}, hepsi kullanımlı"),
            &[("Kullanım", "tool.planUse")],
        ),
        (n, k) => step(
            State::Under,
            format!("Ada · {n} ({k} kullanımsız)"),
            &[("Kullanım", "tool.planUse")],
        ),
    });
    if s.areas > 0 {
        let state = match s.conditioned {
            0 => State::None,
            c if c >= s.areas => State::Done,
            _ => State::Under,
        };
        list = list.push(step(
            state,
            format!("Yapılaşma · {}/{}", s.conditioned, s.areas),
            &[("Yapılaşma", "tool.planConditions")],
        ));
        list = list.push(if s.parcels > 0 {
            step(
                State::Done,
                format!("Parsel · {}", s.parcels),
                &[("Parsel", "tool.planParcels")],
            )
        } else {
            step(
                State::None,
                "Parsel yok".into(),
                &[("Parsel", "tool.planParcels")],
            )
        });
    }
    if let Some(standards) = analysis.map(|a| &a.standards) {
        let short = standards.rows.iter().filter(|r| r.difference < 0.0).count();
        list = list.push(if short == 0 {
            step(State::Done, "Donatı EK-2'yi karşılıyor".into(), &[])
        } else {
            step(State::Under, format!("Donatı · {short} eksik"), &[])
        });
    }
    container(list).padding([8, 12]).width(Fill).into()
}
