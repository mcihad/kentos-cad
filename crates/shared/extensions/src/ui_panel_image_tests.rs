//! ui_panel.rs's `image_tests` (kept beside it so the file stays under the size limit; plan/bakim.md BK-40).

use serde_json::json;

use super::*;

/// docs/adr/8057 §40: an image takes an id, and optionally its label, `alt` and `height` (80–600 px); a height out
/// of bounds and an empty `alt` are said where they are written.
#[test]
fn an_image_has_its_alt_and_height_in_bounds() {
    let panel = |image: Value| json!({ "format": FORMAT, "schemaVersion": VERSION, "title": "Görsel", "body": [image] });
    let fits = panel(
        json!({ "type": "image", "id": "grafik", "label": "Alanlar", "alt": "Çubuklar", "height": 140 }),
    );
    assert!(check("ui/g.panel.json", &fits, &[]).is_empty());
    assert_eq!(
        read(&fits).unwrap().body[0],
        Component::Image {
            id: "grafik".into(),
            label: Some("Alanlar".into()),
            alt: Some("Çubuklar".into()),
            height: Some(140.0)
        }
    );
    let wrong = check(
        "ui/g.panel.json",
        &panel(json!({ "type": "image", "id": "grafik", "alt": " ", "height": 900 })),
        &[],
    );
    let mut at: Vec<&str> = wrong.iter().filter_map(|p| p.at.as_deref()).collect();
    at.sort_unstable();
    assert_eq!(at, ["/body/0/alt", "/body/0/height"], "{wrong:?}");
}
