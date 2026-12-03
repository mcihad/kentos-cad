//! A large layer's styled parts (docs/adr/0121): built in runs of places,
//! one edit builds its own part again and leaves the others as they are, a
//! part left empty goes, a layer that reads `$sıra` stays one run, and the
//! parts drawn in the scene's order draw what the layer built whole draws.

use std::collections::BTreeMap;
use std::sync::Arc;

use kentos_commands::{
    AngleUnit, AreaUnit, DocumentSnapshotV1, Entity, EntityBase, LayerNode, LayerNodeType,
    LayerStyle, LineType, PathEntity, ProjectSettings, ProjectStyles, Vec2,
};
use kentos_domain::Slot;
use kentos_interaction::Spatial;
use kentos_native_style::StylePalette;
use kentos_native_style::batches::{DecodeOptions, decode};
use kentos_native_style::library::StyleLibrary;
use kentos_native_style::program::{BuildOptions, build_layer};
use kentos_render_wgpu::Bounds;
use kentos_render_wgpu::scene;
use kentos_render_wgpu::styled::{StyledLayerPart, StyledScene};
use serde_json::{Value, json};

use super::scene::{
    LeftOut, Look, PART_PLACES, PARTS_FROM, SMALL_PART_PLACES, SMALL_PARTS_FROM, SMALL_SPAN,
    StyledCache, construction_clip,
};
use crate::document::Document;

fn layer(id: &str, color: &str, renderer: Option<Value>) -> LayerNode {
    LayerNode {
        mobile: None,
        source_crs: None,
        geometry: None,
        table_styles: Vec::new(),
        subtypes: None,
        contingents: Vec::new(),
        frozen: None,
        plot: None,
        id: id.into(),
        name: id.into(),
        kind: LayerNodeType::Layer,
        visible: true,
        locked: false,
        expanded: true,
        style: LayerStyle {
            line_pattern: None,
            color: color.into(),
            line_type: LineType::Continuous,
            line_weight: 0.35,
            fill: Some("#E06C7533".into()),
            point: None,
            label: None,
            pick_interior: None,
            renderer,
            labels: None,
        },
        children: Vec::new(),
        snap: None,
        fields: Vec::new(),
        service: None,
        data: None,
        feed: None,
        time: None,
        scenario: None,
        replaces: None,
        actions: Vec::new(),
        card: None,
        compose: None,
        filter: None,
        rules: Vec::new(),
        indexes: Vec::new(),
        dataset: None,
        derivation: None,
        class_counts: None,
        origin: None,
    }
}

/// `n` square parcels on `parsel`, then ten two-bend roads on `yol`, in that document order.
fn drawing(n: usize, renderer: Option<Value>) -> Document {
    drawing_with(n, renderer, |_| {})
}

/// As `drawing`, its snapshot changed by `edit` before it opens.
fn drawing_with(
    n: usize,
    renderer: Option<Value>,
    edit: impl FnOnce(&mut DocumentSnapshotV1),
) -> Document {
    let mut entities = Vec::with_capacity(n + 10);
    let base = |id: u32, layer: &str| EntityBase {
        look: Default::default(),
        id,
        layer_id: layer.into(),
        color: None,
        attrs: BTreeMap::from([("Nitelik".to_owned(), "Arsa".to_owned())]),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    };
    for i in 0..n {
        let (x, y) = (
            486_000.0 + (i % 200) as f64 * 30.0,
            4_420_000.0 + (i / 200) as f64 * 30.0,
        );
        let pts = [(0.0, 0.0), (25.0, 0.0), (25.0, 25.0), (0.0, 25.0)]
            .iter()
            .map(|(dx, dy)| Vec2 {
                x: x + dx,
                y: y + dy,
            })
            .collect();
        entities.push(Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: base(i as u32 + 1, "parsel"),
            pts,
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }));
    }
    for i in 0..10 {
        let y = 4_420_000.0 + f64::from(i) * 100.0;
        entities.push(Entity::Polyline(PathEntity {
            space_separator: None,
            ms: None,
            base: base(n as u32 + i + 1, "yol"),
            pts: vec![
                Vec2 { x: 486_000.0, y },
                Vec2 {
                    x: 487_000.0,
                    y: y + 40.0,
                },
                Vec2 { x: 488_000.0, y },
            ],
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }));
    }
    let snapshot = DocumentSnapshotV1 {
        format: "kentos.document".into(),
        version: 1,
        name: "parcalar".into(),
        settings: ProjectSettings {
            map_srid: None,
            auto_select: None,
            edit_grouping: None,
            leader_styles: Vec::new(),
            wall_styles: Vec::new(),
            arch: None,
            line_type_scale: None,
            line_types: Vec::new(),
            length_style: None,
            xref_paths: Vec::new(),
            profile_files: Vec::new(),
            standard_docs: Vec::new(),
            approved_sheet_templates: Vec::new(),
            table_styles: Vec::new(),
            standard_exceptions: Vec::new(),
            review_notes: Vec::new(),
            heights: None,
            coordinate_epoch: None,
            working_elevation: None,
            road: None,
            map_work: None,
            map_survey: None,
            parcel_register: None,
            zoning_plan: None,
            survey_adjustments: Vec::new(),
            monitoring_reviews: Vec::new(),
            tool_layers: Vec::new(),
            pens: Vec::new(),
            named_ucs: Vec::new(),
            named_views: Vec::new(),
            view_templates: Vec::new(),
            forms: Vec::new(),
            relations: Vec::new(),
            join_views: Vec::new(),
            linear_events: Vec::new(),
            lineage: Vec::new(),
            source_bases: Vec::new(),
            ucs: None,
            srid: 5256,
            length_decimals: 3,
            area_decimals: 2,
            area_unit: AreaUnit::M2,
            angle_unit: AngleUnit::Grad,
            plot_scale: 1000.0,
            workspace: None,
            cad_work: None,
            drawing_font: None,
            drawing_unit: None,
            second_srid: None,
            custom_crs: None,
            second_custom_crs: None,
            datum_transforms: Vec::new(),
            layer_states: Vec::new(),
            survey: None,
            dimension_styles: Vec::new(),
            topology: None,
            annotation: None,
            text_styles: Vec::new(),
            connections: Vec::new(),
            networks: Vec::new(),
            variables: Vec::new(),
            address_locators: Vec::new(),
            domains: Vec::new(),
            hatch_patterns: Vec::new(),
            sources: Vec::new(),
        },
        origin: Vec2 {
            x: 486_000.0,
            y: 4_420_000.0,
        },
        home_view: None,
        // The top of the tree draws last: `parsel` over `yol`, which is the scene's first part.
        layers: vec![
            layer("parsel", "#E06C75", renderer),
            layer("yol", "#4E79A7", None),
        ],
        active_layer: "parsel".into(),
        entities,
        styles: ProjectStyles::default(),
        blocks: Vec::new(),
    };
    let mut snapshot = snapshot;
    edit(&mut snapshot);
    Document::new(snapshot, None).expect("opens")
}

