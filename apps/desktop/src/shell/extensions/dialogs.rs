//! An extension's dialog (docs/adr/8057 §29): its running code
//! asks the user (`ctx.dialog`, `ctx.confirm`), a KentOS window over the drawing with a panel's fields; the run waits
//! for the answer.
//!
//! - **A panel's fields, drawn by the same code** (panel_view.rs's `panel_form`): text, number, date, time, moment,
//!   choice, multiple choice, check, layer and field pickers, and words. No buttons, rows or commands of its own: the
//!   dialog answers the code that asked. Tamam gives the values by id, checked as a panel's (a wrong number is said by
//!   its label and the window stays); İptal, Esc and the window's ✕ give none.
//! - **Checked when asked:** its fields go through Kapı 1's panel check; a wrong one is the call's error, nothing shown
//!   (the extension's mistake, said to its code and its log, not put to the user).
//! - **One at a time, the run's own:** the run's Durdur and its end close it; the code is answered none and hears
//!   Durdur after. A run without a window to ask in (no drawing, another dialog open) is answered at once.
//! - **A wizard when asked** (`steps=True`, docs/adr/8057 §60): its fields' tabs are the steps of KentOS's wizard, in
//!   the order they first appear; İleri checks the step's fields (a wrong one is said under it and the step stays),
//!   Geri goes back unchecked, the last step's button is the dialog's own (`ok`) and checks them all. At least two
//!   steps; the fields without a tab are on every step.
//! - **Asked again** (`wrong`, docs/adr/8057 §137): what only the code can judge (a formula, a name already taken) it
//!   asks again, the field it found wrong marked with why, as the window marks one of its own.

use iced::widget::column;
use iced::{Element, Task};
use kentos_extensions::ui_panel;
use kentos_headless::HeadlessError;
use kentos_ui::label;
use kentos_ui::widget::Dialog as Frame;
use serde_json::{Value, json};

use super::panels::{OpenPanel, PanelEvent};
use super::{Event, msg};
use crate::app::{App, Message};
use crate::exchange::words;

/// What a dialog may hold: a panel's fields and words.
const FIELDS: [&str; 14] = [
    "text",
    "section",
    "divider",
    "filePicker",
    "textField",
    "numberField",
    "dateField",
    "timeField",
    "dateTimeField",
    "select",
    "multiSelect",
    "checkbox",
    "layerPicker",
    "fieldPicker",
];

/// An extension's dialog open over the window.
pub(crate) struct ExtDialog {
    pub(crate) ext: String,
    /// The call it answers (its id in the extension's process).
    pub(crate) call: Value,
    pub(crate) ok: String,
    pub(crate) cancel: String,
    /// Its fields and what the user wrote in them, as a panel's; a wizard's step is its tab.
    pub(crate) panel: OpenPanel,
}

fn refused(code: &'static str, message: impl Into<String>) -> HeadlessError {
    HeadlessError::new(code, message)
}

/// A button's words from the call, at most 40 characters; `default` when none is given.
fn words_of(params: &Value, key: &str, default: &str) -> String {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map_or_else(|| default.to_owned(), |w| w.chars().take(40).collect())
}

