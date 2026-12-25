//! A view's scale in words (docs/adr/9327): a split view's badge and the scale summary say it one way. Closer in than
//! full size it is the enlargement N:1; neither number is ever 0.

use kentos_project::scales::scale_text;

use crate::app::App;

/// A view's scale, the N of 1:N, as every readout says it (docs/adr/9327): 1:N at N of one or more; closer in than
/// full size, the enlargement N:1 (the N of 1:N rounded to 0 read “1:0”, and a view's badge and the status bar
/// disagreed); none readable, a dash. Either way the number is a whole one of at least 1.
pub(crate) fn scale_words(n: f64) -> String {
    if !n.is_finite() || n <= 0.0 {
        return "—".to_owned();
    }
    if n >= 1.0 {
        return scale_text(n.round());
    }
    format!(
        "{}:1",
        scale_text((1.0 / n).round()).trim_start_matches("1:")
    )
}

impl App {
    /// The view's 1:N as the status bar says it.
    pub(crate) fn view_scale(&self) -> f64 {
        self.scale_of(&self.viewport.camera)
    }

    /// A view's 1:N through its own camera, as the status bar says the active one's (docs/adr/9327): a split view's
    /// badge and the status bar say the same scale.
    pub(crate) fn scale_of(&self, camera: &kentos_render_wgpu::Camera) -> f64 {
        camera.screen_scale()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UR-098, docs/adr/9327: a view zoomed in past full size says its enlargement, never “1:0”; at 1:1 the two ways
    /// meet, and neither number is ever 0.
    #[test]
    fn a_scale_reads_one_way_on_both_sides_of_full_size() {
        assert_eq!(scale_words(68.4), "1:68");
        assert_eq!(scale_words(2646.0), "1:2646");
        assert_eq!(scale_words(1.0), "1:1");
        assert_eq!(scale_words(1.4), "1:1");
        assert_eq!(scale_words(0.99), "1:1", "just closer than full size");
        assert_eq!(
            scale_words(0.5),
            "2:1",
            "half the paper's metre: twice the size"
        );
        assert_eq!(scale_words(0.2), "5:1");
        assert_eq!(scale_words(0.4), "3:1");
        assert_eq!(scale_words(1.0 / 2646.0), "2646:1", "the deepest zoom");
        assert_eq!(scale_words(0.0), "—");
        assert_eq!(scale_words(f64::NAN), "—");
        // Within the camera's reach: 2 646:1 closest in.
        for n in [
            0.3,
            0.51,
            0.7,
            1.0 / 2646.0,
            1e-3,
            0.999,
            1.0,
            1.5,
            68.4,
            2.5e8,
        ] {
            let words = scale_words(n);
            assert!(
                !words.starts_with("0:") && !words.ends_with(":0"),
                "{n}: {words}"
            );
        }
    }
}