const VIEW: Bounds = Bounds {
    min_x: 486_000.0,
    min_y: 4_420_000.0,
    max_x: 492_000.0,
    max_y: 4_422_000.0,
};

fn look(doc: &Document) -> Look {
    Look {
        line_types: Default::default(),
        palette: StylePalette::graphite(),
        symbol_scale: 1000.0,
        screen: false,
        hairlines: false,
        hold_weights: false,
        fixed_weights: false,
        weight_scale: 1.0,
        origin: scene::scene_origin(doc),
        view_build: Default::default(),
        view_colors: Default::default(),
        phasing: Default::default(),
        reading_unit: kentos_native_style::reading_unit(doc.model.settings()),
    }
}

fn scene_of(
    cache: &mut StyledCache,
    doc: &Document,
    spatial: &mut Spatial,
    library: &StyleLibrary,
) -> StyledScene {
    spatial.sync(&doc.model);
    cache.scene(
        1,
        &doc.model,
        spatial.store(),
        library,
        &look(doc),
        &VIEW,
        1.0,
        true,
        1,
    )
}

/// The scene's parts of `parsel`: every part after the first (`yol`, one run, drawn beneath).
fn parcel_parts(scene: &StyledScene) -> &[Arc<StyledLayerPart>] {
    &scene.layers[1..]
}

#[test]
fn a_large_layer_is_built_in_runs_of_places_and_a_small_one_whole() {
    let library = kentos_native_style::system::library();
    let n = PARTS_FROM + 2000;
    let doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    let runs = (n as u64).div_ceil(PART_PLACES) as usize;
    assert_eq!(scene.layers.len(), 1 + runs, "yol whole, parsel in runs");
    assert!(scene.order.is_some(), "the parts have their order");
    // A layer below the threshold draws its batches in turn: the first entries are yol's.
    let order = scene.order.as_ref().expect("order");
    let yol = scene.layers[0].batches().len();
    assert!(
        order[..yol]
            .iter()
            .enumerate()
            .all(|(i, &(l, b))| l == 0 && b as usize == i)
    );
    assert_eq!(
        order.len(),
        scene
            .layers
            .iter()
            .map(|l| l.batches().len())
            .sum::<usize>(),
        "every batch once"
    );
}

#[test]
fn one_edit_builds_its_part_again_and_the_others_stay() {
    let library = kentos_native_style::system::library();
    let n = PARTS_FROM + 2000;
    let mut doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    // A parcel of the second run moves by a metre.
    let slot = Slot(PART_PLACES as u32 + 100);
    let Some(Entity::Polygon(mut p)) = doc.model.get(slot).cloned() else {
        panic!("a parcel");
    };
    for v in &mut p.pts {
        v.x += 1.0;
    }
    assert!(doc.model.update(slot, Entity::Polygon(p)));
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(after.layers.len(), before.layers.len());
    assert!(
        Arc::ptr_eq(&after.layers[0], &before.layers[0]),
        "yol stays"
    );
    let (was, now) = (parcel_parts(&before), parcel_parts(&after));
    for (i, (a, b)) in was.iter().zip(now).enumerate() {
        assert_eq!(
            Arc::ptr_eq(a, b),
            i != 1,
            "part {i}: only the moved parcel's is built again"
        );
    }
    assert_eq!(
        cache.last_build.map(|(_, parts)| parts),
        Some(1),
        "one part built"
    );
}

