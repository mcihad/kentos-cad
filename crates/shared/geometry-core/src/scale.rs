//! Ölçek: the view's scale as 1:N on a 96 dpi screen, the one rule every part reads (the owner, 14 November 2026:
//! "ölçek birçok yerde işimize yarayabilir, her yerden erişilebilir olmalı"): the status bar, the camera, the tools,
//! the labels' and the layers' visibility, the expressions. A view holds its scale as pixels per metre (px/m); its
//! denominator N is 1 / (px/m × 0.26458 mm), a 96 dpi pixel on paper.

/// Metres of paper a screen pixel is at 96 dpi.
pub const METRES_PER_PX: f64 = 0.000_264_58;

/// The N of 1:N for a view of `px_per_metre` pixels a metre.
pub fn denominator(px_per_metre: f64) -> f64 {
    1.0 / (px_per_metre * METRES_PER_PX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_of_3_78_pixels_a_metre_is_1_to_1000() {
        // 1:1000 on a 96 dpi screen: a metre is 3.78 px.
        assert!((denominator(3.779_575) - 1000.0).abs() < 1e-3);
    }
}