/// A dialog's fields (`params`: `title`, `body`, `ok`, `cancel`) checked as the window checks them: its panel and its
/// two buttons' words; or why not, the call's error. `granted` says whether the user gave the extension a capability
/// (a file picker's). The window's and a trial's (docs/adr/8057 §52) dialogs alike.
pub(crate) fn dialog_panel(
    ext: &str,
    params: &Value,
    granted: &dyn Fn(kentos_extensions::manifest::Capability) -> bool,
) -> Result<(OpenPanel, String, String), HeadlessError> {
    let title = params
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .ok_or_else(|| refused("invalid_input", "Pencerenin başlığı (title) gerekli."))?;
    let body = params
        .get("body")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            refused(
                "invalid_input",
                "Pencerenin alanları (body) bir liste olmalı.",
            )
        })?;
    for (i, c) in body.iter().enumerate() {
        let kind = c.get("type").and_then(Value::as_str).unwrap_or_default();
        if !FIELDS.contains(&kind) {
            return Err(refused(
                "invalid_input",
                format!(
                    "body[{i}]: “{kind}” pencerede olamaz; olanlar: {}.",
                    FIELDS.join(", ")
                ),
            ));
        }
        if c.get("onChange").is_some() {
            return Err(refused(
                "invalid_input",
                format!(
                    "body[{i}]: pencerenin alanı komut çalıştırmaz (onChange yok); değerler Tamam'la döner."
                ),
            ));
        }
    }
    // A file picker reads a file the user gives, a save picker writes one where the user chose: only for an
    // extension the user granted that (docs/adr/8057 §41, §44).
    let pickers = || body.iter().filter(|c| c["type"] == "filePicker");
    if pickers().any(|c| c["save"] != true)
        && !granted(kentos_extensions::manifest::Capability::FilesUserSelected)
    {
        return Err(refused(
            "invalid_input",
            "Pencerenin dosya seçicisi (filePicker) kullanıcının seçtiği dosyayı okur: eklenti \
             files.userSelected yeteneğini istemeli, kullanıcı da kurarken vermiş olmalı.",
        ));
    }
    if pickers().any(|c| c["save"] == true)
        && !granted(kentos_extensions::manifest::Capability::FilesUserSelectedWrite)
    {
        return Err(refused(
            "invalid_input",
            "Pencerenin kaydetme yeri (filePicker, save) kullanıcının seçtiği yere dosya yazar: eklenti \
             files.userSelectedWrite yeteneğini istemeli, kullanıcı da kurarken vermiş olmalı.",
        ));
    }
    // The fields as a panel's, through Kapı 1's check (its words, its places).
    let panel = json!({ "format": ui_panel::FORMAT, "schemaVersion": ui_panel::VERSION, "title": title,
                        "body": body });
    if let Some(problem) = ui_panel::check("dialog", &panel, &[]).into_iter().next() {
        let at = problem.at.as_deref().unwrap_or("");
        return Err(refused(
            "invalid_input",
            format!("{at}: {}", problem.message),
        ));
    }
    let definition = ui_panel::read(&panel)
        .ok_or_else(|| refused("invalid_input", "Pencerenin alanları okunamadı."))?;
    let mut panel = OpenPanel::new(ext, "dialog", definition);
    // A wizard: its tabs are its steps, two at least (docs/adr/8057 §60).
    if params.get("steps") == Some(&Value::Bool(true)) {
        if panel.tabs().len() < 2 {
            return Err(refused(
                "invalid_input",
                "steps=True bir sihirbaz ister: alanların en az iki sekmesi (tab) olmalı, her sekme bir adım.",
            ));
        }
        panel.steps = true;
    }
    if let Some(wrong) = params.get("wrong").filter(|w| !w.is_null()) {
        let part = |key: &str| {
            let words = wrong.get(key).and_then(Value::as_str).map(str::trim);
            words.filter(|w| !w.is_empty()).map(str::to_owned)
        };
        let (Some(id), Some(why)) = (part("id"), part("why")) else {
            return Err(refused(
                "invalid_input",
                "wrong: yanlış alanın kimliği (id) ve nedeni (why) gerekli.",
            ));
        };
        let its_own = |c: &ui_panel::Component| c.is_input() && c.id() == Some(id.as_str());
        if !panel.definition.body.iter().any(its_own) {
            return Err(refused(
                "invalid_input",
                format!("wrong: “{id}” pencerenin bir alanı değil."),
            ));
        }
        panel.mark_invalid(id, why);
    }
    Ok((
        panel,
        words_of(params, "ok", "Tamam"),
        words_of(params, "cancel", "İptal"),
    ))
}