#[test]
fn an_object_drawn_in_its_own_order_builds_its_layer_whole_and_back_in_parts() {
    // docs/adr/0260 §5: a layer with such an object is drawn whole, in that order; docs/adr/0742: an edit asks only
    // the parts it touched whether they hold one.
    let library = kentos_native_style::system::library();
    let n = PARTS_FROM + 2000;
    let mut doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let runs = (n as u64).div_ceil(PART_PLACES) as usize;
    assert_eq!(
        parcel_parts(&scene_of(&mut cache, &doc, &mut spatial, &library)).len(),
        runs
    );
    let slot = Slot(PART_PLACES as u32 + 100);
    let with = |order: Option<i32>, doc: &mut Document| {
        let mut e = doc.model.get(slot).cloned().expect("a parcel");
        e.base_mut().look.order = order;
        assert!(doc.model.update(slot, e));
    };
    with(Some(5), &mut doc);
    let whole = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(parcel_parts(&whole).len(), 1, "drawn whole");
    // An edit in another part keeps it whole.
    let other = Slot(10);
    let mut e = doc.model.get(other).cloned().expect("a parcel");
    e.base_mut().attrs.insert("Not".into(), "yeni".into());
    assert!(doc.model.update(other, e));
    assert_eq!(
        parcel_parts(&scene_of(&mut cache, &doc, &mut spatial, &library)).len(),
        1,
        "still whole"
    );
    with(None, &mut doc);
    assert_eq!(
        parcel_parts(&scene_of(&mut cache, &doc, &mut spatial, &library)).len(),
        runs,
        "in parts again"
    );
}

#[test]
fn a_part_left_empty_goes() {
    let library = kentos_native_style::system::library();
    let n = 2 * PART_PLACES as usize + 100;
    let mut doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(parcel_parts(&before).len(), 3);
    // The last run's hundred parcels are removed.
    let last: Vec<Slot> = (2 * PART_PLACES as u32 + 1..=n as u32).map(Slot).collect();
    assert_eq!(doc.model.remove(&last), 100);
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(parcel_parts(&after).len(), 2, "the empty part is gone");
    assert!(Arc::ptr_eq(
        &parcel_parts(&after)[0],
        &parcel_parts(&before)[0]
    ));
    assert!(Arc::ptr_eq(
        &parcel_parts(&after)[1],
        &parcel_parts(&before)[1]
    ));
}

#[test]
fn a_layer_that_reads_its_objects_places_stays_one_run() {
    let library = kentos_native_style::system::library();
    let renderer = json!({
        "type": "categorized",
        "expr": "$sıra % 2",
        "categories": [{
            "value": "1",
            "label": "Tek",
            "symbols": { "line": { "type": "line", "layers": [
                { "id": "t", "type": "simpleLine", "color": "fg", "width": 0.35 }
            ] } }
        }],
        "other": { "line": { "type": "line", "layers": [
            { "id": "o", "type": "simpleLine", "color": "fgDim", "width": 0.18 }
        ] } }
    });
    let doc = drawing(PARTS_FROM + 2000, Some(renderer));
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(
        scene.layers.len(),
        2,
        "parsel is one run: $sıra counts the whole layer"
    );
    assert!(scene.order.is_none(), "no layer in parts");
}

/// plan/render.md RM-11: the markers a path left out over its limit are said once for the layer, never dropped unseen.
#[test]
fn the_markers_a_layer_left_out_are_said_once() {
    let library = kentos_native_style::system::library();
    // A dot every 0.05 mm round a 25 m parcel: 2 000 000 places, the limit's 1 000 000 drawn.
    let renderer = json!({ "type": "single", "symbols": { "fill": { "type": "fill", "layers": [{
        "id": "t", "type": "markerLine", "unit": "m", "placement": "interval", "interval": 0.00005,
        "marker": { "type": "marker", "layers": [
            { "id": "d", "type": "shape", "shape": "circle", "size": 0.01, "fill": "fg" }
        ] }
    }] } } });
    let doc = drawing(1, Some(renderer));
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    let said = cache.take_dropped();
    assert_eq!(said.len(), 1, "{said:?}");
    let (name, kind, left) = &said[0];
    assert_eq!((name.as_str(), *kind), ("parsel", LeftOut::Markers));
    let carried: u64 = scene.layers.iter().map(|l| l.markers_left()).sum();
    assert_eq!(carried, *left, "the scene's parts carry the count");
    assert!((999_990..=1_000_010).contains(left), "{left}");
    // Said once: the next scene of the same layer says nothing.
    scene_of(&mut cache, &doc, &mut spatial, &library);
    assert!(cache.take_dropped().is_empty());
}

/// plan/render.md RM-19: a layer whose markers cut another (a mask by its markers' boxes, docs/adr/0226 §3) keeps its
/// parts' numbers for the mask to read on the CPU; every other layer's parts let them go once the GPU has them.
#[test]
fn a_mask_s_source_keeps_its_numbers_and_the_rest_let_them_go() {
    let library = kentos_native_style::system::library();
    let doc = drawing_with(1, None, |s| {
        s.layers[0].compose = Some(kentos_commands::LayerCompose {
            mask: Some(kentos_commands::LayerMask {
                labels: false,
                markers: true,
                size: 1.0,
                targets: vec!["yol".into()],
            }),
            ..Default::default()
        });
    });
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert_eq!(scene.layers.len(), 2, "yol beneath, parsel over it");
    assert!(scene.layers[0].lets_numbers_go(), "yol lets its numbers go");
    assert!(
        !scene.layers[1].lets_numbers_go(),
        "parsel cuts yol with its markers: it keeps them"
    );
}

