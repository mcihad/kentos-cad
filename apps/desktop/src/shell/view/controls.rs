//! What stands over the drawing for looking around it (docs/adr/9509): the view's controls at its top left, three small
//! lists between brackets (the window, the view, how it is drawn), and the navigation bar at its right edge. Both only
//! run the commands of the Görünüm tab, and both can be put away (`view.viewControls`, `view.navigationBar`; kept with
//! the layout).

use iced::widget::{Space, column};
use kentos_ui::widget::NavigationBar;

use super::*;
use crate::command_rows::{CommandRow, command_row};

pub(crate) static ROWS: &[CommandRow] = &[
    command_row!("view.viewControls", |app, _id| app
        .turn_over_drawing("viewControls"))
    .checked(|app, _id| app.layout.flag("viewControls")),
    command_row!("view.navigationBar", |app, _id| app
        .turn_over_drawing("navigationBar"))
    .checked(|app, _id| app.layout.flag("navigationBar")),
];

/// From the drawing's edge to the controls and the bar, logical pixels.
const EDGE: f32 = 6.0;
/// The controls' row, at the interface's type scale.
const ROW: f32 = 22.0;
/// The buttons of the navigation bar; none: a line between two groups.
const NAVIGATION: [Option<&str>; 6] = [
    Some("tool.pan"),
    Some("view.zoomExtents"),
    Some("tool.zoomWindow"),
    None,
    Some("view.previous"),
    Some("view.next"),
];
/// The room the bar needs above and below: a lower drawing goes without it.
const LEAST_HEIGHT: f64 = 260.0;

impl App {
    fn turn_over_drawing(&mut self, key: &str) {
        let on = !self.layout.flag(key);
        self.layout
            .keep(key, serde_json::Value::from(on), std::time::Instant::now());
    }

    /// The controls and the bar, for the drawing area's stack.
    pub(super) fn over_drawing(&self) -> Vec<Element<'_, Message>> {
        let mut out = Vec::new();
        if self.layout.flag("viewControls") {
            out.push(self.view_controls());
        }
        if self.layout.flag("navigationBar") && self.viewport.camera.height >= LEAST_HEIGHT {
            out.push(self.navigation_bar());
        }
        out
    }

    /// `[−] [Üst] [2B çizgi]`: each opens its list. Beside Genel bakış while that stands in the corner.
    fn view_controls(&self) -> Element<'_, Message> {
        let left = match self.overview_rect() {
            Some([x, y, w, _]) if y < f64::from(EDGE + typography::scaled(ROW)) => {
                (x + w) as f32 + EDGE
            }
            _ => EDGE,
        };
        // The drawing's own ink: its ground may be dark under a light interface.
        let ink = crate::viewport::mark_colors(self.canvas())
            .fg
            .scale_alpha(0.72);
        let row = row![
            control("−", ink, move || self.window_menu()),
            control(self.view_name(), ink, move || self.view_menu()),
            control(self.drawn_name(), ink, move || self.drawn_menu()),
        ];
        container(row)
            .padding(iced::Padding {
                top: EDGE,
                left,
                ..iced::Padding::ZERO
            })
            .into()
    }

    /// The view from above, turned or not.
    fn view_name(&self) -> String {
        let twist = self.viewport.camera.twist.to_degrees();
        if twist.abs() < 0.005 {
            "Üst".to_owned()
        } else {
            format!("Üst, {}°", kentos_interaction::fixed(twist, 1))
        }
    }

    fn drawn_name(&self) -> &'static str {
        if self.checked("view.colorMode.mono") == Some(true) {
            "2B çizgi, siyah beyaz"
        } else if self.checked("view.colorMode.gray") == Some(true) {
            "2B çizgi, gri"
        } else {
            "2B çizgi"
        }
    }

    fn commands_menu(&self, ids: &[&'static str]) -> Menu<Message> {
        ids.iter().fold(Menu::new(), |menu, id| match *id {
            "-" => menu.separator(),
            id => self.command_item(menu, id),
        })
    }

    fn window_menu(&self) -> Menu<Message> {
        self.commands_menu(&[
            "view.zoomExtents",
            "view.previous",
            "view.next",
            "-",
            "view.split",
            "view.overview",
            "view.magnifier",
            "-",
            "view.viewControls",
            "view.navigationBar",
        ])
    }

    /// The kept views by name, then the view's turn and the model in 3B.
    fn view_menu(&self) -> Menu<Message> {
        self.named_views_menu().append(self.commands_menu(&[
            "view.namedViews",
            "-",
            "view.northUp",
            "view.twistUcs",
            "tool.viewTwist",
            "-",
            "scene3d.view",
        ]))
    }

    fn drawn_menu(&self) -> Menu<Message> {
        self.commands_menu(&[
            "view.colorMode.color",
            "view.colorMode.mono",
            "view.colorMode.gray",
            "-",
            "view.lineWeights",
            "view.transparency",
            "view.fills",
            "view.areaEdges",
            "-",
            "view.engineSettings",
        ])
    }

    /// At the right edge, in the middle of the height.
    fn navigation_bar(&self) -> Element<'_, Message> {
        let bar = NAVIGATION
            .iter()
            .fold(NavigationBar::new(), |bar, id| match id {
                None => bar.separator(),
                Some(id) => match catalog().get(id) {
                    Some(command) => bar.button(command.icon, command.title, Message::Run(id)),
                    None => bar,
                },
            });
        column![
            Space::new().height(Fill),
            row![
                Space::new().width(Fill),
                iced::widget::opaque(bar),
                Space::new().width(EDGE)
            ],
            Space::new().height(Fill),
        ]
        .into()
    }
}

/// One list of the controls: its name between brackets, quiet over the drawing.
fn control<'a>(
    name: impl Into<String>,
    ink: iced::Color,
    menu: impl Fn() -> Menu<Message> + 'a,
) -> Element<'a, Message> {
    let words = label::body(format!("[{}]", name.into())).color(ink);
    kentos_ui::widget::MenuButton::new(
        container(words)
            .height(typography::scaled(ROW))
            .padding([0, 3])
            .align_y(iced::Center),
        menu,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files_testing::app_with_drawing;

    /// Both show until they are put away, their lists run only commands the program has, and the choice is kept.
    #[test]
    fn the_controls_run_known_commands_and_can_be_put_away() {
        let mut app = app_with_drawing();
        // Room for the bar: a drawing area as tall as a window's.
        app.viewport.camera.height = 600.0;
        assert_eq!(app.over_drawing().len(), 2);
        for id in NAVIGATION.into_iter().flatten() {
            assert!(catalog().get(id).is_some(), "{id}");
        }
        assert_eq!(app.view_name(), "Üst");
        app.viewport.camera.twist = std::f64::consts::FRAC_PI_6;
        assert_eq!(app.view_name(), "Üst, 30.0°");
        let _ = app.update(Message::Run("view.navigationBar"));
        assert_eq!(app.over_drawing().len(), 1);
        let _ = app.update(Message::Run("view.viewControls"));
        assert!(app.over_drawing().is_empty());
        assert_eq!(app.checked("view.viewControls"), Some(false));
        let _ = app.update(Message::Run("view.viewControls"));
        assert_eq!(app.over_drawing().len(), 1);
    }
}
