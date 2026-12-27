//! A panel follows the drawing in front (docs/adr/8057 §133), and a run that only opened a panel says nothing more. The
//! process's lines are given here as it would send them.

use serde_json::{Value, json};

use super::agent_runs::{Trial, VITRIN, vitrin};
use super::panels::PanelEvent;
use super::*;
use crate::app::Panel;
use crate::files_testing::{app_with_drawing, drawing};
use crate::works::By;

/// The command that fills the panel for a drawing, and one of the ribbon that takes the panel's values.
const FILLS: &str = "parsel-karti";
const SUMMARY: &str = "katman-ozeti";
const PANEL: &str = "parsel-paneli";

/// The demo extension, its Parsel kartı filled by a command for the drawing in front.
fn trial(name: &str) -> Trial {
    let package = vitrin(|files| {
        let file = files.get_mut("ui/parsel-karti.panel.json").unwrap();
        let mut panel: Value = serde_json::from_slice(file).unwrap();
        panel["onDocument"] = json!(FILLS);
        *file = serde_json::to_vec_pretty(&panel).unwrap();
    });
    Trial::of(name, app_with_drawing(), package)
}

/// A message to the program, with all that comes after it.
fn send(t: &mut Trial, event: Event) {
    let _ = t.app.update(msg(event));
}

fn open_by_hand(t: &mut Trial) {
    send(t, Event::OpenPanel(VITRIN.into(), PANEL.into()));
}

/// Another drawing comes to the front, the one there before in its tab.
fn another_drawing(t: &mut Trial) {
    let _ = t
        .app
        .update(Message::Opened(Some(Ok(Box::new(drawing(1))))));
}

/// What the panel is running, by its command.
fn running(t: &Trial) -> Option<String> {
    let panel = t.app.extensions.panel()?;
    panel.running.as_ref()?;
    let call = t.app.extensions.panel_calls.first();
    Some(call.map_or("runs".to_owned(), |c| c.command.clone()))
}

fn done(t: &mut Trial, result: Value) {
    t.say(json!({ "type": "done", "ok": true, "result": result }));
    let _ = t.app.update(msg(Event::Panel(PanelEvent::Scrolled(0.0))));
}

/// Opened by hand it is filled at once, and again when another drawing comes to the front or the drawing is saved as
/// another file, its values as they stood given to the code; nothing is said of it. The same drawing asks for nothing
/// more.
#[cfg(unix)]
#[test]
fn a_panel_is_filled_for_the_drawing_in_front() {
    let mut t = trial("panel-izler");
    open_by_hand(&mut t);
    assert_eq!(running(&t).as_deref(), Some(FILLS), "filled at its opening");
    let before = t.titles();
    t.launch(FILLS, By::You);
    done(&mut t, json!({ "kind": "none" }));
    assert_eq!(running(&t), None);
    assert_eq!(t.titles(), before, "no notice of it");
    let typed = PanelEvent::Text("gecerli".into(), "31.12.2026 09:30".into());
    send(&mut t, Event::Panel(typed));
    assert_eq!(running(&t), None, "the same drawing");

    another_drawing(&mut t);
    assert_eq!(running(&t).as_deref(), Some(FILLS));
    let call = &t.app.extensions.panel_calls[0];
    assert_eq!(
        call.params["gecerli"], "2026-12-31T09:30",
        "what was typed for the drawing before is given: {:#}",
        call.params
    );
    t.launch(FILLS, By::You);
    done(&mut t, json!({ "kind": "none" }));
    assert_eq!(running(&t), None);

    let saved = t.app.document.as_mut().expect("the drawing");
    saved.path = Some("/tmp/baska.dwg".into());
    open_by_hand(&mut t);
    assert_eq!(running(&t).as_deref(), Some(FILLS), "saved as another file");
    t.launch(FILLS, By::You);
    done(&mut t, json!({ "kind": "none" }));
    assert_eq!(t.titles(), before);
}

