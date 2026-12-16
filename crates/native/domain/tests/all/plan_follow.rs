//! The zoning plan follows its roads (docs/adr/9255 §8): a road drawn, moved or deleted works the blocks out again in
//! the same undo step; a block keeps its object and its decision where it stays, a divided one gives its decision to
//! both halves; a block reshaped by hand becomes an area of its own, unless the whole plan moved.

use kentos_domain::contracts::{DocumentSnapshotV1, Entity, PlanPart};
use kentos_domain::{Document, Slot};
use serde_json::{Value, json};

/// A boundary 200 × 100 m on layer `a` (1), and `more`.
fn drawing(more: Vec<Value>) -> Document {
    let mut entities = vec![
        json!({"kind":"polygon","id":1,"layerId":"a","attrs":{},"planPart":"boundary",
        "pts":[{"x":0,"y":0},{"x":200,"y":0},{"x":200,"y":100},{"x":0,"y":100}]}),
    ];
    entities.extend(more);
    let snapshot = json!({"format":"kentos.document","version":1,"name":"İmar planı","settings":{"srid":5254,
        "lengthDecimals":3,"areaDecimals":2,"areaUnit":"m2","angleUnit":"grad","plotScale":1000},
        "origin":{"x":0,"y":0},"layers":[{"id":"a","name":"A","type":"layer","visible":true,"locked":false,
        "expanded":true,"style":{"color":"fg","lineType":"continuous","lineWeight":0.18},"children":[]}],
        "activeLayer":"a","entities":entities,"styles":{"items":[],"categories":[]}});
    Document::from_snapshot(DocumentSnapshotV1::from_json(&snapshot.to_string()).expect("reads"))
        .expect("opens")
}

/// A road of the plan from `a` to `b`, `width` wide.
fn road(a: (f64, f64), b: (f64, f64), width: f64) -> Entity {
    serde_json::from_value(json!({"kind":"polyline","id":0,"layerId":"a",
        "attrs":{"Genislik": width.to_string()},"planPart":"road",
        "pts":[{"x":a.0,"y":a.1},{"x":b.0,"y":b.1}]}))
    .expect("a road")
}

fn part(e: &Entity) -> Option<PlanPart> {
    e.base().look.plan_part
}

