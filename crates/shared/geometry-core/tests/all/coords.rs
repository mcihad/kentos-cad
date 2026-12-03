//! A path's vertices and their Z column (docs/adr/9407 §2, plan/geometri.md GM-20): the invariants, the reader's
//! missing Zs, the contract's form and the memory a million vertices take.

use kentos_geometry_core::coords::{Coords, CoordsError, Z};
use kentos_geometry_core::vec2::Vec2;
use kentos_linalg::Vec3;

fn square() -> Vec<Vec2> {
    vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(10.0, 0.0),
        Vec2::new(10.0, 10.0),
        Vec2::new(0.0, 10.0),
    ]
}

#[test]
fn a_path_is_xy_or_xyz() {
    let plane = Coords::plane(square());
    assert!(!plane.has_z());
    assert_eq!((plane.len(), plane.z_at(0), plane.zs()), (4, None, None));
    let level = Coords::level(square(), 1040.25).expect("a finite level");
    assert!(level.has_z());
    assert_eq!(level.z_at(3), Some(1040.25));
    assert_eq!(level.zs(), Some(vec![Some(1040.25); 4]));
    let each = Coords::each(square(), vec![1.0, 2.0, 3.0, -4.5]).expect("one per vertex");
    assert_eq!(
        each.with_z().map(|(_, z)| z).collect::<Vec<_>>(),
        [Some(1.0), Some(2.0), Some(3.0), Some(-4.5)]
    );
    assert_eq!(each.point3(1), Some(Vec3::new(10.0, 0.0, 2.0)));
    assert_eq!((each.z_at(4), each.point3(4)), (None, None));
    assert_eq!(each.missing(), 0);
}

#[test]
fn every_z_is_one_per_vertex_and_finite() {
    assert_eq!(
        Coords::each(square(), vec![1.0, 2.0]),
        Err(CoordsError::Count { vertices: 4, zs: 2 })
    );
    assert_eq!(
        Coords::each(square(), vec![1.0, 2.0, f64::NAN, 4.0]),
        Err(CoordsError::NotFinite(2))
    );
    assert_eq!(
        Coords::each(square(), vec![f64::INFINITY, 2.0, 3.0, 4.0]),
        Err(CoordsError::NotFinite(0))
    );
    assert_eq!(
        Coords::level(square(), f64::NEG_INFINITY),
        Err(CoordsError::NotFinite(0))
    );
    assert_eq!(
        Coords::read(square(), Some(vec![Some(1.0); 3])),
        Err(CoordsError::Count { vertices: 4, zs: 3 })
    );
}

/// docs/adr/9407 §6: old data's vertices without a Z open as an XYZ path with missing Zs, kept; none is made up. A Z
/// that is not finite is missing.
#[test]
fn a_reader_s_missing_zs_are_marked() {
    let xy = square();
    assert_eq!(
        Coords::read(xy.clone(), None).expect("XY"),
        Coords::plane(xy.clone())
    );
    let full = Coords::read(
        xy.clone(),
        Some(vec![Some(1.0), Some(2.0), Some(3.0), Some(4.0)]),
    )
    .expect("every Z");
    assert_eq!(full.z(), &Z::Each(vec![1.0, 2.0, 3.0, 4.0]));
    let old = Some(vec![Some(1.0), None, Some(f64::NAN), Some(4.0)]);
    let gaps = Coords::read(xy.clone(), old).expect("some missing");
    assert_eq!(gaps.z(), &Z::Gaps(vec![Some(1.0), None, None, Some(4.0)]));
    assert!(gaps.has_z());
    assert_eq!(
        (gaps.missing(), gaps.z_at(1), gaps.z_at(3)),
        (2, None, Some(4.0))
    );
    assert_eq!(gaps.point3(1), None);
    // Every one missing is still the file's XYZ object: kept as read.
    let none = Coords::read(xy, Some(vec![None; 4])).expect("all missing");
    assert_eq!((none.has_z(), none.missing()), (true, 4));
}

/// The contract's `zs` and back: the same Zs (a level comes back a Z per vertex, the same numbers).
#[test]
fn the_contract_s_zs_go_both_ways() {
    let paths = [
        Coords::plane(square()),
        Coords::each(square(), vec![1.0, -0.0, 3.0, 4.0]).expect("XYZ"),
        Coords::read(square(), Some(vec![None, Some(2.0), None, Some(4.0)])).expect("gaps"),
    ];
    for c in paths {
        let back = Coords::read(c.xy().to_vec(), c.zs()).expect("the same");
        assert_eq!(back, c);
        let bits = |c: &Coords| {
            c.zs()
                .map(|zs| zs.iter().map(|z| z.map(f64::to_bits)).collect::<Vec<_>>())
        };
        assert_eq!(bits(&back), bits(&c));
    }
    let level = Coords::level(square(), 7.5).expect("level");
    let back = Coords::read(level.xy().to_vec(), level.zs()).expect("each");
    assert_eq!(back.z(), &Z::Each(vec![7.5; 4]));
    assert_eq!(back.zs(), level.zs());
}

/// The plane's algorithms read the places as they are held: no copy.
#[test]
fn the_plane_is_read_without_a_copy() {
    let xy = square();
    let at = xy.as_ptr();
    let c = Coords::each(xy, vec![1.0, 2.0, 3.0, 4.0]).expect("XYZ");
    assert_eq!(c.xy().as_ptr(), at);
    let (xy, z) = c.into_parts();
    assert_eq!((xy.as_ptr(), z), (at, Z::Each(vec![1.0, 2.0, 3.0, 4.0])));
}

