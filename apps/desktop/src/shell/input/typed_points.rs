//! Words typed in the command line while a command runs, before the command reads them (docs/adr/9505 §2): the
//! standard short names of the one-shot snaps (END, MID …), FROM, TK, TT and M2P while a point is asked, and a
//! command run over the running one by `'` before its name (`'PAN`).

use iced::Task;
use kentos_interaction::SnapKind;
use kentos_interaction::point_calc::CalcKind;
use kentos_interaction::point_track::{PointTrack, STARTED};

use crate::app::{App, Message, fold};
use crate::catalog::catalog;
use crate::drawing_menus::{OnceSnap, once_label};

/// The one-shot snaps by their standard short names.
const SNAP_WORDS: [(&str, OnceSnap); 15] = [
    ("END", OnceSnap::Kind(SnapKind::Endpoint)),
    ("MID", OnceSnap::Kind(SnapKind::Midpoint)),
    ("CEN", OnceSnap::Kind(SnapKind::Center)),
    ("GCE", OnceSnap::Kind(SnapKind::Centroid)),
    ("GCEN", OnceSnap::Kind(SnapKind::Centroid)),
    ("NOD", OnceSnap::Kind(SnapKind::Node)),
    ("QUA", OnceSnap::Kind(SnapKind::Quadrant)),
    ("INT", OnceSnap::Kind(SnapKind::Intersection)),
    ("EXT", OnceSnap::Kind(SnapKind::Extension)),
    ("INS", OnceSnap::Kind(SnapKind::Insertion)),
    ("PER", OnceSnap::Kind(SnapKind::Perpendicular)),
    ("TAN", OnceSnap::Kind(SnapKind::Tangent)),
    ("NEA", OnceSnap::Kind(SnapKind::Nearest)),
    ("PAR", OnceSnap::Kind(SnapKind::Parallel)),
    ("NON", OnceSnap::Off),
];

/// The families of commands that leave a running command as it is: how the drawing is looked at and drawn on.
const OVER_FAMILIES: [&str; 3] = ["view.", "draft.", "help."];

/// Whether a command may run over the running one (`'` before its name).
fn runs_over(id: &str) -> bool {
    id.strip_prefix("tool.")
        .is_some_and(kentos_interaction::Session::is_transparent)
        || OVER_FAMILIES.iter().any(|family| id.starts_with(family))
}

impl App {
    /// A word the point step reads itself. None when it is none of them, or no point is asked.
    pub(super) fn typed_point_word(&mut self, text: &str) -> Option<Task<Message>> {
        let asked = self.session.asks_point() || self.session.grip_active();
        if !asked || self.session.takes_words() {
            return None;
        }
        // `_end` is the same word in every language's program.
        let word = text.strip_prefix('_').unwrap_or(text).to_ascii_uppercase();
        if let Some((_, once)) = SNAP_WORDS.iter().find(|(name, _)| *name == word) {
            self.set_snap_once(Some(*once));
            self.output(format!("Sonraki nokta: {}.", once_label(*once)));
            return Some(self.line_answered());
        }
        match word.as_str() {
            "FROM" | "FRO" => {
                self.with_tool(|s, cx| s.ask_reference(cx));
            }
            "TT" => {
                self.with_tool(|s, cx| s.ask_track_point(cx));
            }
            "M2P" | "MTP" if self.session.can_calc_point() => {
                let started = self.start_point_calc(CalcKind::Mid);
                return Some(Task::batch([started, self.line_answered()]));
            }
            "TK" | "TRACK" | "TRACKING" if self.session.can_calc_point() => {
                self.field = None;
                self.with_tool(|s, cx| {
                    s.nest(Box::new(PointTrack::default()), STARTED.to_owned(), cx);
                });
            }
            _ => return None,
        }
        Some(self.line_answered())
    }

    /// Typed text to the running command; whether it took it. A one-shot snap was for the point it gave.
    pub(super) fn give_text(&mut self, text: &str) -> bool {
        let before = self.session.last_point();
        let taken = self.with_tool(|s, cx| s.input(text, cx)) == Some(true);
        if taken && self.session.last_point() != before {
            self.snap_once = None;
        }
        taken
    }

    /// `'name`: the command run over the running one, which goes on where it was; refused for one that would end it.
    pub(super) fn run_over(&mut self, name: &str) -> Task<Message> {
        let name = name.trim();
        let Some(id) = self.command_named_in_full(name) else {
            self.warn(format!("“{name}” adında bir komut yok."));
            return self.line_answered();
        };
        if !runs_over(id) {
            let title = catalog().get(id).map_or(id, |c| c.title);
            self.warn(format!(
                "{title} çalışan komutun üstünde çalışmaz. Önce komutu bitirin (Enter) ya da bırakın (Esc)."
            ));
            return self.line_answered();
        }
        self.remember(&format!("'{name}"));
        let task = self.run(id);
        Task::batch([task, self.line_answered()])
    }

    /// The command a whole typed name starts, as [`Self::run_typed`] reads it.
    fn command_named_in_full(&self, text: &str) -> Option<&'static str> {
        if fold(text).is_empty() {
            return None;
        }
        crate::keymap::active()
            .command_named(text)
            .or_else(|| {
                crate::alias_profile::classic()
                    .find(text)
                    .map(|n| n.command)
            })
            .or_else(|| match crate::typed_names::named(text, self.sheet_tab) {
                crate::typed_names::Named::One(command, false) => Some(command.id),
                _ => None,
            })
    }

    /// The command `text` names in full that may take the running one's place: any while the tool has written an object
    /// and waits for the next one's first point ([`kentos_interaction::Session::between_objects`]); Seç always, for it
    /// only leaves the running command.
    pub(super) fn named_in_place(&self, text: &str) -> Option<&'static str> {
        let id = self.command_named_in_full(text)?;
        let revision = self.document.as_ref()?.model.revision();
        (id == "tool.select" || self.session.between_objects(revision)).then_some(id)
    }

    /// What is said when a running command is given another command's name, which does not start it; none when
    /// `text` names none.
    pub(super) fn named_while_running(&self, text: &str) -> Option<String> {
        // A letter or two is a mistyped option, not a command.
        if text.chars().count() < 3 {
            return None;
        }
        let command = catalog().get(self.command_named_in_full(text)?)?;
        let running = self.session.prompt().title().unwrap_or_default();
        Some(if runs_over(command.id) {
            format!(
                "{running} sürüyor. {} komutunu onun üstünde çalıştırmak için başına ' koyun: '{text}",
                command.title
            )
        } else {
            format!(
                "{running} sürüyor. {} için önce komutu bitirin (Enter) ya da bırakın (Esc).",
                command.title
            )
        })
    }
}

#[cfg(test)]
#[path = "typed_points_tests.rs"]
mod tests;
