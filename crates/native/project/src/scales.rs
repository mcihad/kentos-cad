//! The scales a drawing is made and seen at (docs/adr/0205 §4, 0622 §2, 9365): the ones its unit offers, the one it
//! starts at, and how a scale is written.

use kentos_contracts::DrawingUnit;
use kentos_num::text::shortest;

/// Drawing scales (1:N): the view's, and a drawing's in any unit but metres.
pub const CAD_SCALES: [f64; 10] = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0, 1000.0];
/// A drawing's scales in metres: from a detail's 1:20 to a site's 1:5000.
pub const PLAN_SCALES: [f64; 8] = [20.0, 50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0];

/// A drawing's scales in its unit.
pub fn scales(unit: DrawingUnit) -> &'static [f64] {
    match unit {
        DrawingUnit::M => &PLAN_SCALES,
        DrawingUnit::Mm | DrawingUnit::Cm | DrawingUnit::In | DrawingUnit::Ft => &CAD_SCALES,
    }
}

/// The scale a drawing in this unit starts at (docs/adr/0626 §1): a part in millimetres 1:1, a room in centimetres
/// 1:50, a building in metres 1:100; feet and inches 1:1.
pub fn default_scale(unit: DrawingUnit) -> f64 {
    match unit {
        DrawingUnit::Mm | DrawingUnit::In | DrawingUnit::Ft => 1.0,
        DrawingUnit::Cm => 50.0,
        DrawingUnit::M => 100.0,
    }
}

/// The plot scales a project's Ölçek offers (docs/adr/0205 §4): its unit's, with the current one in its place when it
/// is none of them.
pub fn project_scales(unit: DrawingUnit, current: f64) -> Vec<f64> {
    let mut out = scales(unit).to_vec();
    if current.is_finite() && current > 0.0 && !out.contains(&current) {
        out.push(current);
        out.sort_by(f64::total_cmp);
    }
    out
}

/// A scale as written (docs/adr/9365): `1:1000`, `1:25 000` (a no-break space; no point that reads as a decimal one);
/// a scale not whole keeps its decimals with a comma.
pub fn scale_text(n: f64) -> String {
    if n.is_finite() && n >= 1.0 && n.fract() == 0.0 && n < 1e15 {
        return format!("1:{}", kentos_num::text::scale_number(n as u64));
    }
    format!("1:{}", tr_number(n))
}

/// `n.toLocaleString('tr-TR')`: digits grouped by dots, at most three decimals after a comma.
fn tr_number(n: f64) -> String {
    let thousandths = (n.abs() * 1000.0).round();
    let whole = (thousandths / 1000.0).trunc();
    let fraction = thousandths - whole * 1000.0;
    let digits = shortest(whole);
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    if fraction > 0.0 {
        let f = format!("{:03}", fraction as u32);
        out.push(',');
        out.push_str(f.trim_end_matches('0'));
    }
    if n < 0.0 && thousandths > 0.0 {
        format!("-{out}")
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_units_scales_hold_the_one_it_starts_at_and_the_current_one() {
        for unit in [
            DrawingUnit::Mm,
            DrawingUnit::Cm,
            DrawingUnit::M,
            DrawingUnit::In,
            DrawingUnit::Ft,
        ] {
            assert!(scales(unit).contains(&default_scale(unit)), "{unit:?}");
        }
        assert_eq!(project_scales(DrawingUnit::M, 100.0), PLAN_SCALES);
        assert_eq!(
            project_scales(DrawingUnit::Cm, 25.0)[..6],
            [1.0, 2.0, 5.0, 10.0, 20.0, 25.0]
        );
        assert_eq!(project_scales(DrawingUnit::M, f64::NAN), PLAN_SCALES);
    }

    #[test]
    fn scales_are_written_without_a_point_between_their_digits() {
        // docs/adr/9365: a point there reads as a decimal one; from 10 000 on a no-break space parts the thousands.
        assert_eq!(
            [1.0, 1000.0, 25_000.0, 1_000_000.0, 2.5, 0.125].map(scale_text),
            [
                "1:1",
                "1:1000",
                "1:25\u{a0}000",
                "1:1\u{a0}000\u{a0}000",
                "1:2,5",
                "1:0,125"
            ]
        );
    }
}
