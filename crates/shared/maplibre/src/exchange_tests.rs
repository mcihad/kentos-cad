//! The crate's `exchange_tests` (kept in their own file; plan/bakim.md BK-40).

use super::*;

#[test]
fn maplibre_does_what_the_profile_says() {
    let mut sources = Map::new();
    sources.insert(
        "k".into(),
        json!({ "type": "geojson", "data": "k.geojson" }),
    );
    let wrong = kentos_formats::style_exchange::check("maplibre", &|renderer, kinds| {
        let l = LayerIn {
            id: "k",
            name: "Katman",
            renderer,
            kinds,
            opacity: 1.0,
            source: "k",
            source_layer: None,
            label: None,
            labels: None,
        };
        let w = write("Profil", &[l], &sources, None, &|_| None);
        let back = parse(&w.json).ok().and_then(|style| {
            let all: Vec<&StyleLayer> = style.layers.iter().collect();
            renderer_of(&all)
                .ok()
                .map(|r| r.renderer)
                .filter(|r| !r.is_null())
        });
        (w.lost, back)
    });
    assert!(wrong.is_empty(), "{wrong:#?}");
}
