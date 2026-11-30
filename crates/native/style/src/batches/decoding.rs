//! The batches decoded, the checks a frame makes and the fixtures' form (batches.rs re-exports it).

use super::*;

// ── Decoding ───────────────────────────────────────────────────────────

/// The core's batches of a layer as GPU batches, in the core's (draw) order (`styledBatches`).
pub fn decode(out: Batches, o: &DecodeOptions) -> Result<StyledLayer, String> {
    let described: Value = serde_json::from_str(&out.json)
        .map_err(|e| format!("Stil çekirdeğinin yanıtı okunamadı: {e}"))?;
    let looks = Looks { o };
    // A paper width w mm is w × plot_scale / 1000 world units; at 1/(METRES_PER_PX × plot_scale) px a unit it is drawn
    // w mm wide, as the screen shows the drawing scale (docs/adr/0793 §1).
    // Ekranda sabit is the held width with its sign turned (docs/adr/9367): the shaders keep it at every zoom. The
    // screen's weight factor widens a held width (docs/adr/9369); a width in the world it leaves alone.
    let held = if o.hold_weights && o.plot_scale > 0.0 {
        let factor = if o.weight_scale.is_finite() && o.weight_scale > 0.0 {
            o.weight_scale
        } else {
            1.0
        };
        let k = factor / (crate::program::METRES_PER_PX * o.plot_scale);
        if o.fixed_weights { -k } else { k }
    } else {
        0.0
    };
    let ground: std::collections::HashSet<u32> = out.ground.iter().copied().collect();
    let mut batches = Vec::new();
    for (at, d) in described.as_array().into_iter().flatten().enumerate() {
        let paper = |style: &Value| {
            Unit::read(style.get("unit")) == Unit::World && !ground.contains(&(at as u32))
        };
        let from = n(d, "from") as usize;
        let len = n(d, "len") as usize;
        let range = from..(from + len).min(out.data.len());
        let bounds = quad(d, "bounds");
        let origin = pair(d, "origin");
        let (dw, dh) = (n(d, "w"), n(d, "h"));
        let style = d.get("style").unwrap_or(&Value::Null);
        // Bound malformed/custom style workloads before any GPU allocation.
        // The UI's named definitions have a smaller independent format limit.
        if style
            .get("dash")
            .and_then(Value::as_array)
            .is_some_and(|d| d.len() > 4096)
        {
            return Err(
                "Çizgi deseni 4096 öğe güvenlik sınırını aşıyor; desen kesilmeden reddedildi."
                    .into(),
            );
        }
        let min_scale = d.get("minScale").and_then(Value::as_f64);
        let max_scale = d.get("maxScale").and_then(Value::as_f64);
        let (level, key) = order_of(d, style);
        let group = d.get("group").and_then(Value::as_u64).unwrap_or(0) as u32;
        let effect = (group > 0)
            .then(|| {
                d.get("effect")
                    .map(|e| std::sync::Arc::new(looks.effect(e)))
            })
            .flatten();
        let batch = match s(d, "kind") {
            "stroke" => {
                let unit = Unit::read(style.get("unit"));
                StyledBatch {
                    range,
                    kind: BatchKind::Stroke {
                        color: looks.rgba(s(style, "color"), n(style, "opacity")),
                        width: n(style, "width"),
                        unit,
                        dash: dash_list(style, "dash"),
                        dash_offset: n(style, "dashOffset"),
                        cap: Cap::read(style.get("cap")),
                        blur: n(style, "blur"),
                    },
                    level,
                    key,
                    bounds,
                    origin,
                    reach: dw + 1.0,
                    reach_unit: unit,
                    min_scale,
                    max_scale,
                    group,
                    effect: effect.clone(),
                    weight_cap: if paper(style) { held } else { 0.0 },
                    line_type_loss: line_type_loss(style),
                    lod: lod_of(d),
                    instances: instances_of(d),
                }
            }
            "fill" => StyledBatch {
                range,
                kind: BatchKind::Fill {
                    paint: fold(looks.paint(style), origin),
                },
                level,
                key,
                bounds,
                origin,
                reach: 0.0,
                reach_unit: Unit::World,
                min_scale,
                max_scale,
                group,
                effect: effect.clone(),
                weight_cap: if s(style, "kind") == "hatch" && paper(style) {
                    held
                } else {
                    0.0
                },
                line_type_loss: (s(style, "kind") == "hatch")
                    .then(|| line_type_loss(style))
                    .flatten(),
                lod: lod_of(d),
                instances: instances_of(d),
            },
            _ => {
                let common = style.get("common").unwrap_or(&Value::Null);
                let look = looks.look(style);
                // A text marker is as wide as its text; an image as its proportions say.
                let mut w = dw;
                if let MarkerLook::Image { image, .. } = &look {
                    match image {
                        AtlasImage::Text { text, .. } => {
                            w = w.max((dh / TEXT_BOX) * 0.62 * text.encode_utf16().count() as f64);
                        }
                        AtlasImage::Svg { width, height, .. }
                        | AtlasImage::Raster { width, height, .. } => {
                            let side = if dh != 0.0 { dh } else { dw };
                            w = w.max(side * (width / height.max(1e-9)));
                        }
                        AtlasImage::Tile { .. } => {}
                    }
                }
                let offset = pair(common, "offset");
                let unit = Unit::read(common.get("unit"));
                StyledBatch {
                    range,
                    kind: BatchKind::Marker {
                        unit,
                        look,
                        offset,
                        anchor: anchor_of(s(common, "anchor")),
                        opacity: n(common, "opacity"),
                        extent: [dw, dh],
                        vectors: false,
                    },
                    level,
                    key,
                    bounds,
                    origin,
                    reach: w.max(dh).max(dw) * 1.5 + kentos_num::hypot(offset[0], offset[1]) + 2.0,
                    reach_unit: unit,
                    min_scale,
                    max_scale,
                    group,
                    effect: effect.clone(),
                    weight_cap: 0.0,
                    line_type_loss: None,
                    lod: lod_of(d),
                    instances: instances_of(d),
                }
            }
        };
        batches.push(batch);
    }
    let mut layer = StyledLayer {
        data: out.data,
        low: out.low,
        batches,
        pictures: out.pictures,
        dropped: out.dropped,
        markers_left: out.markers_left,
        waves_left: out.waves_left,
        cells: Vec::new(),
    };
    // The model screen draws every edge and fill triangle at every distance, as paper and the PDF do: its far levels
    // moved what they drew by up to half a pixel and are gone (docs/adr/9222).
    if o.hold_weights {
        // Ground-sized SVG symbols as vectors (svg_marks.rs, docs/adr/9208): a bitmap magnified close up turned their
        // slanted edges into steps.
        crate::svg_marks::add(&mut layer, o.text_outlines);
        // A large batch's items by cell, last, once its batches are what they will be (cells.rs, plan/render.md RM-08):
        // a view near the ground drew a whole city's segments.
        crate::cells::add(&mut layer);
    }
    Ok(layer)
}

