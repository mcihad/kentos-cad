//! A panel's rows as the form draws them (docs/adr/8057 §55): the drawn components next to each other with the same
//! `row` become one line of cells (`kentos_ui` `Form::cells`): side by side where each has room, one under another as
//! the form's other fields where not. A row of nothing but buttons is a line of buttons (`Form::beside`, §134): each its
//! own width. A hidden component leaves the others their line; a row ends at the first drawn component of another row
//! or of none, and before a tab's bar.

use kentos_ui::widget::Form;

use super::panels::OpenPanel;

impl OpenPanel {
    /// Component `at`'s row as written; none for a line of its own.
    pub(crate) fn row_at(&self, at: usize) -> Option<&str> {
        self.definition.rules.get(at).and_then(|r| r.row.as_deref())
    }
}

/// A row that ended, its lines to be gathered into one.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Ended {
    /// Where its cells begin among the form's lines, and where the last ended.
    bounds: Vec<usize>,
    /// It holds nothing but buttons.
    buttons: bool,
}

impl Ended {
    /// `form` with the row's lines as one.
    pub(super) fn gather<'a, Message: 'a>(&self, form: Form<'a, Message>) -> Form<'a, Message> {
        if self.buttons {
            form.beside(&self.bounds)
        } else {
            form.cells(&self.bounds)
        }
    }
}

/// The row being drawn: its name and what it holds so far.
#[derive(Debug, Default)]
pub(super) struct Rows {
    open: Option<(String, Ended)>,
}

impl Rows {
    /// A drawn component of `row` comes at the form's line `line`: the open row when it is not its member (the row
    /// ended), none when it goes on or none was open.
    pub(super) fn end_unless(&mut self, row: Option<&str>, line: usize) -> Option<Ended> {
        let goes_on = self
            .open
            .as_ref()
            .is_some_and(|(name, _)| Some(name.as_str()) == row);
        if goes_on {
            return None;
        }
        self.end(line)
    }

    /// The drawn component of `row`, a `button` or not, begins at line `line`: a row begun, or its next cell.
    pub(super) fn go_on(&mut self, row: Option<&str>, line: usize, button: bool) {
        match (&mut self.open, row) {
            (Some((_, open)), Some(_)) => {
                open.bounds.push(line);
                open.buttons &= button;
            }
            (None, Some(row)) => {
                let bounds = vec![line];
                let buttons = button;
                self.open = Some((row.to_owned(), Ended { bounds, buttons }));
            }
            _ => {}
        }
    }

    /// The form ended at line `line`, or a row did: the open row.
    pub(super) fn end(&mut self, line: usize) -> Option<Ended> {
        self.open.take().map(|(_, mut open)| {
            open.bounds.push(line);
            open
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Ended, Rows};

    /// Two cells of one row, then a line of its own, then a row of buttons that runs to the form's end: each row's bounds
    /// when it ends, its cells' first lines and its last line's end, and whether it holds only buttons.
    #[test]
    fn a_row_gathers_its_cells_until_another_line_comes() {
        let mut rows = Rows::default();
        assert_eq!(rows.end_unless(Some("Konum"), 0), None);
        rows.go_on(Some("Konum"), 0, true);
        assert_eq!(rows.end_unless(Some("Konum"), 1), None, "its second cell");
        rows.go_on(Some("Konum"), 1, false);
        assert_eq!(
            rows.end_unless(None, 3),
            Some(Ended {
                bounds: vec![0, 1, 3],
                buttons: false
            }),
            "the second cell had two lines (a field and its words)"
        );
        rows.go_on(None, 3, true);
        assert_eq!(rows.end_unless(Some("Düğmeler"), 4), None);
        rows.go_on(Some("Düğmeler"), 4, true);
        rows.go_on(Some("Düğmeler"), 5, true);
        assert_eq!(
            rows.end(6),
            Some(Ended {
                bounds: vec![4, 5, 6],
                buttons: true
            })
        );
        assert_eq!(rows.end(6), None, "nothing open");
    }
}
