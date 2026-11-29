//! A Hesap window's measurements table (the web's `Grid`, `ui/calc/common.ts`,
//! docs/adr/0070, 0071): the row number, the columns' cells (some fixed, as
//! a known station's name), a delete button per row and “Satır ekle” under
//! it. Enter goes down a column and adds a row at the end; several lines or
//! cells pasted from a spreadsheet fill from the cell down and right, adding
//! rows as needed. It looks as the web's does: a sheet in a framed box, the
//! head fixed above its rows, which scroll past a height. Blok öznitelikleri
//! (block_attributes.rs) uses it too: its [`Owner`] names the cells and the
//! messages, and its rows have a button of their own (Sahneden seç).
//! Vektör oturtma (fit/) has a check box column (Kullan) and marks its
//! rows: a pair left out reads faded, the worst residual in the warning
//! colour (the web's `check` and `mark`).

use iced::widget::tooltip::Position;
use iced::widget::{Column, Row, button, column, container, row, scrollable, text};
use iced::{Center, Element, Fill, Length, Right, Task, Theme};
use kentos_interaction::{is_white, trim_white};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::horizontal_divider;
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::widget::{Tip, tip};

use super::read::read_number;
use super::{Event, Window, event};
use crate::app::Message;

/// Whose table it is: its cells' fields and the messages its controls send.
pub trait Owner: Copy {
    fn cell_id(self, row: usize, col: usize) -> iced::widget::Id;
    fn cell(self, row: usize, col: usize, text: String) -> Message;
    fn paste(self, row: usize, col: usize, text: String) -> Message;
    fn submit(self, row: usize, col: usize) -> Message;
    fn remove_row(self, row: usize) -> Message;
    fn add_row(self) -> Message;
    /// The add button's words.
    fn add_label(self) -> &'static str {
        "Satır ekle"
    }
    /// Whether the table has an add button: not when its rows come from
    /// elsewhere (Kenar eşleme's links; the web's `addLabel: null`).
    fn adds(self) -> bool {
        true
    }
}

/// A Hesap window's table.
impl Owner for Window {
    fn cell_id(self, row: usize, col: usize) -> iced::widget::Id {
        iced::widget::Id::from(format!("calc-{self:?}-{row}-{col}"))
    }
    fn cell(self, row: usize, col: usize, text: String) -> Message {
        event(Event::Cell(row, col, text))
    }
    fn paste(self, row: usize, col: usize, text: String) -> Message {
        event(Event::Paste(row, col, text))
    }
    fn submit(self, row: usize, col: usize) -> Message {
        event(Event::Submit(row, col))
    }
    fn remove_row(self, row: usize) -> Message {
        event(Event::RemoveRow(row))
    }
    fn add_row(self) -> Message {
        event(Event::AddRow)
    }
    /// Vektör oturtma's rows are pairs (the web's `addLabel`).
    fn add_label(self) -> &'static str {
        match self {
            Window::Fit => "Çift ekle",
            Window::RasterFit => "Nokta ekle",
            _ => "Satır ekle",
        }
    }
    /// Kenar eşleme's links and Karne editörü's observations come from elsewhere.
    fn adds(self) -> bool {
        !matches!(self, Window::Edgematch | Window::FieldBook)
    }
}

/// A column: its heading, the unit after it, whether its values are numbers.
#[derive(Clone, Copy, Debug)]
pub struct Col {
    pub label: &'static str,
    pub unit: Option<&'static str>,
    pub numeric: bool,
}

/// How a row reads (the web's `data-mark`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// Left out (a pair not used): the row reads faded.
    Off,
    /// The worst residual of the pairs used: its fixed cells in the warning colour.
    Worst,
}

