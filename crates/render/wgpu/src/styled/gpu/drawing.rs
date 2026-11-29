//! The frame drawn (gpu.rs's StyledGpu).

use super::*;

impl StyledGpu {
    /// Draws a view's visible batches, layer by layer in their order.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, view: &ViewStyled, samples: u32) {
        self.draw_seq(pass, view, samples, 0..view.seq.len());
    }

    /// Draws the batches of a stretch of the view's draw order (`ViewStyled::seq`):
    /// the composer's runs (docs/adr/0226).
    pub fn draw_seq(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &ViewStyled,
        samples: u32,
        range: Range<usize>,
    ) {
        let pairs = view.seq.get(range).unwrap_or(&[]);
        self.draw_through(
            pass,
            view,
            samples,
            &view.frame_bind,
            &view.pictures,
            view.raster_binds.as_ref(),
            None,
            pairs,
        );
    }

    /// A strip of the view's own picture (docs/adr/1067 §2): its batches as [`StyledGpu::draw`] draws them, those
    /// that do not reach `strip` (the view's coordinates, the camera's centre from the origin) left out.
    pub fn draw_strip(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &ViewStyled,
        samples: u32,
        strip: [f64; 4],
    ) {
        let (_, px_per_m, dpr, _, _) = view.frame_facts();
        self.draw_through(
            pass,
            view,
            samples,
            &view.frame_bind,
            &view.pictures,
            view.raster_binds.as_ref(),
            Some((strip, px_per_m, dpr)),
            &view.seq,
        );
    }

    /// The same through the lens [`StyledGpu::prepare_lens`] set: only the
    /// batches that reach its box.
    pub fn draw_lens(&self, pass: &mut wgpu::RenderPass<'_>, view: &ViewStyled) {
        if let (Some((_, bind)), Some(seen)) = (&view.lens, view.lens_view) {
            self.draw_through(
                pass,
                view,
                1,
                bind,
                &view.lens_pictures,
                view.lens_raster_binds.as_ref(),
                Some(seen),
                &view.seq,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw_through(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        view: &ViewStyled,
        samples: u32,
        frame_bind: &wgpu::BindGroup,
        pictures: &HashMap<String, (Arc<wgpu::TextureView>, wgpu::BindGroup)>,
        rasters: Option<&super::super::raster_tiles::RasterBinds>,
        seen: Option<([f64; 4], f64, f64)>,
        pairs: &[(u32, u32)],
    ) {
        let Some(pipes) = self.pipelines.get(&samples) else {
            return;
        };
        if view.layers.is_empty() || pairs.is_empty() {
            return;
        }
        pass.set_bind_group(0, frame_bind, &[]);
        let mut current: Option<Pipe> = None;
        // The last batch of a run of far hatches the next batch draws with it (docs/adr/1066 §2): the batch itself
        // when it draws alone.
        let run_end = std::cell::Cell::new(0usize);
        let mut batch = |layer: &GpuLayer, i: usize| {
            let Some(b) = layer.batches.get(i) else {
                return;
            };
            // A map service's picture tiles: their quads with the raster atlas
            // in group 0, as a raster's (docs/adr/0208 §3); it has no vertices of its own.
            if b.service.is_some() {
                let (Some(binds), Some(quads)) = (rasters, &view.quad_buffer) else {
                    return;
                };
                if !b.visible || b.quads.is_empty() {
                    return;
                }
                if current != Some(Pipe::Raster) {
                    pass.set_pipeline(pipes.get(Pipe::Raster));
                    current = Some(Pipe::Raster);
                }
                pass.set_bind_group(0, &binds.linear, &[]);
                pass.set_bind_group(1, &layer.bind[b.pattern_page], &[b.offset]);
                pass.set_vertex_buffer(0, quads.slice(..));
                pass.draw(b.quads.clone(), 0..1);
                pass.set_bind_group(0, frame_bind, &[]);
                return;
            }
            let Some(vertex) = &layer.vertex else {
                return;
            };
            if !b.visible || b.count == 0 {
                return;
            }
            // A cloud: its picture over its plan, the main camera's only (docs/adr/0207 §6).
            if let Some(paint) = &b.cloud {
                if seen.is_some() {
                    return;
                }
                let Some((_, bind)) = view.cloud_binds.get(&paint.key) else {
                    return;
                };
                if current != Some(Pipe::Cloud) {
                    pass.set_pipeline(pipes.get(Pipe::Cloud));
                    current = Some(Pipe::Cloud);
                }
                pass.set_bind_group(0, bind, &[]);
                pass.set_bind_group(1, &layer.bind[b.pattern_page], &[b.offset]);
                pass.set_vertex_buffer(0, vertex.slice(b.bytes.clone()));
                // The cloud's plan is drawn with the area shader's precise variant: its low parts too.
                if let Some(low) = &layer.low {
                    pass.set_vertex_buffer(1, low.slice(b.bytes.clone()));
                }
                pass.draw(0..b.count, 0..1);
                pass.set_bind_group(0, frame_bind, &[]);
                return;
            }
            // A raster: its tiles' quads with the raster atlas in group 0 (docs/adr/0204 §5).
            if let Some(paint) = &b.raster {
                let (Some(binds), Some(quads)) = (rasters, &view.quad_buffer) else {
                    return;
                };
                if b.quads.is_empty() {
                    return;
                }
                if current != Some(Pipe::Raster) {
                    pass.set_pipeline(pipes.get(Pipe::Raster));
                    current = Some(Pipe::Raster);
                }
                pass.set_bind_group(
                    0,
                    if paint.nearest {
                        &binds.nearest
                    } else {
                        &binds.linear
                    },
                    &[],
                );
                pass.set_bind_group(1, &layer.bind[b.pattern_page], &[b.offset]);
                pass.set_vertex_buffer(0, quads.slice(..));
                pass.draw(b.quads.clone(), 0..1);
                pass.set_bind_group(0, frame_bind, &[]);
                return;
            }
            if let Some((box_, px_per_m, dpr)) = seen
                && !layer
                    .source
                    .layer
                    .batches
                    .get(i)
                    .is_some_and(|s| s.in_view(box_, px_per_m, dpr))
            {
                return;
            }
            // A picture draws with its own texture in group 0 (docs/adr/0192 §3).
            let picture = match &b.picture {
                Some(key) => match pictures.get(key) {
                    Some((_, bind)) => Some(bind),
                    None => return,
                },
                None => None,
            };
            // A pattern tile magnified past its bitmap draws from its marks' triangles (plan/render.md RM-11), the lens at
            // its own scale.
            let px_per_m = seen.map_or(f64::from(view.uniform.px_per_m), |(_, px_per_m, _)| {
                px_per_m
            });
            let pipe = if b.vector_tile(px_per_m) {
                Pipe::TileVector
            } else {
                b.pipe
            };
            if current != Some(pipe) {
                pass.set_pipeline(pipes.get(pipe));
                current = Some(pipe);
            }
            if let Some(bind) = picture {
                pass.set_bind_group(0, bind, &[]);
            }
            pass.set_bind_group(1, &layer.bind[b.pattern_page], &[b.offset]);
            // The lens sees its own scale: its curves' level is its own (docs/adr/1063 §3).
            let source = layer.source.layer.batches.get(i);
            let level = match (seen, source.and_then(|s| s.lod.as_ref())) {
                (Some((_, px_per_m, dpr)), Some(lod)) => lod.level(
                    px_per_m / dpr.max(1e-9),
                    source
                        .and_then(|s| s.instances.as_ref())
                        .map_or(1.0, |i| i.scale),
                ),
                _ => b.level,
            };
            // The lens sees its own scale: its blocks' proxy is its own too (docs/adr/1065 §2).
            let proxied = match (seen, source.and_then(|s| s.instances.as_ref())) {
                (Some((_, px_per_m, dpr)), Some(inst)) => inst.proxied(px_per_m / dpr.max(1e-9)),
                _ => b.proxied,
            };
            let lod = source.and_then(|s| s.lod.as_ref());
            // A batch with cells draws the cells its view meets (plan/render.md RM-08): the lens its own.
            let cells = layer.source.layer.cells.get(i).and_then(|c| c.as_deref());
            let shown = match (seen, source) {
                (Some((box_, px_per_m, dpr)), Some(s)) => {
                    culled(s, cells, level, box_, px_per_m, dpr)
                }
                _ => b.shown.clone(),
            };
            if let Some(placed) = &b.own {
                pass.set_vertex_buffer(0, placed.mesh.slice(..));
                pass.set_vertex_buffer(1, placed.instances.slice(..));
                let floats = if matches!(b.pipe, Pipe::StrokeInstanced) {
                    STROKE_FLOATS
                } else {
                    AREA_FLOATS
                };
                // The placements the view meets, in their order (docs/adr/9244): the lens its own.
                let placements = match (seen, source) {
                    (Some((box_, px_per_m, dpr)), Some(s)) => {
                        placed_in(s, cells, box_, px_per_m, dpr)
                    }
                    _ => b.placed_shown.clone(),
                }
                .unwrap_or_else(|| std::iter::once(0..placed.count).collect());
                let definition: Vec<Range<u32>> =
                    match (lod, placed.proxy.clone().filter(|_| proxied)) {
                        (_, Some(proxy)) => std::iter::once(proxy).collect(),
                        (Some(lod), None) => lod
                            .ranges(level)
                            .into_iter()
                            .map(|r| {
                                (r.start / floats) as u32 * placed.per_item
                                    ..(r.end / floats) as u32 * placed.per_item
                            })
                            .filter(|r| r.end > r.start)
                            .collect(),
                        (None, None) => std::iter::once(0..placed.vertices).collect(),
                    };
                for d in &definition {
                    for p in &placements {
                        DRAWN_INSTANCES.fetch_add(
                            u64::from(p.end - p.start),
                            std::sync::atomic::Ordering::Relaxed,
                        );
                        pass.draw(d.clone(), p.clone());
                    }
                }
            } else {
                // A run of far hatches drawn as one (docs/adr/1066 §2): their areas one after another in the buffer.
                let end = run_end.get().max(i);
                let (bytes, count) = match layer.batches.get(end).filter(|_| end > i) {
                    Some(last) => (
                        b.bytes.start..last.bytes.end,
                        layer.batches[i..=end].iter().map(|g| g.count).sum(),
                    ),
                    None => (b.bytes.clone(), b.count),
                };
                pass.set_vertex_buffer(0, vertex.slice(bytes.clone()));
                if let Some(low) = &layer.low {
                    pass.set_vertex_buffer(1, low.slice(bytes));
                }
                match (lod, b.instanced) {
                    (_, true) if let Some(shown) = shown.as_ref().filter(|_| end == i) => {
                        let floats = match b.pipe {
                            Pipe::Marker => MARKER_FLOATS,
                            _ => STROKE_FLOATS,
                        };
                        for r in shown {
                            let (a, z) = ((r.start / floats) as u32, (r.end / floats) as u32);
                            if z > a {
                                DRAWN_INSTANCES.fetch_add(
                                    u64::from(z - a),
                                    std::sync::atomic::Ordering::Relaxed,
                                );
                                pass.draw(0..corners(b.pipe), a..z);
                            }
                        }
                    }
                    (_, false) if let Some(shown) = shown.as_ref().filter(|_| end == i) => {
                        for r in shown {
                            let (a, z) =
                                ((r.start / AREA_FLOATS) as u32, (r.end / AREA_FLOATS) as u32);
                            if z > a {
                                pass.draw(a..z, 0..1);
                            }
                        }
                    }
                    (Some(lod), true) => {
                        let floats = match b.pipe {
                            Pipe::Marker => MARKER_FLOATS,
                            _ => STROKE_FLOATS,
                        };
                        for r in lod.ranges(level) {
                            let (a, z) = ((r.start / floats) as u32, (r.end / floats) as u32);
                            if z > a {
                                DRAWN_INSTANCES.fetch_add(
                                    u64::from(z - a),
                                    std::sync::atomic::Ordering::Relaxed,
                                );
                                pass.draw(0..corners(b.pipe), a..z);
                            }
                        }
                    }
                    (_, true) => {
                        DRAWN_INSTANCES
                            .fetch_add(u64::from(b.count), std::sync::atomic::Ordering::Relaxed);
                        pass.draw(0..corners(b.pipe), 0..b.count)
                    }
                    // A solid fill with levels: the level's vertices.
                    (Some(lod), false) if end == i => {
                        for r in lod.ranges(level) {
                            let (a, z) =
                                ((r.start / AREA_FLOATS) as u32, (r.end / AREA_FLOATS) as u32);
                            if z > a {
                                pass.draw(a..z, 0..1);
                            }
                        }
                    }
                    (_, false) => pass.draw(0..count, 0..1),
                }
            }
            if picture.is_some() {
                pass.set_bind_group(0, frame_bind, &[]);
            }
        };
        // A service's vector tiles are drawn where its batch is (docs/adr/0208 §9).
        // `KENTOS_DIAG_SKIP` (a measurement's, plan/render.md F3): the styled batches of these pipes left undrawn.
        let skipped = |g: &GpuBatch| {
            static ASKED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            let asked = ASKED.get_or_init(|| std::env::var("KENTOS_DIAG_SKIP").unwrap_or_default());
            !asked.is_empty()
                && match g.pipe {
                    Pipe::Stroke | Pipe::StrokeInstanced => {
                        // Halves of the strokes: dashed or not, small batches or large, wide or blurred (style units).
                        let f = &g.block.f;
                        asked.split(',').any(|w| match w {
                            "stroke" => true,
                            "stroke-dash" => f[21] > 0.0,
                            "stroke-plain" => f[21] <= 0.0,
                            "stroke-small" => g.count < 2000,
                            "stroke-big" => g.count >= 2000,
                            "stroke-wide" => f[20] > 1.0,
                            "stroke-blur" => f[24] > 1.0,
                            _ => false,
                        })
                    }
                    Pipe::Solid | Pipe::SolidInstanced => asked.contains("solid"),
                    Pipe::Hatch => asked.contains("hatch"),
                    Pipe::Pattern | Pipe::Tile | Pipe::TileVector | Pipe::Gradient => {
                        asked.contains("pattern")
                    }
                    Pipe::Marker => asked.contains("marker"),
                    Pipe::Image | Pipe::Raster | Pipe::Cloud => asked.contains("raster"),
                }
        };
        let mut draw = |layer: &GpuLayer, i: usize| match layer.batches.get(i) {
            Some(g) if skipped(g) => {}
            Some(g) if !g.vector.is_empty() => {
                for id in &g.vector {
                    if let Some((tile, _)) = view.vector_layers.get(id) {
                        for j in 0..tile.batches.len() {
                            batch(tile, j);
                        }
                    }
                }
            }
            _ => batch(layer, i),
        };
        // Far hatches (docs/adr/1066 §2): where a pattern's lines are under three device pixels apart the hatch shader
        // draws their averaged coverage, which reads only the colour, the lines' width and spacing, the unit, the tile
        // and the paper width held (`hatchFs`); consecutive batches that agree on those, side by side in the buffer,
        // draw the same pixels in one call as in theirs. The lens draws each as it is.
        let (_, px_per_m, dpr, _, _) = view.frame_facts();
        let far = |g: &GpuBatch| {
            let k = if g.block.u[0] == 0 { px_per_m } else { dpr } as f32;
            g.pipe == Pipe::Hatch
                && g.visible
                && g.count > 0
                && !g.instanced
                && g.own.is_none()
                && g.picture.is_none()
                && g.raster.is_none()
                && g.service.is_none()
                && g.cloud.is_none()
                && g.vector.is_empty()
                && g.block.f[22] * k < 3.0
        };
        let alike = |a: &GpuBatch, b: &GpuBatch| {
            a.bytes.end == b.bytes.start
                && a.block.f[0..4] == b.block.f[0..4]
                && a.block.f[22..24] == b.block.f[22..24]
                && a.block.u[0] == b.block.u[0]
                && a.block.origin[0..3] == b.block.origin[0..3]
        };
        let mut k = 0;
        while k < pairs.len() {
            let (l, b) = pairs[k];
            let mut end = k;
            if let Some(layer) = view.layers.get(l as usize) {
                if seen.is_none() && layer.batches.get(b as usize).is_some_and(far) {
                    while let Some(&(nl, nb)) = pairs.get(end + 1) {
                        let (Some(last), Some(next)) = (
                            layer.batches.get(pairs[end].1 as usize),
                            layer.batches.get(nb as usize),
                        ) else {
                            break;
                        };
                        if nl != l || nb != pairs[end].1 + 1 || !far(next) || !alike(last, next) {
                            break;
                        }
                        end += 1;
                    }
                }
                run_end.set(pairs[end].1 as usize);
                draw(layer, b as usize);
                run_end.set(0);
            }
            k = end + 1;
        }
    }
}
