//! A run of an extension's command is told once (docs/adr/8057 §136): by its panel while that is in sight, by a notice
//! while it is not. The process's lines are given here as it would send them.

use serde_json::{Value, json};

use super::agent_runs::{Trial, VITRIN, vitrin};
use super::panels::PanelEvent;
use super::*;
use crate::app::Panel;
use crate::exchange::words::Kind;
use crate::files_testing::app_with_drawing;
use crate::works::By;

const PANEL: &str = "yapi-paneli";
/// Its button, the command it runs, and one of the ribbon that needs no panel.
const BUTTON: &str = "numarala";
const NUMBERS: &str = "yapilari-numarala";
const SUMMARY: &str = "katman-ozeti";

/// The demo extension, its Yapı ara panel open and nothing running.
fn trial(name: &str) -> Trial {
    let mut t = Trial::of(name, app_with_drawing(), vitrin(|_| {}));
    send(&mut t, Event::OpenPanel(VITRIN.into(), PANEL.into()));
    assert!(t.app.docks.is_shown(Panel::Extension));
    t
}

fn send(t: &mut Trial, event: Event) {
    let _ = t.app.update(msg(event));
}

/// The panel's own button pressed; its run goes.
fn press(t: &mut Trial) {
    send(t, Event::Panel(PanelEvent::Press(BUTTON.into())));
    t.launch(NUMBERS, By::You);
    let panel = t.app.extensions.panel().expect("the panel");
    assert_eq!(panel.running.as_deref(), Some(BUTTON));
}

/// A tab of the panel's side brought in front.
fn front(t: &mut Trial, panel: Panel) {
    let selected = kentos_ui::widget::docking::Event::Selected(panel);
    t.app.docks.update(selected);
    any_message(t);
}

fn any_message(t: &mut Trial) {
    send(t, Event::Panel(PanelEvent::Scrolled(0.0)));
}

/// What the notice of the run that goes says, and how far it shows it to be; none without one.
fn goes(t: &Trial) -> Option<(String, Option<f32>)> {
    let mut toasts = t.app.toasts.iter();
    let (_, notice, _) = toasts.find(|(_, n, _)| n.title().ends_with("çalışıyor"))?;
    Some((
        notice.description().unwrap_or_default().to_owned(),
        notice.progress_value().flatten(),
    ))
}

fn progress(done: u32, words: &str) -> Value {
    json!({ "type": "progress", "done": done, "total": 5, "text": words })
}

fn numbered() -> Value {
    json!({ "type": "done", "ok": true,
             "result": { "kind": "message", "message": "5 yapı numaralandı." } })
}

/// The panel in front shows its run and what came of it, and no notice says it again; behind another tab the notice
/// comes with how far the run is, and goes when the panel is back; a run that ends unseen is said by a notice.
#[cfg(unix)]
#[test]
fn a_run_is_told_by_its_panel_in_sight_and_by_a_notice_out_of_it() {
    let mut t = trial("bildirim-yer");
    let before = t.titles();
    press(&mut t);
    assert_eq!(t.titles(), before, "the panel tells of it");
    t.say(progress(2, "3. yapı numaralanıyor"));

    front(&mut t, Panel::Layers);
    let first = goes(&t).expect("behind Katmanlar");
    assert_eq!(first, ("%40 · 3. yapı numaralanıyor".into(), Some(0.4)));
    t.say(progress(3, "4. yapı numaralanıyor"));
    assert_eq!(goes(&t).expect("it goes on").1, Some(0.6));

    front(&mut t, Panel::Extension);
    assert_eq!(t.titles(), before, "in sight again");
    t.say(numbered());
    assert_eq!(t.titles(), before, "the panel says it");
    let said = |t: &Trial| t.app.extensions.panel().expect("the panel").said.clone();
    assert_eq!(said(&t), Some((Kind::Ok, "5 yapı numaralandı.".into())));
    send(&mut t, Event::Panel(PanelEvent::Tab("Başka".into())));
    assert_eq!(said(&t), None, "said about the page left");

    press(&mut t);
    front(&mut t, Panel::Layers);
    t.say(numbered());
    assert!(goes(&t).is_none(), "it ended");
    assert_eq!(t.titles().len(), before.len() + 1, "{:?}", t.titles());
}

/// Leaving the window a run asks in ends it without a word, the panel as it was; Durdur is said. While the window
/// waits for the user nothing is said to run behind it.
#[cfg(unix)]
#[test]
fn a_window_left_is_not_told() {
    let stopped = || json!({ "type": "done", "ok": false, "stopped": true });
    let mut t = trial("bildirim-vazgec");
    let before = t.titles();
    press(&mut t);
    t.say(stopped());
    let panel = t.app.extensions.panel().expect("the panel");
    assert!(panel.running.is_none() && panel.said.is_none());
    assert_eq!(t.titles(), before);

    press(&mut t);
    send(&mut t, Event::StopRun(VITRIN.into()));
    t.say(stopped());
    let panel = t.app.extensions.panel().expect("the panel");
    assert_eq!(panel.said, Some((Kind::Info, "Durduruldu.".into())));
    assert_eq!(t.titles(), before, "the panel says it");

    // From the ribbon, no panel telling of it.
    t.launch(SUMMARY, By::You);
    assert!(goes(&t).is_some());
    let asks = json!({ "title": "Hangi kat?",
                       "body": [{ "type": "textField", "id": "kat", "label": "Kat" }] });
    let opened = t.app.ext_dialog_open(VITRIN, json!(1), &asks);
    assert!(opened.is_ok(), "{opened:?}");
    any_message(&mut t);
    assert_eq!(t.titles(), before, "the window waits for the user");
    t.say(stopped());
    assert_eq!(t.titles(), before);
    assert!(t.app.extensions.dialog.is_none());
}