/// What a table's rows are and what may be done to them (the web's `GridModel`).
pub trait Table {
    fn columns(&self) -> usize;
    fn rows(&self) -> usize;
    fn get(&self, row: usize, col: usize) -> &str;
    fn set(&mut self, row: usize, col: usize, text: String);
    /// A cell that cannot be typed in (a known station's name, a leg after the last point).
    fn readonly(&self, _row: usize, _col: usize) -> bool {
        false
    }
    /// A column's share of the width among the typed and computed ones (a coordinate's eleven figures want more than
    /// a residual's); 1 each by default.
    fn portion(&self, _col: usize) -> u16 {
        1
    }
    /// A check box column (the web's `GridColumn.check`): on unless the
    /// cell holds "0"; a click writes "1" or "0". Nothing is pasted into it.
    fn check(&self, _col: usize) -> bool {
        false
    }
    /// How a row reads (the web's `GridModel.mark`).
    fn mark(&self, _row: usize) -> Option<Mark> {
        None
    }
    /// Whether a new row may follow this one.
    fn can_insert_after(&self, _row: usize) -> bool {
        true
    }
    /// A new row after the table's row `row`.
    fn insert_after(&mut self, row: usize);
    /// Whether an empty table takes a first row from “Satır ekle” (the
    /// Hesap tables always keep one; the web's add inserts after row −1).
    fn can_insert_first(&self) -> bool {
        false
    }
    /// The first row of an empty table.
    fn insert_first(&mut self) {}
    fn can_remove(&self, row: usize) -> bool;
    fn remove(&mut self, row: usize);
}

/// A cell's field, for moving the keyboard to it.
pub fn cell_id(owner: impl Owner, row: usize, col: usize) -> iced::widget::Id {
    owner.cell_id(row, col)
}

/// Enter in a cell: the next row with this column open, or a new row after
/// this one (the web's `key`).
pub fn submit(table: &mut dyn Table, owner: impl Owner, row: usize, col: usize) -> Task<Message> {
    if let Some(next) = (row + 1..table.rows()).find(|&next| !table.readonly(next, col)) {
        return iced::widget::operation::focus(owner.cell_id(next, col));
    }
    if !table.can_insert_after(row) {
        return Task::none();
    }
    table.insert_after(row);
    iced::widget::operation::focus(owner.cell_id(row + 1, col))
}

/// ↑ or ↓ in the cell `from` (the web's `key`): ↓ is Enter (the next row
/// with this column open, or a new row); ↑ goes to the nearest row above
/// with this column open. A fixed cell takes no keyboard, so it is passed
/// over (the web focuses its read-only field). Nothing when `from` is none of
/// the table's cells.
pub fn arrow(
    table: &mut dyn Table,
    owner: impl Owner,
    from: &iced::widget::Id,
    up: bool,
) -> Task<Message> {
    let Some((row, col)) = cell_of(table, owner, from) else {
        return Task::none();
    };
    if !up {
        return submit(table, owner, row, col);
    }
    match above(table, row, col) {
        Some(r) => iced::widget::operation::focus(owner.cell_id(r, col)),
        None => Task::none(),
    }
}

/// The table's cell whose field is `id`.
fn cell_of(table: &dyn Table, owner: impl Owner, id: &iced::widget::Id) -> Option<(usize, usize)> {
    (0..table.rows())
        .flat_map(|r| (0..table.columns()).map(move |c| (r, c)))
        .find(|&(r, c)| owner.cell_id(r, c) == *id)
}

/// The nearest row above `row` whose column `col` is typed in.
fn above(table: &dyn Table, row: usize, col: usize) -> Option<usize> {
    (0..row).rev().find(|&r| !table.readonly(r, col))
}

/// “Satır ekle”: a row after the last one that may take one (the web's
/// `add`), and the keyboard to its first open cell. An empty table that
/// takes rows gets its first one.
pub fn add(table: &mut dyn Table, owner: impl Owner) -> Task<Message> {
    let after = (0..table.rows()).rev().find(|&r| table.can_insert_after(r));
    let row = match after {
        Some(after) => {
            table.insert_after(after);
            after + 1
        }
        None if table.rows() == 0 && table.can_insert_first() => {
            table.insert_first();
            0
        }
        None => return Task::none(),
    };
    let col = (0..table.columns())
        .find(|&c| !table.readonly(row, c) && !table.check(c))
        .unwrap_or(0);
    iced::widget::operation::focus(owner.cell_id(row, col))
}

/// A pasted line's cells: the web's `/\t|;|\s{2,}|\s(?=[-+\d.])/` split
/// (a tab, a semicolon, two white spaces or more, or one before a number),
/// each cell trimmed.
pub fn cells(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let spaces = chars[i..].iter().take_while(|&&c| is_white(c)).count();
        let split = if c == '\t' || c == ';' {
            1
        } else if spaces >= 2 {
            spaces
        } else if spaces == 1
            && chars
                .get(i + 1)
                .is_some_and(|n| n.is_ascii_digit() || matches!(n, '-' | '+' | '.'))
        {
            1
        } else {
            0
        };
        if split > 0 {
            out.push(trim_white(&cell).to_owned());
            cell.clear();
            i += split;
        } else {
            cell.push(c);
            i += 1;
        }
    }
    out.push(trim_white(&cell).to_owned());
    out
}

