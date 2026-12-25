//! 3B görünüm's look (DESIGN.md §7.20; docs/adr/8060 §9, docs/adr/8067 §9, 8119): the model viewer's layout (DESIGN.md
//! §7.21: the tree with its search at the left, the details at the right, the section's card in the scene), Katlar ▾,
//! Güneş and Paftaya koy at its strip's end.
//!
//! It is always the whole of an operating-system window beside the plan, through the windows' contract ([`View3d`],
//! shell/windows/surface.rs, docs/adr/8060 §10, 8122): it is never brought over the drawing, so the plan and the model
//! are never one over the other. The sky is the drawing area's own ground (Görünüm › Çizim zemini) a little bluer at the zenith, so
//! the model reads as the plan's and its walls stand out from the ground.

use iced::widget::{container, space};
use iced::{Background, Border, Color, Element, Fill, Task, Theme};
use kentos_interaction::shadow_tool::DAYS;
use kentos_model_view_ui::look;
use kentos_ui::icon::Icon;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Dialog as Frame, Menu};

use super::{Event, TITLE, Window, msg};
use crate::app::{App, Dialog, Message};
use crate::scene3d_sun::{SunAt, SunChange};
use crate::style::strip;
use crate::traces::Control;
use crate::viewport::Canvas;
use crate::windows::{OwnWindow, Surface};

/// The surface this window is (shell/windows/).
const SURFACE: Surface = Surface::Scene3d;

/// 3B görünüm as a window of its own (shell/windows/surface.rs): it always opens beside the plan (docs/adr/8122); Esc
/// and its close button close it, Tab goes round its fields.
pub(crate) struct View3d;

impl OwnWindow for View3d {
    fn kept_as(&self) -> &'static str {
        "3b-gorunum"
    }

    /// The in-canvas window's width and the scene's room under its tool strip.
    fn sizes(&self) -> (iced::Size, iced::Size) {
        (
            iced::Size::new(1180.0, 760.0),
            iced::Size::new(720.0, 460.0),
        )
    }

    /// The model is looked at beside the plan, often on another screen.
    fn opens_apart(&self) -> bool {
        true
    }

    /// Never over the drawing (docs/adr/8122, the owner's choice of 18 November).
    fn always_apart(&self) -> bool {
        true
    }

    fn what(&self) -> &'static str {
        "3B görünümü"
    }

    fn apart_tip(&self) -> &'static str {
        "3B görünümü kendi penceresinde açar: pencereyi başka bir ekrana taşıyıp çizerken modeli izleyebilirsiniz. Sonraki açılışlar da ayrı pencerede olur."
    }

    fn return_tip(&self) -> &'static str {
        "3B görünümü yeniden ana pencerede, çizimin üstünde açar. Sonraki açılışlar da orada olur."
    }

    fn dialog(&self) -> Dialog {
        Dialog::Own(crate::dialogs::Shown(&crate::scene3d_window::SCENE3D))
    }

    fn is_open(&self, app: &App) -> bool {
        app.scene3d_window.is_some()
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.scene3d_window_view()
    }

    fn close(&self, app: &mut App) -> Task<Message> {
        app.scene3d_event(Event::Close)
    }

    fn trace_title(&self, _app: &App) -> Option<String> {
        Some(TITLE.to_owned())
    }

    fn trace_control(
        &self,
        app: &App,
        control: Control<'_>,
    ) -> Option<Result<Option<Message>, String>> {
        Some(app.scene3d_control(control))
    }
}