/// A batch's level and key (`StyledBatch::level`, `key`) from the core's
/// description: a stroke's and a fill's style is its key as it is; a mark's
/// key leaves out its size and height and turns it to 0 (`MarkerStyle::key`),
/// as the description carries the first mark's.
pub(super) fn order_of(d: &Value, style: &Value) -> (f64, u64) {
    let kind = s(d, "kind");
    let (level, keyed) = match kind {
        "stroke" | "fill" => (n(style, "level"), style.clone()),
        _ => {
            let mut keyed = style.clone();
            if let Some(o) = keyed.as_object_mut() {
                o.remove("size");
                o.remove("height");
                if let Some(common) = o.get_mut("common").and_then(Value::as_object_mut) {
                    common.insert("rotation".into(), json!(0.0));
                }
            }
            (
                n(style.get("common").unwrap_or(&Value::Null), "level"),
                keyed,
            )
        }
    };
    let mut hasher = DefaultHasher::new();
    kind.hash(&mut hasher);
    keyed.to_string().hash(&mut hasher);
    d.get("minScale").map(Value::to_string).hash(&mut hasher);
    d.get("maxScale").map(Value::to_string).hash(&mut hasher);
    // A style's batches in two tiles are two (docs/adr/0157); the anchor's
    // tile says none, and its keys stay as they were.
    if let Some(origin) = d.get("origin") {
        origin.to_string().hash(&mut hasher);
    }
    // An effect group's batches are its own (docs/adr/0226 §2); without one the key stays.
    if let Some(group) = d.get("group") {
        group.to_string().hash(&mut hasher);
    }
    (level, hasher.finish())
}

