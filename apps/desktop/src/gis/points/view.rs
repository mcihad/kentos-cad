//! Noktalar's view (docs/adr/0153 §1–§5; the web's `PointTable`): the bar
//! (search, layer, only the selected, Bağlı çizgiler izler, the count,
//! İşlemler ▾, Satır ekle, Sil, Göster) over the table; a value cell
//! double-clicked holds the editor's field (`cell.rs`), the draft row after
//! the points, a row's right click its menu.

use crate::gis;
use iced::widget::{button, container, mouse_area, row, space, text};
use iced::{Center, Element, Fill, Length};
use kentos_commands::Entity;
use kentos_geometry_core::tools::point_text::trim_white;
use kentos_interaction::Format;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::search_box::SearchBox;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::table::{Column as TableColumn, Row as TableLine, SortOrder, Table};
use kentos_ui::widget::{Menu, MenuButton, Tip, tip};

use super::batch::{self, Kind};
use super::edit::{EditColumn, cell_text};
use super::{COLUMNS, Event, RowAction, Rows, Target, Walk, cell, layer_name, texts};
use crate::app::{App, Message};
use crate::exchange::words;
use crate::icons::from_web;

fn msg(e: Event) -> Message {
    Message::Gis(gis::Event::Points(e))
}

/// A bar button: its icon and words, its hint above it.
fn bar_button<'a>(
    glyph: &str,
    words: &'a str,
    hint: &'a str,
    on: Option<Message>,
) -> Element<'a, Message> {
    tip(
        button(
            row![icon(from_web(Some(glyph))).size(14.0), label::body(words)]
                .spacing(6)
                .align_y(Center),
        )
        .style(style::button::secondary)
        .padding(kentos_ui::theme::metrics::action())
        .on_press_maybe(on),
        Tip::new(words).body(hint),
        iced::widget::tooltip::Position::Top,
    )
}

/// The batch operations as a menu lists them (İşlemler ▾, a row's menu):
/// each sends `on(kind)`, then Dışa aktar `export` and Cihaza gönder `send`
/// where the program offers it (`field.send`, docs/adr/0802); none without rows.
fn batch_items(
    menu: Menu<Message>,
    on: impl Fn(Kind) -> Message,
    export: Message,
    send: Option<Message>,
    any: bool,
) -> Menu<Message> {
    let menu = [
        (
            Kind::Rename,
            texts::RENAME,
            "pointRename",
            texts::RENAME_HINT,
        ),
        (
            Kind::Number,
            texts::NUMBER,
            "pointNumber",
            texts::NUMBER_HINT,
        ),
        (Kind::Layer, texts::LAYER, "pointLayer", texts::LAYER_HINT),
        (
            Kind::Dedupe,
            texts::DEDUPE,
            "pointDedupe",
            texts::DEDUPE_HINT,
        ),
    ]
    .into_iter()
    .fold(menu, |menu, (kind, words, glyph, detail)| {
        menu.item(words, any.then(|| on(kind)))
            .icon(from_web(Some(glyph)))
            .detail(detail)
    })
    .separator()
    .item(texts::EXPORT, any.then_some(export))
    .icon(from_web(Some("export")))
    .detail(texts::EXPORT_HINT);
    match send {
        Some(send) => menu
            .item(texts::SEND, any.then_some(send))
            .icon(from_web(Some("fieldSend")))
            .detail(texts::SEND_HINT),
        None => menu,
    }
}

/// A row's menu's header when the row is not selected: the point by its
/// name (the web's `rowHeader`).
pub fn row_header(p: &kentos_commands::PointEntity) -> String {
    match p
        .base
        .label
        .as_deref()
        .map(trim_white)
        .filter(|n| !n.is_empty())
    {
        Some(name) => format!("Nokta {name}"),
        None => "Adsız nokta".to_owned(),
    }
}

/// A row's menu (the web's `rowItems`): Göster, the batch operations, Sil;
/// over the selected rows when the row is one of them, else over that row (a
/// command selects it alone first). The right click leaves the selection.
fn row_menu(at: usize, header: String, send: bool) -> Menu<Message> {
    let on = move |a| msg(Event::Row(at, a));
    let menu = Menu::new()
        .header(header)
        .item(texts::SHOW, Some(on(RowAction::Show)))
        .icon(from_web(Some("zoomSelection")))
        .separator();
    batch_items(
        menu,
        |k| on(RowAction::Batch(k)),
        on(RowAction::Export),
        send.then(|| on(RowAction::Send)),
        true,
    )
    .separator()
    .item(texts::REMOVE, Some(on(RowAction::Remove)))
    .icon(from_web(Some("erase")))
}