/// Several lines or cells pasted into the cell (`row`, `col`) fill from it
/// down and right, adding rows (the web's `paste`); the row the paste ended
/// in. None for a single value: it stays as the field pasted it.
pub fn paste(table: &mut dyn Table, row: usize, col: usize, raw: &str) -> Option<usize> {
    if !trim_white(raw).contains(['\t', ';', '\n']) {
        return None;
    }
    let text = raw.replace('\r', "");
    let lines = text.split('\n').filter(|l| !trim_white(l).is_empty());
    let mut at = row;
    for (i, line) in lines.enumerate() {
        if i > 0 {
            if at + 1 >= table.rows() || table.readonly(at + 1, col) {
                if !table.can_insert_after(at) {
                    break;
                }
                table.insert_after(at);
            }
            at += 1;
        }
        for (j, value) in cells(line).into_iter().enumerate() {
            let c = col + j;
            if c < table.columns() && !table.readonly(at, c) && !table.check(c) {
                table.set(at, c, value);
            }
        }
    }
    Some(at)
}

/// The row number's and the delete button's columns.
const NO: f32 = 34.0;
const ACT: f32 = 30.0;
/// A check box column's width: its heading's (the web's `width: 1%`).
const CHECK: f32 = 60.0;
/// A row left out (the web's `opacity: .55`).
const FADED: f32 = 0.55;
/// Where the rows start to scroll (the web's 280 px box).
const HEIGHT: f32 = 280.0;

/// The table as the web draws it; `placeholder` gives a cell's hint.
pub fn view<'a>(
    window: Window,
    columns: &'a [Col],
    table: &'a dyn Table,
    placeholder: impl Fn(usize, usize) -> String,
) -> Element<'a, Message> {
    view_with(window, columns, table, placeholder, 0, |_| Vec::new())
}

/// The table with `actions` buttons of each row's own before its delete
/// button (the web's `GridModel.actions`).
pub fn view_with<'a>(
    owner: impl Owner + 'a,
    columns: &'a [Col],
    table: &'a dyn Table,
    placeholder: impl Fn(usize, usize) -> String,
    actions: usize,
    row_actions: impl Fn(usize) -> Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let act = ACT * (actions + 1) as f32;
    let check_width = Length::Fixed(typography::scaled(CHECK));
    let number = |n: String, off: bool| -> Element<'a, Message> {
        let words = label::caption(n);
        let words = if off {
            words.style(faded(style::text::muted))
        } else {
            words
        };
        container(words)
            .width(Length::Fixed(NO))
            .padding([0, 8])
            .align_x(Right)
            .into()
    };
    let mut head = Row::new().push(
        container(kentos_ui::widget::table::title("#"))
            .width(Length::Fixed(NO))
            .height(Fill)
            .padding([0, 8])
            .align_x(Right)
            .align_y(Center),
    );
    for (i, c) in columns.iter().enumerate() {
        // The unit set off by the row's own gap: a leading space in its text is lost at some widths.
        let mut words = Row::new()
            .spacing(4)
            .align_y(Center)
            .push(kentos_ui::widget::table::title(c.label));
        if let Some(unit) = c.unit {
            words = words.push(label::caption(format!("({unit})")));
        }
        // Left, over numbers too, as the web's heads are.
        let width = if table.check(i) {
            check_width
        } else {
            Length::FillPortion(table.portion(i))
        };
        head = head.push(kentos_ui::widget::vertical_divider()).push(
            container(words)
                .width(width)
                .height(Fill)
                .padding([0, 8])
                .align_y(Center),
        );
    }
    head = head
        .push(kentos_ui::widget::vertical_divider())
        .push(container(label::caption("")).width(Length::Fixed(act)));
    let mut body = Column::new();
    for r in 0..table.rows() {
        if r > 0 {
            body = body.push(horizontal_divider());
        }
        let mark = table.mark(r);
        let off = mark == Some(Mark::Off);
        let mut line = Row::new()
            .push(number(format!("{}", r + 1), off))
            .height(Length::Fixed(kentos_ui::theme::metrics::row()))
            .align_y(Center);
        for (c, col) in columns.iter().enumerate() {
            let value = table.get(r, c);
            let share = Length::FillPortion(table.portion(c));
            line = line.push(kentos_ui::widget::vertical_divider());
            line = line.push(if table.check(c) {
                check(owner, r, c, value, check_width)
            } else if table.readonly(r, c) {
                container(fixed(value, col.numeric, mark))
                    .width(share)
                    .into()
            } else {
                container(cell(owner, r, c, col, value, placeholder(r, c), off))
                    .width(share)
                    .into()
            });
        }
        let remove: Element<'a, Message> = if table.can_remove(r) {
            tip(
                button(icon(Icon::Close).size(12.0))
                    .on_press(owner.remove_row(r))
                    .padding(kentos_ui::theme::metrics::icon(12.0))
                    .style(style::button::ghost),
                Tip::new("Satırı sil"),
                Position::Left,
            )
        } else {
            iced::widget::space().into()
        };
        let mut buttons = Row::new().align_y(Center);
        for b in row_actions(r) {
            buttons = buttons.push(container(b).width(Length::Fixed(ACT)).align_x(Center));
        }
        buttons = buttons.push(container(remove).width(Length::Fixed(ACT)).align_x(Center));
        body = body.push(
            line.push(kentos_ui::widget::vertical_divider())
                .push(container(buttons).width(Length::Fixed(act))),
        );
    }
    let sheet = container(
        column![
            kentos_ui::widget::table::band(head),
            container(
                scrollable(body)
                    .direction(style::field::body_scrollbar())
                    .height(Length::Shrink)
            )
            .max_height(typography::scaled(HEIGHT)),
        ]
        .width(Fill),
    )
    .width(Fill)
    .padding(1)
    .style(style::container::bordered);
    let can_add = (0..table.rows()).any(|r| table.can_insert_after(r))
        || (table.rows() == 0 && table.can_insert_first());
    let add = button(
        row![icon(Icon::Plus).size(14.0), label::body(owner.add_label())]
            .spacing(6)
            .align_y(Center),
    )
    .on_press_maybe(can_add.then(|| owner.add_row()))
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary);
    if !owner.adds() {
        return sheet.into();
    }
    column![sheet, add].spacing(6).into()
}