/// A paint whose phase comes from the world (a hatch, a tile or a pattern
/// in metres) drawn from its tile's origin `o` rather than the anchor: its
/// offsets folded so that the shader, given positions from the tile, draws
/// the very pattern it would from the anchor (docs/adr/0157 §3). The rest
/// of the period is the whole: a remainder is never below zero.
pub(super) fn fold(paint: FillPaintBatch, o: [f64; 2]) -> FillPaintBatch {
    use kentos_num::{cos, sin};
    if o == [0.0, 0.0] {
        return paint;
    }
    let rest = |v: f64, period: f64| {
        if period > 0.0 {
            v.rem_euclid(period)
        } else {
            0.0
        }
    };
    match paint {
        FillPaintBatch::Hatch {
            color,
            angle,
            spacing,
            width,
            offset,
            dash,
            dash_offset,
            stagger,
            unit: Unit::World,
        } => {
            // The lines run along (cos, sin); the offset is across them. The tile's first
            // line is `m` lines past the anchor's: a staggered family's dashes start m
            // staggers further along there (docs/adr/0186 §3).
            let (c, s) = (cos(angle), sin(angle));
            let along = dash.as_deref().map_or(0.0, dash_period);
            let across = -s * o[0] + c * o[1];
            let m = if spacing > 0.0 {
                ((across - rest(across, spacing)) / spacing).round()
            } else {
                0.0
            };
            FillPaintBatch::Hatch {
                color,
                angle,
                spacing,
                width,
                offset: offset - rest(across, spacing),
                dash,
                dash_offset: dash_offset + rest(c * o[0] + s * o[1] - m * stagger, along),
                stagger,
                unit: Unit::World,
            }
        }
        // A gradient's frame from the tile: along its direction, and its middle.
        FillPaintBatch::Gradient {
            color,
            color2,
            shape,
            inverted,
            dir,
            from,
            to,
            centre,
            radius,
        } => {
            let shift = cos(dir) * o[0] + sin(dir) * o[1];
            FillPaintBatch::Gradient {
                color,
                color2,
                shape,
                inverted,
                dir,
                from: from - shift,
                to: to - shift,
                centre: [centre[0] - o[0], centre[1] - o[1]],
                radius,
            }
        }
        // A raster's first pixel's corner from the tile (docs/adr/0204 §5).
        FillPaintBatch::Raster {
            raster,
            look,
            affine: [x0, a, b, y0, c, d],
            size,
            nearest,
            opacity,
        } => FillPaintBatch::Raster {
            raster,
            look,
            affine: [x0 - o[0], a, b, y0 - o[1], c, d],
            size,
            nearest,
            opacity,
        },
        // A picture's frame from the tile (docs/adr/0192 §3).
        FillPaintBatch::Image {
            image,
            corner,
            size,
            angle,
            mirror,
            opacity,
            warped,
        } => FillPaintBatch::Image {
            image,
            corner: [corner[0] - o[0], corner[1] - o[1]],
            size,
            angle,
            mirror,
            opacity,
            warped,
        },
        FillPaintBatch::Tile {
            image,
            size,
            angle,
            offset,
            opacity,
            unit: Unit::World,
        } => {
            let (c, s) = (cos(angle), sin(angle));
            let turned = [c * o[0] + s * o[1], -s * o[0] + c * o[1]];
            FillPaintBatch::Tile {
                image,
                size,
                angle,
                offset: [
                    offset[0] - rest(turned[0], size[0]),
                    offset[1] - rest(turned[1], size[1]),
                ],
                opacity,
                unit: Unit::World,
            }
        }
        FillPaintBatch::Pattern {
            angle,
            offset,
            size,
            stagger,
            unit: Unit::World,
            shape,
            fill,
            stroke,
            stroke_width,
            half,
            mark_offset,
            mark_rotation,
            params,
            jitter,
            coverage,
            seed,
            tint,
            opacity,
        } => {
            let (c, s) = (cos(angle), sin(angle));
            let turned = [c * o[0] + s * o[1], -s * o[0] + c * o[1]];
            // Staggered rows alternate: two rows make the period, so a row keeps its kind.
            let rows = if stagger { 2.0 * size[1] } else { size[1] };
            FillPaintBatch::Pattern {
                angle,
                offset: [
                    offset[0] - rest(turned[0], size[0]),
                    offset[1] - rest(turned[1], rows),
                ],
                size,
                stagger,
                unit: Unit::World,
                shape,
                fill,
                stroke,
                stroke_width,
                half,
                mark_offset,
                mark_rotation,
                params,
                jitter,
                coverage,
                seed,
                tint,
                opacity,
            }
        }
        paint => paint,
    }
}

