//! Parçala (docs/adr/0140) cuts line work into separate objects: where the
//! chosen objects cross one another, into equal parts, or into pieces of a
//! given length from one end; arcs stay arcs, polylines keep their arc edges.

use crate::api::Op;
use crate::api::json::{ToJson, field};
use crate::entity::{Entity, Shape, is_multi_part};
use crate::geom::intersect::Edge;
use crate::op;
use crate::ops::edges::entity_edges;
use crate::ops::path::{Division, Path, cuts_on, division_params, path_of, sub_path};
use kentos_num::maximum;

/// The kinds Parçala cuts: lines, open polylines, arcs and circles; not a
/// multi-part polyline, whose cut part would not be known (docs/adr/0174).
fn splittable(s: &Shape) -> bool {
    !is_multi_part(s)
        && matches!(
            s,
            Shape::Line { .. } | Shape::Polyline { .. } | Shape::Arc { .. } | Shape::Circle { .. }
        )
}

/// The object cut at arc lengths `cuts` (sorted, inside the path): its
/// pieces in order along it, each with the object's other fields. A circle
/// needs two cuts at least (one leaves it whole). `None` when nothing is cut.
pub fn pieces_at(e: &Entity, path: &Path, cuts: &[f64]) -> Option<Vec<Entity>> {
    let circle = matches!(e.shape, Shape::Circle { .. });
    if cuts.is_empty() || (circle && cuts.len() < 2) {
        return None;
    }
    let mut bounds: Vec<f64> = Vec::with_capacity(cuts.len() + 2);
    if path.closed {
        bounds.extend_from_slice(cuts);
        // The last piece runs round past the start to the first cut.
        bounds.push(cuts[0] + path.length);
    } else {
        bounds.push(0.0);
        bounds.extend_from_slice(cuts);
        bounds.push(path.length);
    }
    let eps = 1e-9 * maximum(1.0, path.length);
    let pieces: Vec<Entity> = bounds
        .windows(2)
        .filter(|w| w[1] - w[0] > eps)
        .map(|w| e.with(sub_path(path, w[0], w[1], &e.shape).shape))
        .collect();
    (pieces.len() > 1).then_some(pieces)
}

/// One object's pieces: which of the given objects it is, and its pieces.
pub struct Pieces {
    pub index: usize,
    pub pieces: Vec<Entity>,
}

impl ToJson for Pieces {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "index", &(self.index as f64));
        field(out, &mut first, "pieces", &self.pieces);
        out.push('}');
    }
}

/// Parçala, Kesişimlerden: each of `list` that can be cut is cut where the
/// others cross it (every object with edges cuts, whatever its kind; an
/// object does not cut itself). Only the objects that came apart are named.
pub fn split_at_crossings(list: &[Entity]) -> Vec<Pieces> {
    let edges: Vec<Vec<Edge>> = list.iter().map(|e| entity_edges(&e.shape)).collect();
    let mut out = Vec::new();
    for (i, e) in list.iter().enumerate() {
        if !splittable(&e.shape) {
            continue;
        }
        let Some(path) = path_of(&e.shape) else {
            continue;
        };
        let others: Vec<Edge> = edges
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .flat_map(|(_, es)| es.iter().cloned())
            .collect();
        let cuts = cuts_on(&path, &others);
        if let Some(pieces) = pieces_at(e, &path, &cuts) {
            out.push(Pieces { index: i, pieces });
        }
    }
    out
}

/// Parçala, Eşit parçalara: the object in `parts` pieces of equal length
/// (2 to 10 000). `None` for a kind Parçala does not cut or a bad count.
pub fn split_equal(e: &Entity, parts: f64) -> Option<Vec<Entity>> {
    if !splittable(&e.shape) || !(2.0..=10_000.0).contains(&parts) {
        return None;
    }
    let path = path_of(&e.shape)?;
    let cuts = division_params(&path, &Division::Parts(parts));
    pieces_at(e, &path, &cuts)
}

/// Parçala, Uzunluktan: pieces `length` metres long from the start (or from
/// the end, `from_end`), the last one shorter. A circle is measured from its
/// east point counter-clockwise. `None` for a kind Parçala does not cut, a
/// length not above zero, one that leaves the object whole, or more than
/// 10 000 pieces.
pub fn split_by_length(e: &Entity, length: f64, from_end: bool) -> Option<Vec<Entity>> {
    if !splittable(&e.shape) || !(length > 0.0) {
        return None;
    }
    let path = path_of(&e.shape)?;
    if path.length / length > 10_000.0 {
        return None;
    }
    let mut cuts = division_params(&path, &Division::Step(length));
    if path.closed {
        // A circle's first piece starts at its start too.
        cuts.insert(0, 0.0);
    }
    if from_end && !path.closed {
        cuts = cuts.iter().rev().map(|s| path.length - s).collect();
    }
    pieces_at(e, &path, &cuts)
}

