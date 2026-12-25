use super::*;

/// docs/adr/0597: while the view pans the labels keep their placing (not asked of the store again); once it settles
/// they are placed for the view where it stopped.
#[test]
fn the_labels_wait_for_the_view_to_settle() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.view();
    let first = app.cad.label_spots.key().expect("placed");
    app.viewport.update(
        crate::viewport::Event::Panned {
            by: iced::Vector::new(40.0, 0.0),
            at: iced::Point::new(300.0, 300.0),
        },
        None,
    );
    assert!(app.viewport.moving());
    let _ = app.view();
    assert_eq!(
        app.cad.label_spots.key(),
        Some(first),
        "placed again while moving"
    );
    app.viewport.update(crate::viewport::Event::Settled, None);
    assert!(!app.viewport.moving());
    let _ = app.view();
    assert_ne!(
        app.cad.label_spots.key(),
        Some(first),
        "not placed once settled"
    );
}

/// A wheel turn the last placing serves (a quarter's zoom at most), then the view settling where it stopped: the labels
/// are placed again at the same camera, and their picture is drawn for that placing (docs/adr/9202). Its key held only
/// the camera and the look, so the picture of the placing made for the view the wheel started from, its grown texts at
/// that view's sizes, stayed until the next move; RM-02's truth check found it on 4 of 4 settled frames of a
/// million-object project.
#[test]
fn a_settled_wheel_draws_the_placing_made_where_it_stopped() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.view();
    let first = app.cad.label_spots.placing().expect("placed");
    app.viewport.update(
        crate::viewport::Event::Zoomed {
            factor: 1.1,
            at: iced::Point::new(300.0, 300.0),
        },
        None,
    );
    assert!(app.viewport.moving());
    let _ = app.view();
    assert_eq!(
        app.cad.label_spots.placing(),
        Some(first),
        "the last placing serves while the wheel turns"
    );
    let camera = app.viewport.camera;
    app.viewport.update(crate::viewport::Event::Settled, None);
    let _ = app.view();
    assert_eq!(app.viewport.camera, camera, "the view did not move");
    assert_eq!(
        app.cad.label_spots.placing(),
        Some(first + 1),
        "placed again where it stopped"
    );
}

/// A zoom out while the view still moves places the labels for the larger view at once: the last placing served
/// whatever the view outside true sizes, and the edges a zoom out showed stayed without labels until the view stopped
/// (14 November 2026, the owner: "zoom yaparken bazen kayboluyor").
#[test]
fn a_zoom_out_while_moving_places_the_labels_again() {
    let mut app = crate::files_testing::app_with_drawing();
    let _ = app.view();
    let first = app.cad.label_spots.key().expect("placed");
    // A small pan: the last placing serves.
    app.viewport.update(
        crate::viewport::Event::Panned {
            by: iced::Vector::new(10.0, 0.0),
            at: iced::Point::new(300.0, 300.0),
        },
        None,
    );
    let _ = app.view();
    assert_eq!(
        app.cad.label_spots.key(),
        Some(first),
        "a small pan keeps the placing"
    );
    // Twice as far, still moving: placed again for the larger view.
    app.viewport.update(
        crate::viewport::Event::Zoomed {
            factor: 0.5,
            at: iced::Point::new(300.0, 300.0),
        },
        None,
    );
    assert!(app.viewport.moving());
    let _ = app.view();
    assert_ne!(
        app.cad.label_spots.key(),
        Some(first),
        "placed again while moving"
    );
}

/// The owner's choice (docs/adr/8053 §14): a CAD drawing's texts in their own colours, else their layers'; a
/// block's text in its own, not the insert's.
#[test]
fn a_cad_drawings_texts_take_their_own_colours() {
    let mut raw: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/kcad/v2/dynamic-blocks.json"
    ))
    .expect("the sample");
    raw["version"] = serde_json::json!(1);
    let text = |id: u32, x: f64, color: Option<&str>| {
        let mut t = serde_json::json!({
            "kind":"text", "id":id, "layerId":"kapilar", "attrs":{}, "p":{"x":x,"y":5.0},
            "text":format!("T{id}"), "height":0.5, "rotation":0.0
        });
        if let Some(c) = color {
            t["color"] = c.into();
        }
        t
    };
    let block = &mut raw["blocks"][0];
    block.as_object_mut().expect("a block").remove("dynamic");
    block["entities"] = serde_json::json!([{
        "kind":"text", "id":1, "layerId":"", "attrs":{}, "color":"#00FF00", "p":{"x":0.0,"y":0.0},
        "text":"P1", "height":0.5, "rotation":0.0
    }]);
    let mut insert = raw["entities"][0].clone();
    insert.as_object_mut().expect("insert").remove("parameters");
    insert["id"] = 3.into();
    raw["entities"] =
        serde_json::json!([text(1, 0.0, Some("#FF0000")), text(2, 4.0, None), insert]);
    let painted = {
        let snapshot = kentos_commands::DocumentSnapshotV1::from_json(&raw.to_string())
            .expect("the drawing reads");
        let doc = crate::document::Document::new(snapshot, None).expect("opens");
        let mut spatial = Spatial::new();
        spatial.reload(&doc.model);
        let camera = Camera {
            metres_per_unit: 1.0,
            center: kentos_render_wgpu::Vec2::new(3.0, 3.0),
            scale: 40.0,
            width: 800.0,
            height: 600.0,
            twist: 0.0,
        };
        let view = camera.visible_bounds();
        let spots = spatial.labels(
            Vec2::new(view.min_x, view.min_y),
            Vec2::new(view.max_x, view.max_y),
            camera.scale,
        );
        let mut texts: Vec<(String, String)> =
            texts_on_screen(&doc.model, spots, camera, paper_colors())
                .into_iter()
                .filter(|t| !t.text.is_empty())
                .map(|t| (t.text, t.color.to_lowercase()))
                .collect();
        texts.sort();
        texts
    };
    assert_eq!(
        painted,
        [
            ("P1".to_owned(), "#00ff00".to_owned()),
            ("T1".to_owned(), "#ff0000".to_owned()),
            ("T2".to_owned(), "#c8a165".to_owned()),
        ]
    );
}

#[test]
fn the_sample_drawing_shows_its_texts_labels_and_dimensions() {
    let mut app = crate::files_testing::app_with_drawing();
    // Its texts and dimensions are on Çizim, hidden in the file.
    let _ = app.update(crate::app::Message::Run("layer.showAll"));
    let doc = &app.document.as_ref().expect("open").model;
    let mut spatial = Spatial::new();
    spatial.reload(doc);
    let extent = spatial.extent().expect("objects");
    let spots = spatial.labels(
        Vec2::new(extent.min_x, extent.min_y),
        Vec2::new(extent.max_x, extent.max_y),
        4.0,
    );
    assert!(!spots.is_empty());
    for slot in slots(&spots) {
        assert!(doc.get(slot).is_some());
    }
}