/// Full Float64 period, before origin-relative FP32 phase folding.
pub(super) fn dash_period(dash: &[f64]) -> f64 {
    crate::uniform::normalized_dashes(dash).iter().sum()
}

/// Where a batch's kind draws within its level: fills, then lines, then marks (the core's `Kind`). A symbol drawn by
/// its vectors draws where its marker batch did (docs/adr/9208).
pub(super) fn kind_rank(b: &StyledBatch) -> u8 {
    match &b.kind {
        BatchKind::Fill { .. } if b.instances.as_ref().is_some_and(|i| i.mark.is_some()) => 2,
        BatchKind::Fill { .. } => 0,
        BatchKind::Stroke { .. } => 1,
        BatchKind::Marker { .. } => 2,
    }
}

/// The draw order of one layer built in parts that follow one another in
/// document order (the desktop's parts of a large layer): `(part, batch)`
/// pairs in the order the layer built whole draws. The core orders a layer's
/// batches by level, then fills, lines and marks, then the order it first
/// met them; a part's batches are in that order among themselves. So a
/// batch's place in the whole layer is its level, its kind and where its key
/// is first met (the first part that has it, and its place there), and the
/// parts of one batch draw one after another, as its objects do.
///
/// `parts` are the parts' batches (`StyledLayer::batches`).
pub fn merged_order(parts: &[&[StyledBatch]]) -> Vec<(usize, usize)> {
    let mut first: std::collections::HashMap<u64, (usize, usize)> =
        std::collections::HashMap::new();
    for (p, batches) in parts.iter().enumerate() {
        for (b, batch) in batches.iter().enumerate() {
            first.entry(batch.key).or_insert((p, b));
        }
    }
    let mut all: Vec<(usize, usize)> = parts
        .iter()
        .enumerate()
        .flat_map(|(p, batches)| (0..batches.len()).map(move |b| (p, b)))
        .collect();
    all.sort_by(|&(pa, ba), &(pb, bb)| {
        let (a, b) = (&parts[pa][ba], &parts[pb][bb]);
        a.level
            .total_cmp(&b.level)
            .then(a.group.cmp(&b.group))
            .then(kind_rank(a).cmp(&kind_rank(b)))
            .then(first[&a.key].cmp(&first[&b.key]))
            .then(pa.cmp(&pb))
    });
    all
}

