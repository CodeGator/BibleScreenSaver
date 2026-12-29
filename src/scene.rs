//! The map as one window shows it.

use crate::data::Data;
use crate::gpu::Gpu;
use crate::options::Options;
use crate::paint::{Moment, Painter};
use crate::show::{self, View};
use bytemuck::{Pod, Zeroable};

/// The time between frames, in seconds. A map does not need more.
pub const STEP: f32 = 1.0 / 30.0;
/// How long the picture takes to fade once its time is up.
const FADE_OUT: f32 = 20.0;
/// How much the sheet is enlarged, so that creeping never shows an edge.
const ZOOM: f32 = 1.012;
/// The most rows of pixels a map is drawn with; the screen stretches it from there.
const MOST_ROWS: u32 = 1080;
/// The fewest: a small preview is drawn larger and shrunk, so that it stays legible.
const FEWEST_ROWS: u32 = 540;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms {
    offset: [f32; 2],
    fade: f32,
    zoom: f32,
}

/// 1 while the picture shows, falling to 0 once it has had `dark_after` seconds, so that nothing
/// burns into the display. None means that it never goes dark.
pub fn brightness(seconds: f32, dark_after: Option<f32>) -> f32 {
    dark_after.map_or(1.0, |end| ((end - seconds) / FADE_OUT).clamp(0.0, 1.0))
}

/// The texture the drawn map is copied into, and what binds it to the shader.
struct Sheet {
    texture: wgpu::Texture,
    group: wgpu::BindGroup,
}

pub struct Scene {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    data: Data,
    painter: Option<(Painter, Sheet)>,
    testament: String,
    pace: i32,
    /// Whether to note each event, so as to carry on from it next time.
    remember: bool,
    index: usize,
    /// When this event began, and what the map was looking at then.
    began: f32,
    from: View,
    view: View,
}

impl Scene {
    pub fn new(
        gpu: &Gpu,
        options: &Options,
        format: wgpu::TextureFormat,
        seed: u64,
        remember: bool,
    ) -> Result<Self, String> {
        let data = Data::load()?;
        let index = show::starting(
            &data,
            &options.testament,
            &options.start,
            &Options::left_off(),
            // The low digits of the clock are too even to be dice by themselves.
            seed / 1000,
        );
        if remember {
            Options::leave_off(&data.events[index].reference);
        }
        let device = &gpu.device;
        let shader = device.create_shader_module(wgpu::include_wgsl!("blit.wgsl"));
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(
                    0,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                ),
                entry(
                    1,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                entry(
                    2,
                    wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                ),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("map"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: size_of::<Uniforms>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Ok(Self {
            pipeline,
            layout,
            sampler,
            uniforms,
            data,
            painter: None,
            testament: options.testament.clone(),
            pace: options.pace,
            remember,
            index,
            began: 0.0,
            from: show::OPENING,
            view: show::OPENING,
        })
    }

    fn sheet(&self, gpu: &Gpu, width: u32, height: u32) -> Sheet {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&Default::default());
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniforms.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        Sheet { texture, group }
    }

    /// Moves on to where the show is at `time`, for a screen `aspect` times as wide as high.
    fn advance(&mut self, time: f32, aspect: f32) -> Moment {
        let timing =
            |scene: &Self| show::timing(&scene.data, &scene.data.events[scene.index], scene.pace);
        if time - self.began > timing(self).total() {
            self.index = show::allowed(&self.data, self.index + 1, &self.testament);
            self.began = time;
            self.from = self.view;
            if self.remember {
                Options::leave_off(&self.data.events[self.index].reference);
            }
        }
        let now = timing(self);
        let t = time - self.began;
        let event = &self.data.events[self.index];
        let to = show::view_for(&self.data, event, aspect);
        self.view = show::between(self.from, to, t / now.travel);
        let arrived = (t - now.travel * 0.7).clamp(0.0, 1.0);
        let drawn = ((t - now.travel) / now.draw).clamp(0.0, 1.0);
        let journey = event.route.len() > 1;
        Moment {
            index: self.index,
            view: self.view,
            // Eases in and out.
            journey: drawn * drawn * (3.0 - 2.0 * drawn),
            marker: if journey {
                ((drawn - 0.9) * 10.0).clamp(0.0, 1.0)
            } else {
                arrived
            },
            caption: arrived.min(((now.total() - t) / 0.7).clamp(0.0, 1.0)),
            clock: time,
        }
    }

    /// Draws the map as it is `time` seconds in, at a brightness from 0 to 1, into a target of
    /// the size given.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        (width, height): (u32, u32),
        time: f32,
        brightness: f32,
    ) -> Result<(), String> {
        let mut offset = [0.0, 0.0];
        let fade = brightness;
        // Once dark, the cleared black frame is all that is needed.
        if brightness > 0.0 {
            let rows = height.clamp(FEWEST_ROWS, MOST_ROWS);
            let columns = (u64::from(width) * u64::from(rows) / u64::from(height.max(1))) as u32;
            let size = (columns.max(1), rows);
            if self
                .painter
                .as_ref()
                .is_none_or(|(p, _)| (p.frame.width(), p.frame.height()) != size)
            {
                let painter = Painter::new(size.0, size.1)?;
                let sheet = self.sheet(gpu, size.0, size.1);
                self.painter = Some((painter, sheet));
            }
            let moment = self.advance(time, size.0 as f32 / size.1 as f32);
            if let Some((painter, sheet)) = &mut self.painter {
                painter.paint(&self.data, &moment);
                gpu.queue.write_texture(
                    sheet.texture.as_image_copy(),
                    painter.frame.data(),
                    wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(size.0 * 4),
                        rows_per_image: None,
                    },
                    sheet.texture.size(),
                );
                // The sheet creeps a few pixels, so that no line stays on one spot for long.
                offset = [
                    (time / 47.0).sin() * 4.0 / size.0 as f32,
                    (time / 61.0).cos() * 3.0 / size.1 as f32,
                ];
            }
        }
        let uniforms = Uniforms {
            offset,
            fade,
            zoom: ZOOM,
        };
        gpu.queue
            .write_buffer(&self.uniforms, 0, bytemuck::bytes_of(&uniforms));
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some((_, sheet)) = &self.painter
                && fade > 0.0
            {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &sheet.group, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        gpu.queue.submit([encoder.finish()]);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn goes_dark_only_when_asked() {
        assert_eq!(brightness(0.0, Some(900.0)), 1.0);
        assert_eq!(brightness(890.0, Some(900.0)), 0.5);
        assert_eq!(brightness(1000.0, Some(900.0)), 0.0);
        assert_eq!(brightness(1e6, None), 1.0);
    }
}
