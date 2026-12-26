//! A viewport's marks: the scale bar (ADR 0110's look and its 1-2-5 rule: the
//! longest 1, 2 or 5 times a power of ten that fits the frame) and the north
//! arrow (ADR 0110's “K”: half filled, half outlined), at the plan's north or at
//! true north by the meridian convergence the host gives.

use super::{Ctx, Note, Pen};
use crate::kinds::*;
use crate::model::Item;
use crate::style::{Stroke, TextStyle};
use crate::text;
use crate::units::*;

/// Metres as a scale bar writes them: whole numbers bare, else to three decimals without trailing zeros.
fn metres_text(v: f64) -> String {
    let s = kentos_geometry_core::display::fixed(v, 3);
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        s
    }
}

struct Bar {
    /// One segment on the ground, metres.
    length: f64,
    /// One segment on the paper, µm.
    seg: f64,
    /// The labels: position along the bar from its left end (µm) and text.
    labels: Vec<(f64, String)>,
    left_pad: f64,
    right_pad: f64,
}

fn layout_bar(s: &ScaleBarItem, scale: f64, width: f64) -> Option<Bar> {
    let n = f64::from(s.segments) + f64::from(s.left_segments);
    let km = |total: f64| match s.unit {
        ScaleUnit::Km => true,
        ScaleUnit::M => false,
        ScaleUnit::Auto => total >= 1000.0,
    };
    let make = |length: f64| -> Bar {
        let seg = length * 1_000_000.0 / scale.max(1e-6);
        let total = length * f64::from(s.segments);
        let in_km = km(total);
        let div = if in_km { 1000.0 } else { 1.0 };
        let mut labels: Vec<(f64, String)> = Vec::new();
        let left = i32::from(s.left_segments);
        for i in 0..=(s.segments as i32 + left) {
            let v = f64::from(i - left) * length / div;
            let mut t = metres_text(v.abs());
            if i == s.segments as i32 + left {
                t.push_str(if in_km { " km" } else { " m" });
            }
            labels.push((f64::from(i) * seg, t));
        }
        let wf = |t: &str| text::text_width(t, &s.text) as f64;
        let left_pad = labels.first().map_or(0.0, |l| wf(&l.1) / 2.0);
        let right_pad = labels.last().map_or(0.0, |l| wf(&l.1) / 2.0);
        // Labels that do not fit side by side give way: the last (with the unit) stays, then zero, then the first, then the rest.
        let last = labels.len().saturating_sub(1);
        let zero = usize::from(s.left_segments);
        let mut order: Vec<usize> = vec![last, zero, 0];
        order.extend(1..last);
        order.dedup();
        let mut kept: Vec<usize> = Vec::new();
        for i in order {
            if kept.contains(&i) {
                continue;
            }
            let (pos, t) = &labels[i];
            let (a, b) = (pos - wf(t) / 2.0, pos + wf(t) / 2.0);
            let clear = kept.iter().all(|&k| {
                let (p2, t2) = &labels[k];
                let (c, d) = (p2 - wf(t2) / 2.0, p2 + wf(t2) / 2.0);
                b + 1_000.0 <= c || d + 1_000.0 <= a
            });
            if clear {
                kept.push(i);
            }
        }
        kept.sort_unstable();
        let labels: Vec<(f64, String)> = kept.into_iter().map(|i| labels[i].clone()).collect();
        Bar {
            length,
            seg,
            labels,
            left_pad,
            right_pad,
        }
    };
    match s.length {
        ScaleBarLength::Fixed(f) => Some(make(f.metres)),
        ScaleBarLength::Auto(_) => {
            for e in (-3..=7).rev() {
                let p = pow10(e);
                for m in [5.0, 2.0, 1.0] {
                    let b = make(m * p);
                    if n * b.seg + b.left_pad + b.right_pad <= width {
                        return Some(b);
                    }
                }
            }
            None
        }
    }
}

fn pow10(e: i32) -> f64 {
    let mut p = 1.0;
    for _ in 0..e.unsigned_abs() {
        p *= 10.0;
    }
    if e < 0 { 1.0 / p } else { p }
}