impl App {
    /// Over the drawing: a window like the others, its strip, scene and bar framed as one viewer. The scene takes
    /// what the application window leaves (between 420 and 760 scaled pixels), all of the window's room when it was given a size or made full screen (docs/adr/0746).
    pub(crate) fn scene3d_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.scene3d_window else {
            return space().into();
        };
        let sized = kentos_ui::widget::sizable::sizes::get(TITLE).is_some();
        let room = (self.window_size.height - typography::scaled(270.0))
            .clamp(typography::scaled(420.0), typography::scaled(760.0));
        let viewer = container(self.scene3d_body(w))
            .height(Fill)
            .max_height(if sized { f32::INFINITY } else { room })
            .style(|t: &Theme| container::Style {
                border: Border {
                    color: Tokens::of(t).border,
                    width: 1.0,
                    radius: 0.0.into(),
                },
                ..container::Style::default()
            });
        crate::windows::placed(
            Frame::new(TITLE).fill(viewer).width(1280.0),
            SURFACE,
            false,
            msg(Event::Close),
        )
    }

    /// Beside the plan: the whole of its own window, the strip at the top, the bar at the bottom, the scene between.
    pub(crate) fn scene3d_window_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.scene3d_window else {
            return space().into();
        };
        container(self.scene3d_body(w))
            .width(Fill)
            .height(Fill)
            .style(|t: &Theme| container::Style {
                background: Some(Background::Color(Tokens::of(t).surface)),
                ..container::Style::default()
            })
            .into()
    }

    /// What the window holds: the building's viewer.
    fn scene3d_body<'a>(&'a self, w: &'a Window) -> Element<'a, Message> {
        let b = &w.building;
        let mut items = vec![b.storeys_menu()];
        items.extend(sun_items(b.sun));
        items.push(crate::scene3d_sheet::sheet_button());
        b.viewer
            .layout(self.viewer_host(|m| msg(Event::Viewer(m)), items))
    }
}

#[cfg(any(test, feature = "testing"))]
impl App {
    /// What a picture of 3B görünüm shows: its own window while it is open beside the plan, else the main window.
    pub fn scene3d_shown(&self) -> Element<'_, Message> {
        match self.windows.of(SURFACE) {
            Some(w) if self.surface_wanted(SURFACE) => self.window_view(w.id),
            _ => self.view(),
        }
    }
}

/// The sky over the drawing area's ground (Görünüm › Çizim zemini): towards the drawing area's own blue (its window
/// box's, the same on every ground) at the zenith; the high-contrast ground stays black. The IFC viewer's too.
pub(crate) fn sky(canvas: Canvas) -> Background {
    let [r, g, b, _] = crate::viewport::palette(canvas).background.0;
    let ground = Color::from_rgb8(r, g, b);
    look::sky(
        ground,
        (canvas != Canvas::Black).then(|| crate::viewport::mark_colors(canvas).window),
    )
}

/// Güneş's strip items (scene3d_sun.rs): its switch, and while it is on its day and its hour with the steps either side.
fn sun_items<'a>(at: Option<SunAt>) -> Vec<Element<'a, Message>> {
    let mut items = vec![strip::toggle(
        Some(crate::icons::from_web(Some("sun"))),
        "Güneş",
        "Güneş: binayı seçilen gün ve saatin güneşiyle aydınlatır, gölgelerini düşürür. Konum projenin koordinat \
         sisteminden, yoksa Gölge (GL) aracında yazılan enlem ve boylamdan.",
        at.is_some(),
        Message::Scene3d(Event::Sun(SunChange::Toggle)),
    )];
    let Some(at) = at else { return items };
    items.push(strip::menu(
        Icon::Calendar,
        DAYS[at.day].1,
        "Tarih: güneşin günü.",
        move || {
            DAYS.iter().enumerate().fold(Menu::new(), |m, (i, d)| {
                m.radio(
                    d.1.to_owned(),
                    i == at.day,
                    Message::Scene3d(Event::Sun(SunChange::Day(i))),
                )
            })
        },
    ));
    let step = |by: i8| Some(Message::Scene3d(Event::Sun(SunChange::Hour(by))));
    items.push(strip::icon_button(
        Icon::ChevronLeft,
        "Bir saat önce",
        step(-1),
    ));
    items.push(strip::readout(
        kentos_native_application::shadows::clock(at.hour),
        "Saat: yerel saat (Türkiye UTC+3).",
        44.0,
    ));
    items.push(strip::icon_button(
        Icon::ChevronRight,
        "Bir saat sonra",
        step(1),
    ));
    items
}
