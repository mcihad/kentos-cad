//! Sheets' pictures and PDF files for the owner, run by hand: each step's screens, the comparison with
//! the web, the PDFs written.

use super::*;

/// Pictures of the sheet mode in the desktop for the owner: the demo
/// drawing's sheet, its viewport painted from the drawing's own scene, in the
/// Pafta (light) and Grafit (dark) themes, 1440 and 1100 pixels wide.
/// `cargo test -p kentos-desktop sheet_screens -- --ignored --nocapture`
/// writes `.run/shots/sheet-desktop/masaustu-*.png`.
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn sheet_screens() {
    let out =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots/sheet-desktop");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    crate::drawing_fonts::load();
    kentos_ui::theme::motion::set_reduced(true);
    for (theme, tag) in [("light", "pafta"), ("dark", "grafit")] {
        for (w, h) in [(1440.0, 900.0), (1100.0, 720.0)] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            // The viewport looks at the drawing: the sheet is made where the drawing area looks.
            if let Some(b) = scene::extents(app.document.as_ref().unwrap()) {
                app.viewport.camera.center =
                    Vec2::new((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0);
            }
            new_sheet(&mut app);
            let viewport = app
                .sheets
                .open_sheet()
                .unwrap()
                .items
                .iter()
                .find(|i| i.name == "Görünüm penceresi")
                .map(|i| i.id.clone());
            let _ = app.update(Message::Sheet(Sheet::Select(
                viewport.into_iter().collect(),
            )));
            let mut snapshot =
                kentos_ui::snapshot::Snapshot::software(Size::new(w, h)).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("masaustu-{tag}-{}.png", w as u32));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}
