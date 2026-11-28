//! The program's windows that are a `DialogWindow` (shell/dialogs.rs; plan/bakim.md BK-30), each once: the one list
//! the shell walks. It stands at the crate's root, above the layers, so that the shell names no layer's window: a new
//! window adds its row here and nothing in the shell changes.

use crate::dialogs::DialogWindow;

pub(crate) static ALL: &[&dyn DialogWindow] = &[
    &crate::flatten_window::WINDOW,
    &crate::clean_report_window::WINDOW,
    &crate::open_report_window::WINDOW,
    &crate::exchange_check_window::WINDOW,
    &crate::catalog_report_window::WINDOW,
    &crate::drawing_standard::WINDOW,
    &crate::line_types_window::WINDOW,
    &crate::hatch_patterns_window::WINDOW,
    &crate::style_impact::WINDOW,
    &crate::views::WINDOW,
    &crate::propose_window::WINDOW,
    &crate::layer_purge::WINDOW,
    &crate::layer_list::WINDOW,
    &crate::sheet_set::WINDOW,
    &crate::find_replace::WINDOW,
    &crate::block_attributes::WINDOW,
    &crate::layer_states::WINDOW,
    &crate::ifc_viewer::WINDOW,
    &crate::font_report::WINDOW,
    &crate::annotation_scale::WINDOW,
    &crate::text_tools::FIELD_INSERT,
    &crate::text_tools::TEXT_NUMBER,
    &crate::text_tools::TEXT_CHECK,
    &crate::leader_tools::LEADER_ALIGN,
    &crate::leader_tools::LEADER_STYLES,
    &crate::sheet_details_window::WINDOW,
    &crate::plot_styles_window::WINDOW,
    &crate::review_window::WINDOW,
    &crate::standard_install::WINDOW,
    &crate::tables::extract::WINDOW,
    &crate::tables::insert::WINDOW,
    &crate::tables::editor::WINDOW,
];