pub(crate) fn scale_bar(
    ctx: &Ctx,
    it: &Item,
    s: &ScaleBarItem,
    pen: &mut Pen,
    notes: &mut Vec<Note>,
) {
    let c = it.content_rect();
    let viewport = s.viewport.as_ref().and_then(|id| ctx.viewports.get(id));
    if viewport.is_none() {
        notes.push(Note {
            item: it.id.clone(),
            code: "broken_link",
            detail: s.viewport.clone().unwrap_or_default(),
        });
    }
    let scale = viewport.map(|m| m.scale);
    let ts = &s.text;
    let line_h = (text::ascent(ts) + text::descent(ts)) as f64;
    let cap = text::cap_height(ts) as f64;
    let ratio = scale.map_or_else(
        || crate::expr::missing_mark("görünüm penceresi"),
        |sc| format!("1/{sc}"),
    );
    if s.style == ScaleBarStyle::Numeric {
        let t = if s.show_scale {
            format!("Ölçek {ratio}")
        } else {
            ratio
        };
        let w = text::text_width(&t, ts);
        if w as f64 > f64::from(c.width) + 0.5 || line_h > f64::from(c.height) + 0.5 {
            notes.push(written_overflow(&it.id, "ölçeğin yazısı"));
        }
        let x = f64::from(c.left) + (f64::from(c.width) - w as f64) / 2.0;
        let y = f64::from(c.top) + f64::from(c.height) / 2.0 + cap / 2.0;
        pen.text(&t, [x, y], ts, ts.size, w, 0);
        return;
    }
    let h = f64::from(s.height);
    let gap = 800.0;
    let scale_row = if s.show_scale { gap + line_h } else { 0.0 };
    let total = line_h + gap + h + scale_row;
    let top = f64::from(c.top) + (f64::from(c.height) - total) / 2.0;
    let bar_top = top + line_h + gap;
    let stroke = Stroke::solid(&s.color, s.line_width);
    let Some(scale) = scale else {
        // No viewport: the bar's frame and a mark that says so, never another viewport's scale.
        let x0 = f64::from(c.left);
        let w = f64::from(c.width);
        pen.rect(
            RectUm::new(round_um(x0), round_um(bar_top), round_um(w), round_um(h)),
            None,
            Some(&stroke),
            0,
        );
        let t = crate::expr::missing_mark("görünüm penceresi");
        let tw = text::text_width(&t, ts);
        pen.text(
            &t,
            [
                x0 + (w - tw as f64) / 2.0,
                top + line_h - text::descent(ts) as f64,
            ],
            ts,
            ts.size,
            tw,
            0,
        );
        return;
    };
    let Some(bar) = layout_bar(s, scale, f64::from(c.width)) else {
        notes.push(Note {
            item: it.id.clone(),
            code: "scale_bar_fit",
            detail: String::new(),
        });
        return;
    };
    let n = usize::from(s.segments) + usize::from(s.left_segments);
    let bar_w = n as f64 * bar.seg;
    let used = bar_w + bar.left_pad + bar.right_pad;
    let x0 = f64::from(c.left) + (f64::from(c.width) - used) / 2.0 + bar.left_pad;
    let primary = s.color.as_str();
    let secondary = s.secondary.as_str();
    // The segments: the left ones subdivided.
    let mut parts: Vec<(f64, f64)> = Vec::new();
    let left = usize::from(s.left_segments);
    for i in 0..n {
        let a = x0 + i as f64 * bar.seg;
        if i < left && s.subdivisions > 1 {
            let k = f64::from(s.subdivisions);
            for j in 0..s.subdivisions {
                let w = bar.seg / k;
                parts.push((a + f64::from(j) * w, w));
            }
        } else {
            parts.push((a, bar.seg));
        }
    }
    let rect = |x: f64, y: f64, w: f64, hh: f64| {
        RectUm::new(
            round_um(x),
            round_um(y),
            round_um(x + w) - round_um(x),
            round_um(y + hh) - round_um(y),
        )
    };
    match s.style {
        ScaleBarStyle::SingleBox => {
            for (k, (a, w)) in parts.iter().enumerate() {
                let fill = if k % 2 == 0 { primary } else { secondary };
                pen.rect(rect(*a, bar_top, *w, h), Some(fill), None, 0);
            }
            pen.rect(rect(x0, bar_top, bar_w, h), None, Some(&stroke), 0);
        }
        ScaleBarStyle::DoubleBox => {
            let hh = h / 2.0;
            for (k, (a, w)) in parts.iter().enumerate() {
                let (f1, f2) = if k % 2 == 0 {
                    (primary, secondary)
                } else {
                    (secondary, primary)
                };
                pen.rect(rect(*a, bar_top, *w, hh), Some(f1), None, 0);
                pen.rect(rect(*a, bar_top + hh, *w, h - hh), Some(f2), None, 0);
            }
            pen.rect(rect(x0, bar_top, bar_w, h), None, Some(&stroke), 0);
        }
        ScaleBarStyle::Hollow => {
            let mid = bar_top + h / 2.0;
            let mut segs = Vec::new();
            for (k, (a, w)) in parts.iter().enumerate() {
                if k % 2 == 0 {
                    segs.push([[*a, mid], [*a + *w, mid]]);
                }
                segs.push([[*a, bar_top], [*a, bar_top + h]]);
            }
            pen.rect(
                rect(x0, bar_top, bar_w, h),
                Some(secondary),
                Some(&stroke),
                0,
            );
            pen.lines(&segs, &Stroke::solid(primary, s.line_width.max(1) * 2));
        }
        ScaleBarStyle::Ticks => {
            let base = bar_top + h;
            let mut segs = vec![[[x0, base], [x0 + bar_w, base]]];
            for (k, (a, _)) in parts.iter().enumerate() {
                let tall = k == 0 || k == left;
                segs.push([
                    [*a, base],
                    [*a, if tall { bar_top } else { bar_top + h / 2.0 }],
                ]);
            }
            segs.push([[x0 + bar_w, base], [x0 + bar_w, bar_top]]);
            pen.lines(&segs, &stroke);
        }
        ScaleBarStyle::Stepped => {
            let mut pts = Vec::new();
            for (k, (a, w)) in parts.iter().enumerate() {
                let y = if k % 2 == 0 { bar_top } else { bar_top + h };
                pts.push([*a, y]);
                pts.push([*a + *w, y]);
            }
            pen.path(
                &pts,
                false,
                None,
                Some(&Stroke::solid(primary, s.line_width.max(1) * 2)),
            );
        }
        ScaleBarStyle::Numeric => {}
    }
    let base = bar_top - gap - text::descent(ts) as f64;
    for (pos, t) in &bar.labels {
        let w = text::text_width(t, ts);
        pen.text(t, [x0 + pos - w as f64 / 2.0, base], ts, ts.size, w, 0);
    }
    // Taller than its frame, or its scale's line wider: said (the bar's own fit is `scale_bar_fit`).
    let mut over = total > f64::from(c.height) + 0.5;
    if s.show_scale {
        let t = format!("Ölçek 1/{scale}");
        let w = text::text_width(&t, ts);
        over |= w as f64 > f64::from(c.width) + 0.5;
        let y = bar_top + h + gap + text::ascent(ts) as f64;
        pen.text(&t, [x0 + (bar_w - w as f64) / 2.0, y], ts, ts.size, w, 0);
    }
    if over {
        notes.push(written_overflow(&it.id, "ölçek çubuğunun yazıları"));
    }
    let _ = bar.length;
}

