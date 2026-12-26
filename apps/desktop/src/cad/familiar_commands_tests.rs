//! The commands behind the standard names (docs/adr/9508), as they are typed: groups, text heights and justification,
//! what Sil took given back, objects like another, objects hidden, the quick selection.

use kentos_commands::{Entity, SelectKind};
use kentos_domain::Slot;

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, drive, last_said};
use crate::quick_select::{self, Event, Scope, Take};

fn typed(app: &mut App, line: &str) {
    // As the command line sends it: what follows a message (the picked object's task, the groups) runs too.
    let _ = app.update(Message::CommandInput(line.to_owned()));
    let task = app.update(Message::CommandSubmitted);
    drive(app, task);
}

fn run(app: &mut App, id: &'static str) {
    let task = app.update(Message::Run(id));
    drive(app, task);
}

fn slots(app: &App, test: impl Fn(&Entity) -> bool) -> Vec<Slot> {
    let doc = &app.document.as_ref().expect("a drawing").model;
    doc.entities_with_uids()
        .filter(|(_, e)| test(e))
        .filter_map(|(uid, _)| doc.slot_of(uid))
        .collect()
}

fn texts(app: &App) -> Vec<Slot> {
    slots(app, |e| matches!(e, Entity::Text(_)))
}

fn count(app: &App) -> usize {
    slots(app, |_| true).len()
}

/// A line from a point near the drawing, `up` metres over it.
fn line(app: &mut App, up: f64) -> Slot {
    let before = slots(app, |_| true);
    typed(app, "LINE");
    typed(app, &format!("486500,{}", 4_420_300.0 + up));
    typed(app, "@5,0");
    run(app, "tool.confirm");
    if app.session.is_running() {
        run(app, "tool.cancel");
    }
    slots(app, |_| true)
        .into_iter()
        .find(|s| !before.contains(s))
        .expect("a line")
}

#[test]
fn a_group_is_picked_whole_until_group_selection_is_off() {
    let mut app = app_with_drawing();
    let lines = [
        line(&mut app, 1.0),
        line(&mut app, 2.0),
        line(&mut app, 3.0),
    ];
    app.selection.set([lines[0], lines[1]]);
    typed(&mut app, "G");
    assert!(!app.session.is_running(), "it acts at once on a selection");
    let groups = |app: &App| app.document.as_ref().expect("open").model.groups().to_vec();
    assert_eq!(groups(&app).len(), 1);
    assert_eq!(groups(&app)[0].name, "*A1");
    app.selection.set([lines[1]]);
    assert_eq!(app.selection.len(), 2, "one of them brings the other");
    app.selection.set([lines[2]]);
    assert_eq!(app.selection.len(), 1);
    // The switch, by its name.
    typed(&mut app, "PICKSTYLE 0");
    app.selection.set([lines[1]]);
    assert_eq!(app.selection.len(), 1);
    typed(&mut app, "PICKSTYLE 1");
    app.selection.set([lines[1]]);
    assert_eq!(app.selection.len(), 2);
    typed(&mut app, "UNGROUP");
    assert!(groups(&app).is_empty());
    app.selection.set([lines[1]]);
    assert_eq!(app.selection.len(), 1);
    run(&mut app, "edit.undo");
    assert_eq!(groups(&app).len(), 1);
}

#[test]
fn oops_brings_back_what_erase_took_and_leaves_the_later_work() {
    let mut app = app_with_drawing();
    let gone = line(&mut app, 1.0);
    let n = count(&app);
    run(&mut app, "edit.oops");
    assert_eq!(count(&app), n, "nothing was erased yet");
    app.selection.set([gone]);
    typed(&mut app, "ERASE");
    assert_eq!(count(&app), n - 1);
    line(&mut app, 2.0);
    typed(&mut app, "OOPS");
    assert_eq!(count(&app), n + 1, "{}", last_said(&app));
    let heights = slots(
        &app,
        |e| matches!(e, Entity::Line(l) if l.a.y == 4_420_301.0),
    );
    assert_eq!(heights.len(), 1);
    typed(&mut app, "OOPS");
    assert_eq!(count(&app), n + 1, "once for each Sil");
}

