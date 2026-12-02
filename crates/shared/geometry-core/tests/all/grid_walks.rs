//! The answers worked out by walking a cell grid's cells (plan/geometri.md B3, GM-08) do not hang on the order of the
//! walk, which the hash sets: each is worked out again with every grid walked backwards
//! (`store::grid::walking_backwards`).

use kentos_geometry_core::store::grid::walking_backwards;
use kentos_geometry_core::store::label_audit::audit;
use kentos_geometry_core::store::labels::LABEL_STRIDE;
use kentos_geometry_core::store::placing::{LABEL_PLACED, Shown};

/// 600 boxed labels, 30 to 60 px long and 10 to 20 px high, turned every way, over 2 400 × 1 800 px at 1 px a metre:
/// many cross another and many do not.
fn crowded() -> Shown {
    // A small fixed generator (SplitMix64), so the labels are the same on every run.
    let mut s: u64 = 20_261_202;
    let mut next = || {
        s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut records = Vec::with_capacity(600 * LABEL_STRIDE);
    for k in 0..600 {
        let (x, y) = (next() * 2400.0, next() * 1800.0);
        let (turn, w, h) = (next() * 180.0, 30.0 + next() * 30.0, 10.0 + next() * 10.0);
        // id, what, x, y, rotation, width, height, class, state
        records.extend([
            f64::from(k + 1),
            LABEL_PLACED,
            x,
            y,
            turn,
            w,
            h,
            f64::from(k % 3),
            0.0,
        ]);
    }
    Shown {
        survey_names: false,
        records,
        texts: Vec::new(),
    }
}

/// The audit finds the crossing labels by the cells of a grid of their boxes, walking the cells: the same labels walked
/// backwards.
#[test]
fn the_label_audit_finds_the_same_crossings_walked_backwards() {
    let shown = crowded();
    let layer = |_: f64| 0;
    let ahead = audit(&shown, 1.0, &layer);
    let back = walking_backwards(|| audit(&shown, 1.0, &layer));
    assert_eq!(ahead, back);
    let crossing = ahead.iter().filter(|l| l.collides).count();
    assert!(
        (100..500).contains(&crossing),
        "{crossing} of 600 cross another"
    );
}