#[test]
fn the_parts_draw_what_the_layer_built_whole_draws() {
    parts_draw_whole(PARTS_FROM + 2000);
}

/// docs/adr/8051 §4: a smaller layer in runs of 512 draws what it draws whole too.
#[test]
fn the_shorter_parts_draw_what_the_layer_built_whole_draws() {
    parts_draw_whole(4400);
}

fn parts_draw_whole(n: usize) {
    let library = kentos_native_style::system::library();
    let doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    // The layer built whole, as the cache builds a part.
    let look = look(&doc);
    let names = |id: &str| id.to_owned();
    let opts = BuildOptions {
        line_types: None,
        layer_styles: None,
        origin: look.origin,
        plot_scale: look.symbol_scale,
        screen: look.screen,
        hairlines: look.hairlines,
        screen_widths: false,
        clip: Some(construction_clip(&VIEW)),
        library: &library,
        layer_name: &names,
        view: Default::default(),
        frame: None,
        reading_unit: look.reading_unit,
    };
    let entities: Vec<&Entity> = doc.model.by_layer("parsel").collect();
    let node = doc.model.layers().get("parsel").expect("parsel").clone();
    let (_, batches) = build_layer(spatial.store(), &node.style, &entities, &opts).expect("built");
    let whole = decode(
        batches,
        &DecodeOptions {
            palette: &look.palette,
            plot_scale: look.symbol_scale,
            library: &library,
            view: Default::default(),
            hold_weights: false,
            fixed_weights: false,
            weight_scale: 1.0,
            text_outlines: None,
        },
    )
    .expect("decoded");
    // What the scene draws of parsel, a batch's parts one after another.
    let mut drawn: Vec<(u64, Vec<f32>)> = Vec::new();
    for &(l, b) in scene.order.as_ref().expect("order").iter() {
        if l == 0 {
            continue;
        }
        let part = scene.layers[l as usize].to_layer();
        let batch = &part.batches[b as usize];
        let data = &part.data[batch.range.clone()];
        match drawn.last_mut() {
            Some((key, numbers)) if *key == batch.key => numbers.extend_from_slice(data),
            _ => drawn.push((batch.key, data.to_vec())),
        }
    }
    assert_eq!(
        drawn.len(),
        whole.batches.len(),
        "the whole layer's batches"
    );
    for (i, ((key, numbers), batch)) in drawn.iter().zip(&whole.batches).enumerate() {
        assert_eq!(*key, batch.key, "batch {i} in its place");
        let want = &whole.data[batch.range.clone()];
        assert!(
            numbers.len() == want.len()
                && numbers
                    .iter()
                    .zip(want)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
            "batch {i}: the same numbers in the same order"
        );
    }
}

#[test]
fn a_changed_definition_draws_its_inserts_again() {
    let library = kentos_native_style::system::library();
    let mut doc = drawing(10, None);
    let block: kentos_commands::BlockDefinition = serde_json::from_value(json!({
        "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001", "name": "Rögar", "base": { "x": 0, "y": 0 },
        "entities": [{ "kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": { "x": -2, "y": 0 }, "b": { "x": 2, "y": 0 } }]
    }))
    .expect("a definition");
    doc.model.add_block(block.clone()).expect("defined");
    let insert: Entity = serde_json::from_value(json!({
        "kind": "insert", "id": 0, "layerId": "yol", "attrs": {}, "block": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0001",
        "p": { "x": 486_500.0, "y": 4_420_500.0 }, "scale": 1.0, "rotation": 0.0
    }))
    .expect("an insert");
    doc.model.add(insert).expect("placed");
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    // A new base point: the insert draws its line elsewhere.
    let moved = kentos_commands::BlockDefinition {
        base: Vec2 { x: 5.0, y: 5.0 },
        ..block
    };
    assert!(doc.model.update_block(moved).expect("changed"));
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert!(
        !Arc::ptr_eq(&after.layers[0], &before.layers[0]),
        "yol, which holds the insert, is built again"
    );
    assert!(
        Arc::ptr_eq(&after.layers[1], &before.layers[1]),
        "parsel, which does not, stays"
    );
}