#[test]
fn text_heights_and_justification_are_typed() {
    let mut app = app_with_drawing();
    let slot = *texts(&app).first().expect("a text");
    let at = |app: &App| match app.document.as_ref().expect("open").model.get(slot) {
        Some(Entity::Text(t)) => t.clone(),
        other => panic!("{other:?}"),
    };
    let before = at(&app);
    app.selection.set([slot]);
    typed(&mut app, "SCALETEXT");
    typed(&mut app, "S");
    typed(&mut app, "2");
    assert!(!app.session.is_running(), "{}", last_said(&app));
    assert_eq!(at(&app).height, before.height * 2.0);
    assert_eq!(at(&app).p, before.p);
    run(&mut app, "edit.undo");
    assert_eq!(at(&app), before);
    app.selection.set([slot]);
    typed(&mut app, "JUSTIFYTEXT");
    typed(&mut app, "TR");
    let moved = at(&app);
    assert_eq!(moved.align, Some(kentos_commands::TextAlign::TopRight));
    assert!(moved.p != before.p, "the point goes to the corner");
    // There and back: the letters never moved.
    app.selection.set([slot]);
    typed(&mut app, "JUSTIFYTEXT");
    let key = match before.align {
        None => "L",
        Some(kentos_commands::TextAlign::MiddleCenter) => "MC",
        other => panic!("{other:?}"),
    };
    typed(&mut app, key);
    let back = at(&app);
    assert_eq!(back.align, before.align);
    assert!((back.p.x - before.p.x).abs() < 1e-9 && (back.p.y - before.p.y).abs() < 1e-9);
}

#[test]
fn an_object_like_the_selected_one_takes_its_layer_and_the_active_layer_comes_back() {
    let mut app = app_with_drawing();
    let circles = |app: &App| slots(app, |e| matches!(e, Entity::Circle(_)));
    let like = circles(&app)[0];
    let active = |app: &App| {
        app.document
            .as_ref()
            .expect("open")
            .model
            .layers()
            .active()
            .to_owned()
    };
    let before = active(&app);
    assert_ne!(before, "bina", "the circle is on another layer");
    // A locked layer refuses the drawing, said; unlocked, the tool starts.
    app.selection.set([like]);
    typed(&mut app, "ADDSELECTED");
    assert!(!app.session.is_running());
    assert!(last_said(&app).contains("kilitli"), "{}", last_said(&app));
    app.document
        .as_mut()
        .expect("open")
        .model
        .set_layer_locked("bina", false);
    app.selection.set([like]);
    typed(&mut app, "ADDSELECTED");
    assert!(app.session.is_running(), "{}", last_said(&app));
    typed(&mut app, "486500,4420300");
    typed(&mut app, "2");
    if app.session.is_running() {
        run(&mut app, "tool.cancel");
    }
    let new = *circles(&app).iter().find(|s| **s != like).expect("drawn");
    let doc = &app.document.as_ref().expect("open").model;
    assert_eq!(doc.get(new).expect("there").base().layer_id, "bina");
    assert_eq!(active(&app), before);
}

#[test]
fn hidden_objects_come_back_with_the_end_of_isolation() {
    let mut app = app_with_drawing();
    let one = line(&mut app, 1.0);
    app.selection.set([one]);
    typed(&mut app, "HIDEOBJECTS");
    let shown = |app: &App| {
        app.document
            .as_ref()
            .expect("open")
            .model
            .isolation_shown(one)
    };
    assert!(!shown(&app));
    typed(&mut app, "UNISOLATEOBJECTS");
    assert!(shown(&app));
}

