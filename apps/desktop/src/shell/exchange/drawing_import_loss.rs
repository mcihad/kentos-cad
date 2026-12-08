//! What the import window's read can take only approximately, and what holds its import (docs/adr/9405). The report's
//! items whose details say a geometry loss (docs/adr/0588), counted by what they are, stand beside the buttons, and the
//! primary button says Kabul et ve içe aktar: its press is the explicit acceptance, one click and in sight. A passive
//! button says beside it what holds it: an unapplied scale, a number that is not finite, no layer chosen, a coordinate
//! system that is not the project's.

use kentos_commands::ImportReport;
use kentos_formats::dxf::polyline_policy;

use super::super::words::Kind as Line;
use super::{State, grouped};
use crate::app::App;

/// The primary button when everything goes in as the file has it.
pub(super) const RUN: &str = "İçe aktar";
/// The primary button when the report says approximations: its press accepts them.
pub(super) const ACCEPT: &str = "Kabul et ve içe aktar";

/// What holds the window's import, the first of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Hold {
    /// The file is being read, or an import is going in.
    Busy,
    /// No read result: the read failed (the window says why) or none started.
    Unread,
    /// A scale reference typed and not applied.
    Pending,
    /// An object with a number that is not finite.
    Unusable,
    /// No layer chosen, nor a layout to take.
    Nothing,
    /// The coordinates are not in the project's system and are not moved there.
    System,
}

/// The read's approximations: the objects by what the file calls them, the most first, none when everything goes in as
/// the file has it.
pub(super) fn approximated(report: &ImportReport) -> Option<Vec<(String, u32)>> {
    let mut by: Vec<(String, u32)> = Vec::new();
    let lossy = report
        .notes
        .iter()
        .chain(&report.skipped)
        .filter(|i| polyline_policy::is_loss(i));
    for item in lossy {
        match by.iter_mut().find(|(what, _)| *what == item.what) {
            Some((_, n)) => *n += item.count,
            None => by.push((item.what.clone(), item.count)),
        }
    }
    by.sort_by_key(|&(_, n)| std::cmp::Reverse(n));
    (!by.is_empty()).then_some(by)
}

/// The line beside the buttons for the approximations `by`.
pub(super) fn approximated_text(by: &[(String, u32)]) -> String {
    let total: u32 = by.iter().map(|(_, n)| n).sum();
    let kinds = by
        .iter()
        .map(|(what, n)| format!("{what}: {}", grouped(f64::from(*n))))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{} nesne kayıpsız alınamıyor ({kinds}). Kabul ederseniz yaklaşık alınır; nedenleri raporda.",
        grouped(f64::from(total))
    )
}

impl App {
    /// What holds the window's import; none when it can go (with the approximations accepted, if there are some).
    pub(super) fn drawing_hold(&self, s: &State) -> Option<Hold> {
        if s.reading.is_some() || self.importing.is_some() {
            return Some(Hold::Busy);
        }
        if s.reference_pending {
            return Some(Hold::Pending);
        }
        let Some(r) = &s.result else {
            return Some(Hold::Unread);
        };
        if s.unusable.is_some() {
            return Some(Hold::Unusable);
        }
        let layouts_only = r.entities.is_empty() && !r.layouts.is_empty();
        if self.drawing_included(s).is_empty() && !layouts_only {
            return Some(Hold::Nothing);
        }
        if !(s.crs.matches(&self.project_system()) || self.drawing_moves(s)) {
            return Some(Hold::System);
        }
        None
    }