/// A block's object takes the insert's own line type and transparency (BYBLOCK), one that follows its layer that
/// layer's line type (docs/adr/0312 §4).
#[test]
fn a_block_s_pieces_take_the_insert_s_line_type_and_transparency() {
    let library = kentos_native_style::system::library();
    let mut doc = drawing(1, None);
    let block: kentos_commands::BlockDefinition = serde_json::from_value(json!({
        "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0002", "name": "Kapı", "base": { "x": 0, "y": 0 },
        "entities": [
            { "kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": { "x": -2, "y": 0 }, "b": { "x": 2, "y": 0 } },
            { "kind": "line", "id": 2, "layerId": "parsel", "attrs": {}, "byLayer": ["lineType", "transparency"],
              "a": { "x": 0, "y": -2 }, "b": { "x": 0, "y": 2 } }
        ]
    }))
    .expect("a definition");
    doc.model.add_block(block).expect("defined");
    let insert: Entity = serde_json::from_value(json!({
        "kind": "insert", "id": 0, "layerId": "yol", "attrs": {}, "block": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0002",
        "p": { "x": 486_500.0, "y": 4_420_500.0 }, "scale": 1.0, "rotation": 0.0,
        "lineType": "dashed", "transparency": 0.5
    }))
    .expect("an insert");
    doc.model.add(insert).expect("placed");
    let mut spatial = Spatial::of(&doc.model);
    spatial.sync(&doc.model);
    let look = look(&doc);
    let names = |id: &str| id.to_owned();
    let styles: std::collections::HashMap<String, LayerStyle> = ["yol", "parsel"]
        .iter()
        .map(|id| {
            let n = doc.model.layers().get(id).expect("a layer");
            ((*id).to_owned(), n.style.clone())
        })
        .collect();
    let opts = BuildOptions {
        line_types: None,
        layer_styles: Some(&styles),
        origin: look.origin,
        plot_scale: look.symbol_scale,
        screen: look.screen,
        hairlines: look.hairlines,
        screen_widths: false,
        clip: Some(construction_clip(&VIEW)),
        library: &library,
        layer_name: &names,
        view: Default::default(),
        frame: None,
        reading_unit: look.reading_unit,
    };
    let entities: Vec<&Entity> = doc
        .model
        .by_layer("yol")
        .filter(|e| matches!(e, Entity::Insert(_)))
        .collect();
    let node = doc.model.layers().get("yol").expect("yol").clone();
    let call =
        kentos_native_style::program::layer_call(&node.style, &entities, &opts, spatial.store());
    let program: Value = serde_json::from_str(&call.program).expect("a program");
    let set = |i: usize| program["sets"][call.pieces[i] as usize].to_string();
    assert_eq!(call.pieces.len(), 2);
    assert!(
        set(0).contains("\"dash\":["),
        "the plain piece is dashed: {}",
        set(0)
    );
    assert!(
        set(0).contains("\"opacity\":0.5"),
        "and half seen: {}",
        set(0)
    );
    assert!(
        !set(1).contains("\"dash\":["),
        "the piece on parsel keeps its layer's continuous line: {}",
        set(1)
    );
    assert!(
        !set(1).contains("\"opacity\""),
        "and its layer's opacity: {}",
        set(1)
    );
}

/// A solid, a gradient and a lined hatch with their own transparency are drawn that much seen: their fill takes the
/// opacity like a line (docs/adr/0332 §1).
#[test]
fn a_hatch_s_fill_takes_its_transparency() {
    let library = kentos_native_style::system::library();
    let mut doc = drawing(1, None);
    let ring = json!([{ "x": 486_500.0, "y": 4_420_500.0 }, { "x": 486_510.0, "y": 4_420_500.0 },
                      { "x": 486_510.0, "y": 4_420_510.0 }, { "x": 486_500.0, "y": 4_420_510.0 }]);
    for pattern in [
        json!({ "type": "solid", "angle": 0, "spacing": 1 }),
        json!({ "type": "gradient", "angle": 0, "spacing": 1,
                "gradient": { "shape": "linear", "inverted": false, "color2": "#FFFFFF" } }),
        json!({ "type": "lines", "angle": 45, "spacing": 1 }),
    ] {
        let hatch: Entity = serde_json::from_value(json!({
            "kind": "hatch", "id": 0, "layerId": "yol", "attrs": {}, "ring": ring, "holes": [],
            "pattern": pattern, "transparency": 0.4
        }))
        .expect("a hatch");
        doc.model.add(hatch).expect("hatched");
    }
    let mut spatial = Spatial::of(&doc.model);
    spatial.sync(&doc.model);
    let look = look(&doc);
    let names = |id: &str| id.to_owned();
    let node = doc.model.layers().get("yol").expect("yol").clone();
    let styles: std::collections::HashMap<String, LayerStyle> =
        [("yol".to_owned(), node.style.clone())]
            .into_iter()
            .collect();
    let opts = BuildOptions {
        line_types: None,
        layer_styles: Some(&styles),
        origin: look.origin,
        plot_scale: look.symbol_scale,
        screen: look.screen,
        hairlines: look.hairlines,
        screen_widths: false,
        clip: Some(construction_clip(&VIEW)),
        library: &library,
        layer_name: &names,
        view: Default::default(),
        frame: None,
        reading_unit: look.reading_unit,
    };
    let entities: Vec<&Entity> = doc
        .model
        .by_layer("yol")
        .filter(|e| matches!(e, Entity::Hatch(_)))
        .collect();
    assert_eq!(entities.len(), 3);
    let call =
        kentos_native_style::program::layer_call(&node.style, &entities, &opts, spatial.store());
    let program: Value = serde_json::from_str(&call.program).expect("a program");
    for (i, kind) in ["solid", "gradient", "lines"].iter().enumerate() {
        let set = program["sets"][call.objects[4 * i + 2] as usize].to_string();
        assert!(
            set.contains("\"opacity\":0.6"),
            "the {kind} hatch is 60 % seen: {set}"
        );
    }
}

