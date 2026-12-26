//! Long stretches of strokes and marks drawn one sample a pixel and laid over the picture (docs/adr/9246), with the
//! shared WGSL (`shaders/wgsl/single`, `single.layout.json`): the same picture for a far smaller price, a
//! multisampled target costing every primitive several times. Their edges are smoothed in their shaders and every
//! sample of a pixel they draw gets the same colour.
//!
//! The frame's plan is made in [`Renderer::prepare_styled`] and recorded in [`Renderer::render`]: the parts between
//! the stretches go straight into the picture, in the draw order.
//!
//! [`Renderer::prepare_styled`]: crate::renderer::Renderer::prepare_styled
//! [`Renderer::render`]: crate::renderer::Renderer::render

use std::collections::HashMap;
use std::ops::Range;

/// The shader laying a stretch over the picture.
pub const SINGLE_WGSL: &str = include_str!("../../../../shaders/wgsl/single/single.wgsl");
/// Its binding and pipeline contract.
pub const SINGLE_LAYOUT_JSON: &str = include_str!("../../../../shaders/wgsl/single.layout.json");

/// One step of a frame with one-sample stretches, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Step {
    /// A stretch of the draw order on the picture's samples.
    Batches(Range<usize>),
    /// A stretch of strokes and marks on one sample a pixel, laid over the picture.
    Single(Range<usize>),
}

/// The draw order's `len` batches as steps: the stretches `singles` (in order, apart) and what is between them.
pub(crate) fn steps(len: usize, singles: &[Range<usize>]) -> Vec<Step> {
    let mut out = Vec::new();
    let mut at = 0;
    for s in singles {
        if s.start > at {
            out.push(Step::Batches(at..s.start));
        }
        out.push(Step::Single(s.clone()));
        at = s.end;
    }
    if at < len {
        out.push(Step::Batches(at..len));
    }
    out
}

/// The pipelines and layout laying a stretch over a picture of `format`.
pub struct Overlay {
    format: wgpu::TextureFormat,
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    /// By the picture's sample count, made the first time it is asked for.
    over: HashMap<u32, wgpu::RenderPipeline>,
}

impl std::fmt::Debug for Overlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Overlay")
            .field("format", &self.format)
            .field("samples", &self.over.keys().collect::<Vec<_>>())
            .finish_non_exhaustive()
    }
}

impl Overlay {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Overlay {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kentos.single"),
            source: wgpu::ShaderSource::Wgsl(SINGLE_WGSL.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("kentos.single"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("kentos.single"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });
        Overlay {
            format,
            module,
            layout,
            pipeline_layout,
            over: HashMap::new(),
        }
    }

    /// The pipeline for a picture of `samples` per pixel, made the first time.
    pub fn ensure(&mut self, device: &wgpu::Device, samples: u32) {
        if self.over.contains_key(&samples) {
            return;
        }
        let premultiplied = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::One,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let made = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("kentos.single.over"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &self.module,
                entry_point: Some("fullVs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: samples,
                ..wgpu::MultisampleState::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.module,
                entry_point: Some("overFs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format,
                    blend: Some(wgpu::BlendState {
                        color: premultiplied,
                        alpha: premultiplied,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview: None,
            cache: None,
        });
        self.over.insert(samples, made);
    }

    /// Lays the stretch in `picture` over a pass's target of `samples` per pixel.
    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        picture: &SinglePicture,
        samples: u32,
    ) {
        if let Some(pipeline) = self.over.get(&samples) {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &picture.bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }
}

/// A view's one-sample picture for one size, kept between frames.
pub(crate) struct SinglePicture {
    pub size: [u32; 2],
    view: wgpu::TextureView,
    bind: wgpu::BindGroup,
    /// Bytes of the picture, for the frame's statistics.
    pub bytes: u64,
}

impl SinglePicture {
    pub fn new(device: &wgpu::Device, overlay: &Overlay, size: [u32; 2]) -> SinglePicture {
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("kentos.single"),
                size: wgpu::Extent3d {
                    width: size[0].max(1),
                    height: size[1].max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                // Half floats: the stretch's colour and alpha kept unrounded until laid over.
                format: crate::styled::gpu::FLOAT_PICTURE_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default());
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("kentos.single"),
            layout: &overlay.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        SinglePicture {
            size,
            view,
            bind,
            bytes: u64::from(size[0]) * u64::from(size[1]) * 8,
        }
    }

    /// The picture's attachment, cleared to transparent.
    pub fn cleared(&self) -> wgpu::RenderPassColorAttachment<'_> {
        wgpu::RenderPassColorAttachment {
            view: &self.view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_its_stretches_and_what_is_between_them() {
        assert_eq!(
            steps(10, &[2..4, 6..10]),
            [
                Step::Batches(0..2),
                Step::Single(2..4),
                Step::Batches(4..6),
                Step::Single(6..10),
            ]
        );
        assert_eq!(steps(3, &[0..3]), [Step::Single(0..3)]);
        assert_eq!(steps(3, &[]), [Step::Batches(0..3)]);
    }
}