impl App {
    /// `dialog` asked by `ext`'s running code (`params`: `title`, `body`, `ok`, `cancel`): opened, answered later; or
    /// why not now, the call's error.
    pub(crate) fn ext_dialog_open(
        &mut self,
        ext: &str,
        call: Value,
        params: &Value,
    ) -> Result<(), HeadlessError> {
        if self
            .extensions
            .runners
            .get(ext)
            .and_then(|r| r.run.as_ref())
            .is_none()
        {
            return Err(refused("busy", "Eklentinin çalışan bir işlevi yok."));
        }
        if self.extensions.dialog.is_some() {
            return Err(refused(
                "busy",
                "Bir eklenti penceresi zaten açık: kullanıcı onu yanıtlayınca sorun.",
            ));
        }
        let granted = |capability| {
            self.extensions
                .registry
                .as_ref()
                .and_then(|r| r.grant(ext))
                .is_some_and(|g| g.capabilities.contains(&capability))
        };
        let (panel, ok, cancel) = dialog_panel(ext, params, &granted)?;
        self.extensions.dialog = Some(ExtDialog {
            ext: ext.to_owned(),
            call,
            ok,
            cancel,
            panel,
        });
        Ok(())
    }

    /// What the user does in the dialog's fields, as in a panel's (no command runs); a file picker's Seç… opens the
    /// computer's file window.
    pub(crate) fn ext_dialog_event(&mut self, event: PanelEvent) -> Task<Message> {
        let Some(panel) = self.extensions.dialog.as_mut().map(|d| &mut d.panel) else {
            return Task::none();
        };
        if let PanelEvent::PickFile(id) = &event {
            let Some(picker) = super::panel_files::picker_of(panel, id) else {
                return Task::none();
            };
            let id = id.clone();
            return super::panel_files::pick(&picker, move |path| {
                msg(Event::Dialog(PanelEvent::Picked(id.clone(), path)))
            });
        }
        panel.forget_invalid(&event);
        match event {
            PanelEvent::Text(id, text) | PanelEvent::Picked(id, text) => {
                panel.texts.insert(id, text);
            }
            PanelEvent::Check(id, on) => {
                panel.checks.insert(id, on);
            }
            PanelEvent::Choose(id, value) => panel.choose(id, value),
            PanelEvent::Toggle(id, value) => {
                let chosen = panel.multi.entry(id).or_default();
                match chosen.iter().position(|v| *v == value) {
                    Some(i) => {
                        chosen.remove(i);
                    }
                    None => chosen.push(value),
                }
            }
            PanelEvent::Section(at) => panel.toggle_section(at),
            PanelEvent::Tab(name) => panel.show_tab(&name),
            _ => {}
        }
        // Its calculations follow the values, as a panel's (panel_values.rs).
        panel.recalculate();
        Task::none()
    }

    /// Tamam (`ok`): the values by id when they are right, else why under the fields, the window open; İptal, Esc, ✕:
    /// none. Either way the code that asked goes on.
    pub(crate) fn ext_dialog_answer(&mut self, ok: bool) {
        let Some(dialog) = self.extensions.dialog.as_mut() else {
            return;
        };
        let answer = if ok {
            match dialog.panel.check_params() {
                Ok(values) => values,
                Err((input, why)) => {
                    dialog.panel.mark_invalid(input, why);
                    return;
                }
            }
        } else {
            Value::Null
        };
        if let Some(dialog) = self.extensions.dialog.take() {
            self.ext_dialog_reply(&dialog, answer);
        }
    }

    /// A wizard's İleri (`sign` 1): its step's fields checked, then the next step; Geri (−1): the step before,
    /// unchecked.
    pub(crate) fn ext_dialog_step(&mut self, sign: i8) {
        let Some(dialog) = self.extensions.dialog.as_mut() else {
            return;
        };
        let p = &mut dialog.panel;
        let steps: Vec<String> = p.tabs().into_iter().map(str::to_owned).collect();
        let Some(now) = p
            .active_tab(&steps.iter().map(String::as_str).collect::<Vec<_>>())
            .map(str::to_owned)
        else {
            return;
        };
        let at = steps.iter().position(|s| *s == now).unwrap_or(0);
        if sign > 0 {
            if let Err((input, why)) = p.check_page(&now) {
                p.mark_invalid(input, why);
                return;
            }
            p.invalid = None;
            p.said = None;
            if let Some(next) = steps.get(at + 1) {
                p.show_tab(next);
            }
        } else if at > 0 {
            p.show_tab(&steps[at - 1]);
        }
    }