/// The blocks, by slot, with their areas, the leftmost lowest first.
fn blocks(doc: &Document) -> Vec<(Slot, f64, (f64, f64))> {
    let mut out: Vec<(Slot, f64, (f64, f64))> = doc
        .entities()
        .filter(|e| part(e) == Some(PlanPart::Block))
        .filter_map(|e| match e {
            Entity::Polygon(p) => {
                let n = p.pts.len();
                let twice: f64 = (0..n)
                    .map(|i| {
                        let (a, b) = (p.pts[i], p.pts[(i + 1) % n]);
                        a.x * b.y - b.x * a.y
                    })
                    .sum();
                let low = p
                    .pts
                    .iter()
                    .map(|q| (q.x, q.y))
                    .fold((f64::MAX, f64::MAX), |m, q| if q < m { q } else { m });
                Some((Slot(e.base().id), twice.abs() / 2.0, low))
            }
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| a.2.partial_cmp(&b.2).expect("finite"));
    out
}

fn areas(doc: &Document) -> Vec<f64> {
    blocks(doc)
        .iter()
        .map(|b| (b.1 * 1000.0).round() / 1000.0)
        .collect()
}

fn attr(doc: &Document, slot: Slot, key: &str) -> Option<String> {
    doc.get(slot).and_then(|e| e.base().attrs.get(key).cloned())
}

#[test]
fn a_road_across_the_boundary_leaves_two_blocks_in_the_same_step() {
    let mut doc = drawing(Vec::new());
    assert!(blocks(&doc).is_empty());
    let r = doc
        .add(road((100.0, 0.0), (100.0, 100.0), 10.0))
        .expect("a slot");
    // 95 × 100 on either side of the 10 m road; on the boundary's layer, the plan having no settings.
    assert_eq!(areas(&doc), vec![9500.0, 9500.0]);
    assert!(
        blocks(&doc)
            .iter()
            .all(|b| doc.get(b.0).is_some_and(|e| e.base().layer_id == "a"))
    );
    // One undo takes the road and its blocks back.
    assert!(doc.undo().is_some());
    assert!(doc.get(r).is_none());
    assert!(blocks(&doc).is_empty());
    assert!(doc.redo().is_some());
    assert_eq!(areas(&doc), vec![9500.0, 9500.0]);
}

#[test]
fn a_crossing_road_divides_the_blocks_cuts_their_corners_and_both_halves_keep_the_decision() {
    let mut doc = drawing(Vec::new());
    doc.add(road((100.0, 0.0), (100.0, 100.0), 10.0))
        .expect("a slot");
    let left = blocks(&doc)[0].0;
    let uid = doc.uid(left).expect("an id");
    let mut decided = doc.get(left).cloned().expect("the block");
    decided
        .base_mut()
        .attrs
        .insert("Kullanim".into(), "park".into());
    decided
        .base_mut()
        .attrs
        .insert("KararKimlik".into(), "K-1".into());
    assert!(doc.update(left, decided));
    // A use alone writes no block again.
    assert_eq!(blocks(&doc)[0].0, left);
    doc.add(road((0.0, 50.0), (200.0, 50.0), 10.0))
        .expect("a slot");
    // Four blocks of 95 × 45, each with a 5 m corner cut at the junction (both roads under 20 m): 4275 − 12.5.
    assert_eq!(areas(&doc), vec![4262.5, 4262.5, 4262.5, 4262.5]);
    let b = blocks(&doc);
    // The lower left half is the old block, with its decision and its id; the upper left has the decision too, but
    // not the decision's own id.
    assert_eq!(doc.uid(b[0].0), Some(uid));
    assert_eq!(attr(&doc, b[0].0, "Kullanim").as_deref(), Some("park"));
    assert_eq!(attr(&doc, b[0].0, "KararKimlik").as_deref(), Some("K-1"));
    assert_eq!(attr(&doc, b[1].0, "Kullanim").as_deref(), Some("park"));
    assert_eq!(attr(&doc, b[1].0, "KararKimlik"), None);
    assert_eq!(attr(&doc, b[2].0, "Kullanim"), None);
    // One undo: two blocks again, the old one as it was.
    assert!(doc.undo().is_some());
    assert_eq!(areas(&doc), vec![9500.0, 9500.0]);
    assert_eq!(blocks(&doc)[0].0, left);
    assert_eq!(attr(&doc, left, "Kullanim").as_deref(), Some("park"));
}

#[test]
fn a_road_moved_reshapes_its_blocks_and_one_deleted_joins_them() {
    let mut doc = drawing(Vec::new());
    let r = doc
        .add(road((100.0, 0.0), (100.0, 100.0), 10.0))
        .expect("a slot");
    let before: Vec<Slot> = blocks(&doc).iter().map(|b| b.0).collect();
    assert!(doc.update(r, road((110.0, 0.0), (110.0, 100.0), 10.0)));
    assert_eq!(areas(&doc), vec![10500.0, 8500.0]);
    // The same objects, reshaped.
    assert_eq!(blocks(&doc).iter().map(|b| b.0).collect::<Vec<_>>(), before);
    // Wider: 15 m.
    assert!(doc.update(r, road((110.0, 0.0), (110.0, 100.0), 15.0)));
    assert_eq!(areas(&doc), vec![10250.0, 8250.0]);
    // A second road, then deleted: the halves join again.
    let h = doc
        .add(road((0.0, 50.0), (200.0, 50.0), 10.0))
        .expect("a slot");
    assert_eq!(blocks(&doc).len(), 4);
    doc.remove(&[h]);
    assert_eq!(areas(&doc), vec![10250.0, 8250.0]);
    // The road deleted: no road, no block.
    doc.remove(&[r]);
    assert!(blocks(&doc).is_empty());
}

#[test]
fn a_block_reshaped_by_hand_becomes_an_area_and_the_blocks_go_round_it() {
    let mut doc = drawing(Vec::new());
    doc.add(road((100.0, 0.0), (100.0, 100.0), 10.0))
        .expect("a slot");
    let left = blocks(&doc)[0].0;
    let mut moved = doc.get(left).cloned().expect("the block");
    if let Entity::Polygon(p) = &mut moved {
        // Its corner at the road's edge, at the top, 5 m to the west.
        for q in &mut p.pts {
            if q.x == 95.0 && q.y == 100.0 {
                q.x = 90.0;
            }
        }
    }
    assert!(doc.update(left, moved));
    assert_eq!(
        doc.get(left).and_then(part),
        Some(PlanPart::Area),
        "a block reshaped by hand is the user's area"
    );
    // The right block, and the sliver the area leaves at the road: 5 × 100 / 2.
    assert_eq!(areas(&doc), vec![250.0, 9500.0]);
}

#[test]
fn the_whole_plan_moved_keeps_its_blocks() {
    let mut doc = drawing(Vec::new());
    doc.add(road((100.0, 0.0), (100.0, 100.0), 10.0))
        .expect("a slot");
    let before: Vec<Slot> = blocks(&doc).iter().map(|b| b.0).collect();
    let all: Vec<(Slot, Entity)> = doc
        .entities()
        .map(|e| {
            let mut e = e.clone();
            match &mut e {
                Entity::Polygon(p) | Entity::Polyline(p) => {
                    for q in &mut p.pts {
                        q.x += 1000.0;
                        q.y += 500.0;
                    }
                }
                _ => unreachable!("only polygons and polylines"),
            }
            (Slot(e.base().id), e)
        })
        .collect();
    doc.transact("Taşı", |d| {
        for (slot, e) in all {
            assert!(d.update(slot, e));
        }
        Ok::<(), ()>(())
    })
    .expect("moved");
    assert_eq!(blocks(&doc).iter().map(|b| b.0).collect::<Vec<_>>(), before);
    assert!(
        blocks(&doc)
            .iter()
            .all(|b| doc.get(b.0).and_then(part) == Some(PlanPart::Block))
    );
    assert_eq!(areas(&doc), vec![9500.0, 9500.0]);
}

#[test]
fn without_a_boundary_the_roads_close_a_block_and_their_outer_edge_is_drawn() {
    let mut doc = drawing(Vec::new());
    doc.remove(&[Slot(1)]);
    let sides = [
        ((0.0, 0.0), (100.0, 0.0)),
        ((100.0, 0.0), (100.0, 100.0)),
        ((100.0, 100.0), (0.0, 100.0)),
        ((0.0, 100.0), (0.0, 0.0)),
    ];
    doc.transact("Yollar", |d| {
        for (a, b) in sides {
            d.add(road(a, b, 10.0)).expect("a slot");
        }
        Ok::<(), ()>(())
    })
    .expect("drawn");
    // 90 × 90 with four 5 m corner cuts.
    assert_eq!(areas(&doc), vec![8050.0]);
    let edges = doc
        .entities()
        .filter(|e| part(e) == Some(PlanPart::Edge))
        .count();
    assert_eq!(edges, 1);
}
