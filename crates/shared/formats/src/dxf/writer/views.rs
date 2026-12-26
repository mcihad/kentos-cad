//! The project's named views as VIEW records (docs/adr/9503): plan views, each its middle, size and turn. What a view
//! draws with (its recipe) is KentOS's own.

use kentos_contracts::NamedView;

use super::{Handles, Out, layers, template};
use crate::math::{cos, sin};

/// Writes `views` in a file of `per_metre` units a metre; how many.
pub(super) fn records(
    out: &mut Out,
    handles: &mut Handles,
    views: &[NamedView],
    per_metre: f64,
) -> usize {
    let mut taken: Vec<String> = Vec::new();
    for v in views {
        let name = layers::valid_name(&v.name);
        let size = v.width > 0.0 && v.height > 0.0 && v.width.is_finite() && v.height.is_finite();
        let placed = v.center.x.is_finite() && v.center.y.is_finite() && v.twist.is_finite();
        if !(size && placed) || taken.contains(&layers::key(&name)) {
            continue;
        }
        taken.push(layers::key(&name));
        template::record(
            out,
            "VIEW",
            handles.take(),
            template::VIEW_TABLE,
            "AcDbViewTableRecord",
        );
        out.str(2, &name);
        out.int(70, 0);
        out.real(40, v.height * per_metre);
        // The view's own axes are the screen's: the world turned back by the screen's angle from east.
        let (sn, cs) = (sin(v.twist), cos(v.twist));
        out.real(10, (cs * v.center.x + sn * v.center.y) * per_metre);
        out.real(20, (cs * v.center.y - sn * v.center.x) * per_metre);
        out.real(41, v.width * per_metre);
        for (code, x) in [
            (11, 0.0),
            (21, 0.0),
            (31, 1.0),
            (12, 0.0),
            (22, 0.0),
            (32, 0.0),
        ] {
            out.real(code, x);
        }
        out.real(42, 50.0);
        out.real(43, 0.0);
        out.real(44, 0.0);
        // How far the world is turned on the screen, counter-clockwise: the other way from KentOS's angle.
        let turn = (-v.twist).to_degrees().rem_euclid(360.0);
        out.real(50, if turn < 360.0 { turn } else { 0.0 });
        out.int(71, 0);
        out.int(281, 0);
        out.int(72, 0);
    }
    taken.len()
}