/// What the bar needs in one row, logical pixels at the default type size
/// (measured 1 087): the filters (search 200, layer 170, the two boxes) and
/// the count with the four buttons, their gaps and margins.
const BAR_ONE_ROW: f32 = 1110.0;

impl App {
    /// The bar: the filters on the left, the count and the buttons on the
    /// right; a narrow panel takes the right group to a second line, to the
    /// right, rather than cut it (the web's bar wraps the same way). The
    /// panel is as wide as the drawing area above it. Cihaza gönder with `send`
    /// (the program offers `field.send`, docs/adr/0802).
    #[allow(clippy::too_many_arguments)]
    fn points_bar<'a>(
        search: String,
        rows: &Rows,
        layer: Option<String>,
        only_selected: bool,
        follow: bool,
        some: bool,
        header: String,
        width: f32,
        send: bool,
    ) -> Element<'a, Message> {
        let names: Vec<String> = rows.layers.iter().map(|(name, _)| name.clone()).collect();
        let labels: Vec<String> = rows
            .layers
            .iter()
            .map(|(name, n)| format!("{name} ({n})"))
            .collect();
        let chosen = match &layer {
            None => 0,
            Some(l) => names.iter().position(|name| name == l).map_or(0, |i| i + 1),
        };
        let count = format!("{} / {} nokta", rows.shown.len(), rows.points.len());
        {
            // As wide as its place: the box's own width (206 px, more with a
            // larger interface text) ran under the layer choice beside it.
            let search =
                SearchBox::new(search.clone(), texts::SEARCH, |t| msg(Event::Search(t))).fill();
            let mut choices = vec![Choice::new(texts::ALL_LAYERS)];
            choices.extend(labels.iter().map(Choice::new));
            let names = names.clone();
            let layer = Select::new(choices, Some(chosen), move |i| {
                msg(Event::Layer(if i == 0 {
                    None
                } else {
                    names.get(i - 1).cloned()
                }))
            });
            let only = words::check(
                only_selected,
                texts::ONLY_SELECTED,
                Some(msg(Event::OnlySelected(!only_selected))),
            );
            let follow = tip(
                words::check(follow, texts::FOLLOW, Some(msg(Event::Follow(!follow)))),
                Tip::new(texts::FOLLOW).body(
                    "Nokta taşınınca ya da kotu değişince, o yerde köşesi olan çizgi, çoklu çizgi ve alanların köşeleri de izler.",
                ),
                iced::widget::tooltip::Position::Top,
            );
            let mut filters = row![
                container(search).width(Length::Fixed(200.0)),
                container(layer).width(Length::Fixed(170.0)),
                only,
                follow,
            ]
            .spacing(10)
            .align_y(Center);
            // Çiftleri göster: the groups' chip; a press shows the query again.
            let groups = rows.group_no.last().copied();
            if let Some(n) = groups {
                let chip = button(
                    row![
                        text(format!("Çiftler: {n} grup"))
                            .font(typography::ui_strong())
                            .size(typography::caption()),
                        icon(Icon::Close).size(11.0),
                    ]
                    .spacing(6)
                    .align_y(Center),
                )
                .padding([3, 10])
                .style(style::button::toggle(true))
                .on_press(msg(Event::ClearGroups));
                filters = filters.push(tip(
                    chip,
                    Tip::new(format!("Çiftler: {n} grup")).body(texts::GROUPS_HINT),
                    iced::widget::tooltip::Position::Top,
                ));
            }
            // İşlemler ▾: its menu headed by the rows it takes.
            let any = !rows.shown.is_empty();
            let face = container(
                row![
                    icon(from_web(Some("processing"))).size(14.0),
                    label::body(texts::ACTIONS),
                    icon(Icon::ChevronDown).size(12.0).tone(Tone::Muted),
                ]
                .spacing(6)
                .align_y(Center),
            )
            .padding([4, 10])
            .style(style::container::field_box);
            let actions_menu = tip(
                MenuButton::new(face, move || {
                    batch_items(
                        Menu::new().header(header.clone()),
                        |k| msg(Event::Batch(k)),
                        msg(Event::Export),
                        send.then(|| msg(Event::Send)),
                        any,
                    )
                    .item(texts::IMPORT, Some(msg(Event::Import)))
                    .icon(from_web(Some("import")))
                    .detail(texts::IMPORT_HINT)
                }),
                Tip::new(texts::ACTIONS).body(if send {
                    texts::ACTIONS_HINT
                } else {
                    texts::ACTIONS_HINT_NO_SEND
                }),
                iced::widget::tooltip::Position::Top,
            );
            let actions = row![
                label::muted(count.clone()),
                actions_menu,
                bar_button(
                    "plus",
                    texts::ADD,
                    "Tablonun sonunda yeni satır: Ad, Y, X, Z ve Kod yazılır, Enter satırı tablonun üstünde gösterilen katmana yazar ve sonrakini açar.",
                    Some(msg(Event::AddRow)),
                ),
                bar_button(
                    "erase",
                    texts::REMOVE,
                    "Seçili noktaları siler",
                    some.then(|| msg(Event::Remove)),
                ),
                bar_button(
                    "zoomSelection",
                    texts::SHOW,
                    "Seçili noktalara yakınlaştırır",
                    some.then(|| msg(Event::Show)),
                ),
            ]
            .spacing(10)
            .align_y(Center);
            // Before the area reports its size, one row.
            // The groups' chip takes its own room.
            let need = BAR_ONE_ROW + if groups.is_some() { 130.0 } else { 0.0 };
            let one_row = width <= 0.0 || width >= typography::from_default(need);
            let bar: Element<'_, Message> = if one_row {
                row![filters, space::horizontal(), actions]
                    .align_y(Center)
                    .into()
            } else {
                iced::widget::column![filters, row![space::horizontal(), actions]]
                    .spacing(6)
                    .into()
            };
            container(bar).padding([6, 10]).width(Fill).into()
        }
    }

    /// Inline editor shared with the Noktalar table; multipart child rows carry the parent identity.
    pub(crate) fn coordinate_point_cell(
        &self,
        slot: Option<kentos_domain::Slot>,
        col: EditColumn,
        value: String,
        index: usize,
        count: usize,
    ) -> Element<'_, Message> {
        let numeric = col == EditColumn::Z;
        let shown = if numeric {
            label::mono(value)
        } else {
            label::body(value)
        };
        let Some(slot) = slot.filter(|s| self.editable_coordinate_point(*s)) else {
            return shown.into();
        };
        if self.gis.points.editing == Some((Target::Point(slot), col)) {
            return cell::edit_box(
                &self.gis.points.text,
                numeric,
                kentos_ui::widget::table::cell_pads(index, count),
                |s| msg(Event::Input(s)),
                msg(Event::Finish(Some(Walk::Down))),
                msg(Event::Leave(Target::Point(slot), col)),
                msg(Event::Cancel),
            );
        }
        mouse_area(
            container(shown)
                .width(Fill)
                .height(kentos_ui::widget::table::row_height())
                .align_y(Center)
                .align_x(if numeric {
                    iced::alignment::Horizontal::Right
                } else {
                    iced::alignment::Horizontal::Left
                }),
        )
        .interaction(iced::mouse::Interaction::Text)
        .on_press(msg(Event::EditCoordinate(slot, col)))
        .into()
    }

    /// The Noktalar tab: its bar over the table.
    pub(crate) fn points_tab(&self) -> Element<'_, Message> {
        let Some(doc) = &self.document else {
            return container(label::muted(texts::NONE)).padding(12).into();
        };
        let rows = self.point_rows(doc);
        let format = Format::of(doc.model.settings());
        let panel = &self.gis.points;
        // Cihaza gönder where the program offers it (docs/adr/0802).
        let send = self.offers("field.send");

        let bar = Self::points_bar(
            panel.search.clone(),
            &rows,
            panel.layer.clone(),
            panel.only_selected,
            panel.follow,
            !self.selection.is_empty(),
            batch::targets(&rows.shown, |s| self.selection.contains(s)).1,
            self.viewport.bounds.width,
            send,
        );
        // A row's menu names the selected rows; a row not selected, itself alone.
        let selected_header = batch::targets(&rows.shown, |s| self.selection.contains(s)).1;

        // East and north as the project's type names them (docs/adr/0165 §4).
        let columns = COLUMNS
            .iter()
            .enumerate()
            .map(|(i, (title, key, numeric, _))| {
                let order = key.filter(|k| panel.sort == Some(k)).map(|_| {
                    if panel.descending {
                        SortOrder::Descending
                    } else {
                        SortOrder::Ascending
                    }
                });
                let width = match i {
                    0 => Length::Fixed(56.0),
                    1 | 5 | 6 => Length::FillPortion(2),
                    _ => Length::FillPortion(3),
                };
                let column = TableColumn::new(format.axes_text(title))
                    .width(width)
                    .sortable(order, msg(Event::Sort(i)));
                if *numeric {
                    column.align_right()
                } else {
                    column
                }
            });
        let map = self.map_cad_project();
        let model = &doc.model;
        let selection = &self.selection;
        let shown = rows.shown.clone();
        let group_no = rows.group_no.clone();
        let editing = panel.editing;
        let text = panel.text.clone();
        let draft = panel.draft.clone();
        // The draft's layer, named in its Katman cell as above the table (docs/adr/9320).
        let draft_target = draft.as_ref().and_then(|_| self.draft_target());
        let draft_layer = draft_target
            .as_ref()
            .map_or_else(String::new, |c| c.name.clone());
        let count = shown.len() + usize::from(draft.is_some());
        // The cell at row `i`, column `j`: the editor's field when it is edited, its value else.
        let cell =
            move |i: usize, j: usize, value: String, target: Target| -> Element<'_, Message> {
                let (_, _, numeric, col) = COLUMNS[j];
                if let (Some(col), Some((t, c))) = (col, editing)
                    && t == target
                    && c == col
                {
                    return cell::edit_box(
                        &text,
                        numeric,
                        kentos_ui::widget::table::cell_pads(j, COLUMNS.len()),
                        |t| msg(Event::Input(t)),
                        msg(Event::Finish(Some(Walk::Down))),
                        msg(Event::Leave(target, col)),
                        msg(Event::Cancel),
                    );
                }
                // The draft's cells in the secondary colour, its number cell (Yeni) in the accent.
                let draft_row = target == Target::Draft;
                let shown: Element<'_, Message> = match (j, draft_row) {
                    (0, true) => label::strong(value).style(style::text::accent).into(),
                    (0, false) => label::muted(value).into(),
                    (_, true) if numeric => label::mono(value).style(style::text::muted).into(),
                    (_, true) => label::muted(value).into(),
                    (1, false) => label::strong(value).into(),
                    _ if numeric => label::mono(value).into(),
                    _ => label::body(value).into(),
                };
                if j == 0 && !draft_row {
                    return mouse_area(shown)
                        .on_double_click(msg(Event::Zoom(i)))
                        .into();
                }
                // Ad and Kod of the one selected point: a click edits them, as a selected name is renamed in a
                // file list (docs/adr/1540); any edited cell takes a double click.
                let alone = matches!(target, Target::Point(s)
                    if selection.len() == 1 && selection.contains(s));
                let survey_cell = map
                    && !draft_row
                    && matches!(
                        col,
                        Some(EditColumn::Name | EditColumn::Code | EditColumn::Z)
                    );
                // Every editable cell takes its click or double click over its whole row height and column width
                // (GIS-062): an empty elevation's middle or the space beside a short code is the cell too.
                let shown = if col.is_some() {
                    container(shown)
                        .width(Fill)
                        .height(kentos_ui::widget::table::row_height())
                        .align_y(Center)
                        .align_x(if numeric {
                            iced::alignment::Horizontal::Right
                        } else {
                            iced::alignment::Horizontal::Left
                        })
                        .into()
                } else {
                    shown
                };
                match col {
                    Some(col)
                        if survey_cell
                            || (alone && matches!(col, EditColumn::Name | EditColumn::Code)) =>
                    {
                        mouse_area(shown).on_press(msg(Event::Edit(i, j))).into()
                    }
                    Some(_) => mouse_area(shown)
                        .on_double_click(msg(Event::Edit(i, j)))
                        .into(),
                    None => shown,
                }
            };
        let table = Table::new(columns)
            .grid()
            .virtualized(count, move |i| {
                let Some(&slot) = shown.get(i) else {
                    // The draft after the points.
                    let d = draft.clone().unwrap_or_default();
                    let values = [
                        texts::DRAFT.to_owned(),
                        d.name,
                        d.east,
                        d.north,
                        d.z,
                        d.code,
                        draft_layer.clone(),
                    ];
                    return TableLine::new(
                        values
                            .into_iter()
                            .enumerate()
                            .map(|(j, v)| cell(i, j, v, Target::Draft)),
                    )
                    .selected(true)
                    .current(false);
                };
                let Some(Entity::Point(p)) = model.get(slot) else {
                    return TableLine::new([label::muted("").into()]);
                };
                let value = |col: EditColumn| match col {
                    EditColumn::East => format.coord(p.p.x),
                    EditColumn::North => format.coord(p.p.y),
                    EditColumn::Z => p.z.map(|z| format.length_bare(z)).unwrap_or_default(),
                    _ => cell_text(p, col, 1.0, map),
                };
                let values = [
                    // Under Çiftleri göster, Sıra is the group's number.
                    group_no.get(i).copied().unwrap_or(i + 1).to_string(),
                    value(EditColumn::Name),
                    value(EditColumn::East),
                    value(EditColumn::North),
                    value(EditColumn::Z),
                    value(EditColumn::Code),
                    layer_name(model, &p.base.layer_id),
                ];
                TableLine::new(
                    values
                        .into_iter()
                        .enumerate()
                        .map(|(j, v)| cell(i, j, v, Target::Point(slot))),
                )
                .selected(selection.contains(slot))
                // Every selected row alike, as the web shows them: no primary one.
                .current(false)
                .on_press(msg(Event::Press(i)))
                .menu({
                    let header = if selection.contains(slot) {
                        selected_header.clone()
                    } else {
                        row_header(p)
                    };
                    move |_| row_menu(i, header.clone(), send)
                })
            })
            .reveal(match editing {
                Some((Target::Draft, _)) => Some(rows.shown.len()),
                Some((Target::Point(s), _)) => rows.shown.iter().position(|&x| x == s),
                None => rows.first_selected,
            })
            .empty(if rows.points.is_empty() {
                texts::NONE
            } else {
                texts::NO_MATCH
            });
        let mut body = iced::widget::column![bar, kentos_ui::widget::horizontal_divider()];
        if panel.draft.is_some() {
            body = body.push(self.draft_target_line(&doc.model, draft_target));
        }
        body.push(table).width(Fill).height(Fill).into()
    }

    /// Above the table while a row is drafted (docs/adr/9320): the layer it is written to, chosen among those that
    /// take it, and what holds it back: no such layer (Nokta katmanı oluştur), a data layer closed for editing
    /// (Düzenlemeyi başlat).
    fn draft_target_line(
        &self,
        doc: &kentos_domain::Document,
        chosen: Option<super::target::Choice>,
    ) -> Element<'_, Message> {
        let choices = super::target::choices(doc);
        let mut line = row![label::muted(texts::DRAFT_LAYER)]
            .spacing(10)
            .align_y(Center);
        if choices.is_empty() {
            line = line
                .push(icon(Icon::Warning).size(14.0).tone(Tone::Warning))
                .push(label::body(texts::NO_POINT_LAYER))
                .push(one_line_button(
                    texts::CREATE_LAYER,
                    msg(Event::CreateLayer),
                ));
        } else {
            let names: Vec<Choice> = choices
                .iter()
                .map(|c| Choice::new(c.name.clone()))
                .collect();
            let ids: Vec<String> = choices.iter().map(|c| c.id.clone()).collect();
            let at = chosen
                .as_ref()
                .and_then(|c| ids.iter().position(|id| *id == c.id));
            let select = Select::new(names, at, move |i| {
                msg(Event::DraftLayer(ids.get(i).cloned().unwrap_or_default()))
            });
            line = line.push(container(select).width(Length::Fixed(200.0)));
            // The list names the layer; the words say what Enter does with it.
            line = match &chosen {
                Some(c) if c.closed => line
                    .push(icon(Icon::Warning).size(14.0).tone(Tone::Warning))
                    .push(label::body(texts::DRAFT_CLOSED))
                    .push(one_line_button(
                        texts::START_EDITING,
                        msg(Event::StartEditing),
                    )),
                Some(c) if c.data => line.push(label::muted(texts::DRAFT_TO_EDITS)),
                Some(_) => line.push(label::muted(texts::DRAFT_TO_LAYER)),
                None => line,
            };
        }
        container(line).padding([4, 10]).width(Fill).into()
    }
}

/// A secondary button whose words stay on one line in a narrow panel.
fn one_line_button(words: &'static str, on: Message) -> Element<'static, Message> {
    button(label::body(words).wrapping(iced::widget::text::Wrapping::None))
        .on_press(on)
        .padding(kentos_ui::theme::metrics::action())
        .style(style::button::secondary)
        .into()
}
