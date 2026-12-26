//! A frame rendered: moved, zoomed and whole (renderer.rs's Renderer).

use super::*;

impl Renderer {
    /// A panned view's picture (docs/adr/1067 §2): the kept one moved by `shift` whole picture pixels (x right, y
    /// down), then the strips the move uncovered drawn as the whole picture would draw them there. The moved part is
    /// set aside (`Targets::scratch`) while the pass draws the strips into the picture, its samples resolved over the
    /// whole picture as always, and is laid back over all but the strips. Each strip draws only the batches that reach
    /// it (a few pixels round it, for their widths).
    pub(super) fn render_moved(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        state: &View,
        targets: &Targets,
        pipes: &Pipelines,
        [dx, dy]: [i32; 2],
        clear: wgpu::Color,
    ) {
        let [w, h] = targets.size;
        let (ax, ay) = (dx.unsigned_abs(), dy.unsigned_abs());
        // The part of the old picture still in view: from (sx, sy) to (tx, ty), cw × ch.
        let (sx, tx) = if dx >= 0 { (0, ax) } else { (ax, 0) };
        let (sy, ty) = if dy >= 0 { (0, ay) } else { (ay, 0) };
        let (cw, ch) = (w - ax, h - ay);
        let copy = |enc: &mut wgpu::CommandEncoder,
                    from: &wgpu::Texture,
                    at: [u32; 2],
                    to: &wgpu::Texture,
                    into: [u32; 2]| {
            enc.copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: from,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: at[0],
                        y: at[1],
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: to,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: into[0],
                        y: into[1],
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d {
                    width: cw,
                    height: ch,
                    depth_or_array_layers: 1,
                },
            );
        };
        copy(
            encoder,
            &targets.resolve_texture,
            [sx, sy],
            &targets.scratch,
            [tx, ty],
        );
        // The strips: the columns uncovered at the left or right edge, the rows at the top or bottom between them.
        let mut strips: Vec<[u32; 4]> = Vec::with_capacity(2);
        if ax > 0 {
            strips.push(if dx > 0 {
                [0, 0, ax, h]
            } else {
                [w - ax, 0, w, h]
            });
        }
        if ay > 0 {
            strips.push(if dy > 0 {
                [tx, 0, tx + cw, ay]
            } else {
                [tx, h - ay, tx + cw, h]
            });
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kentos.cad2d.picture.strips"),
                color_attachments: &[Some(targets.attachment(clear))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            for strip in &strips {
                let [x0, y0, x1, y1] = *strip;
                pass.set_scissor_rect(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1));
                state.draw_strip(
                    &mut pass,
                    pipes,
                    self.styled.as_ref().map(|g| (g, targets.samples)),
                    state.parts.len() - state.overlays,
                    state.box_of(*strip, MOVED_STRIP_MARGIN_PX),
                );
            }
        }
        copy(
            encoder,
            &targets.scratch,
            [tx, ty],
            &targets.resolve_texture,
            [tx, ty],
        );
    }

    /// A zoomed view's picture (docs/adr/1068): the source scaled into the pixels it covers, sampled once with a
    /// linear filter, then the ring a zoom out uncovered drawn as the whole picture would draw it there.
    pub(super) fn render_zoomed(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        state: &View,
        targets: &Targets,
        pipes: &Pipelines,
        plan: &crate::zoomed::Plan,
        clear: wgpu::Color,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("kentos.cad2d.picture.zoomed"),
            color_attachments: &[Some(targets.attachment(clear))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        // The ring from the wide picture, under the source; else drawn.
        if plan.wide.is_some() {
            pass.set_pipeline(&pipes.zoomed);
            pass.set_bind_group(0, &targets.wide_bind, &[]);
            pass.draw(0..3, 0..1);
        }
        for strip in &plan.strips {
            let [x0, y0, x1, y1] = *strip;
            pass.set_scissor_rect(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1));
            state.draw_strip(
                &mut pass,
                pipes,
                self.styled.as_ref().map(|g| (g, targets.samples)),
                state.parts.len() - state.overlays,
                state.box_of(*strip, MOVED_STRIP_MARGIN_PX),
            );
        }
        let [x0, y0, x1, y1] = plan.inner;
        pass.set_scissor_rect(x0, y0, (x1 - x0).max(1), (y1 - y0).max(1));
        pass.set_pipeline(&pipes.zoomed);
        pass.set_bind_group(0, &targets.zoom_bind, &[]);
        pass.draw(0..3, 0..1);
    }

    /// Draws `view` into its own targets and composes the picture into
    /// `target` (the host's frame) inside the area, clipped to `clip`
    /// (x, y, width, height in device pixels). The host's frame keeps what is
    /// outside the area.
    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        clip: [u32; 4],
        view: ViewId,
    ) {
        let Some(state) = self.views.get(&view) else {
            return;
        };
        let Some(targets) = &state.targets else {
            return;
        };
        let Some(pipes) = self.pipelines.get(&targets.samples) else {
            return;
        };
        let [r, g, b, a] = state.clear.map(f64::from);
        // A kept picture that is still the one this frame shows is composed as it is.
        let key = state.picture_key();
        if !(state.keep && targets.holds(key))
            && let (Some(steps), Some(single), Some(overlay), Some(gpu), Some(styled)) = (
                &state.steps,
                &state.single,
                &self.overlay,
                &self.styled,
                &state.styled,
            )
        {
            // The ground first, the draw order's steps, the highlights last (docs/adr/9246): each one-sample stretch is
            // drawn into its own picture, then laid over in the picture's next pass, what follows it in the same one.
            let under = styled.under.min(state.parts.len());
            let mut rest = steps.as_slice();
            let mut first = true;
            while !rest.is_empty() {
                let laid = if let Some((Step::Single(seq), after)) = rest.split_first() {
                    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("kentos.single"),
                        color_attachments: &[Some(single.cleared())],
                        depth_stencil_attachment: None,
                        timestamp_writes: None,
                        occlusion_query_set: None,
                    });
                    gpu.draw_seq(
                        &mut pass,
                        styled,
                        crate::styled::gpu::FLOAT_PICTURE,
                        seq.clone(),
                    );
                    rest = after;
                    true
                } else {
                    false
                };
                let batches = if let Some((Step::Batches(seq), after)) = rest.split_first() {
                    rest = after;
                    Some(seq.clone())
                } else {
                    None
                };
                let last = rest.is_empty();
                let clear = first.then_some(wgpu::Color { r, g, b, a });
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("kentos.cad2d.picture"),
                    color_attachments: &[Some(targets.attachment_kept(clear, last))],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                if first {
                    pass.set_bind_group(0, &state.bind_group, &[]);
                    pass.set_pipeline(&pipes.background);
                    pass.draw(0..layout::BACKGROUND.vertex_count.unwrap_or(3), 0..1);
                    state.draw_parts(&mut pass, pipes, 0..under);
                    first = false;
                }
                if laid {
                    overlay.draw(&mut pass, single, targets.samples);
                }
                if let Some(seq) = batches {
                    gpu.draw_seq(&mut pass, styled, targets.samples, seq);
                }
                if last {
                    // The highlights, at their width.
                    pass.set_bind_group(0, &state.highlight.1, &[]);
                    state.draw_parts(&mut pass, pipes, under..state.parts.len() - state.overlays);
                }
            }
            if state.keep {
                targets.keep(key);
            }
            // The plain picture, its strokes laid over one sample a pixel: a pan moves it.
            targets.hold(state.held_now());
            targets.set_sharp(state.sharp_now());
            targets.set_source(None);
            targets.set_wide_at(None);
        } else if let Some(shift) = state
            .shift()
            .filter(|_| !(state.keep && targets.holds(key)))
        {
            // Panned by whole pixels (docs/adr/1067 §2): the kept picture moved, the strips it uncovered drawn. The
            // move uses the spare texture: a zoom's source there is gone.
            self.render_moved(
                encoder,
                state,
                targets,
                pipes,
                shift,
                wgpu::Color { r, g, b, a },
            );
            targets.keep(key);
            targets.hold(state.held_now());
            targets.set_sharp(state.sharp_now());
            targets.set_source(None);
        } else if let Some((plan, refresh)) = state
            .zoom
            .as_ref()
            .filter(|_| !(state.keep && targets.holds(key)))
        {
            // Zoomed by the wheel (docs/adr/1068): the sharp picture scaled, the ring it does not cover drawn.
            if *refresh {
                encoder.copy_texture_to_texture(
                    targets.resolve_texture.as_image_copy(),
                    targets.scratch.as_image_copy(),
                    wgpu::Extent3d {
                        width: targets.size[0],
                        height: targets.size[1],
                        depth_or_array_layers: 1,
                    },
                );
                targets.set_source(targets.sharp());
            }
            self.render_zoomed(
                encoder,
                state,
                targets,
                pipes,
                plan,
                wgpu::Color { r, g, b, a },
            );
            targets.keep(key);
            // A scaled picture is neither moved by a pan nor scaled again.
            targets.hold(None);
            targets.set_sharp(None);
        } else if !(state.keep && targets.holds(key)) {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("kentos.cad2d.picture"),
                color_attachments: &[Some(targets.attachment(wgpu::Color { r, g, b, a }))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            state.draw(
                &mut pass,
                pipes,
                self.styled.as_ref().map(|g| (g, targets.samples)),
                state.parts.len() - state.overlays,
            );
            drop(pass);
            if state.keep {
                targets.keep(key);
            }
            targets.hold(state.held_now());
            targets.set_sharp(state.sharp_now());
            // The wide picture beside the source, for a zoom out's ring (docs/adr/1068 §2).
            if let Some((wide, from_source)) = state.new_wide() {
                let from = if from_source {
                    &targets.scratch
                } else {
                    &targets.resolve_texture
                };
                encoder.copy_texture_to_texture(
                    from.as_image_copy(),
                    targets.wide.as_image_copy(),
                    wgpu::Extent3d {
                        width: targets.size[0],
                        height: targets.size[1],
                        depth_or_array_layers: 1,
                    },
                );
                targets.set_wide_at(Some(wide));
            }
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("kentos.cad2d.compose"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        let [x, y, w, h] = state.placed;
        pass.set_viewport(x, y, w, h, 0.0, 1.0);
        pass.set_scissor_rect(clip[0], clip[1], clip[2].max(1), clip[3].max(1));
        self.compose.draw(&mut pass, targets);
        // The overlays over the picture, at the host's resolution, in the host's area.
        if let (Some((_, bind)), Some(host)) = (&state.overlay, self.pipelines.get(&1))
            && state.overlays > 0
        {
            let [x, y, w, h] = state.viewport;
            pass.set_viewport(x, y, w, h, 0.0, 1.0);
            pass.set_bind_group(0, bind, &[]);
            let all = state.parts.len();
            state.draw_parts(&mut pass, host, all - state.overlays..all);
        }
        // The texts over the picture and the overlays, at the host's resolution (docs/adr/9212 §5): a kept, moved or
        // scaled picture keeps none of them, so they move with the camera whatever the picture does.
        if let Some(gpu) = &self.glyphs
            && !state.glyphs.is_empty()
        {
            let [x, y, w, h] = state.viewport;
            pass.set_viewport(x, y, w, h, 0.0, 1.0);
            for (_, layer) in &state.glyphs {
                gpu.draw(&mut pass, layer, 1);
            }
        }
    }
}
