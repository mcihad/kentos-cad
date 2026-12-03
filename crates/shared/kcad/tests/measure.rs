//! Sizes and times of a large drawing, for docs/adr/0025 (TODOS.md FILE-24 is
//! the full measurement): 100 000 objects, parcels of 20 vertices with
//! attributes, written as KCAD v2 and as v1 JSON, read back. Not a test of
//! correctness and not run by default:
//!
//!     cargo test --release -p kentos-kcad --test measure -- --ignored --nocapture

use std::collections::BTreeMap;
use std::time::Instant;

use kentos_kcad::contracts::{
    AngleUnit, AreaUnit, DocumentSnapshotV1, DocumentSnapshotV2, Entity, EntityBase, EntityId,
    LayerNode, LayerNodeType, LayerStyle, LineType, PathEntity, ProjectSettings, ProjectStyles,
    Vec2,
};

fn drawing(n: usize) -> DocumentSnapshotV2 {
    let mut entities = Vec::with_capacity(n);
    let mut uids = Vec::with_capacity(n);
    for i in 0..n {
        let (x0, y0) = (
            486_000.0 + (i % 300) as f64 * 31.7,
            4_420_000.0 + (i / 300) as f64 * 27.3,
        );
        let pts = (0..20)
            .map(|k| {
                let a = k as f64 / 20.0 * std::f64::consts::TAU;
                Vec2 {
                    x: x0 + 12.5 + 11.0 * kentos_num::cos(a),
                    y: y0 + 12.5 + 9.0 * kentos_num::sin(a),
                }
            })
            .collect();
        let attrs = BTreeMap::from([
            ("Ada".to_owned(), format!("{}", 100 + i / 50)),
            ("Parsel".to_owned(), format!("{}", i % 50 + 1)),
            ("Nitelik".to_owned(), "Arsa".to_owned()),
        ]);
        entities.push(Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: EntityBase {
                look: Default::default(),
                id: i as u32 + 1,
                layer_id: "parsel".into(),
                color: None,
                attrs,
                label: Some(format!("{}/{}", 100 + i / 50, i % 50 + 1)),
                symbol: None,
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
            },
            pts,
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        }));
        // A v7-shaped id: a fixed time, the version, the variant, then the object's number.
        let mut id = [
            0x01, 0x92, 0xf5, 0xa0, 0x7c, 0x3e, 0x70, 0x00, 0x80, 0, 0, 0, 0, 0, 0, 0,
        ];
        id[10..].copy_from_slice(&(i as u64 + 1).to_be_bytes()[2..]);
        uids.push(EntityId(id));
    }
    DocumentSnapshotV2 {
        dimension_sets: Vec::new(),
        casework: Vec::new(),
        constraints: Default::default(),
        format: "kentos.document".into(),
        version: 2,
        name: "Ölçüm".into(),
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
        layers: vec![LayerNode {
            mobile: None,
            source_crs: None,
            geometry: None,
            table_styles: Vec::new(),
            subtypes: None,
            contingents: Vec::new(),
            frozen: None,
            plot: None,
            id: "parsel".into(),
            name: "Parsel".into(),
            kind: LayerNodeType::Layer,
            visible: true,
            locked: false,
            expanded: true,
            style: LayerStyle {
                line_pattern: None,
                color: "#E06C75".into(),
                line_type: LineType::Continuous,
                line_weight: 0.35,
                fill: None,
                point: None,
                label: None,
                pick_interior: None,
                renderer: None,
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
        }],
        active_layer: "parsel".into(),
        entities,
        uids,
        styles: ProjectStyles::default(),
        blocks: Vec::new(),
        project_id: None,
        migrated_from: None,
        sheets: None,
        requests: Vec::new(),
        arrays: Vec::new(),
    }
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

#[test]
#[ignore = "a measurement, run by hand in release mode"]
fn a_large_drawing() {
    let doc = drawing(100_000);
    let t = Instant::now();
    let bytes = kentos_kcad::encode(&doc).expect("writes");
    let encode = ms(t);
    let t = Instant::now();
    let verified = kentos_kcad::encode_verified(&doc).expect("verifies");
    let encode_verified = ms(t);
    let t = Instant::now();
    let back = kentos_kcad::decode(&bytes).expect("reads");
    let decode = ms(t);
    assert_eq!(verified, bytes);
    assert_eq!(back.entities.len(), 100_000);
    let v1 = DocumentSnapshotV1 {
        format: "kentos.document".into(),
        version: 1,
        name: doc.name.clone(),
        settings: doc.settings.clone(),
        origin: doc.origin,
        home_view: None,
        layers: doc.layers.clone(),
        active_layer: doc.active_layer.clone(),
        entities: doc.entities.clone(),
        styles: doc.styles.clone(),
        blocks: Vec::new(),
    };
    let t = Instant::now();
    let json = serde_json::to_vec(&v1).expect("v1 JSON");
    let json_write = ms(t);
    let t = Instant::now();
    let text = std::str::from_utf8(&json).expect("UTF-8");
    let _ = DocumentSnapshotV1::from_json(text).expect("v1 reads");
    let json_read = ms(t);
    println!(
        "100 000 nesne (20 köşeli alan, 3 öznitelik, etiket): KCAD v2 {} bayt, v1 JSON {} bayt",
        bytes.len(),
        json.len()
    );
    println!(
        "v2 yazma {encode:.0} ms, doğrulamalı yazma {encode_verified:.0} ms, okuma {decode:.0} ms; v1 JSON yazma {json_write:.0} ms, okuma {json_read:.0} ms"
    );
}

#[test]
#[ignore = "a measurement, run by hand in release mode"]
fn a_large_drawing_through_the_browsers_columns() {
    // The browser's typed boundary (docs/adr/0030): what the formats worker does for a save
    // (columns in, bytes out, verified against the columns) and an open (bytes in, columns out).
    let doc = drawing(200_000);
    let t = Instant::now();
    let (head, cols) = kentos_kcad::split(doc.clone()).expect("splits");
    let split = ms(t);
    let t = Instant::now();
    let (entities, uids) = kentos_kcad::columns::unpack(&cols).expect("unpacks");
    let unpack = ms(t);
    let t = Instant::now();
    let bytes = kentos_kcad::encode(&doc).expect("writes");
    let encode = ms(t);
    let t = Instant::now();
    let back = kentos_kcad::decode(&bytes).expect("reads");
    let decode = ms(t);
    let t = Instant::now();
    assert_eq!(
        kentos_kcad::columns::differs(&cols, &back.entities, &back.uids),
        None
    );
    let differs = ms(t);
    let t = Instant::now();
    let _ = kentos_kcad::encode_columns(&head, &cols, &mut kentos_kcad::Quiet).expect("verified");
    let whole = ms(t);
    let t = Instant::now();
    let _ = kentos_kcad::encode_verified(&doc).expect("verified");
    let verified = ms(t);
    drop((entities, uids));
    println!(
        "200 000 nesne, {} bayt: sütunlara ayırma {split:.0} ms, sütunlardan çizim {unpack:.0} ms, yazma {encode:.0} ms, okuma {decode:.0} ms, sütunlarla karşılaştırma {differs:.0} ms; encode_columns bütünü {whole:.0} ms; encode_verified {verified:.0} ms",
        bytes.len()
    );
}
