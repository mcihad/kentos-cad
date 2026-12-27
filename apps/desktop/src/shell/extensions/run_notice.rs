//! The notice saying a command of an extension runs, with its Durdur (docs/adr/8057 §136): for a run nothing else in
//! sight tells of. The panel it was started from tells of its own (its bar, its Durdur, its words), and so does
//! Asistan's chat; the same said twice, at every press, was in the way. A long one may outlive the user's look: when
//! the panel goes behind another tab or is closed the notice comes, and the run's end is said by one too; when the
//! panel is in front again it goes. A window the code opened waits for the user, so nothing is said to run behind it.

use kentos_ui::widget::toast::{Id, Toast};

use super::panels::OpenPanel;
use super::runner::{ExtRun, progress_words};
use super::{Event, msg};
use crate::app::{App, Panel};
use crate::works::By;

impl App {
    /// Whether the user sees, without a notice, that `run` goes and how it ends.
    pub(super) fn ext_run_in_sight(&self, run: &ExtRun) -> bool {
        if run.by == By::Assistant {
            return true;
        }
        let Some(origin) = &run.origin else {
            return false;
        };
        // What fills a panel by itself is not told at all (panel_document.rs).
        OpenPanel::is_follow(&origin.button)
            || self.docks.is_shown(Panel::Extension)
                && self
                    .extensions
                    .panel()
                    .is_some_and(|panel| panel.instance == origin.instance)
    }

    /// After every message, and as a run starts: a notice for each run out of sight, none for the others.
    pub(crate) fn ext_run_notices(&mut self) {
        let asks = self.extensions.dialog.as_ref().map(|d| d.ext.as_str());
        let turned: Vec<(String, bool)> = self
            .extensions
            .runners
            .iter()
            .filter_map(|(ext, runner)| {
                let run = runner.run.as_ref()?;
                let wanted = asks != Some(ext.as_str()) && !self.ext_run_in_sight(run);
                (wanted != run.notice.is_some()).then(|| (ext.clone(), wanted))
            })
            .collect();
        for (ext, wanted) in turned {
            let notice = if wanted {
                self.ext_run_notice(&ext)
            } else {
                None
            };
            if let Some(run) = self
                .extensions
                .runners
                .get_mut(&ext)
                .and_then(|r| r.run.as_mut())
                && let Some(old) = std::mem::replace(&mut run.notice, notice)
            {
                self.toasts.dismiss(old);
            }
        }
    }

    /// The notice of `ext`'s run as it stands now.
    fn ext_run_notice(&mut self, ext: &str) -> Option<Id> {
        let name = self.extension_name(ext);
        let run = self.extensions.runners.get(ext)?.run.as_ref()?;
        let mut notice = Toast::info(format!("{name}: “{}” çalışıyor", run.title))
            .body(if run.by == By::Agent {
                "Bağlı ajan başlattı; ayrı süreçte çalışıyor."
            } else {
                "Ayrı süreçte, kendi Python ortamında."
            })
            .action("Durdur", msg(Event::StopRun(ext.to_owned())))
            .sticky();
        if let Some(progress) = &run.progress {
            let (share, words) = progress_words(progress);
            notice.set_body(words);
            notice.set_progress(share);
        }
        Some(self.toasts.push(notice))
    }

    pub(super) fn dismiss_notice(&mut self, run: &ExtRun) {
        if let Some(id) = run.notice {
            self.toasts.dismiss(id);
        }
    }
}
