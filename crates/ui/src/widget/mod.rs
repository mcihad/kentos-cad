//! Uygulama çerçevesi bileşenleri.
//!
//! Bileşenler yapıcı (builder) desenini izler ve `Element`'e dönüşür:
//!
//! ```ignore
//! Panel::new("Katmanlar", table).meta("6 katman").into()
//! ```
//!
//! Hepsi uygulamanın `Message` türünden bağımsızdır ve renklerini temadan
//! okur.

pub mod ai;
mod animated_surface;
pub mod app_menu;
pub mod assets;
mod axis;
pub mod beside;
pub mod brand;
pub mod cell;
pub mod chips;
pub mod class_scale;
pub mod color;
pub mod command_keys;
pub mod command_line;
pub mod compare;
pub mod compass;
pub mod context_menu;
pub mod date_picker;
pub mod dialog;
pub mod dock;
pub mod docking;
mod dropdown;
pub mod edit_cell;
pub mod elided;
pub mod fallback;
pub mod fit;
pub mod floating;
pub mod floor_picker;
pub mod focus_watch;
pub mod form;
pub mod grow;
pub mod hover_edge;
pub mod info_card;
pub mod input_field;
pub mod inspector;
pub mod key_focus;
pub mod key_tip;
pub mod legend;
pub(crate) mod library;
pub mod list_details;
pub mod material;
pub mod material_browser;
pub mod mesh;
pub mod mini_toolbar;
pub mod navigation_bar;
pub mod notes;
pub mod notice;
pub mod number;
pub mod object_browser;
pub mod overlay;
pub mod pairs;
pub mod panes;
pub mod picture;
pub mod progress;
pub mod properties;
pub mod property_grid;
pub mod python;
pub mod query_builder;
pub mod radial;
pub mod radio;
pub mod range;
pub mod reactive;
pub mod responsive;
pub mod ribbon;
pub mod rulers;
pub mod sash;
pub mod scrub;
pub mod search_box;
pub mod segmented;
pub mod select;
pub mod severity;
pub mod sheet_row;
pub mod sizable;
pub mod stat_card;
pub mod status;
pub mod status_bar;
pub mod status_tree;
pub mod strip;
pub mod suggest;
#[cfg(all(test, feature = "snapshot"))]
mod surface_tests;
pub mod switch;
pub mod table;
pub mod tabs;
pub mod timeline;
pub mod toast;
pub mod toolbar;
pub mod tree_view;
pub mod viewports;
pub mod virtual_list;
pub mod wizard;

mod tip;

pub use ai::{
    AiActivity, AiContent, AiConversation, AiMessage, AiPrompt, AiQuestion, AiStream, AiThinking,
    AiToolCall,
};
pub use app_menu::AppMenu;
pub use assets::AssetBrowser;
pub use beside::{
    above_left, above_right, beside, beside_above_left, beside_above_right, beside_clear,
    beside_clear_of, beside_pointer,
};
pub use brand::{brand_logo, brand_mark};
pub use cell::Cell;
pub use chips::ChipInput;
pub use class_scale::ClassScale;
pub use color::ColorPicker;
pub use command_keys::{CommandKeys, command_keys};
pub use command_line::CommandLine;
pub use compare::Compare;
pub use compass::Compass;
pub use context_menu::{ContextMenu, Menu, MenuButton};
pub use date_picker::{DatePicker, TimePicker};
pub use dialog::{Confirm, Dialog, ShortcutList, unsaved};
pub use dock::{Dock, Panel};
pub use docking::{DockSpace, Docks, Pane};
pub use edit_cell::EditCell;
pub use elided::Elided;
pub use fallback::{Fallback, fallback};
pub use floating::{Floating, ToolWindow};
pub use floor_picker::FloorPicker;
pub use focus_watch::{FocusWatch, focus_watch};
pub use form::Form;
pub use hover_edge::{HoverEdge, hover_edge};
pub use info_card::InfoCard;
pub use input_field::{InputField, bare_field, text_field};
pub use inspector::Inspector;
pub use key_focus::{KeyFocus, key_focus};
pub use key_tip::{KeyTip, key_tip};
pub use legend::Legend;
pub use list_details::ListDetails;
pub use material::Material;
pub use material_browser::MaterialBrowser;
pub use mini_toolbar::MiniToolbar;
pub use navigation_bar::NavigationBar;
pub use notes::notes;
pub use notice::{Banner, EmptyState};
pub use number::{Dial, NumberInput};
pub use object_browser::{Object3d, ObjectBrowser};
pub use pairs::Pairs;
pub use panes::Panes;
pub use progress::{Task, TaskList};
pub use properties::PropertiesDialog;
pub use property_grid::{PropertyGrid, PropertySheet};
pub use python::{PythonEditor, PythonRepl};
pub use query_builder::QueryBuilder;
pub use radial::RadialMenu;
pub use radio::RadioGroup;
pub use range::RangeSlider;
pub use reactive::{Presented, presented};
pub use responsive::Responsive;
pub use ribbon::Ribbon;
pub use rulers::{Guides, Rulers};
pub use sash::Sash;
pub use scrub::Scrub;
pub use search_box::{Found, SearchBox};
pub use segmented::Segmented;
pub use select::{Choice, Select};
pub use severity::Severity;
pub use stat_card::{StatCard, StatRow, split_unit};
pub use status::{Status, status_filter, status_pill};
pub use status_bar::StatusBar;
pub use status_tree::{Item as StatusItem, StatusTree};
pub use suggest::{Suggest, Suggestion};
pub use switch::Switch;
pub use table::Table;
pub use tabs::{Tab, Tabs};
pub use timeline::Timeline;
pub use tip::{Tip, tip};
pub use toast::{Toast, Toaster, Toasts};
pub use toolbar::Toolbar;
pub use tree_view::{Toggle, TreeView};
pub use viewports::{View, Viewports, Views};
pub use virtual_list::VirtualList;
pub use wizard::Wizard;

use iced::widget::{Rule, container, rule, space};
use iced::{Color, Element};

use crate::label;
use crate::style;

/// Yatay, 1 piksellik bölücü çizgi.
pub fn horizontal_divider<'a>() -> Rule<'a> {
    rule::horizontal(1).style(style::field::hairline)
}

/// Dikey, 1 piksellik bölücü çizgi.
pub fn vertical_divider<'a>() -> Rule<'a> {
    rule::vertical(1).style(style::field::hairline)
}

/// Katman veya sembol rengini gösteren küçük kare.
pub fn swatch<'a, Message: 'a>(color: Color) -> Element<'a, Message> {
    container(space::horizontal())
        .width(11)
        .height(11)
        .style(style::container::swatch(color))
        .into()
}

/// Kenarlı, eş aralıklı kısa etiket (ör. dosya biçimi "PDF").
pub fn badge<'a, Message: 'a>(content: &'a str) -> Element<'a, Message> {
    container(label::mono_caption(content).style(style::text::default))
        .width(64)
        .padding([3, 0])
        .align_x(iced::Center)
        .style(style::container::badge)
        .into()
}