/// The view zoomed far in past the construction lines' box (twenty views' width, docs/adr/1068 §5): with none in the
/// drawing only the box follows and the scene is the one built; with one, its part is clipped again.
#[test]
fn a_far_zoom_builds_again_only_for_construction_lines() {
    let library = kentos_native_style::system::library();
    let zoomed = Bounds {
        min_x: 488_900.0,
        min_y: 4_420_950.0,
        max_x: 489_100.0,
        max_y: 4_421_050.0,
    };
    let scene_at =
        |cache: &mut StyledCache, doc: &Document, spatial: &mut Spatial, view: &Bounds| {
            spatial.sync(&doc.model);
            cache.scene(
                1,
                &doc.model,
                spatial.store(),
                &library,
                &look(doc),
                view,
                1.0,
                false,
                1,
            )
        };
    for with_line in [false, true] {
        let mut doc = drawing(200, None);
        if with_line {
            let mut base = doc.model.get(Slot(1)).expect("a parcel").base().clone();
            base.id = 0;
            let line = Entity::Xline(kentos_commands::ConstructionEntity {
                base,
                p: Vec2 {
                    x: 489_000.0,
                    y: 4_421_000.0,
                },
                dir: Vec2 { x: 1.0, y: 0.5 },
            });
            assert!(doc.model.add(line).is_ok(), "the line is added");
        }
        let mut spatial = Spatial::of(&doc.model);
        let mut cache = StyledCache::default();
        let before = scene_at(&mut cache, &doc, &mut spatial, &VIEW);
        cache.last_build = None;
        let after = scene_at(&mut cache, &doc, &mut spatial, &zoomed);
        assert_eq!(
            cache.last_build.is_some(),
            with_line,
            "built again: {with_line}"
        );
        if !with_line {
            assert_eq!(after.layers.len(), before.layers.len());
            assert!(
                after
                    .layers
                    .iter()
                    .zip(&before.layers)
                    .all(|(a, b)| Arc::ptr_eq(a, b)),
                "the same parts"
            );
            // The box followed the view: the next frame there is a comparison too.
            scene_at(&mut cache, &doc, &mut spatial, &zoomed);
            assert!(cache.last_build.is_none());
        }
    }
}

/// docs/adr/8051 §4: a storey of 4 400 objects is built in runs of 512 places, and an edit builds its run again; below
/// half of 1 024 objects it is whole again. A layer of as many objects scattered among another layer's is whole.
#[test]
fn a_smaller_layer_whose_objects_lie_close_is_built_in_shorter_runs() {
    let library = kentos_native_style::system::library();
    let n = 4400;
    let mut doc = drawing(n, None);
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    let runs = (n as u64).div_ceil(SMALL_PART_PLACES) as usize;
    assert_eq!(parcel_parts(&before).len(), runs, "parsel in runs of 512");
    let slot = Slot(SMALL_PART_PLACES as u32 + 100);
    let Some(Entity::Polygon(mut p)) = doc.model.get(slot).cloned() else {
        panic!("a parcel");
    };
    for v in &mut p.pts {
        v.x += 1.0;
    }
    assert!(doc.model.update(slot, Entity::Polygon(p)));
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    for (i, (a, b)) in parcel_parts(&before)
        .iter()
        .zip(parcel_parts(&after))
        .enumerate()
    {
        assert_eq!(
            Arc::ptr_eq(a, b),
            i != 1,
            "part {i}: only the moved parcel's is built again"
        );
    }
    assert_eq!(
        cache.last_build.map(|(_, parts)| parts),
        Some(1),
        "one part built"
    );
    // Down to 600 objects it stays in runs; below 512 it is whole.
    let gone: Vec<Slot> = (601..=n as u32).map(Slot).collect();
    assert_eq!(doc.model.remove(&gone), gone.len());
    assert_eq!(
        parcel_parts(&scene_of(&mut cache, &doc, &mut spatial, &library)).len(),
        2
    );
    let gone: Vec<Slot> = (101..=600).map(Slot).collect();
    assert_eq!(doc.model.remove(&gone), gone.len());
    assert_eq!(
        parcel_parts(&scene_of(&mut cache, &doc, &mut spatial, &library)).len(),
        1,
        "whole"
    );
    // A layer of SMALL_PARTS_FROM objects spread over more than SMALL_SPAN places: whole.
    let mut doc = drawing(SMALL_SPAN as usize + 2 * SMALL_PARTS_FROM, None);
    let moved: Vec<(Slot, Entity)> = (1..=SMALL_SPAN as u32 + 2 * SMALL_PARTS_FROM as u32)
        .filter(|i| i % 16 != 1)
        .map(|i| {
            let mut e = doc.model.get(Slot(i)).cloned().expect("a parcel");
            e.base_mut().layer_id = "yol".into();
            (Slot(i), e)
        })
        .collect();
    assert_eq!(
        doc.model.update_many(moved, "Katman"),
        (SMALL_SPAN as usize + 2 * SMALL_PARTS_FROM) / 16 * 15
    );
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let scene = scene_of(&mut cache, &doc, &mut spatial, &library);
    assert!(doc.model.count("parsel") >= SMALL_PARTS_FROM);
    // yol is large and in runs of 4096; parsel, its objects one in sixteen, whole.
    assert!(doc.model.count("yol") >= PARTS_FROM);
    let yol: std::collections::BTreeSet<u64> = doc
        .model
        .layer_slots("yol")
        .map(|(place, _)| place / PART_PLACES)
        .collect();
    assert_eq!(
        scene.layers.len(),
        yol.len() + 1,
        "yol in runs, parsel whole"
    );
}