/// A cell that is typed in: borderless in the sheet, the accent edge while
/// typed in, a red one while its number cannot be read; faded in a row
/// left out.
fn cell<'a>(
    owner: impl Owner + 'a,
    r: usize,
    c: usize,
    col: &Col,
    value: &'a str,
    placeholder: String,
    off: bool,
) -> Element<'a, Message> {
    let bad = col.numeric && read_number(value).is_some_and(f64::is_nan);
    let input = kentos_ui::widget::bare_field(&placeholder, value)
        .id(owner.cell_id(r, c))
        .on_input(move |t| owner.cell(r, c, t))
        .on_paste(move |t| owner.paste(r, c, t))
        .on_submit(owner.submit(r, c))
        .padding(kentos_ui::theme::metrics::padding(
            kentos_ui::theme::metrics::row(),
            8.0,
        ))
        .width(Fill)
        .style(move |theme: &Theme, status| {
            let mut s = style::field::bare_input(theme, status);
            if off {
                s.value = s.value.scale_alpha(FADED);
                s.placeholder = s.placeholder.scale_alpha(FADED);
            }
            s
        });
    // Numbers in the figures' face; a hint in the words' face, as the web's.
    let input: Element<'a, Message> = if col.numeric && !value.is_empty() {
        input.font(typography::mono()).align_x(Right).into()
    } else if col.numeric {
        input.font(typography::ui()).align_x(Right).into()
    } else {
        input.font(typography::ui()).into()
    };
    kentos_ui::widget::Cell::new(input).invalid(bad).into()
}

/// A fixed cell: a known station's name, a dash where nothing is measured,
/// a computed number (a residual) in the figures' face; in the warning
/// colour in the worst row, faded in a row left out.
fn fixed<'a>(value: &str, numeric: bool, mark: Option<Mark>) -> Element<'a, Message> {
    let shown = if value.is_empty() { "—" } else { value };
    let words = label::body(shown.to_owned()).font(if numeric && !value.is_empty() {
        typography::mono()
    } else {
        typography::ui_strong()
    });
    let words = match mark {
        Some(Mark::Worst) => words.style(|theme: &Theme| text::Style {
            color: Some(Tokens::of(theme).warning),
        }),
        Some(Mark::Off) => words.style(faded(style::text::muted)),
        None => words.style(style::text::muted),
    };
    let boxed = container(words).width(Fill).padding([0, 8]);
    if numeric {
        boxed.align_x(Right).into()
    } else {
        boxed.into()
    }
}

