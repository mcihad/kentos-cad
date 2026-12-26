// A stretch of strokes and marks drawn one sample a pixel, laid over the drawing (docs/adr/9246): a triangle over the
// whole target, premultiplied source-over by the pipeline, at the target's sample count.

@group(0) @binding(0) var stretch: texture_2d<f32>;

@vertex fn fullVs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  let q = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
  return vec4f(q * 2.0 - 1.0, 0.0, 1.0);
}

// The stretch's picture is the target's size: the fragment's own texel is always inside it.
@fragment fn overFs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
  return textureLoad(stretch, vec2i(pos.xy), 0);
}
