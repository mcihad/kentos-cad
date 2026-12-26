//! A typed table in a window: the row number, the columns' cells, a delete
//! button per row and “Satır ekle” under it. Enter goes down a column and
//! adds a row at the end; several lines or cells pasted from a spreadsheet
//! fill from the cell down and right, adding rows as needed. A sheet in a
//! framed box, the head fixed above its rows, which scroll past a height.
//! Blok öznitelikleri (block_attributes.rs) uses it: its [`Owner`] names the
//! cells and the messages, and its rows have a button of their own (Sahneden
//! seç).

use iced::widget::tooltip::Position;
use iced::widget::{Column, Row, button, column, container, row, scrollable};
use iced::{Center, Element, Fill, Length, Right, Task};
use kentos_interaction::{is_white, trim_white};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::horizontal_divider;
use kentos_ui::widget::{Tip, tip};

use crate::app::Message;
use crate::numbers::read_number;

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
}

/// A column: its heading, the unit after it, whether its values are numbers.
#[derive(Clone, Copy, Debug)]
pub struct Col {
    pub label: &'static str,
    pub unit: Option<&'static str>,
    pub numeric: bool,
}

/// What a table's rows are and what may be done to them.
pub trait Table {
    fn columns(&self) -> usize;
    fn rows(&self) -> usize;
    fn get(&self, row: usize, col: usize) -> &str;
    fn set(&mut self, row: usize, col: usize, text: String);
    /// A new row after the table's row `row`.
    fn insert_after(&mut self, row: usize);
    /// Whether an empty table takes a first row from “Satır ekle”.
    fn can_insert_first(&self) -> bool {
        false
    }
    /// The first row of an empty table.
    fn insert_first(&mut self) {}
    fn can_remove(&self, row: usize) -> bool;
    fn remove(&mut self, row: usize);
}

/// Enter in a cell: the next row, or a new one after the last.
pub fn submit(table: &mut dyn Table, owner: impl Owner, row: usize, col: usize) -> Task<Message> {
    if row + 1 >= table.rows() {
        table.insert_after(row);
    }
    iced::widget::operation::focus(owner.cell_id(row + 1, col))
}

/// ↑ or ↓ in the cell `from`: ↓ is Enter (the next row, or a new one); ↑ goes
/// to the row above. Nothing when `from` is none of the table's cells.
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
    match row.checked_sub(1) {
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

/// “Satır ekle”: a row after the last one, and the keyboard to its first
/// cell. An empty table that takes rows gets its first one.
pub fn add(table: &mut dyn Table, owner: impl Owner) -> Task<Message> {
    let rows = table.rows();
    if rows > 0 {
        table.insert_after(rows - 1);
    } else if table.can_insert_first() {
        table.insert_first();
    } else {
        return Task::none();
    }
    iced::widget::operation::focus(owner.cell_id(rows, 0))
}

/// A pasted line's cells: split at `/\t|;|\s{2,}|\s(?=[-+\d.])/`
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
/// down and right, adding rows; the row the paste ended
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
            if at + 1 >= table.rows() {
                table.insert_after(at);
            }
            at += 1;
        }
        for (j, value) in cells(line).into_iter().enumerate() {
            let c = col + j;
            if c < table.columns() {
                table.set(at, c, value);
            }
        }
    }
    Some(at)
}

/// The row number's and the delete button's columns.
const NO: f32 = 34.0;
const ACT: f32 = 30.0;
/// Where the rows start to scroll.
const HEIGHT: f32 = 280.0;