/// The meridian convergence at a viewport's centre, as the host gives it.
fn convergence(ctx: &Ctx, viewport: &str) -> Option<f64> {
    ctx.inputs
        .viewports
        .iter()
        .find(|m| m.item == viewport)
        .and_then(|m| m.convergence)
}

/// A signed angle in degrees and minutes, “−0°06'”. The minute mark is the apostrophe: every drawing face draws it as a
/// narrow tick.
fn signed(deg: f64) -> String {
    let total = libm::round(deg.abs() * 60.0) as i64;
    let sign = if deg < 0.0 && total != 0 { "−" } else { "+" };
    format!("{sign}{}°{:02}'", total / 60, total % 60)
}

pub(crate) fn north_arrow(
    ctx: &Ctx,
    it: &Item,
    n: &NorthArrowItem,
    pen: &mut Pen,
    notes: &mut Vec<Note>,
) {
    let c = it.content_rect();
    let mf = n.viewport.as_ref().and_then(|id| ctx.viewports.get(id));
    if mf.is_none() {
        notes.push(Note {
            item: it.id.clone(),
            code: "broken_link",
            detail: n.viewport.clone().unwrap_or_default(),
        });
    }
    let gamma = n.viewport.as_deref().and_then(|m| convergence(ctx, m));
    if n.north != NorthKind::Grid && gamma.is_none() && mf.is_some() {
        notes.push(Note {
            item: it.id.clone(),
            code: "convergence_unknown",
            detail: String::new(),
        });
    }
    // Where the arrow points: the viewport's grid north, turned to true north by the convergence.
    let grid = mf.map_or(0, |m| m.grid_north());
    let gamma_m = gamma.map_or(0, |g| round_i64(g * 1000.0));
    let angle = match n.north {
        NorthKind::Grid => i64::from(grid),
        NorthKind::True => i64::from(grid) - gamma_m,
    };
    // The note's lines under the arrow.
    let note_style = TextStyle {
        size: (n.text.size / 2).max(1_800),
        weight: 400,
        ..n.text.clone()
    };
    let mut note_lines: Vec<String> = Vec::new();
    if n.note {
        note_lines.push(
            match n.north {
                NorthKind::Grid => "Plan kuzeyi",
                NorthKind::True => "Coğrafi kuzey",
            }
            .to_owned(),
        );
        if let Some(g) = gamma {
            note_lines.push(format!("Yakınsama {}", signed(g)));
        }
    }
    let ts = &n.text;
    let cap = text::cap_height(ts) as f64;
    let gap = cap * 0.35;
    // The note under the arrow: one block, wrapped at spaces, smaller only if it must be (to the
    // legible size); the arrow keeps at least its letter and a short arrow above it (in a roomy
    // frame the note takes only its own height and the arrow the rest).
    let note = (!note_lines.is_empty()).then(|| {
        let arrow_min = cap * 3.0;
        written_block(
            &note_lines.join("\n"),
            &note_style,
            c,
            f64::from(c.height) - arrow_min - gap,
        )
    });
    if note.as_ref().is_some_and(|b| b.overflow) {
        notes.push(written_overflow(&it.id, "kuzey okunun notu"));
    }
    let note_h = note.as_ref().map_or(0.0, |b| b.height as f64);
    let avail_h = f64::from(c.height) - note_h - if note.is_some() { gap } else { 0.0 };
    let avail_w = f64::from(c.width);
    let color = n.color.as_str();
    let cx = f64::from(c.left) + avail_w / 2.0;
    let dir = |d: f64| {
        let (s, k) = sin_cos(sat(angle));
        [d * s, -d * k]
    };
    match n.style {
        NorthArrowStyle::KentosK | NorthArrowStyle::Simple => {
            // ADR 0110's proportions: 12 wide, 22 tall, the notch at 17 from the tip.
            let ah = (avail_h - cap - gap)
                .min(avail_w * 22.0 / 12.0)
                .max(1_000.0);
            let aw = ah * 12.0 / 22.0;
            let total = cap + gap + ah;
            let top = f64::from(c.top) + (avail_h - total) / 2.0;
            let center = [cx, top + cap + gap + ah / 2.0];
            let turn = |p: [f64; 2]| rotate(p, center, sat(angle));
            let tip = turn([center[0], center[1] - ah / 2.0]);
            if n.style == NorthArrowStyle::KentosK {
                let notch = turn([center[0], center[1] - ah / 2.0 + ah * 17.0 / 22.0]);
                let right = turn([center[0] + aw / 2.0, center[1] + ah / 2.0]);
                let left = turn([center[0] - aw / 2.0, center[1] + ah / 2.0]);
                let line = Stroke::solid(color, round_um((aw / 30.0).max(250.0)));
                pen.path(&[tip, right, notch], true, Some(color), Some(&line));
                pen.path(&[tip, left, notch], true, None, Some(&line));
            } else {
                let head = ah * 0.38;
                let base = turn([center[0], center[1] + ah / 2.0]);
                let neck = turn([center[0], center[1] - ah / 2.0 + head]);
                let l = turn([center[0] - aw / 2.0, center[1] - ah / 2.0 + head]);
                let r = turn([center[0] + aw / 2.0, center[1] - ah / 2.0 + head]);
                pen.path(
                    &[base, neck],
                    false,
                    None,
                    Some(&Stroke::solid(color, round_um((aw / 12.0).max(250.0)))),
                );
                pen.path(&[tip, r, l], true, Some(color), None);
            }
            // “K” beyond the tip, upright.
            let d = dir(ah / 2.0 + gap + cap / 2.0);
            let k = "K";
            let w = text::text_width(k, ts);
            pen.text(
                k,
                [
                    center[0] + d[0] - w as f64 / 2.0,
                    center[1] + d[1] + cap / 2.0,
                ],
                ts,
                ts.size,
                w,
                0,
            );
        }
        NorthArrowStyle::Compass => {
            let letter = cap;
            let radius = ((avail_h.min(avail_w)) / 2.0 - letter * 1.6).max(1_000.0);
            let center = [cx, f64::from(c.top) + avail_h / 2.0];
            let line = Stroke::solid(color, round_um((radius / 40.0).max(180.0)));
            pen.ellipse(center, radius * 0.72, radius * 0.72, None, Some(&line));
            let point = |a: i64, len: f64| {
                let (s, k) = sin_cos(norm_mdeg(i64::from(sat(angle)) + a));
                [center[0] + len * s, center[1] - len * k]
            };
            let narrow = radius * 0.16;
            for (q, filled) in [
                (0, true),
                (90_000, false),
                (180_000, false),
                (270_000, false),
            ] {
                let p = point(q, radius);
                let l = point(q - 45_000, narrow);
                let r = point(q + 45_000, narrow);
                if filled {
                    pen.path(&[p, r, center], true, Some(color), Some(&line));
                    pen.path(&[p, l, center], true, None, Some(&line));
                } else {
                    pen.path(&[p, r, center, l], true, None, Some(&line));
                }
            }
            for (q, t) in [(0, "K"), (90_000, "D"), (180_000, "G"), (270_000, "B")] {
                let p = point(q, radius + letter * 0.9);
                let w = text::text_width(t, ts);
                let small = TextStyle {
                    weight: if q == 0 { ts.weight } else { 400 },
                    ..ts.clone()
                };
                pen.text(
                    t,
                    [p[0] - w as f64 / 2.0, p[1] + cap / 2.0],
                    &small,
                    ts.size,
                    w,
                    0,
                );
            }
        }
    }
    if let Some(b) = &note {
        pen.block(b, &note_style);
    }
}

