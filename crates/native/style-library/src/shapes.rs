//! The drawing's marker shapes, y up: a named shape as a tiny-skia path (what the renderer's atlas fills and strokes)
//! and as polylines (what a PDF writes, docs/adr/0252, and what `cad.symbols.place` writes as drawing objects,
//! docs/adr/9377). Pure: no GPU, no window. Here in the style library, below the product commands; the style page
//! re-exports it.
//!
//! One geometry draws both ([`draw`]): in float64 through the numeric base (`kentos-num`, docs/adr/9403), so a
//! symbol written as objects is the same on every platform; the atlas's path takes it as float32.

use tiny_skia::{Path, PathBuilder};

/// Shapes drawn as lines only (their fill colour, if any, strokes them).
pub const OPEN: [&str; 6] = ["cross", "x", "line", "arrow", "chevron", "arc"];

const PI: f64 = std::f64::consts::PI;

/// What a shape is drawn into: the atlas's path builder, or an outline of polylines.
pub trait Pen {
    fn move_to(&mut self, x: f64, y: f64);
    fn line_to(&mut self, x: f64, y: f64);
    fn cubic_to(&mut self, c1: [f64; 2], c2: [f64; 2], p: [f64; 2]);
    fn close(&mut self);
}

impl Pen for PathBuilder {
    fn move_to(&mut self, x: f64, y: f64) {
        PathBuilder::move_to(self, x as f32, y as f32);
    }
    fn line_to(&mut self, x: f64, y: f64) {
        PathBuilder::line_to(self, x as f32, y as f32);
    }
    fn cubic_to(&mut self, c1: [f64; 2], c2: [f64; 2], p: [f64; 2]) {
        PathBuilder::cubic_to(
            self,
            c1[0] as f32,
            c1[1] as f32,
            c2[0] as f32,
            c2[1] as f32,
            p[0] as f32,
            p[1] as f32,
        );
    }
    fn close(&mut self) {
        PathBuilder::close(self);
    }
}

/// An arc as cubic pieces of at most a quarter turn, counter-clockwise from `a0` to `a1` (radians), y up.
fn arc_on(pen: &mut dyn Pen, r: f64, a0: f64, a1: f64, move_first: bool) {
    let sweep = a1 - a0;
    let n = ((sweep.abs() / (PI / 2.0)).ceil() as usize).max(1);
    let step = sweep / n as f64;
    let k = 4.0 / 3.0 * kentos_num::tan(step / 4.0);
    let (s0, c0) = kentos_num::sin_cos(a0);
    let (mut x, mut y) = (r * c0, r * s0);
    if move_first {
        pen.move_to(x, y);
    } else {
        pen.line_to(x, y);
    }
    for i in 0..n {
        let t0 = a0 + step * i as f64;
        let t1 = t0 + step;
        let (st0, ct0) = kentos_num::sin_cos(t0);
        let (st1, ct1) = kentos_num::sin_cos(t1);
        let (x1, y1) = (r * ct1, r * st1);
        pen.cubic_to(
            [x - k * r * st0, y + k * r * ct0],
            [x1 + k * r * st1, y1 - k * r * ct1],
            [x1, y1],
        );
        x = x1;
        y = y1;
    }
}

/// [`arc_on`] into the atlas's path builder (the raster's own shapes).
pub fn arc(b: &mut PathBuilder, r: f32, a0: f32, a1: f32, move_first: bool) {
    arc_on(b, f64::from(r), f64::from(a0), f64::from(a1), move_first);
}

fn polygon(pen: &mut dyn Pen, pts: &[(f64, f64)]) {
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            pen.move_to(*x, *y);
        } else {
            pen.line_to(*x, *y);
        }
    }
    pen.close();
}

fn regular(n: usize, r: f64, rot: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let (s, c) = kentos_num::sin_cos(rot + i as f64 * 2.0 * PI / n as f64);
            (c * r, s * r)
        })
        .collect()
}

