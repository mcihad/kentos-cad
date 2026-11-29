//! Tablo (docs/adr/0184 §3–§6): what the desktop's table windows and tool
//! read of a drawing. The rules are the
//! geometry core's (`ops::table`): a schedule's rows from objects, a file's
//! rows as cells, a new table's sizes; here the drawing's objects are given
//! to them in its order, and a table is made of their cells.

use std::collections::HashSet;

use kentos_commands::{TableSheet, TableSource};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::ops::table::{self as rules, Cells, ScheduleKind};

pub use kentos_native_application::table_make::{BLANK_COLUMN, Look, fit, new_table};
pub use kentos_native_application::table_schedule::{listed, schedule, units};

/// The objects at `slots`, in the drawing's order.
pub fn in_order(doc: &Document, slots: &[Slot]) -> Vec<Slot> {
    let wanted: HashSet<u32> = slots.iter().map(|s| s.0).collect();
    doc.entities()
        .map(|e| Slot(e.base().id))
        .filter(|s| wanted.contains(&s.0))
        .collect()
}

/// The source a schedule of `kind` keeps: the objects' persistent ids, in order.
pub fn source_of(doc: &Document, kind: ScheduleKind, slots: &[Slot]) -> TableSource {
    let objects = slots
        .iter()
        .filter_map(|s| doc.uid(*s))
        .map(|u| kentos_commands::EntityId(*u.as_bytes()))
        .collect();
    match kind {
        ScheduleKind::Coordinates => TableSource::Coordinates { objects },
        ScheduleKind::Areas => TableSource::Areas { objects },
        ScheduleKind::Attributes => TableSource::Attributes { objects },
    }
}

/// A blank table's cells: `rows` × `columns` empty ones.
pub fn blank_cells(rows: usize, columns: usize) -> Cells {
    Cells {
        cells: vec![vec![String::new(); columns]; rows],
        aligns: vec!["left".to_owned(); columns],
        fitted: 0,
        problem: None,
    }
}

/// What is said of a sheet with more rows than a table holds: the reader
/// stops past them, so the rule's count would be the reader's, not the
/// sheet's.
pub const SHEET_CUT: &str = "Sayfada 10.000'den çok satır var; bir tablo en çok 10.000 satırdır. Sayfayı bölün ya da fazla satırları silin.";

/// A file sheet's rows as cells (the empty rows and columns after the last
/// with words dropped); refused as [`SHEET_CUT`] when the reader stopped
/// past a table's rows (Tablo ekle, Tabloyu güncelle).
pub fn sheet_cells(sheet: &TableSheet, header: bool) -> Cells {
    let mut cells = rules::from_rows(sheet.rows.clone(), header);
    if cells.problem.is_some() && sheet.cut {
        cells.problem = Some(SHEET_CUT.to_owned());
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(n: usize, cut: bool) -> TableSheet {
        TableSheet {
            name: None,
            rows: vec![vec!["a".to_owned()]; n],
            cut,
        }
    }

    /// The reader stops one row past a table's: a sheet it cut is refused in
    /// the sheet's words, not by the reader's count.
    #[test]
    fn a_cut_sheet_is_refused_in_its_own_words() {
        assert_eq!(
            sheet_cells(&sheet(10_001, true), false).problem.as_deref(),
            Some(SHEET_CUT)
        );
        assert!(
            sheet_cells(&sheet(10_001, false), false)
                .problem
                .is_some_and(|p| p.contains("10001"))
        );
        let cells = sheet_cells(&sheet(3, true), true);
        assert_eq!(cells.problem, None);
        assert_eq!(cells.cells, vec![vec!["a".to_owned()]; 3]);
    }
}