pub(crate) static OPS: &[Op] = &[
    op!("splitAtCrossings", |list: Vec<Entity>| split_at_crossings(
        &list
    )),
    op!("splitEqual", |e: Entity, parts: f64| split_equal(&e, parts)),
    op!("splitByLength", |e: Entity, length: f64, from_end: bool| {
        split_by_length(&e, length, from_end)
    }),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::json::Json;
    use crate::coords::Coords;
    use crate::vec2::Vec2;
    use kentos_num::PI;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn with_id(id: f64, layer: &str, shape: Shape) -> Entity {
        Entity {
            shape,
            rest: vec![
                ("id".into(), Json::Num(id)),
                ("layerId".into(), Json::Str(layer.into())),
            ],
        }
    }

    fn line(ax: f64, ay: f64, bx: f64, by: f64) -> Entity {
        Entity::new(Shape::Line {
            a: v(ax, ay),
            b: v(bx, by),
            za: None,
            zb: None,
        })
    }

    #[test]
    fn crossing_lines_come_apart_where_they_cross() {
        // A plus sign and a line that meets nothing.
        let list = vec![
            line(-5.0, 0.0, 5.0, 0.0),
            line(0.0, -5.0, 0.0, 5.0),
            line(10.0, 10.0, 20.0, 10.0),
        ];
        let out = split_at_crossings(&list);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].index, 0);
        assert_eq!(
            out[0]
                .pieces
                .iter()
                .map(|p| p.shape.clone())
                .collect::<Vec<_>>(),
            vec![
                Shape::Line {
                    a: v(-5.0, 0.0),
                    b: v(0.0, 0.0),
                    za: None,
                    zb: None
                },
                Shape::Line {
                    a: v(0.0, 0.0),
                    b: v(5.0, 0.0),
                    za: None,
                    zb: None
                },
            ]
        );
        assert_eq!(out[1].pieces.len(), 2);
    }

    #[test]
    fn a_circle_needs_two_cuts_and_its_pieces_are_arcs() {
        let circle = Entity::new(Shape::Circle {
            c: v(0.0, 0.0),
            r: 5.0,
            z: None,
        });
        // One line through the centre crosses it twice.
        let out = split_at_crossings(&[circle.clone(), line(-10.0, 0.0, 10.0, 0.0)]);
        let arcs: Vec<&Pieces> = out.iter().filter(|p| p.index == 0).collect();
        assert_eq!(arcs.len(), 1);
        assert_eq!(arcs[0].pieces.len(), 2);
        for p in &arcs[0].pieces {
            let Shape::Arc { r, a0, a1, .. } = p.shape else {
                panic!("an arc");
            };
            assert!((r - 5.0).abs() < 1e-12);
            let sweep = (a1 - a0).rem_euclid(2.0 * PI);
            assert!((sweep - PI).abs() < 1e-9, "half circles");
        }
        // A tangent line touches it once: it stays whole.
        let out = split_at_crossings(&[circle, line(-10.0, 5.0, 10.0, 5.0)]);
        assert!(out.iter().all(|p| p.index != 0));
    }

    #[test]
    fn equal_parts_and_lengths_from_either_end() {
        let l = with_id(
            4.0,
            "a",
            Shape::Line {
                a: v(0.0, 0.0),
                b: v(10.0, 0.0),
                za: None,
                zb: None,
            },
        );
        let parts = split_equal(&l, 4.0).expect("four");
        assert_eq!(parts.len(), 4);
        assert_eq!(
            parts[1].shape,
            Shape::Line {
                a: v(2.5, 0.0),
                b: v(5.0, 0.0),
                za: None,
                zb: None
            }
        );
        assert_eq!(parts[1].rest, l.rest, "the pieces keep the object's fields");
        let by = split_by_length(&l, 3.0, false).expect("pieces");
        assert_eq!(by.len(), 4);
        assert_eq!(
            by[3].shape,
            Shape::Line {
                a: v(9.0, 0.0),
                b: v(10.0, 0.0),
                za: None,
                zb: None
            }
        );
        let back = split_by_length(&l, 3.0, true).expect("pieces");
        assert_eq!(
            back[0].shape,
            Shape::Line {
                a: v(0.0, 0.0),
                b: v(1.0, 0.0),
                za: None,
                zb: None
            }
        );
        assert!(
            split_by_length(&l, 20.0, false).is_none(),
            "longer than the line: whole"
        );
        assert!(split_equal(&l, 1.0).is_none());
        assert!(split_by_length(&l, 0.0, false).is_none());
        let area = Entity::new(Shape::Polygon {
            pts: Coords::plane(vec![v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0)]),
            bulges: None,
            holes: None,
            parts: None,
        });
        assert!(
            split_equal(&area, 2.0).is_none(),
            "areas split with Alan böl"
        );
    }

    #[test]
    fn a_polyline_keeps_its_arc_edges_in_its_pieces() {
        let p = Entity::new(Shape::Polyline {
            pts: Coords::plane(vec![v(0.0, 0.0), v(10.0, 0.0), v(20.0, 0.0)]),
            bulges: Some(vec![0.0, 1.0, 0.0]),
            holes: None,
            parts: None,
            closed: false,
            widths: None,
        });
        let parts = split_equal(&p, 2.0).expect("two");
        assert_eq!(parts.len(), 2);
        let arc_pieces = parts
            .iter()
            .filter(|e| match &e.shape {
                Shape::Polyline { bulges, .. } => {
                    bulges.as_ref().is_some_and(|b| b.iter().any(|x| *x != 0.0))
                }
                Shape::Arc { .. } => true,
                _ => false,
            })
            .count();
        assert!(arc_pieces >= 1);
    }
}