/// A gear: a body circle with square teeth, one centred on +x (the shaders' field).
fn gear(pen: &mut dyn Pen, r: f64, teeth: f64, depth: f64) {
    let n = (teeth.round() as usize).max(3);
    let rb = r * (1.0 - depth);
    let a = 2.0 * PI / n as f64;
    let hw = 0.25 * a * (rb + (r - rb) / 2.0);
    let foot = (rb * rb - hw * hw).max(0.0).sqrt();
    let side = kentos_num::atan2(hw, foot);
    let rot = |k: usize, x: f64, y: f64| {
        let (s, c) = kentos_num::sin_cos(k as f64 * a);
        (x * c - y * s, x * s + y * c)
    };
    for k in 0..n {
        let pts = [
            rot(k, foot, -hw),
            rot(k, r, -hw),
            rot(k, r, hw),
            rot(k, foot, hw),
        ];
        for (i, (x, y)) in pts.iter().enumerate() {
            if k == 0 && i == 0 {
                pen.move_to(*x, *y);
            } else {
                pen.line_to(*x, *y);
            }
        }
        arc_on(
            pen,
            rb,
            k as f64 * a + side,
            (k + 1) as f64 * a - side,
            false,
        );
    }
    pen.close();
}

/// A shape, centre (0, 0), y up, half sizes `hw`, `hh` (`shapePath`), drawn into `pen`. `params`: the hole's share,
/// the teeth, the arc's sweep (radians) and the teeth's depth.
pub fn draw(shape: &str, hw: f64, hh: f64, params: [f64; 4], pen: &mut dyn Pen) {
    let r = hw.min(hh);
    match shape {
        "square" => polygon(pen, &[(-r, -r), (r, -r), (r, r), (-r, r)]),
        "rectangle" => polygon(pen, &[(-hw, -hh), (hw, -hh), (hw, hh), (-hw, hh)]),
        "diamond" => polygon(pen, &[(0.0, hh), (hw, 0.0), (0.0, -hh), (-hw, 0.0)]),
        "triangle" => {
            let s = 2.0 * r;
            let h = s * 3f64.sqrt() / 2.0;
            polygon(
                pen,
                &[
                    (0.0, 2.0 * h / 3.0),
                    (s / 2.0, -h / 3.0),
                    (-s / 2.0, -h / 3.0),
                ],
            );
        }
        "pentagon" => polygon(pen, &regular(5, r / kentos_num::cos(PI / 5.0), PI / 2.0)),
        "hexagon" => polygon(pen, &regular(6, r / kentos_num::cos(PI / 6.0), PI / 2.0)),
        "octagon" => polygon(pen, &regular(8, r / kentos_num::cos(PI / 8.0), PI / 8.0)),
        "star" => {
            let pts: Vec<(f64, f64)> = (0..10)
                .map(|i| {
                    let (s, c) = kentos_num::sin_cos(PI / 2.0 + i as f64 * PI / 5.0);
                    let rr = if i % 2 == 1 { r * 0.4 } else { r };
                    (c * rr, s * rr)
                })
                .collect();
            polygon(pen, &pts);
        }
        "semicircle" => {
            arc_on(pen, r, 0.0, PI, true);
            pen.close();
        }
        "quartercircle" => {
            pen.move_to(0.0, 0.0);
            arc_on(pen, r, 0.0, PI / 2.0, false);
            pen.close();
        }
        "arrowhead" => polygon(pen, &[(hw, 0.0), (-hw, hh * 0.8), (-hw, -hh * 0.8)]),
        "chevron" => {
            pen.move_to(-hw, hh);
            pen.line_to(hw, 0.0);
            pen.line_to(-hw, -hh);
        }
        "cross" => {
            pen.move_to(-r, 0.0);
            pen.line_to(r, 0.0);
            pen.move_to(0.0, -r);
            pen.line_to(0.0, r);
        }
        "x" => {
            let d = r * std::f64::consts::FRAC_1_SQRT_2;
            pen.move_to(-d, -d);
            pen.line_to(d, d);
            pen.move_to(-d, d);
            pen.line_to(d, -d);
        }
        "line" => {
            pen.move_to(-hw, 0.0);
            pen.line_to(hw, 0.0);
        }
        "arrow" => {
            pen.move_to(-hw, 0.0);
            pen.line_to(hw, 0.0);
            pen.move_to(hw - hw * 0.5, hh * 0.4);
            pen.line_to(hw, 0.0);
            pen.line_to(hw - hw * 0.5, -hh * 0.4);
        }
        "gear" => gear(pen, r, params[1], params[3]),
        "arc" => {
            let half = PI.min(params[2] / 2.0);
            arc_on(pen, r, PI / 2.0 - half, PI / 2.0 + half, true);
        }
        // circle, ring and anything unknown
        _ => {
            arc_on(pen, r, 0.0, 2.0 * PI, true);
            pen.close();
        }
    }
    // A round hole in a closed shape; the even-odd fill leaves it empty and the stroke rings it.
    if params[0] > 0.0 && !OPEN.contains(&shape) {
        let hr = params[0] * r;
        arc_on(pen, hr, 0.0, 2.0 * PI, true);
        pen.close();
    }
}