#[test]
fn the_quick_selection_finds_by_kind_and_value() {
    let mut app = app_with_drawing();
    let own = line(&mut app, 1.0);
    typed(&mut app, "QSELECT");
    assert!(app.shows(&quick_select::WINDOW));
    let send = |app: &mut App, e: Event| {
        let task = app.update(quick_select::msg(e));
        drive(app, task);
    };
    let found = |app: &App| {
        app.dialogs
            .get::<quick_select::State>()
            .expect("the window")
            .found
            .clone()
    };
    // The drawing's own layer is hidden: only the objects shown are asked.
    let all = found(&app).expect("asked");
    let doc = &app.document.as_ref().expect("open").model;
    let shown = slots(&app, |e| doc.layers().is_visible(&e.base().layer_id)).len();
    assert_eq!(all, shown);
    assert!(all < count(&app));
    send(&mut app, Event::Kind(Some(SelectKind::Circle)));
    assert_eq!(found(&app), Ok(1));
    send(&mut app, Event::Kind(Some(SelectKind::Line)));
    send(
        &mut app,
        Event::Property(Some(kentos_commands::TestedProperty::Length)),
    );
    send(&mut app, Event::Value("5".into()));
    let fives = found(&app).expect("asked");
    assert!(fives >= 1);
    // The others of the scope, then the found ones chosen.
    send(&mut app, Event::Take(Take::Others));
    assert_eq!(found(&app), Ok(all - fives));
    send(&mut app, Event::Take(Take::Found));
    send(&mut app, Event::Go);
    assert!(app.dialog.is_none());
    assert_eq!(app.selection.len(), fives);
    assert!(app.selection.ids().contains(&own));
    // Within the selection only.
    typed(&mut app, "QSELECT");
    send(&mut app, Event::Scope(Scope::Selection));
    send(&mut app, Event::Kind(None));
    send(&mut app, Event::Property(None));
    assert_eq!(found(&app), Ok(fives));
}

#[test]
fn an_object_inside_a_block_is_copied_and_the_block_stays() {
    let mut app = app_with_drawing();
    let one = line(&mut app, 1.0);
    let two = line(&mut app, 2.0);
    let uids: Vec<String> = [one, two]
        .iter()
        .map(|s| {
            app.document
                .as_ref()
                .expect("open")
                .model
                .uid(*s)
                .expect("there")
                .to_string()
        })
        .collect();
    let doc = &mut app.document.as_mut().expect("open").model;
    let input = serde_json::from_value(serde_json::json!({
        "clip": match kentos_native_application::entities_copy::answer(
            doc,
            &kentos_commands::EntitiesCopy { uids, base: None },
        ) {
            kentos_commands::CommandResult::Completed { output, .. } => output,
            other => panic!("{other:?}"),
        },
        "asBlock": "Masa",
        "at": {"x": 486_500.0, "y": 4_420_321.0},
    }))
    .expect("the input");
    let pasted = kentos_native_application::entities_paste::execute(
        &mut kentos_native_application::ExecutionContext::new(doc),
        input,
    );
    assert!(
        matches!(pasted, kentos_commands::CommandResult::Completed { .. }),
        "{pasted:?}"
    );
    // A message runs the hooks: the picking store follows the drawing.
    run(&mut app, "view.zoomExtents");
    let n = count(&app);
    typed(&mut app, "NCOPY");
    let click = |app: &mut App, x: f64, y: f64| {
        let at = kentos_interaction::Vec2::new(x, y);
        let _ = app.with_tool(|s, cx| {
            let p = kentos_interaction::Pointer {
                world: at,
                raw: at,
                screen: [0.0, 0.0],
                shift: false,
                snap: None,
                tracked: false,
                ctrl: false,
            };
            s.pointer_down(&p, cx);
        });
    };
    // The lower line of the block stands at y = …321, the upper one a metre over it.
    click(&mut app, 486_502.0, 4_420_322.0);
    run(&mut app, "tool.confirm");
    typed(&mut app, "486500,4420322");
    typed(&mut app, "@0,10");
    assert!(!app.session.is_running(), "{}", last_said(&app));
    assert_eq!(count(&app), n + 1, "{}", last_said(&app));
    let copied = slots(
        &app,
        |e| matches!(e, Entity::Line(l) if (l.a.y - 4_420_332.0).abs() < 1e-6 && (l.b.y - 4_420_332.0).abs() < 1e-6),
    );
    assert_eq!(copied.len(), 1);
    assert_eq!(slots(&app, |e| matches!(e, Entity::Insert(_))).len(), 1);
    run(&mut app, "edit.undo");
    assert_eq!(count(&app), n, "one step");
}

#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib add_selected::tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    crate::files_testing::usage_shots("9508", "02-hizli-sec", || {
        let mut app = app_with_drawing();
        typed(&mut app, "QSELECT");
        for event in [
            Event::Kind(Some(SelectKind::Line)),
            Event::Property(Some(kentos_commands::TestedProperty::Color)),
        ] {
            let task = app.update(quick_select::msg(event));
            drive(&mut app, task);
        }
        app
    });
}