/// A panel its own code filled on this drawing is not filled again; one behind another tab waits until it is seen.
#[cfg(unix)]
#[test]
fn a_panel_filled_or_out_of_sight_is_let_be() {
    let mut t = trial("panel-gorunmez");
    let press = Event::Run(VITRIN.into(), "command".into(), SUMMARY.into());
    send(&mut t, press);
    t.launch(SUMMARY, By::You);
    let opened = t
        .app
        .ext_panel_session(VITRIN, "panel.open", &json!({ "panel": PANEL }));
    assert_eq!(opened.expect("opened")["applied"], true);
    done(&mut t, json!({ "kind": "none" }));
    assert_eq!(running(&t), None, "its code filled it");

    assert!(t.app.docks.is_shown(Panel::Extension));
    t.app
        .docks
        .update(kentos_ui::widget::docking::Event::Selected(Panel::Layers));
    assert!(!t.app.docks.is_shown(Panel::Extension), "behind Katmanlar");
    another_drawing(&mut t);
    assert_eq!(running(&t), None, "not in sight");
    t.app
        .docks
        .update(kentos_ui::widget::docking::Event::Selected(
            Panel::Extension,
        ));
    send(&mut t, Event::Panel(PanelEvent::Scrolled(1.0)));
    assert_eq!(running(&t).as_deref(), Some(FILLS), "in sight again");
}

/// The ribbon's button pressed while a panel is being filled runs when that ends, with the panel's values.
#[cfg(unix)]
#[test]
fn a_button_pressed_meanwhile_waits_for_the_panel() {
    let mut t = trial("panel-bekletir");
    open_by_hand(&mut t);
    let before = t.titles();
    let press = Event::Run(VITRIN.into(), "command".into(), SUMMARY.into());
    send(&mut t, press);
    assert_eq!(t.titles(), before, "not told to wait");
    t.launch(FILLS, By::You);
    done(&mut t, json!({ "kind": "none" }));
    assert_eq!(running(&t).as_deref(), Some(SUMMARY));
    assert!(t.app.extensions.pressed_meanwhile.is_none());
}

/// Python not ready: nothing runs and nothing opens; ready, the panel is filled. A launch that fails lets the panel go
/// without a word and is not tried at every message.
#[test]
fn a_panel_that_cannot_be_filled_now_says_nothing() {
    let mut t = trial("panel-hazir-degil");
    let why = Some("Bu eklentinin Python ortamı hazırlanmadı.".to_owned());
    t.app.extensions.python_reasons.insert(VITRIN.into(), why);
    open_by_hand(&mut t);
    let before = t.titles();
    assert_eq!(running(&t), None);
    assert!(t.app.extensions.setup.is_none(), "no window opens for it");
    t.app.extensions.python_reasons.insert(VITRIN.into(), None);
    send(&mut t, Event::Panel(PanelEvent::Scrolled(0.0)));
    assert_eq!(running(&t).as_deref(), Some(FILLS));

    t.launched(FILLS, Err("Ortam bulunamadı.".into()));
    let panel = t.app.extensions.panel().expect("the panel");
    assert!(
        panel.running.is_none() && panel.said.is_none(),
        "{:?}",
        panel.said
    );
    assert_eq!(t.titles(), before);
    send(&mut t, Event::Panel(PanelEvent::Scrolled(2.0)));
    assert_eq!(running(&t), None, "not again on the same drawing");
}

/// A run that opened a panel and says nothing ends without a notice: the panel is its answer. With words it says them.
#[cfg(unix)]
#[test]
fn a_run_that_only_opened_a_panel_says_nothing_more() {
    let mut t = trial("panel-acti");
    let before = t.titles();
    let press = |t: &mut Trial, result: Value| {
        t.launch(SUMMARY, By::You);
        let open = json!({ "panel": PANEL });
        let _ = t.app.ext_panel_session(VITRIN, "panel.open", &open);
        done(t, result);
    };
    press(&mut t, json!({ "kind": "none" }));
    assert_eq!(t.titles(), before);
    press(&mut t, json!({ "kind": "message", "message": "Hazır." }));
    assert_eq!(t.titles().len(), before.len() + 1, "{:?}", t.titles());
}

