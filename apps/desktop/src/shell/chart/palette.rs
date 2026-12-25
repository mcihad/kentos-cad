//! A chart's colours (docs/adr/0227 §10):
//! the roles of the core's drawing list as the theme gives them, the chart
//! tokens `--chart-1` … `--chart-8` and `--chart-other` of the web's
//! `tokens.css` (a test keeps them equal), and the light theme's colours on
//! white paper for a saved picture.

use iced::Color;
use kentos_geometry_core::ops::charts::layout::Role;
use kentos_ui::theme::Tokens;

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
