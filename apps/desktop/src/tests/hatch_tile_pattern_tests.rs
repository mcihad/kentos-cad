//! SVG and raster tile patterns (usage review G30-35, docs/adr/9388): a pattern designed as the general library's tree
//! drawing in staggered rows, saved without PAT text, offered by Tarama, a parcel hatched with it; its DXF the tree as a
//! block inserted at each tile and the boundary, said in the report. `screens` draws the designer and the hatched parcel
//! into `.run/gui-evidence/kullanim-9388/`.

use serde_json::json;

use crate::app::{App, Message};
use crate::files_testing::{app_with_drawing, command, make_cad};
use crate::hatch_pattern_editor::{Edit, Kind};
use crate::hatch_patterns_window::Event as PatternsEvent;

const TREE: &str = "genel.svg.agac";

fn send(app: &mut App, e: PatternsEvent) {
    let _ = app.update(crate::hatch_patterns_window::msg(e));
}

/// The designer open on a new SVG tile pattern of trees, 4 mm on paper, 8 × 7 mm apart, staggered.
fn designing() -> App {
    let mut app = app_with_drawing();
    make_cad(&mut app);
    let _ = app.update(Message::Run("hatchPatterns.manage"));
    send(&mut app, PatternsEvent::NewPattern);
    for e in [
        Edit::Name("AGACLIK".into()),
        Edit::Description("Ağaçlık alan".into()),
        Edit::Kind(Kind::Svg),
        Edit::Asset(TREE.into()),
        Edit::Size("4".into()),
        Edit::Spacing(0, "8".into()),
        Edit::Spacing(1, "7".into()),
        Edit::Stagger(true),
    ] {
        send(&mut app, PatternsEvent::Editor(e));
    }
    app
}

/// The pattern saved and the drawing's parcel hatched with it at 1:1000.
fn hatched() -> App {
    let mut app = designing();
    send(&mut app, PatternsEvent::SaveEditor);
    send(&mut app, PatternsEvent::Close);
    let model = &app.document.as_ref().expect("a drawing").model;
    let parcel = model
        .entities()
        .find(|e| match e {
            kentos_commands::Entity::Polygon(_) => true,
            kentos_commands::Entity::Polyline(p) => p.closed,
            _ => false,
        })
        .map(|e| model.uid(kentos_domain::Slot(e.base().id)).expect("its id").to_string())
        .expect("the drawing's parcel");
    let made = command(
        &mut app,
        "cad.entities.hatch",
        json!({ "layerId": "parsel", "pattern": { "name": "AGACLIK" }, "region": { "kind": "objects", "uids": [parcel] } }),
    );
    assert!(made["output"]["created"][0].is_string(), "{made}");
    app
}

#[test]
fn a_tile_pattern_is_designed_saved_offered_and_hatched() {
    let app = designing();
    let editor = app
        .cad
        .hatch_patterns_window
        .as_ref()
        .and_then(|w| w.editor.clone())
        .expect("the designer");
    let def = editor.read().expect("a pattern");
    let tile = def.tile.as_ref().expect("a tile");
    assert_eq!(
        (tile.kind, tile.asset.as_str(), tile.size, tile.spacing, tile.stagger),
        (kentos_commands::PatternTileKind::Svg, TREE, 4.0, Some([8.0, 7.0]), true)
    );
    assert!(def.lines.is_empty(), "no families");
    let mut app = hatched();
    let saved = app.document.as_ref().expect("a drawing").settings().hatch_patterns.clone();
    assert_eq!(saved.len(), 1);
    assert!(saved[0].tile.is_some());
    // The hatch carries the tile and the paper's metres per millimetre at 1:1000.
    let model = &app.document.as_ref().expect("a drawing").model;
    let hatch = model
        .entities()
        .filter_map(|e| match e {
            kentos_commands::Entity::Hatch(h) if h.pattern.tile.is_some() => Some(h.clone()),
            _ => None,
        })
        .next()
        .expect("a tile hatch");
    assert_eq!(hatch.pattern.scale, Some(1.0));
    assert!(hatch.pattern.lines.is_none());
    let _ = app.update(Message::Run("tool.hatch"));
    assert!(app.session.option_choices("D").iter().any(|c| c.label == "AGACLIK (proje)"));
    let _ = app.update(Message::Run("tool.cancel"));

    // DXF: the trees a block inserted at each tile, the boundary a polyline, said.
    let doc = &app.document.as_ref().expect("a drawing").model;
    let all: Vec<&kentos_commands::Entity> = doc.entities().collect();
    let chosen = vec![("Tümü".to_owned(), all)];
    let input = kentos_headless::export::dxf_input(doc, &chosen);
    assert!(input.blocks.iter().any(|b| b.name.starts_with("KARO-agac-4")), "the tree's block");
    let inserts = input
        .entities
        .iter()
        .filter(|e| matches!(e, kentos_commands::Entity::Insert(_)))
        .count();
    assert!(inserts > 10, "a tree a tile: {inserts}");
    assert!(
        !input
            .entities
            .iter()
            .any(|e| matches!(e, kentos_commands::Entity::Hatch(h) if h.pattern.tile.is_some())),
        "no tile hatch left for DXF"
    );
    let note = input
        .notes
        .iter()
        .find(|n| n.what == "Sembol karolu tarama")
        .expect("said");
    assert!(note.reason.contains("blok"), "{}", note.reason);
    let (bytes, _) = kentos_formats::dxf::write_checked(&input).expect("writes");
    assert!(!bytes.is_empty());
}

#[test]
fn a_raster_tile_needs_an_image_and_a_lines_pattern_comes_back() {
    let mut app = designing();
    send(&mut app, PatternsEvent::Editor(Edit::Kind(Kind::Raster)));
    let editor = |app: &App| {
        app.cad
            .hatch_patterns_window
            .as_ref()
            .and_then(|w| w.editor.clone())
            .expect("the designer")
    };
    assert_eq!(editor(&app).read().unwrap_err(), "Karonun çizimini kitaplıktan seçin.", "another kind's drawing cleared");
    // A raster tile's spacing and stagger are an SVG's alone: not written.
    send(&mut app, PatternsEvent::Editor(Edit::Asset(TREE.into())));
    let def = editor(&app).read().expect("reads");
    let tile = def.tile.expect("a tile");
    assert_eq!((tile.spacing, tile.stagger), (None, false));
    // Kaydet refuses an SVG drawing as an image, said in the window.
    send(&mut app, PatternsEvent::SaveEditor);
    let said = app.cad.hatch_patterns_window.as_ref().and_then(|w| w.said.clone()).map(|s| s.1);
    assert!(said.is_some_and(|s| s.contains("türüne uymuyor")));
    // Back to families: the default family again.
    send(&mut app, PatternsEvent::Editor(Edit::Kind(Kind::Lines)));
    assert_eq!(editor(&app).read().expect("a lines pattern").lines.len(), 1);
}

/// The pictures: the designer on the tree tiles with its preview, and the parcel hatched with them.
#[test]
#[ignore = "pictures: cargo test -p kentos-desktop --lib hatch_tile_pattern_tests::screens -- --ignored --nocapture"]
fn screens() {
    crate::files_testing::usage_shots("9388", "01-karo-tasarlayici", designing);
    crate::files_testing::usage_shots("9388", "02-karo-tarama", || {
        let mut app = hatched();
        let _ = app.update(Message::WindowResized(iced::Size::new(1440.0, 900.0)));
        let _ = app.update(Message::Run("view.zoomExtents"));
        app
    });
}