    /// The run of `ext` ended or was stopped: its dialog closed, its code answered none (it hears Durdur after).
    pub(crate) fn ext_dialog_close_for(&mut self, ext: &str) {
        if self
            .extensions
            .dialog
            .as_ref()
            .is_some_and(|d| d.ext == ext)
            && let Some(dialog) = self.extensions.dialog.take()
        {
            self.ext_dialog_reply(&dialog, Value::Null);
        }
    }

    fn ext_dialog_reply(&self, dialog: &ExtDialog, answer: Value) {
        if let Some(runner) = self.extensions.runners.get(&dialog.ext) {
            runner
                .send(&json!({ "type": "reply", "id": dialog.call, "ok": true, "result": answer }));
        }
    }

    /// A wizard dialog over the window (docs/adr/8057 §60): KentOS's wizard, its steps the tabs, the step's fields as
    /// a panel's; the problem with İleri or with the last step's button beside the buttons.
    fn ext_wizard_view<'a>(&'a self, dialog: &'a ExtDialog) -> Element<'a, Message> {
        let p = &dialog.panel;
        let steps = p.tabs();
        let at = p
            .active_tab(&steps)
            .and_then(|t| steps.iter().position(|s| *s == t))
            .unwrap_or(0);
        let (form, _) = self.panel_form(p, |e| msg(Event::Dialog(e)), None, None);
        let body = column![
            label::caption(format!("{} soruyor", self.extension_name(&dialog.ext))),
            form
        ]
        .spacing(12);
        let mut wizard = kentos_ui::widget::Wizard::new(p.definition.title.clone(), steps.clone())
            .current(at)
            .body(iced::widget::scrollable(body))
            .back(msg(Event::DialogStep(-1)))
            .next(Some(msg(Event::DialogStep(1))))
            .finish(dialog.ok.clone(), Some(msg(Event::DialogAnswer(true))))
            .on_cancel(msg(Event::DialogAnswer(false)))
            .size(560.0, 380.0);
        if let Some((words::Kind::Error, said)) = p.said.as_ref() {
            wizard = wizard.problem(said.clone());
        }
        kentos_ui::widget::overlay::blocking(iced::widget::container(wizard).padding(24))
    }

    /// The dialog over the window: whose it is, its fields as a panel's, what was wrong with Tamam, its two buttons.
    pub(crate) fn ext_dialog_view(&self) -> Option<Element<'_, Message>> {
        let dialog = self.extensions.dialog.as_ref()?;
        let p = &dialog.panel;
        if p.steps {
            return Some(self.ext_wizard_view(dialog));
        }
        let (form, _) = self.panel_form(
            p,
            |e| msg(Event::Dialog(e)),
            Some(msg(Event::DialogAnswer(true))),
            None,
        );
        let mut body = column![
            label::caption(format!("{} soruyor", self.extension_name(&dialog.ext))),
            form
        ]
        .spacing(12);
        // A wrong field's words are under it (the window is short); others under the fields.
        if let Some((kind, said)) = p.said.as_ref().filter(|_| p.invalid.is_none()) {
            body = body.push(words::line(*kind, label::caption(said.clone())));
        }
        Some(
            Frame::new(p.definition.title.clone())
                .key("eklenti-penceresi")
                .scroll(body)
                .action(words::secondary(
                    dialog.cancel.clone(),
                    Some(msg(Event::DialogAnswer(false))),
                ))
                .action(words::primary(
                    dialog.ok.clone(),
                    Some(msg(Event::DialogAnswer(true))),
                ))
                .width(480.0)
                .max_height(600.0)
                .modal(msg(Event::DialogAnswer(false))),
        )
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{ExtDialog, dialog_panel};
    use crate::extensions::panels::PanelEvent;

