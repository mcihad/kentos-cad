//! Uploads and the frame's preparation: vectors, clouds, rasters and the lens (gpu.rs's StyledGpu).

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
                // A picture on a map of another system: its small triangles, x, y, u, v, drawn as a raster's
                // tiles are with its own texture (docs/adr/0630 §2).
                BatchKind::Fill {
                    paint: FillPaintBatch::Image { warped: true, .. },
                } => (Pipe::Raster, RASTER_FLOATS, false),
                BatchKind::Fill { paint } => (
                    match paint {
                        FillPaintBatch::Solid { .. } => Pipe::Solid,
                        FillPaintBatch::Hatch { .. } => Pipe::Hatch,
                        FillPaintBatch::Gradient { .. } => Pipe::Gradient,
                        FillPaintBatch::Pattern { .. } => Pipe::Pattern,
                        FillPaintBatch::Tile { .. } => Pipe::Tile,
                        FillPaintBatch::Image { .. } => Pipe::Image,
                        FillPaintBatch::Raster { .. } | FillPaintBatch::Service { .. } => {
                            Pipe::Raster
                        }
                        FillPaintBatch::PointCloud { .. } => Pipe::Cloud,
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
            // A raster draws its tiles in view, not its frame's triangles (docs/adr/0204 §5).
            let raster = match &b.kind {
                BatchKind::Fill {
                    paint:
                        FillPaintBatch::Raster {
                            raster,
                            look,
                            affine,
                            size,
                            nearest,
                            ..
                        },
                } => Some(super::super::raster_tiles::RasterPaint::new(
                    raster, look, *affine, *size, *nearest,
                )),
                _ => None,
            };
            // A cloud shows its picture over its plan (docs/adr/0207 §6).
            let cloud = match &b.kind {
                BatchKind::Fill {
                    paint:
                        FillPaintBatch::PointCloud {
                            cloud, look, color, ..
                        },
                } => Some(super::super::points::CloudPaint::new(cloud, look, color)),
                _ => None,
            };
            // A map service shows its tiles in view (docs/adr/0208 §3, §9).
            let service = match &b.kind {
                BatchKind::Fill {
                    paint: FillPaintBatch::Service { service, .. },
                } => Some(super::super::service_tiles::ServicePaint {
                    service: service.clone(),
                }),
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
                raster,
                cloud,
                service,
                vector: Vec::new(),
                quads: 0..0,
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
        // The rasters' tiles in view (docs/adr/0204 §5): their quads in one buffer, the atlas filled.
        let raster_waits = self.prepare_rasters(device, queue, view, box_, frame, images);
        // The services' vector tiles in view (docs/adr/0208 §9), each a styled layer of its own.
        let vector_waits = self.prepare_vectors(device, queue, view, box_, frame, images);
        // The clouds' pictures (docs/adr/0207 §6), each bound with the frame.
        let cloud_waits = self.prepare_clouds(device, queue, view, frame, images);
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
        self.atlas.pending || raster_waits || cloud_waits || vector_waits
    }

    /// The clouds in view drawn into their pictures; whether a node waits for another frame.
    pub(super) fn prepare_clouds(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &mut ViewStyled,
        frame: &StyledFrame,
        images: &dyn ImageSource,
    ) -> bool {
        let mut paints: Vec<super::super::points::CloudPaint> = Vec::new();
        for layer in &view.layers {
            for g in &layer.batches {
                if let (true, Some(p)) = (g.visible, &g.cloud)
                    && !paints.iter().any(|q| q.key == p.key)
                {
                    paints.push(p.clone());
                }
            }
        }
        if paints.is_empty() {
            view.cloud_targets.clear();
            view.cloud_binds.clear();
            return false;
        }
        let waiting = self.points.prepare(
            device,
            queue,
            &paints,
            &mut view.cloud_targets,
            [
                frame.center[0] + frame.origin[0],
                frame.center[1] + frame.origin[1],
            ],
            frame.scale * frame.dpr,
            frame.dpr,
            frame.size_px,
            frame.twist,
            frame.map,
            images,
        );
        view.cloud_rev = view.cloud_rev.wrapping_add(1);
        for (key, target) in &view.cloud_targets {
            let fresh = view
                .cloud_binds
                .get(key)
                .is_some_and(|(t, _)| Arc::ptr_eq(t, &target.view));
            if !fresh {
                let bind = super::super::pictures::binding(
                    device,
                    &self.frame_layout,
                    &view.frame,
                    &target.view,
                    &self.pictures.sampler,
                );
                view.cloud_binds
                    .insert(key.clone(), (target.view.clone(), bind));
            }
        }
        view.cloud_binds
            .retain(|k, _| view.cloud_targets.contains_key(k));
        waiting
    }

    /// The services' vector tiles in view (docs/adr/0208 §9): each tile's
    /// styled layer uploaded once and kept while it is drawn lately, its
    /// batches' visibility and images decided as a layer's are; a service's
    /// batch keeps the tiles it draws, in order. Whether a tile waits.
    pub(super) fn prepare_vectors(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &mut ViewStyled,
        box_: [f64; 4],
        frame: &StyledFrame,
        images: &dyn ImageSource,
    ) -> bool {
        let mut wanted: Vec<(usize, usize, String)> = Vec::new();
        for (li, layer) in view.layers.iter_mut().enumerate() {
            for (bi, g) in layer.batches.iter_mut().enumerate() {
                if let Some(p) = &g.service {
                    g.vector.clear();
                    if g.visible {
                        wanted.push((li, bi, p.service.clone()));
                    }
                }
            }
        }
        if wanted.is_empty() && view.vector_layers.is_empty() {
            return false;
        }
        view.vector_frame += 1;
        let stamp = view.vector_frame;
        let box_world = [
            box_[0] + frame.origin[0],
            box_[1] + frame.origin[1],
            box_[2] + frame.origin[0],
            box_[3] + frame.origin[1],
        ];
        let mut waiting = false;
        for (li, bi, service) in wanted {
            let Some(sv) = images.service_view(&service).filter(|s| s.vector) else {
                continue;
            };
            let Some(seen) = super::super::service_tiles::in_view(&sv, box_world, frame.scale)
            else {
                continue;
            };
            let zoom = super::super::service_tiles::display_zoom(&sv, seen.view.units_per_px);
            let mut parts = Vec::with_capacity(seen.tiles.len());
            for &t in &seen.tiles {
                let Some(tile) = images.service_vector(&service, t, zoom) else {
                    waiting = true;
                    continue;
                };
                let id = tile.part.id;
                if let Some((_, at)) = view.vector_layers.get_mut(&id) {
                    *at = stamp;
                } else {
                    let uploaded = self.upload(device, &tile.part);
                    view.vector_layers.insert(id, (uploaded, stamp));
                }
                parts.push(id);
            }
            // Coarser tiles first: a finer one drawn over the part it shares.
            if let Some(g) = view.layers.get_mut(li).and_then(|l| l.batches.get_mut(bi)) {
                g.vector = parts;
            }
        }
        // Tiles not drawn for a while let their buffers go.
        if view.vector_layers.len() > VECTOR_LAYERS {
            let keep = stamp.saturating_sub(2);
            view.vector_layers.retain(|_, (_, at)| *at >= keep);
        }
        // Each drawn tile's batches: shown or not, their images placed.
        let px_per_m = frame.scale * frame.dpr;
        for _ in 0..2 {
            let generation = self.atlas.generation;
            for (layer, at) in view.vector_layers.values_mut() {
                if *at != stamp {
                    continue;
                }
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
        waiting
    }

    /// Points the clouds keep on the GPU (statistics).
    pub fn cloud_points(&self) -> u64 {
        self.points.resident()
    }

    /// The rasters' quads of a frame and their bindings; whether a tile waits for another frame.
    pub(super) fn prepare_rasters(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &mut ViewStyled,
        box_: [f64; 4],
        frame: &StyledFrame,
        images: &dyn ImageSource,
    ) -> bool {
        let px_per_m = frame.scale * frame.dpr;
        view.quads.clear();
        let any = view.layers.iter().any(|l| {
            l.batches
                .iter()
                .any(|g| g.visible && (g.raster.is_some() || g.service.is_some()))
        });
        if !any {
            return false;
        }
        self.rasters.begin_frame();
        self.meshes.begin_frame();
        images.raster_frame();
        images.service_frame();
        let mut uploads = 0;
        // A service's quads are relative to the tile of the view's centre
        // (docs/adr/0157): exact in float32 however far the view goes.
        let tile = super::super::service_tiles::center_tile(frame.center);
        let box_world = [
            box_[0] + frame.origin[0],
            box_[1] + frame.origin[1],
            box_[2] + frame.origin[0],
            box_[3] + frame.origin[1],
        ];
        for layer in &mut view.layers {
            let batches = &layer.source.layer.batches;
            for (g, b) in layer.batches.iter_mut().zip(batches) {
                if let Some(paint) = &g.service {
                    let shown = g
                        .visible
                        .then(|| images.service_view(&paint.service))
                        .flatten();
                    g.quads = match shown.filter(|s| !s.vector) {
                        // A picture's level by the device's pixels: sharp on a high DPI screen
                        // (a vector tile's zoom is the logical pixel's, docs/adr/0208 §3).
                        Some(service) => view.quads.add_service(
                            paint,
                            &service,
                            [tile[0] + frame.origin[0], tile[1] + frame.origin[1]],
                            box_world,
                            frame.scale * frame.dpr,
                            &mut self.rasters,
                            &mut self.meshes,
                            queue,
                            images,
                            &mut uploads,
                        ),
                        None => 0..0,
                    };
                    let origin = [
                        tile[0] as f32,
                        tile[1] as f32,
                        g.block.origin[2],
                        g.block.origin[3],
                    ];
                    if g.block.origin != origin {
                        g.block.origin = origin;
                        queue.write_buffer(&layer.styles, u64::from(g.offset), &g.block.bytes());
                    }
                    continue;
                }
                let Some(paint) = &g.raster else {
                    continue;
                };
                g.quads = if g.visible {
                    view.quads.add(
                        paint,
                        b.origin,
                        box_,
                        px_per_m,
                        frame.map.map(|m| (m, frame.origin)),
                        &mut self.rasters,
                        queue,
                        images,
                        &mut uploads,
                    )
                } else {
                    0..0
                };
            }
        }
        // The quads into the view's buffer, grown when they outgrow it.
        let bytes: &[u8] = bytemuck::cast_slice(&view.quads.data);
        if !bytes.is_empty() {
            let fits = view
                .quad_buffer
                .as_ref()
                .is_some_and(|b| b.size() >= bytes.len() as u64);
            if !fits {
                view.quad_buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("kentos.raster.quads"),
                    size: (bytes.len() as u64).next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            if let Some(buffer) = &view.quad_buffer {
                queue.write_buffer(buffer, 0, bytes);
            }
        }
        if view.raster_binds.is_none() {
            view.raster_binds = Some(super::super::raster_tiles::bindings(
                device,
                &self.frame_layout,
                &view.frame,
                &self.rasters,
            ));
        }
        view.quads.waiting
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
        // The rasters' atlas with the lens's frame too (docs/adr/0204 §5).
        if view.lens_raster_binds.is_none()
            && let Some((buffer, _)) = &view.lens
        {
            view.lens_raster_binds = Some(super::super::raster_tiles::bindings(
                device,
                &self.frame_layout,
                buffer,
                &self.rasters,
            ));
        }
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