/// A shape's outline as the atlas's path, centre (0, 0), y up, half sizes `hw`, `hh` (`shapePath`).
pub fn shape_path(shape: &str, hw: f32, hh: f32, params: [f32; 4]) -> Option<Path> {
    let mut b = PathBuilder::new();
    draw(
        shape,
        f64::from(hw),
        f64::from(hh),
        params.map(f64::from),
        &mut b,
    );
    b.finish()
}

/// The arcs are cubic quarter turns at most: 16 chords each is π/32.
const CHORDS: usize = 16;

/// Polylines drawn by [`draw`]: each cubic cut into [`CHORDS`] chords, each part with whether it closes.
struct Outline {
    parts: Vec<(Vec<[f64; 2]>, bool)>,
    at: [f64; 2],
    /// A ring's end is its start within this (the arithmetic of its arcs).
    near: f64,
}

impl Pen for Outline {
    fn move_to(&mut self, x: f64, y: f64) {
        self.at = [x, y];
        self.parts.push((vec![self.at], false));
    }
    fn line_to(&mut self, x: f64, y: f64) {
        self.at = [x, y];
        if let Some(last) = self.parts.last_mut() {
            last.0.push(self.at);
        }
    }
    fn cubic_to(&mut self, c1: [f64; 2], c2: [f64; 2], q: [f64; 2]) {
        let from = self.at;
        if let Some(last) = self.parts.last_mut() {
            for i in 1..=CHORDS {
                let t = i as f64 / CHORDS as f64;
                let u = 1.0 - t;
                let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                last.0.push([
                    a * from[0] + b * c1[0] + c * c2[0] + d * q[0],
                    a * from[1] + b * c1[1] + c * c2[1] + d * q[1],
                ]);
            }
        }
        self.at = q;
    }
    fn close(&mut self) {
        let near = self.near;
        if let Some(last) = self.parts.last_mut() {
            // A ring's last point is its first: written once.
            if let (Some(a), Some(z)) = (last.0.first(), last.0.last())
                && last.0.len() > 1
                && (a[0] - z[0]).abs() <= near
                && (a[1] - z[1]).abs() <= near
            {
                last.0.pop();
            }
            last.1 = true;
            self.at = last.0.first().copied().unwrap_or(self.at);
        }
    }
}

/// A shape's outline as polylines, centre (0, 0), y up, half sizes `hw`, `hh`: [`draw`] with each curve cut into
/// chords of at most π/32 of an arc, each part with whether it closes. A PDF writes a point symbol so; so does
/// `cad.symbols.place` as drawing objects.
pub fn shape_outline(
    shape: &str,
    hw: f64,
    hh: f64,
    params: [f64; 4],
) -> Vec<(Vec<[f64; 2]>, bool)> {
    let mut out = Outline {
        parts: Vec::new(),
        at: [0.0, 0.0],
        near: 1e-9 * hw.max(hh).max(1.0),
    };
    draw(shape, hw, hh, params, &mut out);
    out.parts.retain(|(pts, _)| pts.len() >= 2);
    out.parts
}