    /// A wizard (docs/adr/8057 §60): its tabs are its steps; İleri checks the step's fields and stays on a wrong one,
    /// Geri goes back unchecked; one tab is no wizard.
    #[test]
    fn a_wizard_goes_step_by_step_checking_each() {
        let params = json!({ "title": "Katmanı CSV'ye yaz", "steps": true, "ok": "Yaz", "body": [
            { "type": "text", "text": "Her nesne bir satır." },
            { "type": "textField", "id": "ayirici", "label": "Ayırıcı", "required": true, "tab": "Sütunlar" },
            { "type": "textField", "id": "yer", "label": "Dosya", "required": true, "tab": "Dosya" }
        ] });
        let (panel, ok, cancel) = dialog_panel("tr.ornek.x", &params, &|_| true).expect("a wizard");
        assert!(panel.steps);
        let mut app = crate::files_testing::app_with_drawing();
        app.extensions.dialog = Some(ExtDialog {
            ext: "tr.ornek.x".into(),
            call: json!(1),
            ok,
            cancel,
            panel,
        });
        let step = |app: &crate::app::App| {
            let p = &app.extensions.dialog.as_ref().expect("open").panel;
            p.active_tab(&p.tabs()).map(str::to_owned)
        };
        app.ext_dialog_step(1);
        let p = &app.extensions.dialog.as_ref().expect("open").panel;
        assert_eq!(
            p.invalid.as_ref().map(|(id, _)| id.as_str()),
            Some("ayirici")
        );
        assert_eq!(step(&app).as_deref(), Some("Sütunlar"), "the step stays");
        let p = &mut app.extensions.dialog.as_mut().expect("open").panel;
        p.texts.insert("ayirici".into(), ";".into());
        app.ext_dialog_step(1);
        assert_eq!(step(&app).as_deref(), Some("Dosya"));
        assert!(app.ext_dialog_view().is_some(), "drawn as KentOS's wizard");
        app.ext_dialog_step(-1);
        assert_eq!(step(&app).as_deref(), Some("Sütunlar"));
        // The code asks again for a field of a later step: that step is shown.
        let mut again = params.clone();
        again["wrong"] = json!({ "id": "yer", "why": "Bu dosya var." });
        let (panel, ..) = dialog_panel("tr.ornek.x", &again, &|_| true).expect("asked again");
        assert_eq!(panel.active_tab(&panel.tabs()), Some("Dosya"));

        let one = json!({ "title": "Tek", "steps": true, "body": [
            { "type": "textField", "id": "a", "label": "A", "tab": "Bir" }
        ] });
        let refused = dialog_panel("tr.ornek.x", &one, &|_| true).expect_err("refused");
        assert!(
            refused.message.contains("en az iki sekmesi"),
            "{}",
            refused.message
        );
    }

    /// Asked again with what is wrong (docs/adr/8057 §137): the field is marked with why until the user changes it;
    /// what is no field of the window is the code's mistake.
    #[test]
    fn a_window_asked_again_marks_the_wrong_field() {
        let mut params = json!({ "title": "Kural", "body": [
            { "type": "text", "id": "hukum", "text": "madde 2" },
            { "type": "textField", "id": "sinir", "label": "Sınır", "value": "üç" }
        ] });
        let marked = |params: &serde_json::Value| dialog_panel("tr.ornek.x", params, &|_| true);
        let (plain, ..) = marked(&params).expect("a window");
        assert!(plain.invalid.is_none() && plain.said.is_none());

        params["wrong"] = json!({ "id": "sinir", "why": "“üç” okunamadı." });
        let (mut panel, ..) = marked(&params).expect("asked again");
        let wrong = panel.invalid.clone().expect("marked");
        assert_eq!(wrong, ("sinir".to_owned(), "“üç” okunamadı.".to_owned()));
        assert_eq!(panel.texts["sinir"], "üç", "as it was written");
        panel.forget_invalid(&PanelEvent::Text("sinir".into(), "3".into()));
        assert!(panel.invalid.is_none() && panel.said.is_none());

        for wrong in [
            json!({ "id": "yok", "why": "x" }),
            json!({ "id": "hukum", "why": "x" }),
            json!({ "id": "sinir" }),
        ] {
            params["wrong"] = wrong;
            let refused = marked(&params).expect_err("refused");
            assert_eq!(refused.code, "invalid_input", "{}", refused.message);
        }
    }
}