// ── Checks a frame makes (`render/types.ts`) ────────────────────────────

/// Text smaller than this on screen (CSS px) is left out (`MIN_TEXT_PX`).
pub const MIN_TEXT_PX: f64 = 3.0;

impl StyledBatch {
    /// Whether the batch is drawn at the screen scale 1:`den` (`inScale`).
    pub fn in_scale(&self, den: f64) -> bool {
        !(self.min_scale.is_some_and(|m| den < m) || self.max_scale.is_some_and(|m| den > m))
    }

    /// Its box (origin-relative metres) grown by its reach at `px_per_m` device pixels per metre.
    pub fn reach_bounds(&self, px_per_m: f64, dpr: f64) -> [f64; 4] {
        let r = match self.reach_unit {
            Unit::World => self.reach,
            Unit::Px => self.reach * dpr / px_per_m,
        };
        let [x0, y0, x1, y1] = self.bounds;
        [x0 - r, y0 - r, x1 + r, y1 + r]
    }

    /// Whether it can show in `view` (origin-relative box in metres) at
    /// `px_per_m` device pixels per metre (`batchInView`).
    pub fn in_view(&self, view: [f64; 4], px_per_m: f64, dpr: f64) -> bool {
        let r = match self.reach_unit {
            Unit::World => self.reach,
            Unit::Px => self.reach * dpr / px_per_m,
        };
        let [x0, y0, x1, y1] = self.bounds;
        x1 + r >= view[0] && x0 - r <= view[2] && y1 + r >= view[1] && y0 - r <= view[3]
    }

    /// The atlas image it draws with, if any (`batchImage`).
    pub fn image(&self) -> Option<&AtlasImage> {
        match &self.kind {
            BatchKind::Fill {
                paint: FillPaintBatch::Tile { image, .. },
            } => Some(image),
            BatchKind::Marker {
                look: MarkerLook::Image { image, .. },
                ..
            } => Some(image),
            _ => None,
        }
    }

    /// Device pixels its image is shown at: a tile's width, a text marker's
    /// height, an SVG or raster marker's width (`batchImagePx`).
    pub fn image_px(&self, px_per_m: f64, dpr: f64) -> f64 {
        let k = |unit: Unit| if unit == Unit::World { px_per_m } else { dpr };
        match &self.kind {
            BatchKind::Fill {
                paint: FillPaintBatch::Tile { size, unit, .. },
            } => size[0] * k(*unit),
            BatchKind::Marker {
                look: MarkerLook::Image { fit_height, .. },
                extent,
                unit,
                ..
            } => (if *fit_height { extent[1] } else { extent[0] }) * k(*unit),
            _ => 0.0,
        }
    }

    /// False for a text batch too small to read at this zoom (`batchLegible`). A symbol drawn both ways (docs/adr/9208)
    /// shows its bitmap while it is at most [`crate::svg_marks::VECTORS_FROM_PX`] device pixels wide and its vectors
    /// past that, never both.
    pub fn legible(&self, px_per_m: f64, dpr: f64) -> bool {
        if let Some(i) = self.instances.as_ref().filter(|i| i.mark.is_some()) {
            return i.scale * px_per_m > crate::svg_marks::VECTORS_FROM_PX;
        }
        let px = self.image_px(px_per_m, dpr);
        // A text too small to read is drawn neither way (docs/adr/9245): its bitmap's batch keeps the rule.
        let readable = match self.image() {
            Some(AtlasImage::Text { .. }) => px >= MIN_TEXT_PX * dpr,
            _ => true,
        };
        match self.kind {
            BatchKind::Marker { vectors: true, .. } => {
                readable && px <= crate::svg_marks::VECTORS_FROM_PX
            }
            _ => readable,
        }
    }
}

// ── As the fixtures write batches (`batchesJson`) ───────────────────────

pub(super) fn f32s(data: &[f32]) -> Value {
    Value::Array(data.iter().map(|x| json!(f64::from(*x))).collect())
}