/// docs/adr/9407 §3 and §7: a move in plan keeps every Z; the other way round takes each vertex's Z with it.
#[test]
fn a_move_keeps_the_zs_and_a_reverse_takes_them() {
    let mut c =
        Coords::read(square(), Some(vec![Some(1.0), None, Some(3.0), Some(4.0)])).expect("gaps");
    c.map_xy(|p| Vec2::new(p.x + 100.0, p.y - 5.0));
    assert_eq!(c.xy()[2], Vec2::new(110.0, 5.0));
    assert_eq!(c.zs(), Some(vec![Some(1.0), None, Some(3.0), Some(4.0)]));
    c.reverse();
    assert_eq!(c.xy()[0], Vec2::new(100.0, 5.0));
    assert_eq!(c.zs(), Some(vec![Some(4.0), Some(3.0), None, Some(1.0)]));
    let mut level = Coords::level(square(), 2.0).expect("level");
    level.reverse();
    assert_eq!(
        (level.xy()[0], level.z()),
        (Vec2::new(0.0, 10.0), &Z::Level(2.0))
    );
}

/// plan/geometri.md GM-21: the contract's paths are read with their `zs`; Zs that are not one per vertex are not the
/// path's, and it stays XY (the contract checks its `zs` where it is written).
#[test]
fn the_contract_s_paths_are_read_with_their_zs_or_as_xy() {
    let zs = [Some(1.0), None, Some(3.0), Some(4.0)];
    assert_eq!(
        Coords::read_or_plane(square(), Some(&zs)),
        Coords::read(square(), Some(zs.to_vec())).expect("one per vertex")
    );
    assert_eq!(
        Coords::read_or_plane(square(), Some(&[Some(2.0); 4])).z(),
        &Z::Each(vec![2.0; 4])
    );
    assert_eq!(
        Coords::read_or_plane(square(), Some(&zs[..3])),
        Coords::plane(square())
    );
    assert_eq!(
        Coords::read_or_plane(square(), None),
        Coords::plane(square())
    );
}

/// docs/adr/9407 §3: an edit in plan moves places and keeps each vertex's Z; cutting a path short or starting a ring
/// elsewhere takes each Z with its vertex.
#[test]
fn an_edit_in_plan_keeps_each_vertex_s_z() {
    let mut c = Coords::each(square(), vec![1.0, 2.0, 3.0, 4.0]).expect("XYZ");
    c.set(1, Vec2::new(12.0, -1.0));
    c.xy_mut()[3] = Vec2::new(-1.0, 11.0);
    assert_eq!(
        (c.xy()[1], c.xy()[3], c.z()),
        (
            Vec2::new(12.0, -1.0),
            Vec2::new(-1.0, 11.0),
            &Z::Each(vec![1.0, 2.0, 3.0, 4.0])
        )
    );
    c.rotate_left(1);
    assert_eq!(c.xy()[0], Vec2::new(12.0, -1.0));
    assert_eq!(
        c.zs(),
        Some(vec![Some(2.0), Some(3.0), Some(4.0), Some(1.0)])
    );
    c.truncate(3);
    assert_eq!(
        (c.len(), c.zs()),
        (3, Some(vec![Some(2.0), Some(3.0), Some(4.0)]))
    );
    let mut gaps =
        Coords::read(square(), Some(vec![None, Some(2.0), None, Some(4.0)])).expect("gaps");
    gaps.rotate_left(3);
    gaps.truncate(2);
    assert_eq!(gaps.zs(), Some(vec![Some(4.0), None]));
    let mut level = Coords::level(square(), 5.0).expect("level");
    level.rotate_left(2);
    level.truncate(1);
    assert_eq!(
        (level.xy(), level.z()),
        (&[Vec2::new(10.0, 10.0)][..], &Z::Level(5.0))
    );
}

/// plan/geometri.md GM-20: a million vertices. Today a path's places and its Zs are `Vec<Vec2>` and
/// `Vec<Option<f64>>`, 32 bytes a vertex; an XYZ path takes 24, a level one 16 and one number, an XY one 16.
#[test]
fn a_million_vertices_take_24_bytes_each_with_their_zs() {
    const N: usize = 1_000_000;
    let xy: Vec<Vec2> = (0..N)
        .map(|i| Vec2::new(i as f64, 0.5 * i as f64))
        .collect();
    let today = N * (size_of::<Vec2>() + size_of::<Option<f64>>());
    let each = Coords::each(xy.clone(), (0..N).map(|i| i as f64 / 8.0).collect()).expect("XYZ");
    let level = Coords::level(xy.clone(), 1040.0).expect("level");
    let plane = Coords::plane(xy);
    println!(
        "1 000 000 köşe: bugün {} MB; XYZ {} MB, düz kot {} MB, XY {} MB; yolun kendisi {} bayt",
        today / 1_000_000,
        each.heap_bytes() / 1_000_000,
        level.heap_bytes() / 1_000_000,
        plane.heap_bytes() / 1_000_000,
        size_of::<Coords>()
    );
    assert_eq!(today, 32 * N);
    assert_eq!(each.heap_bytes(), 24 * N);
    assert_eq!(level.heap_bytes(), 16 * N);
    assert_eq!(plane.heap_bytes(), 16 * N);
}