/// A table on the layer: 40 rows of five cells, at (486 100, 4 420 400).
fn with_table(doc: &mut Document) -> Slot {
    let rows: Vec<Vec<String>> = (0..40)
        .map(|i| (0..5).map(|j| format!("{i}.{j}")).collect())
        .collect();
    let table: Entity = serde_json::from_value(json!({
        "kind": "table", "id": 0, "layerId": "parsel", "attrs": {},
        "p": { "x": 486_100.0, "y": 4_420_400.0 }, "rotation": 0.0, "height": 2.5,
        "rows": vec![6.0; 40], "columns": vec![20.0; 5], "cells": rows
    }))
    .expect("a table");
    doc.model.add(table).expect("placed")
}

/// docs/adr/8051 §4: a table whose words alone change (a schedule's rows written again) leaves its part as it was;
/// a row taller builds it again. The style engine draws its lines, the labels its words.
#[test]
fn a_table_whose_words_alone_changed_leaves_its_part() {
    let library = kentos_native_style::system::library();
    for n in [100, 4400] {
        let mut doc = drawing(n, None);
        let slot = with_table(&mut doc);
        let mut spatial = Spatial::of(&doc.model);
        let mut cache = StyledCache::default();
        let before = scene_of(&mut cache, &doc, &mut spatial, &library);
        let Some(Entity::Table(mut t)) = doc.model.get(slot).cloned() else {
            panic!("the table");
        };
        t.cells[3][2] = "değişti".into();
        assert!(doc.model.update(slot, Entity::Table(t.clone())));
        let after = scene_of(&mut cache, &doc, &mut spatial, &library);
        assert_eq!(after.layers.len(), before.layers.len());
        for (i, (a, b)) in before.layers.iter().zip(&after.layers).enumerate() {
            assert!(Arc::ptr_eq(a, b), "{n}: part {i} stays");
        }
        // Undone, the words as they were: nothing again.
        doc.model.undo();
        let undone = scene_of(&mut cache, &doc, &mut spatial, &library);
        assert!(
            before
                .layers
                .iter()
                .zip(&undone.layers)
                .all(|(a, b)| Arc::ptr_eq(a, b)),
            "{n}: undone"
        );
        // A row taller: its lines move, its part is built again.
        t.rows[3] = 9.0;
        assert!(doc.model.update(slot, Entity::Table(t)));
        let taller = scene_of(&mut cache, &doc, &mut spatial, &library);
        let rebuilt = before
            .layers
            .iter()
            .zip(&taller.layers)
            .filter(|(a, b)| !Arc::ptr_eq(a, b))
            .count();
        assert_eq!(rebuilt, 1, "{n}: the table's part again");
    }
}

/// plan/render.md RM-24: a deep view's scene builds only the objects its box meets, and splits their edges where they
/// cross the box's edge, so the pieces in the view have their ends near it.
#[test]
fn a_deep_view_builds_the_objects_its_box_meets_split_at_its_edge() {
    use kentos_native_style::batches::BatchKind;
    let library = kentos_native_style::system::library();
    let doc = drawing(400, None);
    let mut spatial = Spatial::of(&doc.model);
    spatial.sync(&doc.model);
    // The numbers the strokes of a scene hold: as many as its segments, six a segment.
    let strokes = |scene: &StyledScene| -> usize {
        scene
            .layers
            .iter()
            .flat_map(|p| p.batches())
            .filter(|b| matches!(b.kind, BatchKind::Stroke { .. }))
            .map(|b| b.range.len())
            .sum()
    };
    let deep_scene = |deep: Bounds| {
        let mut cache = StyledCache::default();
        cache.set_only(Some(deep));
        let mut l = look(&doc);
        l.view_build.deep = Some(kentos_native_style::Deep {
            bounds: deep,
            tolerance: 1e-3,
        });
        let view = Bounds {
            min_x: deep.min_x + 0.4,
            min_y: deep.min_y + 0.4,
            max_x: deep.max_x - 0.4,
            max_y: deep.max_y - 0.4,
        };
        cache.scene(
            1,
            &doc.model,
            spatial.store(),
            &library,
            &l,
            &view,
            1000.0,
            true,
            1,
        )
    };
    let whole = StyledCache::default().scene(
        1,
        &doc.model,
        spatial.store(),
        &library,
        &look(&doc),
        &VIEW,
        1.0,
        true,
        1,
    );
    // In the first parcel, clear of its edges and of the first road below it: the parcel and the road, whose box
    // meets it, as they are.
    let inside = deep_scene(Bounds {
        min_x: 486_010.0,
        min_y: 4_420_010.0,
        max_x: 486_012.0,
        max_y: 4_420_012.0,
    });
    // Across the parcel's lower edge, which the road crosses too: each split once more on both sides.
    let across = deep_scene(Bounds {
        min_x: 486_011.5,
        min_y: 4_419_999.0,
        max_x: 486_013.5,
        max_y: 4_420_001.0,
    });
    let (w, i, a) = (strokes(&whole), strokes(&inside), strokes(&across));
    assert!(
        i > 0 && i * 50 < w,
        "the deep scene holds the parcel and the road alone: {i} of {w}"
    );
    // Parcel 4 + road 2 segments; split, parcel 6 + road 4.
    assert_eq!(i / 6 * 10, a / 6 * 6, "{i} → {a}");
}