/// The table with `actions` buttons of each row's own before its delete
/// button.
pub fn view_with<'a>(
    owner: impl Owner + 'a,
    columns: &'a [Col],
    table: &'a dyn Table,
    placeholder: impl Fn(usize, usize) -> String,
    actions: usize,
    row_actions: impl Fn(usize) -> Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let act = ACT * (actions + 1) as f32;
    let number = |n: String| -> Element<'a, Message> {
        container(label::caption(n))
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
    for c in columns {
        // The unit set off by the row's own gap: a leading space in its text is lost at some widths.
        let mut words = Row::new()
            .spacing(4)
            .align_y(Center)
            .push(kentos_ui::widget::table::title(c.label));
        if let Some(unit) = c.unit {
            words = words.push(label::caption(format!("({unit})")));
        }
        // Left, over numbers too.
        head = head.push(kentos_ui::widget::vertical_divider()).push(
            container(words)
                .width(Fill)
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
        let mut line = Row::new()
            .push(number(format!("{}", r + 1)))
            .height(Length::Fixed(kentos_ui::theme::metrics::row()))
            .align_y(Center);
        for (c, col) in columns.iter().enumerate() {
            let value = table.get(r, c);
            line = line
                .push(kentos_ui::widget::vertical_divider())
                .push(container(cell(owner, r, c, col, value, placeholder(r, c))).width(Fill));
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
    let can_add = table.rows() > 0 || table.can_insert_first();
    let add = button(
        row![icon(Icon::Plus).size(14.0), label::body(owner.add_label())]
            .spacing(6)
            .align_y(Center),
    )
    .on_press_maybe(can_add.then(|| owner.add_row()))
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary);
    column![sheet, add].spacing(6).into()
}

/// A cell that is typed in: borderless in the sheet, the accent edge while
/// typed in, a red one while its number cannot be read.
fn cell<'a>(
    owner: impl Owner + 'a,
    r: usize,
    c: usize,
    col: &Col,
    value: &'a str,
    placeholder: String,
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
        .style(style::field::bare_input);
    // Numbers in the figures' face; a hint in the words' face.
    let input: Element<'a, Message> = if col.numeric && !value.is_empty() {
        input.font(typography::mono()).align_x(Right).into()
    } else if col.numeric {
        input.font(typography::ui()).align_x(Right).into()
    } else {
        input.font(typography::ui()).into()
    };
    kentos_ui::widget::Cell::new(input).invalid(bad).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A table of two columns.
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

    /// Two windows' tables, told apart by their cells' ids.
    #[derive(Clone, Copy)]
    struct Of(&'static str);

    impl Owner for Of {
        fn cell_id(self, row: usize, col: usize) -> iced::widget::Id {
            iced::widget::Id::from(format!("{}-{row}-{col}", self.0))
        }
        fn cell(self, _row: usize, _col: usize, _text: String) -> Message {
            Message::DialogClosed
        }
        fn paste(self, _row: usize, _col: usize, _text: String) -> Message {
            Message::DialogClosed
        }
        fn submit(self, _row: usize, _col: usize) -> Message {
            Message::DialogClosed
        }
        fn remove_row(self, _row: usize) -> Message {
            Message::DialogClosed
        }
        fn add_row(self) -> Message {
            Message::DialogClosed
        }
    }

    /// ↑ ↓ find the focused cell by its field.
    #[test]
    fn the_arrows_find_the_cell() {
        let sheet = Sheet(vec![Default::default(); 3]);
        let id = Of("a").cell_id(2, 1);
        assert_eq!(cell_of(&sheet, Of("a"), &id), Some((2, 1)));
        assert_eq!(cell_of(&sheet, Of("b"), &id), None, "another window's");
    }

    #[test]
    fn a_pasted_line_splits_at_tabs_semicolons_and_spaces() {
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
    fn a_pasted_block_fills_down_and_right() {
        let mut sheet = Sheet(vec![Default::default(); 2]);
        // Into the second column of the first row.
        assert_eq!(paste(&mut sheet, 0, 1, "1\r\n2\n\n3\n"), Some(2));
        assert_eq!(
            sheet.0.iter().map(|r| r[1].as_str()).collect::<Vec<_>>(),
            ["1", "2", "3"]
        );
        // Two cells a line from the first column.
        let mut sheet = Sheet(vec![Default::default(); 1]);
        paste(&mut sheet, 0, 0, "A\t1\nB\t2");
        assert_eq!(sheet.0[0], ["A".to_owned(), "1".to_owned()]);
        assert_eq!(sheet.0[1], ["B".to_owned(), "2".to_owned()]);
        // A single value stays as the field pasted it.
        assert_eq!(paste(&mut sheet, 1, 1, " 7 "), None);
        assert_eq!(sheet.0[1][1], "2");
    }
}
