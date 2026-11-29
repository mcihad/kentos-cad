//! A chart's colours (docs/adr/0227 §10; the web's `ui/charts/drawChart.ts`):
//! the roles of the core's drawing list as the theme gives them, the chart
//! tokens `--chart-1` … `--chart-8` and `--chart-other` of the web's
//! `tokens.css` (a test keeps them equal), and the light theme's colours on
//! white paper for a saved picture.

use iced::Color;
use kentos_geometry_core::ops::charts::layout::Role;
use kentos_geometry_core::ops::charts::svg::Palette;
use kentos_ui::theme::Tokens;

#[cfg(test)]
pub use kentos_ui::theme::tokens::{DARK_OTHER, DARK_SERIES};
/// The series' colours are the kit's tokens (`Tokens::series`), Yol's charts' too.
pub use kentos_ui::theme::tokens::{LIGHT_OTHER, LIGHT_SERIES};

/// A role's colour in the theme.
pub fn color(t: &Tokens, role: Role) -> Color {
    match role {
        Role::Surface => t.surface,
        Role::Grid => t.border,
        Role::Axis => t.border_strong(),
        Role::Ink1 => t.text,
        Role::Ink2 => t.muted,
        Role::Ink3 => t.faint,
        Role::Series(k) => t.series(k as usize),
        Role::Other => t.series_other(),
        Role::Selection => t.accent,
    }
}

fn css(rgb: u32) -> String {
    format!("#{rgb:06x}")
}

/// The light theme's colours on white paper and the interface's typeface: a
/// saved picture's (the web's `PAPER`).
pub fn paper(font: &str) -> Palette {
    Palette {
        background: "#ffffff".into(),
        surface: "#ffffff".into(),
        grid: "#d3d9df".into(),
        axis: "#b5bfc9".into(),
        ink1: "#1b232c".into(),
        ink2: "#4d5966".into(),
        ink3: "#7a8591".into(),
        series: LIGHT_SERIES.iter().map(|c| css(*c)).collect(),
        other: css(LIGHT_OTHER),
        selection: "#1f4a96".into(),
        font: font.to_owned(),
    }
}