/// A check box cell (the web's `calc-grid__check`): on unless the cell
/// holds "0"; never faded, so a pair left out can be taken back.
fn check<'a>(
    owner: impl Owner + 'a,
    r: usize,
    c: usize,
    value: &str,
    width: Length,
) -> Element<'a, Message> {
    let on = value != "0";
    let state = if on { Check::Checked } else { Check::Unchecked };
    let flip = owner.cell(r, c, if on { "0" } else { "1" }.to_owned());
    container(check_box(state, Some(flip)))
        .width(width)
        .align_x(Center)
        .into()
}

/// A text style faded as a row left out reads.
fn faded(look: fn(&Theme) -> text::Style) -> impl Fn(&Theme) -> text::Style {
    move |theme| {
        let s = look(theme);
        text::Style {
            color: s.color.map(|c| c.scale_alpha(FADED)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of two columns, the first row's first cell fixed.
    struct Sheet(Vec<[String; 2]>);

    impl Table for Sheet {
        fn columns(&self) -> usize {
            2
        }
        fn rows(&self) -> usize {
            self.0.len()
        }
        fn get(&self, row: usize, col: usize) -> &str {
            &self.0[row][col]
        }
        fn set(&mut self, row: usize, col: usize, text: String) {
            self.0[row][col] = text;
        }
        fn readonly(&self, row: usize, col: usize) -> bool {
            row == 0 && col == 0
        }
        fn insert_after(&mut self, row: usize) {
            self.0.insert(row + 1, Default::default());
        }
        fn can_remove(&self, _row: usize) -> bool {
            self.0.len() > 1
        }
        fn remove(&mut self, row: usize) {
            self.0.remove(row);
        }
    }

    /// ↑ ↓ find the focused cell by its field; ↑ passes over a fixed cell.
    #[test]
    fn the_arrows_find_the_cell_and_the_row_above() {
        let sheet = Sheet(vec![Default::default(); 3]);
        let id = cell_id(Window::Polar, 2, 1);
        assert_eq!(cell_of(&sheet, Window::Polar, &id), Some((2, 1)));
        assert_eq!(
            cell_of(&sheet, Window::Traverse, &id),
            None,
            "another window's"
        );
        assert_eq!(above(&sheet, 2, 1), Some(1));
        assert_eq!(
            above(&sheet, 1, 0),
            None,
            "the first row's first cell is fixed"
        );
        assert_eq!(above(&sheet, 1, 1), Some(0));
    }

    #[test]
    fn a_pasted_line_splits_as_the_webs_does() {
        assert_eq!(cells("P1\tP2"), ["P1", "P2"]);
        assert_eq!(cells("P1;12,3"), ["P1", "12,3"]);
        assert_eq!(cells("P1   Q"), ["P1", "Q"]);
        assert_eq!(cells("Nokta 12.5 -3"), ["Nokta", "12.5", "-3"]);
        assert_eq!(cells("Köşe taşı"), ["Köşe taşı"]);
        // Two white spaces, a tab among them, are one separator.
        assert_eq!(cells("a \t\tb"), ["a", "b"]);
        assert_eq!(cells("  P1\tP2"), ["", "P1", "P2"]);
    }

    #[test]
    fn a_pasted_block_fills_down_and_right_past_fixed_cells() {
        let mut sheet = Sheet(vec![Default::default(); 2]);
        // Into the second column of the first row: the fixed cell is kept.
        assert_eq!(paste(&mut sheet, 0, 1, "1\r\n2\n\n3\n"), Some(2));
        assert_eq!(
            sheet.0.iter().map(|r| r[1].as_str()).collect::<Vec<_>>(),
            ["1", "2", "3"]
        );
        // Two cells a line from the first column: the fixed cell is skipped.
        let mut sheet = Sheet(vec![Default::default(); 1]);
        paste(&mut sheet, 0, 0, "A\t1\nB\t2");
        assert_eq!(sheet.0[0], [String::new(), "1".to_owned()]);
        assert_eq!(sheet.0[1], ["B".to_owned(), "2".to_owned()]);
        // A single value stays as the field pasted it.
        assert_eq!(paste(&mut sheet, 1, 1, " 7 "), None);
        assert_eq!(sheet.0[1][1], "2");
    }
}