/// Filled by itself, a panel's code reads the drawing and fills the panel: it writes nothing, opens no window, asks no
/// agent, and the user goes on with the drawing meanwhile. The same code run by a press may do all of it.
#[cfg(unix)]
#[test]
fn a_panel_filled_by_itself_only_reads_and_fills() {
    let mut t = trial("panel-yalniz-okur");
    let more = [
        ("dialog", json!({})),
        ("ai.start", json!({})),
        ("file.open", json!({ "path": "/tmp/a.pdf" })),
        ("select", json!({ "uids": [] })),
        ("run", json!({ "op": "execute" })),
    ];
    let reads = [
        ("summary", json!({})),
        ("panel.set", json!({ "panel": PANEL })),
        ("run", json!({ "op": "plan" })),
    ];
    let refused = |t: &Trial, asked: &[(&str, Value)]| {
        let mut asked = asked.iter();
        asked.all(|(method, params)| {
            let why = t.app.ext_follow_refuses(VITRIN, method, params);
            why.is_some_and(|e| e.code == "capability")
        })
    };
    open_by_hand(&mut t);
    t.launch(FILLS, By::You);
    assert!(refused(&t, &more));
    assert!(
        reads
            .iter()
            .all(|one| !refused(&t, std::slice::from_ref(one)))
    );
    assert_eq!(t.app.tabs_held(), None, "another drawing may be chosen");
    done(&mut t, json!({ "kind": "none" }));

    let press = Event::Run(VITRIN.into(), "command".into(), SUMMARY.into());
    send(&mut t, press);
    t.launch(SUMMARY, By::You);
    assert!(
        more.iter()
            .all(|one| !refused(&t, std::slice::from_ref(one)))
    );
    assert!(t.app.tabs_held().is_some(), "it may write");
}

/// Code of an extension finds its drawing again by the opening's name, whatever file it is saved to; an agent is told
/// the files alone, another program's it was opened from too.
#[cfg(unix)]
#[test]
fn code_knows_a_drawing_by_its_opening() {
    let mut t = trial("panel-acilis");
    let summary = |t: &mut Trial| {
        let press = Event::Run(VITRIN.into(), "command".into(), SUMMARY.into());
        send(t, press);
        t.launch(SUMMARY, By::You);
        let said = t.app.ext_answer_for_test(VITRIN, "summary", &json!({}));
        done(t, json!({ "kind": "none" }));
        said.expect("a summary")
    };
    let new = summary(&mut t);
    assert!(
        new["path"].is_null() && new["opening"].is_string(),
        "{new:#}"
    );
    t.app.document.as_mut().expect("the drawing").path = Some("/tmp/lale.dwg".into());
    let saved = summary(&mut t);
    assert_eq!(saved["path"], "/tmp/lale.dwg");
    assert_eq!(saved["opening"], new["opening"]);

    another_drawing(&mut t);
    let doc = t.app.document.as_mut().expect("the other drawing");
    doc.source = Some("/tmp/baska.dxf".into());
    let other = summary(&mut t);
    assert_ne!(other["opening"], new["opening"]);
    assert!(other["path"].is_null(), "it is not saved there");
    assert_eq!(other["openedCad"]["path"], "/tmp/baska.dxf");
    let told = t.app.agent_request(&json!({ "method": "summary" }), "Ajan");
    let told = told.expect("a summary");
    assert_eq!(told["openedCad"]["path"], "/tmp/baska.dxf");
    assert!(told.get("opening").is_none(), "{told:#}");
}
