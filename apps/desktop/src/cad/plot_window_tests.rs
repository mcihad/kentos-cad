//! Yazdır from the model (plot_window.rs): what each choice asks of the plotter, a window picked on the drawing, the
//! PDF written where the user says and the one opened to print.

use super::*;
use crate::files_testing::{app_with_drawing, drive, last_said, scratch};
use crate::viewport;

fn app() -> App {
    let mut app = app_with_drawing();
    let area = Rectangle::new(Point::ORIGIN, Size::new(1000.0, 800.0));
    let _ = app.update(Message::Viewport(viewport::Event::Resized(area)));
    app
}

fn run(app: &mut App, message: Message) {
    let task = app.update(message);
    drive(app, task);
}

fn send(app: &mut App, event: Event) {
    run(app, msg(event));
}

fn state(app: &App) -> &State {
    app.dialogs.get::<State>().expect("the window's state")
}

fn plotted(app: &App) -> ModelPlotted {
    match &state(app).page {
        Some(Ok(page)) => page.plotted.clone(),
        other => panic!("no page: {other:?}"),
    }
}

#[test]
fn plot_prints_the_view_the_drawing_and_a_window_at_the_chosen_paper_and_scale() {
    let mut app = app();
    // As it is typed; Ctrl+P is the same command.
    let task = app.run_typed("PLOT");
    drive(&mut app, task);
    assert!(app.shows(&WINDOW));
    assert_eq!(app.shortcut("Ctrl+P"), Some("file.print"));
    assert_eq!(state(&app).area, Area::Display);
    assert_eq!(plotted(&app).paper, "a4");
    send(&mut app, Event::Area(Area::Extents));
    let whole = state(&app).plot().expect("a plot");
    assert!(whole.window.is_none(), "every object");
    // Picking another paper, side and scale.
    let a3 = model_plot::papers()
        .iter()
        .position(|(id, _)| *id == "a3")
        .expect("A3");
    send(&mut app, Event::Paper(a3));
    send(&mut app, Event::Turn(Turn::Upright));
    send(&mut app, Event::Scale(Scale::Listed(50)));
    let page = plotted(&app);
    assert_eq!(
        (page.paper.as_str(), page.landscape, page.scale),
        ("a3", false, 50.0)
    );
    // Pencere: the window steps aside, two corners are clicked, it comes back with them.
    send(&mut app, Event::Area(Area::Window));
    assert!(app.dialog.is_none(), "the drawing is free to click");
    assert!(app.session.is_running());
    for (x, y) in [(200.0, 200.0), (600.0, 500.0)] {
        let at = Point::new(x, y);
        for event in [
            viewport::Event::Moved(at),
            viewport::Event::Pressed(at),
            viewport::Event::Released(at),
        ] {
            run(&mut app, Message::Viewport(event));
        }
    }
    assert!(app.shows(&WINDOW), "back with the rectangle");
    let w = state(&app).window.expect("the rectangle");
    assert!(w.a != w.b);
    assert_eq!(state(&app).area, Area::Window);
    assert_eq!(state(&app).plot().and_then(|p| p.window), Some(w));
    // Esc in the middle of picking brings the window back as it was.
    send(&mut app, Event::Pick);
    let _ = app.run("tool.cancel");
    assert!(app.shows(&WINDOW));
    assert_eq!(state(&app).window, Some(w));
}

#[test]
fn the_page_is_written_as_a_pdf_or_opened_to_print() {
    let dir = scratch("yazdir");
    let mut app = app();
    run(&mut app, Message::Run("file.export.pdf"));
    assert_eq!(state(&app).device, Device::Pdf, "PDF… starts with the file");
    let file = dir.join("plan");
    app.picker = Picker::File(file);
    send(&mut app, Event::Go);
    let written = std::fs::read(dir.join("plan.pdf")).expect("the PDF, its kind added");
    assert!(written.starts_with(b"%PDF"));
    assert!(
        last_said(&app).starts_with("PDF yazıldı"),
        "{}",
        last_said(&app)
    );
    assert!(app.dialog.is_none());
    // Yazıcı: a file of its own, opened in the viewer.
    run(&mut app, Message::Run("file.print"));
    send(&mut app, Event::Device(Device::Printer));
    send(&mut app, Event::Go);
    let opened = crate::sheet_pdf::OPENED
        .with(|o| o.borrow_mut().pop())
        .expect("opened");
    assert!(
        std::fs::read(&opened)
            .expect("written")
            .starts_with(b"%PDF")
    );
    assert!(
        last_said(&app).contains("oradan yazdırın"),
        "{}",
        last_said(&app)
    );
    let _ = std::fs::remove_dir_all(dir);
}

/// The window's pictures for the owner (`.run/gui-evidence/kullanim-9508`).
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib plot_window::tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::drawing_fonts::load();
    crate::files_testing::usage_shots("9508", "01-yazdir", || {
        let mut app = app();
        run(&mut app, Message::Run("file.print"));
        send(&mut app, Event::Area(Area::Extents));
        send(&mut app, Event::Scale(Scale::Own(120.0)));
        app
    });
}
