//! One fit-to-objects calculation for the designer, Python and AI (ADR 0592).
use crate::{
    GroundPoint, Item, ItemKind, MapView, Mdeg, RectUm, Result, SheetError,
    ops::{Op, SetItemProps},
    paper,
};

/// The denominator a map's frame needs to show `w` × `h` metres of ground.
fn needed(w: f64, h: f64, frame: &RectUm) -> f64 {
    let fw = f64::from(frame.width.max(1)) / 1_000_000.0;
    let fh = f64::from(frame.height.max(1)) / 1_000_000.0;
    (w / fw).max(h / fh)
}

/// The scale a fixed map's `frame` needs to show `w` × `h` metres of ground
/// (the drawing area's view) with its content turned `rotation` in it
/// (Görünüme sığdır, docs/adr/0206 §1): the view's box turned grows to
/// `w·|cos θ| + h·|sin θ|` by `w·|sin θ| + h·|cos θ|`; the largest standard
/// scale that holds it (the smallest standard denominator at least the
/// one needed), else the smallest whole one; none for no ground.
pub fn fit_view_scale(w: f64, h: f64, rotation: Mdeg, frame: &RectUm) -> Option<u32> {
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return None;
    }
    let t = f64::from(rotation) / 1000.0 * core::f64::consts::PI / 180.0;
    let (s, c) = (
        libm::fabs(kentos_num::sin(t)),
        libm::fabs(kentos_num::cos(t)),
    );
    let need = needed(w * c + h * s, w * s + h * c, frame);
    Some(
        paper::standard_scales()
            .iter()
            .copied()
            .find(|s| f64::from(*s) >= need)
            .unwrap_or_else(|| libm::ceil(need).clamp(1.0, 100_000_000.0) as u32),
    )
}

/// A ground rectangle in canonical metres. The margin is a percentage of its size on each side.
/// Uses the map's content (padding and label band excluded), preserves rotation, and never edits the source.
pub fn map(item: &Item, bounds: [f64; 4], margin_pct: u8, standard_scales: bool) -> Result<Op> {
    if bounds.iter().any(|x| !x.is_finite()) || bounds[2] < bounds[0] || bounds[3] < bounds[1] {
        return Err(SheetError::at(
            "invalid_extent",
            "bounds",
            "Kapsam sonlu ve sıralı dört koordinat olmalı.",
        ));
    }
    if margin_pct > 100 {
        return Err(SheetError::at(
            "out_of_range",
            "marginPct",
            "Kenar payı %0–100 arasında olmalı.",
        ));
    }
    if item.locked {
        return Err(SheetError::new(
            "item_locked",
            "Kilitli görünüm penceresi değiştirilemez.",
        ));
    }
    let ItemKind::Map(m) = &item.kind else {
        return Err(SheetError::new(
            "not_fixed_map",
            "Öğe sabit bir görünüm penceresi olmalı.",
        ));
    };
    if m.view_locked {
        return Err(SheetError::new(
            "item_locked",
            "Görünüm kilitli; önce görünüm kilidini açın.",
        ));
    }
    let MapView::Fixed(view) = &m.view else {
        return Err(SheetError::new(
            "not_fixed_map",
            "Atlas görünümü nesneye sığdırılamaz; sabit görünüm seçin.",
        ));
    };
    let frame = crate::display::map_content_rect(item, m);
    let w = bounds[2] - bounds[0];
    let h = bounds[3] - bounds[1];
    let factor = 1. + 2. * f64::from(margin_pct) / 100.;
    let need = crate::projection::fitting_denominator(w, h, &frame, view.rotation) * factor;
    if need > 100_000_000. {
        return Err(SheetError::at(
            "out_of_range",
            "bounds",
            "Kapsam bu çerçeveye desteklenen ölçekte sığmıyor.",
        ));
    }
    let mut scale = if w == 0. && h == 0. {
        view.scale
    } else {
        libm::ceil(need).max(1.) as u32
    };
    if standard_scales && (w > 0. || h > 0.) {
        scale = crate::paper::standard_scales()
            .iter()
            .copied()
            .find(|s| *s >= scale)
            .unwrap_or(scale);
    }
    let center = GroundPoint {
        x: bounds[0] + w / 2.,
        y: bounds[1] + h / 2.,
    };
    let mut patch = serde_json::json!({"kind":{"view":{"center":center,"scale":scale}}});
    if view.ratio.is_some() && (w != 0. || h != 0.) {
        patch["kind"]["view"]["ratio"] = serde_json::Value::Null;
    }
    if !m.source.is_drawing() {
        patch["kind"]["source"] = serde_json::json!({"type":"drawing"});
    }
    Ok(Op::SetItemProps(SetItemProps {
        id: item.id.clone(),
        patch,
    }))
}