/// A block of text the core writes under a figure (a north arrow's note): centred, at the bottom
/// of the frame, at most `room` tall (see [`written_block_in`]).
fn written_block(text: &str, style: &TextStyle, c: RectUm, room: f64) -> text::Block {
    let room = room.max(0.0);
    written_block_in(
        text,
        style,
        RectUm::new(
            c.left,
            round_um(c.bottom() as f64 - room),
            c.width,
            round_um(room),
        ),
        crate::style::HAlign::Center,
        crate::style::VAlign::Bottom,
    )
}

/// A block of text the core writes in `rect`: each line wrapped at spaces to its width, the size
/// going down only when that is not enough, and not below the legible size (`overflow` then
/// says it still does not fit).
fn written_block_in(
    text: &str,
    style: &TextStyle,
    rect: RectUm,
    align: crate::style::HAlign,
    valign: crate::style::VAlign,
) -> text::Block {
    text::layout_down_to(
        text,
        style,
        &rect,
        &text::Layout {
            align,
            valign,
            line_height: 120,
            wrap: true,
            fit: TextFit::ShrinkToFit,
        },
        text::LEGIBLE_MIN.min(style.size),
    )
}

/// A text the core writes that does not fit its item even at the legible size (`what`: whose).
pub(crate) fn written_overflow(item: &str, what: &str) -> Note {
    Note {
        item: item.to_owned(),
        code: "text_overflow",
        detail: format!("written\u{1f}{what}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles_are_written_in_degrees_and_minutes() {
        assert_eq!(signed(5.6833), "+5°41'");
        assert_eq!(signed(-0.099), "−0°06'");
        assert_eq!(signed(-0.001), "+0°00'");
        assert_eq!(signed(2.99999), "+3°00'");
    }

    #[test]
    fn scale_bar_labels_are_plain_numbers() {
        assert_eq!(metres_text(20.0), "20");
        assert_eq!(metres_text(0.5), "0.5");
        assert_eq!(metres_text(2.5), "2.5");
        assert_eq!(metres_text(0.25), "0.25");
    }

    #[test]
    fn the_longest_one_two_five_length_that_fits() {
        let mut s = match crate::kinds::default_kind("scaleBar") {
            Some(ItemKind::ScaleBar(s)) => s,
            _ => unreachable!(),
        };
        s.segments = 4;
        // 1/1000, 80 mm: 4 × 20 m (80 mm) leaves no room for the end labels; 4 × 10 m (40 mm) fits.
        let b = layout_bar(&s, 1000.0, 80_000.0).unwrap();
        assert_eq!(b.length, 10.0);
        // 1/500, 80 mm: 4 × 5 m is 40 mm; 4 × 10 m is 80 mm and does not fit with its labels.
        let b = layout_bar(&s, 500.0, 80_000.0).unwrap();
        assert_eq!(b.length, 5.0);
        // 1/50 000, 100 mm: 4 × 2 000 m is 160 mm; 4 × 1 000 m is 80 mm and fits, labels in km.
        let b = layout_bar(&s, 50_000.0, 100_000.0).unwrap();
        assert_eq!(b.length, 1000.0);
        assert_eq!(b.labels.last().unwrap().1, "4 km");
    }
}
