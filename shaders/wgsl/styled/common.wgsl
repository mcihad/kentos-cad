// Styled drawing (docs/STYLE.md §6): the frame and batch style uniforms, the atlas, and helpers every styled pipeline uses.
struct Frame {
  offset: vec2f,     // camera centre, origin-relative metres: the float32 high part
  scale: vec2f,
  pxPerM: f32,       // device px per metre
  dpr: f32,
  viewport: vec2f,   // device px
  offsetLo: vec2f,   // the camera centre's low part (contract version 3)
  twist: vec2f,      // the view's twist as cos − 1 and sin; zero with the north up (contract version 8)
};
struct SStyle {
  color: vec4f,
  stroke: vec4f,
  dash0: vec4f,
  dash1: vec4f,
  rect: vec4f,
  a: vec4f,
  b: vec4f,
  c: vec4f,
  flags: vec4u,      // unit, cap | kind, shape, fit
  origin: vec4f,     // xy: the batch's tile from the layers' origin, metres, exact; z: a paper width's held px a unit (w unused)
};
// Two groups (contract version 2): the frame and the atlas together, then the batch's style. A native wgpu
// device may offer only two bind groups (Iced's does), so the atlas sits beside the frame.
@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var atlasTex: texture_2d<f32>;
@group(0) @binding(2) var atlasSmp: sampler;
@group(1) @binding(0) var<uniform> st: SStyle;

// A position is from its batch's tile (docs/adr/0157). The camera's high part less the tile's origin is exact (the
// origin is a whole multiple of 2^16 m near it); a position near the camera less that is exact too, and small; the
// camera's low part comes off last, so no step of the camera is lost however far the tile lies from the anchor.
fn toPx(p: vec2f) -> vec2f {
  let d = ((p - (frame.offset - st.origin.xy)) - frame.offsetLo) * frame.pxPerM;
  // The view's twist turns the world by minus its angle about the camera's middle (docs/adr/0285 §2).
  let c = 1.0 + frame.twist.x;
  return vec2f(d.x * c + d.y * frame.twist.y, d.y * c - d.x * frame.twist.y);
}
// Precision companion stream (contract version 10): subtract the camera's parts
// before combining them. Adding low to p first would discard the detail again.
fn toPxLow(p: vec2f, low: vec2f) -> vec2f {
  let d = ((p - (frame.offset - st.origin.xy)) + (low - frame.offsetLo)) * frame.pxPerM;
  let c = 1.0 + frame.twist.x;
  return vec2f(d.x * c + d.y * frame.twist.y, d.y * c - d.x * frame.twist.y);
}
fn pxToClip(px: vec2f) -> vec4f { return vec4f(px / (0.5 * frame.viewport), 0.0, 1.0); }
fn unitK() -> f32 { if (st.flags.x == 0u) { return frame.pxPerM; } return frame.dpr; }
// A line's width in device px per its unit (contract version 9, docs/adr/0793 §1): a paper width on the model screen
// (origin.z, the logical px a world unit at the drawing scale) is held there, zoomed in past it the line keeps its paper
// width instead of swelling with the world; zoomed out it thins with the world, a device pixel at least.
// Ekranda sabit (docs/adr/9367): origin.z below 0 holds the paper width at every zoom.
fn weightK() -> f32 {
  if (st.flags.x != 0u || st.origin.z == 0.0) { return unitK(); }
  if (st.origin.z < 0.0) { return -st.origin.z * frame.dpr; }
  return min(frame.pxPerM, st.origin.z * frame.dpr);
}
// A paper width's least on the screen zoomed out (docs/adr/9367): its width at the drawing scale up to a step by its
// weight (thin 1, middle 1.5, thick 2.5 logical px), so 0.35 and 0.70 mm stay told apart however far the view is;
// a device pixel at least.
fn weightFloor() -> f32 {
  if (st.flags.x != 0u || st.origin.z <= 0.0) { return 1.0; }
  let p = st.a.x * st.origin.z;
  var step = 1.0;
  if (p >= 1.2) { step = 1.5; }
  if (p >= 2.2) { step = 2.5; }
  return max(1.0, min(step, p) * frame.dpr);
}
fn fmod(x: f32, y: f32) -> f32 { return x - y * floor(x / y); }

fn corner(i: u32) -> vec2f {
  var c = array<vec2f, 6>(vec2f(0.0, 0.0), vec2f(1.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 0.0), vec2f(1.0, 1.0), vec2f(0.0, 1.0));
  return c[i];
}

// A dash's ink over a pixel (docs/adr/9249): the pixel's span [u - 1/2, u + 1/2] against the dash's [0, l], half the
// ramp outside the dash and half inside, as a line's sides and its butt ends are smoothed.
fn dashSpan(u: f32, l: f32) -> f32 {
  return max(clamp(u + 0.5, 0.0, 1.0) + clamp(l - u + 0.5, 0.0, 1.0) - 1.0, 0.0);
}
// Dash coverage: s in device px, pattern (raw units) scaled by k; total/on/offset as for WebGL2.
// A drawn dash shorter than a pixel followed by a gap is a dot: it inks a pixel wherever it falls (docs/adr/0186 §3).
// A longer one gives the pixel the share of it the pixel spans, with the dashes of the periods on either side
// (docs/adr/9249).
fn dashCover(s: f32, k: f32, totalRaw: f32, onShare: f32, offsetRaw: f32) -> f32 {
  let total = totalRaw * k;
  if (total <= 0.0) { return 1.0; }
  let d = array<f32, 8>(st.dash0.x, st.dash0.y, st.dash0.z, st.dash0.w, st.dash1.x, st.dash1.y, st.dash1.z, st.dash1.w);
  if (total < 4.0) {
    var dots = 0.0;
    for (var i = 0u; i < 8u; i += 2u) {
      if (d[i + 1u] > 0.0) { dots += max(0.0, 1.0 - d[i] * k); }
    }
    return min(1.0, onShare + dots / total);
  }
  let t = fmod(s + offsetRaw * k, total);
  var acc = 0.0;
  var spot = 0.0;
  var span = 0.0;
  for (var i = 0u; i < 8u; i++) {
    let l = d[i] * k;
    if ((i & 1u) == 0u) {
      if (l < 1.0 && d[i + 1u] > 0.0) {
        let e = abs(t - (acc + 0.5 * l));
        spot = max(spot, clamp(1.0 - min(e, total - e), 0.0, 1.0));
      } else if (l > 0.0) {
        let u = t - acc;
        span += dashSpan(u, l) + dashSpan(u - total, l) + dashSpan(u + total, l);
      }
    }
    acc += l;
  }
  return max(spot, min(span, 1.0));
}