pub(super) fn rgba_json(c: Option<&[f64; 4]>) -> Value {
    c.map_or(Value::Null, |c| json!(c))
}

pub(super) fn image_json(image: &AtlasImage) -> Value {
    let mut text = String::new();
    write_image(&mut text, image);
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

pub(super) fn look_json(look: &MarkerLook) -> Value {
    let mut text = String::new();
    write_look(&mut text, look);
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

impl StyledLayer {
    /// Reconstruct a batch for CPU/export in float64, before its view transform.
    pub fn values(&self, range: Range<usize>) -> Option<Vec<f64>> {
        let high = self.data.get(range.clone())?;
        Some(
            high.iter()
                .enumerate()
                .map(|(i, &v)| {
                    f64::from(v) + f64::from(self.low.get(range.start + i).copied().unwrap_or(0.0))
                })
                .collect(),
        )
    }

    /// The batches as `fixtures/style/v1/batches.json` writes them.
    pub fn to_json(&self) -> Value {
        Value::Array(self.batches.iter().map(|b| self.batch_json(b)).collect())
    }

    pub(super) fn batch_json(&self, b: &StyledBatch) -> Value {
        let data = self.data.get(b.range.clone()).unwrap_or(&[]);
        let mut v = match &b.kind {
            BatchKind::Stroke {
                color,
                width,
                unit,
                dash,
                dash_offset,
                cap,
                blur,
            } => json!({
                "kind": "stroke",
                "segments": f32s(data),
                "color": color,
                "width": width,
                "unit": unit.name(),
                "dash": dash,
                "dashOffset": dash_offset,
                "cap": cap.name(),
                "blur": blur,
            }),
            BatchKind::Fill { paint } => json!({
                "kind": "fill",
                "positions": f32s(data),
                "paint": paint_json(paint),
            }),
            BatchKind::Marker {
                unit,
                look,
                offset,
                anchor,
                opacity,
                extent,
                ..
            } => json!({
                "kind": "marker",
                "instances": f32s(data),
                "unit": unit.name(),
                "look": look_json(look),
                "offset": offset,
                "anchor": anchor,
                "opacity": opacity,
                "extent": extent,
            }),
        };
        if let Value::Object(o) = &mut v {
            if let Some(loss) = &b.line_type_loss {
                o.insert("lineTypeLoss".into(), json!(loss));
            }
            o.insert("bounds".into(), json!(b.bounds));
            if b.origin != [0.0, 0.0] {
                o.insert("origin".into(), json!(b.origin));
            }
            o.insert("reach".into(), json!(b.reach));
            o.insert("reachUnit".into(), json!(b.reach_unit.name()));
            if let Some(m) = b.min_scale {
                o.insert("minScale".into(), json!(m));
            }
            if let Some(m) = b.max_scale {
                o.insert("maxScale".into(), json!(m));
            }
            // Its effect group (docs/adr/0226 §2).
            if let Some(e) = &b.effect {
                o.insert("group".into(), json!(b.group));
                o.insert("effect".into(), effect_json(e));
            }
        }
        v
    }
}

pub(super) fn effect_json(e: &Effect) -> Value {
    let shadow = |s: &ShadowFx| json!({ "dx": s.dx, "dy": s.dy, "blur": s.blur, "color": s.color });
    let glow = |g: &GlowFx| json!({ "spread": g.spread, "blur": g.blur, "color": g.color });
    let mut v = json!({ "unit": e.unit.name() });
    if let Value::Object(o) = &mut v {
        if let Some(s) = &e.shadow {
            o.insert("shadow".into(), shadow(s));
        }
        if let Some(g) = &e.glow {
            o.insert("glow".into(), glow(g));
        }
        if let Some(s) = &e.inner_shadow {
            o.insert("innerShadow".into(), shadow(s));
        }
        if let Some(g) = &e.inner_glow {
            o.insert("innerGlow".into(), glow(g));
        }
        if e.blur > 0.0 {
            o.insert("blur".into(), json!(e.blur));
        }
    }
    v
}

pub(super) fn paint_json(p: &FillPaintBatch) -> Value {
    match p {
        FillPaintBatch::Solid { color } => json!({ "kind": "solid", "color": color }),
        FillPaintBatch::Hatch {
            color,
            angle,
            spacing,
            width,
            offset,
            dash,
            dash_offset,
            stagger,
            unit,
        } => {
            let mut v = json!({
                "kind": "hatch",
                "color": color,
                "angle": angle,
                "spacing": spacing,
                "width": width,
                "offset": offset,
                "dash": dash,
                "dashOffset": dash_offset,
                "unit": unit.name(),
            });
            // Only a staggered family has it (docs/adr/0186 §3).
            if *stagger != 0.0
                && let Some(o) = v.as_object_mut()
            {
                o.insert("stagger".into(), json!(stagger));
            }
            v
        }
        FillPaintBatch::Gradient {
            color,
            color2,
            shape,
            inverted,
            dir,
            from,
            to,
            centre,
            radius,
        } => json!({
            "kind": "gradient",
            "color": color,
            "color2": color2,
            "shape": shape,
            "inverted": inverted,
            "dir": dir,
            "from": from,
            "to": to,
            "centre": centre,
            "radius": radius,
        }),
        FillPaintBatch::Service { service, opacity } => json!({
            "kind": "service",
            "service": service,
            "opacity": opacity,
        }),
        FillPaintBatch::PointCloud {
            cloud,
            look,
            color,
            opacity,
        } => json!({
            "kind": "pointcloud",
            "cloud": cloud,
            "look": look,
            "color": color,
            "opacity": opacity,
        }),
        FillPaintBatch::Raster {
            raster,
            look,
            affine,
            size,
            nearest,
            opacity,
        } => json!({
            "kind": "raster",
            "raster": raster,
            "look": look,
            "affine": affine,
            "size": size,
            "nearest": nearest,
            "opacity": opacity,
        }),
        FillPaintBatch::Image {
            image,
            corner,
            size,
            angle,
            mirror,
            opacity,
            warped,
        } => {
            let mut v = json!({
                "kind": "image",
                "image": image,
                "corner": corner,
                "size": size,
                "angle": angle,
                "mirror": mirror,
                "opacity": opacity,
            });
            // Said only on a map of another system: the web's batches have no such pictures.
            if *warped {
                v["warped"] = json!(true);
            }
            v
        }
        FillPaintBatch::Pattern {
            shape,
            fill,
            stroke,
            stroke_width,
            half,
            mark_offset,
            mark_rotation,
            params,
            size,
            stagger,
            angle,
            offset,
            jitter,
            coverage,
            seed,
            tint,
            opacity,
            unit,
        } => json!({
            "kind": "pattern",
            "shape": shape,
            "fill": rgba_json(fill.as_ref()),
            "stroke": rgba_json(stroke.as_ref()),
            "strokeWidth": stroke_width,
            "half": half,
            "markOffset": mark_offset,
            "markRotation": mark_rotation,
            "params": params,
            "size": size,
            "stagger": stagger,
            "angle": angle,
            "offset": offset,
            "jitter": jitter,
            "coverage": coverage,
            "seed": seed,
            "tint": tint,
            "opacity": opacity,
            "unit": unit.name(),
        }),
        FillPaintBatch::Tile {
            image,
            size,
            angle,
            offset,
            opacity,
            unit,
        } => json!({
            "kind": "tile",
            "image": image_json(image),
            "size": size,
            "angle": angle,
            "offset": offset,
            "opacity": opacity,
            "unit": unit.name(),
        }),
    }
}

/// A colour read straight from hex, for tests and legends.
pub fn hex_rgba(hex: &str) -> [f64; 4] {
    parse_hex(hex, 1.0)
}