/// What a scene draws: each part's batches in turn, their keys and numbers (as bits, NaN included).
fn drawn_of(scene: &StyledScene) -> Vec<(u64, Vec<u32>)> {
    scene
        .layers
        .iter()
        .flat_map(|part| {
            let layer = part.to_layer();
            layer
                .batches
                .iter()
                .map(|b| {
                    (
                        b.key,
                        layer.data[b.range.clone()]
                            .iter()
                            .map(|v| v.to_bits())
                            .collect(),
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The openings' drawing (fixtures/kcad/v2/openings.json): a 6 m wall (slot 1, layer duvar), a door (slot 2) and a window
/// (slot 3) on it (layer kapi), an opening whose wall is gone (slot 4).
fn openings() -> Document {
    let snapshot: kentos_commands::DocumentSnapshotV2 = serde_json::from_str(include_str!(
        "../../../../../fixtures/kcad/v2/openings.json"
    ))
    .expect("the openings' drawing");
    Document::from_v2(snapshot, None).expect("opens")
}

/// What the cache that drew `doc` draws after `edit`, against what a new cache draws of it (plan/render.md RM-16, docs/adr
/// 9221): every object whose drawing the edit changes is built again, whatever changed it, at once.
fn draws_as_new(mut doc: Document, what: &str, edit: impl FnOnce(&mut Document)) {
    let library = kentos_native_style::system::library();
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    edit(&mut doc);
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    let fresh = scene_of(
        &mut StyledCache::default(),
        &doc,
        &mut Spatial::of(&doc.model),
        &library,
    );
    assert_ne!(
        drawn_of(&after),
        drawn_of(&before),
        "{what}: the drawing changed"
    );
    assert_eq!(
        drawn_of(&after),
        drawn_of(&fresh),
        "{what}: drawn as a new cache draws it"
    );
}

/// The owner, 24 November 2026: “pencere koyuyoruz ama görünmüyor, zoom yapınca ancak gözüküyor”. Every edit to the
/// openings' drawing draws at once what a new cache draws: the walls' gaps come from their doors and windows, a wall's
/// corners from the walls it joins, neither from the wall's own source (docs/adr/0340, 0341).
#[test]
fn every_edit_of_walls_and_openings_draws_as_a_new_cache_draws() {
    let v = |x: f64, y: f64| kentos_commands::Vec2 { x, y };
    draws_as_new(openings(), "a door taken off", |doc| {
        assert_eq!(doc.model.remove(&[Slot(2)]), 1);
    });
    draws_as_new(openings(), "a window put on", |doc| {
        let Some(Entity::Opening(mut w)) = doc.model.get(Slot(3)).cloned() else {
            panic!("a window");
        };
        w.opening.at = 5.2;
        w.opening.number = Some("P2".into());
        doc.model.add(Entity::Opening(w)).expect("added");
    });
    draws_as_new(openings(), "the wall moved", |doc| {
        let Some(Entity::Wall(mut wall)) = doc.model.get(Slot(1)).cloned() else {
            panic!("a wall");
        };
        for p in &mut wall.wall.pts {
            p.y += 0.5;
        }
        assert!(doc.model.update(Slot(1), Entity::Wall(wall)));
    });
    draws_as_new(openings(), "a wall joined at its end", |doc| {
        let Some(Entity::Wall(mut wall)) = doc.model.get(Slot(1)).cloned() else {
            panic!("a wall");
        };
        wall.wall.pts = vec![v(6.0, 0.0), v(6.0, 4.0)];
        doc.model.add(Entity::Wall(wall)).expect("added");
    });
    draws_as_new(openings(), "a door moved, then the move undone", |doc| {
        let Some(Entity::Opening(mut door)) = doc.model.get(Slot(2)).cloned() else {
            panic!("a door");
        };
        let at = door.opening.at;
        door.opening.at += 1.0;
        assert!(doc.model.update(Slot(2), Entity::Opening(door.clone())));
        door.opening.at = at + 2.0;
        assert!(doc.model.update(Slot(2), Entity::Opening(door)));
        assert!(doc.model.undo().is_some(), "undone");
    });
}

/// docs/adr/0341 §2: a wall's gaps come from its doors and windows, its own source the same. A door moved along its wall
/// (on another layer) draws the wall again at once, as a new cache draws it, not only after a zoom rebuilds the walls
/// (the owner, 24 November 2026: a window put on a wall did not show until the view was zoomed or moved).
#[test]
fn a_door_moved_along_its_wall_draws_the_wall_again() {
    let library = kentos_native_style::system::library();
    let mut doc = openings();
    let mut spatial = Spatial::of(&doc.model);
    let mut cache = StyledCache::default();
    let before = scene_of(&mut cache, &doc, &mut spatial, &library);
    // The door (slot 2, layer kapi) moves a metre along the wall (slot 1, layer duvar).
    let Some(Entity::Opening(mut door)) = doc.model.get(Slot(2)).cloned() else {
        panic!("a door");
    };
    door.opening.at += 1.0;
    assert!(doc.model.update(Slot(2), Entity::Opening(door)));
    let after = scene_of(&mut cache, &doc, &mut spatial, &library);
    let fresh = scene_of(
        &mut StyledCache::default(),
        &doc,
        &mut Spatial::of(&doc.model),
        &library,
    );
    assert_ne!(drawn_of(&after), drawn_of(&before), "the wall's gap moved");
    assert_eq!(
        drawn_of(&after),
        drawn_of(&fresh),
        "drawn as a new cache draws it"
    );
}