    /// The line beside the window's buttons: what holds the import, or what it takes only approximately; none while
    /// the file is read, when the read failed (the window says why) or when nothing needs saying.
    pub(super) fn drawing_footer(&self, s: &State) -> Option<(Line, String)> {
        match self.drawing_hold(s) {
            Some(Hold::Busy | Hold::Unread) => None,
            Some(Hold::Pending) => Some((
                Line::Info,
                "Yeni ölçü henüz uygulanmadı: Ölçüyü uygula'yı seçin ya da dosyanın birimini seçin.".to_owned(),
            )),
            Some(Hold::Unusable) => s.unusable.clone().map(|why| (Line::Error, why)),
            Some(Hold::Nothing) => Some((
                Line::Warn,
                "Alınacak nesne yok; en az bir katman seçin.".to_owned(),
            )),
            Some(Hold::System) => Some((
                Line::Warn,
                "Koordinatlar projenin sisteminde değil; ne yapılacağı “Bu koordinatlar hangi sistemde?” altında yazıyor."
                    .to_owned(),
            )),
            None => s
                .result
                .as_deref()
                .and_then(|r| approximated(&r.report))
                .map(|by| (Line::Warn, approximated_text(&by))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Event;
    use super::*;
    use crate::app::{Message, Picker};
    use crate::exchange::tests::{count, fixture, run, send};
    use crate::exchange::{Event as X, Window};
    use crate::files_testing::app_with_drawing;
    use crate::traces::Control;
    use kentos_commands::{ReportDetail, ReportItem, ReportSeverity};

    fn window(app: &App) -> &State {
        match &app.exchange {
            Some(Window::DrawingImport(s)) => s,
            _ => panic!("the import window"),
        }
    }

    /// A report with approximations does not hold the import: the primary button says Kabul et ve içe aktar and its
    /// press is the acceptance, the line beside the buttons says what is approximated. İçe aktar alone (a script's Run)
    /// takes nothing; the command's input says the acceptance, as a script's would.
    #[test]
    fn a_report_with_approximations_is_accepted_by_the_primary_button() {
        let mut app = app_with_drawing();
        app.picker = Picker::File(fixture("cad-io/ocs-0-width.dxf"));
        let before = count(&app);
        run(&mut app, "file.import.dxf");
        let s = window(&app);
        let (kind, words) = app.drawing_footer(s).expect("the line beside the buttons");
        assert_eq!(kind, Line::Warn);
        assert!(
            words.starts_with("1 nesne kayıpsız alınamıyor ("),
            "{words}"
        );
        assert!(
            app.drawing_can_import(s),
            "the approximation does not hold it"
        );
        assert!(
            s.trace_control(Control::Press(RUN), &app.project_system(), None)
                .is_err(),
            "the button says the acceptance"
        );
        assert!(
            s.trace_control(Control::Press(ACCEPT), &app.project_system(), None)
                .is_ok_and(|m| m.is_some())
        );
        send(&mut app, X::DrawingImport(Event::Run));
        assert_eq!(count(&app), before, "İçe aktar alone is not an acceptance");
        assert!(matches!(app.exchange, Some(Window::DrawingImport(_))));
        send(&mut app, X::DrawingImport(Event::AcceptAndRun));
        assert_eq!(count(&app), before + 1);
        assert!(app.exchange.is_none(), "the window closes");
        let doc = &app.document.as_ref().expect("open").model;
        let input = doc.journal().last().and_then(|j| j.input.clone());
        assert_eq!(
            input.map(|i| i["allowPolylineLoss"].clone()),
            Some(serde_json::json!(true))
        );
        let _ = app.update(Message::Run("edit.undo"));
        assert_eq!(count(&app), before);
    }

    /// A passive button says beside it what holds it: no layer chosen. A file with nothing approximated has the plain
    /// İçe aktar and nothing beside it.
    #[test]
    fn a_passive_button_says_what_holds_it() {
        let mut app = app_with_drawing();
        app.picker = Picker::File(fixture("entities.dxf"));
        run(&mut app, "file.import.dxf");
        let s = window(&app);
        assert_eq!(app.drawing_footer(s), None);
        assert!(
            s.trace_control(Control::Press(ACCEPT), &app.project_system(), None)
                .is_err(),
            "nothing to accept"
        );
        send(&mut app, X::DrawingImport(Event::ToggleAll));
        let s = window(&app);
        assert_eq!(app.drawing_hold(s), Some(Hold::Nothing));
        assert_eq!(
            app.drawing_footer(s),
            Some((
                Line::Warn,
                "Alınacak nesne yok; en az bir katman seçin.".to_owned()
            ))
        );
    }

    fn item(what: &str, count: u32, property: &str) -> ReportItem {
        ReportItem {
            severity: Some(ReportSeverity::Warning),
            details: vec![ReportDetail {
                property: property.to_owned(),
                ..ReportDetail::default()
            }],
            what: what.to_owned(),
            count,
            reason: "neden".to_owned(),
            lines: Vec::new(),
        }
    }

    #[test]
    fn the_approximations_are_counted_by_what_they_are_the_most_first() {
        let mut r = ImportReport {
            notes: vec![
                item(
                    "Genişlikli kapalı çoklu çizgi",
                    8,
                    "polyline.loss.area_width",
                ),
                item("Blok (INSERT)", 3, "polyline.loss.block_ocs"),
                item("TEXT", 12, "polyline.loss.block_ocs"),
                // Not a loss: a note of another kind is not counted.
                item("IMAGE", 1, "image.size"),
            ],
            skipped: vec![item("Blok (INSERT)", 2, "polyline.loss.block_ocs")],
            ..ImportReport::default()
        };
        let by = approximated(&r).expect("approximations");
        assert_eq!(
            by,
            [
                ("TEXT".to_owned(), 12),
                ("Genişlikli kapalı çoklu çizgi".to_owned(), 8),
                ("Blok (INSERT)".to_owned(), 5),
            ]
        );
        assert_eq!(
            approximated_text(&by),
            "25 nesne kayıpsız alınamıyor (TEXT: 12, Genişlikli kapalı çoklu çizgi: 8, Blok (INSERT): 5). Kabul ederseniz yaklaşık alınır; nedenleri raporda."
        );
        r.notes.clear();
        r.skipped.clear();
        assert_eq!(approximated(&r), None);
    }
}
