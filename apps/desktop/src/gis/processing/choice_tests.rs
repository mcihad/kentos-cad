//! A choice of the processing window as buttons or a list (plan/bakim.md BK-103): buttons only when every label is
//! whole in the control column at the text size in use; else a list, whose rows say each whole.

use kentos_ui::theme::typography::{self, Typography};

use super::fields::fits_as_buttons;

/// The app's typeface (its fonts loaded, as the window measures with them) at `size`.
fn at(size: f32) {
    typography::set(Typography {
        size,
        ..typography::current()
    });
}

/// Short labels are buttons at every text size; long ones a list; more than three a list whatever their length; in
/// between, the text size decides.
#[test]
fn a_choice_is_buttons_only_when_its_labels_fit_whole() {
    let _app = crate::files_testing::app_with_drawing();
    for size in [
        *Typography::SIZES.start(),
        Typography::DEFAULT.size,
        *Typography::SIZES.end(),
    ] {
        at(size);
        assert!(
            fits_as_buttons(&["Belirtilmemiş", "Elipsoit", "Projeninki"]),
            "{size}"
        );
        assert!(
            fits_as_buttons(&["Sorulsun", "Çevrilsin", "Bırakılsın"]),
            "{size}"
        );
        // Each under 22 letters, cut in the column all the same (GM-32's “Elipsoit yük…”).
        assert!(
            !fits_as_buttons(&[
                "Elipsoit yüksekliği",
                "Ortometrik yükseklik",
                "Projenin kotlarıyla"
            ]),
            "{size}"
        );
        assert!(!fits_as_buttons(&["A", "B", "C", "D"]), "{size}");
    }
    // Akış birikimi's Birim, each label under 22 letters: cut in the column at the default size and under, so a list;
    // whole at the largest, where the column grows more than the buttons' fixed padding, so buttons.
    let unit = ["Hücre sayısı", "Alan (m²)", "Özgül havza alanı (m)"];
    for size in [*Typography::SIZES.start(), Typography::DEFAULT.size] {
        at(size);
        assert!(!fits_as_buttons(&unit), "{size}");
    }
    at(*Typography::SIZES.end());
    assert!(fits_as_buttons(&unit));
    at(Typography::DEFAULT.size);
}

/// Seyrelt's, Akış birikimi's and Yeniden sınıflandır's windows at the smallest, the default and the largest text
/// size, light and dark: Akış birikimi's Birim a list up to the default size, buttons at the largest;
/// `.run/gui-evidence/bk-103-secim/`:
///
/// ```text
/// KENTOS_SHOTS=1 cargo test -p kentos-desktop --lib processing::choice_tests::screens -- --ignored --nocapture
/// ```
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use crate::app::{App, Message};
    use iced::Size;

    for (tool, name) in [
        ("pointcloud.thin", "seyrelt"),
        ("hydrology.flowAccumulation", "akis"),
        ("raster.reclassify", "siniflandir"),
    ] {
        for theme in ["light", "dark"] {
            for text in [11.0, 13.0, 18.0] {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app.settings.choose(&[
                    ("appearance.theme", serde_json::Value::from(theme)),
                    ("appearance.textSize", serde_json::Value::from(text)),
                ]);
                app.apply_settings();
                let size = Size::new(1280.0, 860.0);
                let _ = app.update(Message::WindowResized(size));
                let command: &'static str =
                    Box::leak(format!("processing.run.{tool}").into_boxed_str());
                let task = app.run(command);
                crate::files_testing::drive(&mut app, task);
                let mut snapshot = crate::files_testing::pictured(size);
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                crate::files_testing::evidence(
                    &mut snapshot,
                    &app,
                    "bk-103-secim",
                    &format!("{name}-{theme}-{text}"),
                );
            }
        }
    }
}
