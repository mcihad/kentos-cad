//! Uploads and the frame's preparation, and the lens (gpu.rs's StyledGpu).

use super::*;

impl StyledGpu {
    /// A layer's buffers.
    pub(super) fn upload(&self, device: &wgpu::Device, part: &Arc<StyledLayerPart>) -> GpuLayer {
        let layer = &part.layer;
        let held = part.numbers();
        // A part whose numbers are on the GPU only, met by a view without its buffers: drawn as nothing, and the view
        // says it lost the part (`ViewStyled::lost`) so the app builds it again (plan/render.md RM-19).
        let none = Numbers::default();
        let numbers = held.as_ref().unwrap_or(&none);
        let lost = held.is_none();
        let mut patterns = super::super::dashes::DashPages::default();
        let mut batches = Vec::with_capacity(layer.batches.len());
        let mut blocks: Vec<u8> = Vec::with_capacity(layer.batches.len() * self.align as usize);
        let mut own_bytes = 0u64;
        for (i, b) in layer.batches.iter().enumerate() {
            let (pipe, floats, instanced) = match &b.kind {
                BatchKind::Stroke { .. } => (Pipe::Stroke, STROKE_FLOATS, true),
                BatchKind::Marker { .. } => (Pipe::Marker, MARKER_FLOATS, true),
                BatchKind::Fill { paint } => (
                    match paint {
                        FillPaintBatch::Solid { .. } => Pipe::Solid,
                        FillPaintBatch::Hatch { .. } => Pipe::Hatch,
                        FillPaintBatch::Gradient { .. } => Pipe::Gradient,
                        FillPaintBatch::Pattern { .. } => Pipe::Pattern,
                        FillPaintBatch::Tile { .. } => Pipe::Tile,
                        FillPaintBatch::Image { .. } => Pipe::Image,
                    },
                    AREA_FLOATS,
                    false,
                ),
            };
            let mut block = self.block(b);
            // A pattern tile of SVG marks takes their program (plan/render.md RM-11) where a line takes its long dashes.
            let vectors = match &b.kind {
                BatchKind::Fill {
                    paint:
                        FillPaintBatch::Tile {
                            image,
                            size,
                            unit: Unit::World,
                            ..
                        },
                } => kentos_native_style::vector_tiles::switch(image, *size)
                    .zip(kentos_native_style::vector_tiles::program(image)),
                _ => None,
            };
            let (pattern_page, pattern_offset, pattern_count) = match &vectors {
                Some((_, program)) => patterns.insert(program),
                None => patterns.insert(&super::super::uniform::batch_dashes(b)),
            };
            if pattern_count > 0 {
                block.u[2] = pattern_offset;
                block.u[3] = pattern_count;
            }
            let vectors = vectors
                .filter(|_| pattern_count > 0)
                .map(|(switch, _)| switch);
            let offset = (i as u64 * self.align) as u32;
            blocks.extend_from_slice(&block.bytes());
            blocks.resize((i + 1) * self.align as usize, 0);
            let range = b.range.clone();
            let picture = match &b.kind {
                BatchKind::Fill {
                    paint: FillPaintBatch::Image { image, .. },
                } => Some(image.clone()),
                _ => None,
            };
            let placed = b
                .instances
                .as_ref()
                .and_then(|inst| self.placed(device, numbers, b, inst));
            if let Some(p) = &placed {
                own_bytes += p.bytes;
            }
            let pipe = match (&placed, pipe) {
                (Some(_), Pipe::Stroke) => Pipe::StrokeInstanced,
                (Some(_), Pipe::Solid) => Pipe::SolidInstanced,
                _ => pipe,
            };
            let unplaced = b.instances.is_some() && placed.is_none();
            batches.push(GpuBatch {
                own: placed,
                level: 0,
                proxied: false,
                picture,
                pipe,
                bytes: (range.start as u64 * 4)..(range.end as u64 * 4),
                // An instanced batch no instanced pipeline draws is drawn as nothing, never as its raw numbers.
                count: if unplaced || lost {
                    0
                } else {
                    (range.len() / floats) as u32
                },
                instanced,
                block,
                pattern_page,
                vectors,
                shown: None,
                placed_shown: None,
                offset,
                visible: false,
                placed: None,
            });
        }
        let (uploaded, lows) = super::super::dashes::upload_values(&layer.batches, numbers);
        let vertex = (!uploaded.is_empty()).then(|| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("kentos.styled.data"),
                contents: bytemuck::cast_slice(&uploaded),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        let low = vertex.as_ref().map(|_| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("kentos.styled.low"),
                contents: bytemuck::cast_slice(&lows),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        if blocks.is_empty() {
            blocks.resize(self.align as usize, 0);
        }
        let styles = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("kentos.styled.styles"),
            contents: &blocks,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let pattern_bytes: usize = patterns.pages.iter().map(|p| p.len() * 4).sum();
        let bind = patterns
            .pages
            .iter()
            .map(|values| {
                let pattern = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("kentos.styled.long-patterns"),
                    contents: bytemuck::cast_slice(values),
                    usage: wgpu::BufferUsages::STORAGE,
                });
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("kentos.styled.styles"),
                    layout: &self.style_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                buffer: &styles,
                                offset: 0,
                                size: wgpu::BufferSize::new(STYLE_BYTES as u64),
                            }),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: pattern.as_entire_binding(),
                        },
                    ],
                })
            })
            .collect();
        let bytes = (numbers.data.len() * 8 + blocks.len() + pattern_bytes) as u64 + own_bytes;
        drop((uploaded, lows));
        drop(held);
        if !lost {
            part.uploaded();
        }
        GpuLayer {
            id: part.id,
            source: part.clone(),
            vertex,
            low,
            styles,
            bind,
            batches,
            bytes,
            lost,
        }
    }

    /// An instanced batch's own buffers (docs/adr/1063 §2): its definition's numbers per vertex (a stroke segment once
    /// for each of its six corners) and its instances with their translations' low parts; none for a batch no
    /// instanced pipeline draws (it is then drawn as nothing, never as its raw numbers).
    pub(super) fn placed(
        &self,
        device: &wgpu::Device,
        layer: &Numbers,
        b: &kentos_native_style::StyledBatch,
        inst: &kentos_native_style::batches::Instances,
    ) -> Option<Placed> {
        let stroke = match &b.kind {
            BatchKind::Stroke { .. } => true,
            BatchKind::Fill {
                paint: FillPaintBatch::Solid { .. },
            } => false,
            _ => return None,
        };
        let data = layer.data.get(b.range.clone())?;
        let mesh = data.get(..inst.mesh)?;
        let own = data.get(inst.mesh..)?;
        let low = |at: usize| {
            layer
                .low
                .get(b.range.start + inst.mesh + at)
                .copied()
                .unwrap_or(0.0)
        };
        let per = kentos_native_style::batches::INSTANCE_FLOATS;
        let mut instances = Vec::with_capacity(inst.count as usize * INSTANCE_GPU_FLOATS);
        for (n, x) in own.chunks_exact(per).enumerate() {
            instances.extend([
                x[0],
                x[1],
                x[2],
                x[3],
                x[4],
                x[5],
                low(n * per + 4),
                low(n * per + 5),
                x[6],
                0.0,
            ]);
        }
        let mesh: Vec<f32> = if stroke {
            mesh.as_chunks::<STROKE_FLOATS>()
                .0
                .iter()
                .flat_map(|seg| std::iter::repeat_n(seg, 6).flatten().copied())
                .collect()
        } else {
            mesh.to_vec()
        };
        if mesh.is_empty() || instances.is_empty() {
            return None;
        }
        let make = |label, contents: &[f32]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents: bytemuck::cast_slice(contents),
                usage: wgpu::BufferUsages::VERTEX,
            })
        };
        // The definition's own vertices, then its far proxy's (docs/adr/1065 §2).
        let (floats, per_item) = if stroke {
            (STROKE_FLOATS, 6)
        } else {
            (AREA_FLOATS, 1)
        };
        let own_vertices = (inst.definition() / floats) as u32 * per_item;
        let proxy = inst
            .proxy
            .map(|p| own_vertices..own_vertices + (p.len / floats) as u32 * per_item);
        Some(Placed {
            bytes: ((mesh.len() + instances.len()) * 4) as u64,
            vertices: own_vertices,
            proxy,
            per_item,
            mesh: make("kentos.styled.definition", &mesh),
            instances: make("kentos.styled.instances", &instances),
            count: (instances.len() / INSTANCE_GPU_FLOATS) as u32,
        })
    }

    /// Before a frame: uploads layers the view has not drawn, drops the ones
    /// it no longer draws, decides what shows and places its images, writes
    /// the frame uniform. Returns whether an image waits for another frame.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &mut ViewStyled,
        scene: &StyledScene,
        frame: &StyledFrame,
        samples: u32,
        images: &dyn ImageSource,
    ) -> bool {
        self.ensure(device, samples);
        // Layers by id: kept ones stay (parked ones too), new ones are uploaded.
        let mut kept: HashMap<u64, GpuLayer> = view.layers.drain(..).map(|l| (l.id, l)).collect();
        kept.extend(view.parked.drain());
        view.lost = false;
        for part in &scene.layers {
            let layer = kept
                .remove(&part.id)
                .unwrap_or_else(|| self.upload(device, part));
            view.lost |= layer.lost;
            view.layers.push(layer);
        }
        // A layer whose numbers are on the GPU only stays while the app still holds its part undrawn: its buffers are
        // the only copy of its numbers. The rest go with their buffers.
        view.parked = kept
            .into_iter()
            .filter(|(_, l)| !l.lost && l.source.on_gpu_only() && Arc::strong_count(&l.source) > 1)
            .collect();
        view.under = scene.under;
        view.order = scene.order.clone();
        view.compose = scene.compose.clone();
        // A mask's source without its numbers (the mask set after its part was built to let them go): its markers'
        // boxes cannot be read, so the part is built again, as one whose buffers are gone (plan/render.md RM-19).
        view.lost |= view.masks_lack_numbers();
        // The draw order as pairs, whether the scene gave one or not (the composer splits it into runs).
        view.seq = match &view.order {
            Some(order) => order.as_ref().clone(),
            None => view
                .layers
                .iter()
                .enumerate()
                .flat_map(|(l, layer)| (0..layer.batches.len()).map(move |b| (l as u32, b as u32)))
                .collect(),
        };
        let px_per_m = frame.scale * frame.dpr;
        let uniform = frame_uniform(frame);
        queue.write_buffer(&view.frame, 0, bytemuck::bytes_of(&uniform));
        view.uniform = uniform;
        view.twist = frame.twist;
        let hw = f64::from(frame.size_px[0]) / 2.0 / px_per_m;
        let hh = f64::from(frame.size_px[1]) / 2.0 / px_per_m;
        let box_ = view_box(frame.center, hw, hh, frame.twist);
        self.atlas.begin_frame();
        // Twice at most: when the page starts over midway, every image is looked up again.
        for _ in 0..2 {
            let generation = self.atlas.generation;
            for layer in &mut view.layers {
                let batches = &layer.source.layer.batches;
                let mut cells = (0..batches.len())
                    .map(|i| layer.source.layer.cells.get(i).and_then(|c| c.as_deref()));
                for (g, b) in layer.batches.iter_mut().zip(batches) {
                    // A curve's detail level for this view (docs/adr/1063 §3), a block's far proxy (docs/adr/1065 §2).
                    g.level = b.lod.as_ref().map_or(0, |lod| {
                        lod.level(frame.scale, b.instances.as_ref().map_or(1.0, |i| i.scale))
                    });
                    // `KENTOS_DIAG_LEVEL` (a measurement's, plan/render.md F3): every batch with levels at this one.
                    if let Some(forced) = forced_level()
                        && let Some(lod) = &b.lod
                    {
                        g.level = forced.min(lod.levels.len().saturating_sub(1));
                    }
                    g.proxied = b.instances.as_ref().is_some_and(|i| i.proxied(frame.scale));
                    g.visible = b.in_scale(frame.scale_denominator)
                        && b.in_view(box_, px_per_m, frame.dpr)
                        && b.legible(px_per_m, frame.dpr);
                    // Every batch takes its own cells, shown or not: the list follows the batches one for one.
                    let own = cells.next().flatten();
                    g.shown = if g.visible {
                        culled(b, own, g.level, box_, px_per_m, frame.dpr)
                    } else {
                        None
                    };
                    g.placed_shown = if g.visible {
                        placed_in(b, own, box_, px_per_m, frame.dpr)
                    } else {
                        None
                    };
                    if !g.visible || g.vector_tile(px_per_m) {
                        continue;
                    }
                    let Some(image) = b.image() else {
                        continue;
                    };
                    let Some(hit) =
                        self.atlas
                            .lookup(image, b.image_px(px_per_m, frame.dpr), images)
                    else {
                        g.visible = false;
                        continue;
                    };
                    if g.placed == Some((generation, hit.uv)) {
                        continue;
                    }
                    g.placed = Some((generation, hit.uv));
                    g.block.set_rect(hit.uv);
                    if matches!(b.kind, BatchKind::Marker { .. }) {
                        g.block.set_aspect(hit.aspect);
                    }
                    queue.write_buffer(&layer.styles, u64::from(g.offset), &g.block.bytes());
                }
            }
            if self.atlas.generation == generation {
                break;
            }
        }
        // The visible pictures' textures, each bound with the frame (docs/adr/0192 §3).
        let mut drawn = std::collections::HashSet::new();
        for layer in &view.layers {
            for g in &layer.batches {
                if let (true, Some(key)) = (g.visible, &g.picture) {
                    drawn.insert(key.clone());
                }
            }
        }
        for key in &drawn {
            let texture = self.pictures.view(device, queue, key, images);
            let fresh = view
                .pictures
                .get(key)
                .is_some_and(|(t, _)| Arc::ptr_eq(t, &texture));
            if !fresh {
                let bind = super::super::pictures::binding(
                    device,
                    &self.frame_layout,
                    &view.frame,
                    &texture,
                    &self.pictures.sampler,
                );
                view.pictures.insert(key.clone(), (texture, bind));
                view.pictures_rev += 1;
            }
        }
        view.pictures.retain(|k, _| drawn.contains(k));
        for up in self.atlas.take_uploads() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &self.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: up.x,
                        y: up.y,
                        z: 0,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &up.data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * up.width),
                    rows_per_image: Some(up.height),
                },
                wgpu::Extent3d {
                    width: up.width,
                    height: up.height,
                    depth_or_array_layers: 1,
                },
            );
        }
        self.atlas.pending
    }

    /// Büyüteç (docs/adr/0181 §5): after [`StyledGpu::prepare`] of the same
    /// frame, the view's layers seen through a second camera, `frame`: its
    /// frame uniform in a buffer of its own, and the box it sees. What shows is
    /// the view's own choice (visibility, atlas images); single-sampled, into
    /// the host's pass.
    pub fn prepare_lens(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &mut ViewStyled,
        frame: &StyledFrame,
    ) {
        self.ensure(device, 1);
        let uniform = frame_uniform(frame);
        let (buffer, _) = view
            .lens
            .get_or_insert_with(|| frame_binding(device, self, "kentos.styled.lens"));
        queue.write_buffer(buffer, 0, bytemuck::bytes_of(&uniform));
        // The pictures the view binds, with the lens's frame too (docs/adr/0192 §3).
        let mut lens_pictures = std::mem::take(&mut view.lens_pictures);
        for (key, (texture, _)) in &view.pictures {
            let fresh = lens_pictures
                .get(key)
                .is_some_and(|(t, _)| Arc::ptr_eq(t, texture));
            if !fresh && let Some((buffer, _)) = &view.lens {
                let bind = super::super::pictures::binding(
                    device,
                    &self.frame_layout,
                    buffer,
                    texture,
                    &self.pictures.sampler,
                );
                lens_pictures.insert(key.clone(), (texture.clone(), bind));
            }
        }
        lens_pictures.retain(|k, _| view.pictures.contains_key(k));
        view.lens_pictures = lens_pictures;
        let px_per_m = frame.scale * frame.dpr;
        let hw = f64::from(frame.size_px[0]) / 2.0 / px_per_m;
        let hh = f64::from(frame.size_px[1]) / 2.0 / px_per_m;
        view.lens_view = Some((
            view_box(frame.center, hw, hh, frame.twist),
            px_per_m,
            frame.dpr,
        ));
    }
}
