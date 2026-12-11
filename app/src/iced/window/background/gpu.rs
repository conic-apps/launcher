// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The world on the GPU, as an iced shader primitive.
//!
//! The Slint frontend reached the renderer through its notifier, drew into a
//! texture of its own and handed that back as an image. iced's
//! [`Primitive`](iced::widget::shader::Primitive) gives the same three pieces from
//! the other side: `prepare` has the device and the queue, `render` has a command
//! encoder and the target view. So the two world passes run into this module's own
//! colour and depth textures — iced's render pass carries no depth attachment, and
//! the world needs one between its faces — and a third pass composites the result
//! into iced's target.
//!
//! The shaders are `shaders/world.wgsl`, with the uniform block the old renderer
//! declared, unchanged.
//!
//! # What is verified, and what is not
//!
//! This module compiles, its uniform layout is the shader's by construction, and
//! the buffers it uploads are the ones [`scene`](super::scene) builds and the
//! rasteriser reads — but the draw itself has not been exercised on a device here,
//! because the environment this was written in has no window. The rasteriser is
//! therefore still what [`super::Background`] draws by default: the picture is the
//! same either way, and only the cost differs. Enabling this path is a one-line
//! change in `Background::render` and needs a session on a real machine.

use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use iced::Rectangle;
use iced::widget::shader;

use super::scene::{self, Scene};

/// `(position, alpha)` per fill vertex; `(position, blend, other, side)` per
/// outline vertex — the interleaving `scene` builds.
const FILL_STRIDE: u64 = 16;
const EDGE_STRIDE: u64 = 32;

const FILL_ATTRIBUTES: [wgpu::VertexAttribute; 2] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32];
const EDGE_ATTRIBUTES: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32, 2 => Float32x3, 3 => Float32];

const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// One frame's uniforms: the camera, the palette and the layer's opacity, in the
/// order and alignment `Globals` in `world.wgsl` declares them.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
struct Globals {
    /// x, y and z of the camera, then its focal length in pixels.
    cam: [f32; 4],
    /// Half the target's width and height, then the near and far planes.
    plane: [f32; 4],
    /// The crust, which every face is painted.
    crust: [f32; 4],
    /// The outline colour.
    outline: [f32; 4],
    /// The layer's opacity, then the outline's width in device pixels.
    opacity: [f32; 4],
}

/// What one frame of the world needs: the camera, the palette, and the buffers
/// the scene built.
#[derive(Debug, Clone)]
pub struct Primitive {
    globals: Globals,
    fills: Arc<Vec<f32>>,
    fill_indices: Arc<Vec<u32>>,
    edges: Arc<Vec<f32>>,
    size: (u32, u32),
}

/// The parameters a frame is built from.
#[derive(Debug, Clone, Copy)]
pub struct Frame {
    /// Where the camera is.
    pub cam_z: f32,
    /// The palette's `crust`, which every face is painted.
    pub crust: [f32; 3],
    /// Latte outlines in black, every other flavour in white.
    pub dark: bool,
    /// The layer's opacity, which the `.slint` drew at 0.3.
    pub opacity: f32,
}

/// The world as an iced program: it holds the scene and answers a `Primitive` per
/// frame.
pub struct World {
    /// The scene, behind a lock: `Program::draw` takes `&self`, and a primitive
    /// has to be `Sync`, so the one piece of mutable state cannot be a `RefCell`.
    scene: std::sync::Mutex<Scene>,
    frame: Frame,
    width: u32,
    height: u32,
}

impl World {
    /// A world with nothing built yet.
    pub fn new() -> Self {
        Self {
            scene: std::sync::Mutex::new(Scene::new()),
            frame: Frame {
                cam_z: 0.0,
                crust: [0.0; 3],
                dark: true,
                opacity: scene::LAYER_ALPHA,
            },
            width: 1,
            height: 1,
        }
    }

    /// The camera, the palette and the target size for the next frame.
    pub fn frame(mut self, frame: Frame, width: u32, height: u32) -> Self {
        self.frame = frame;
        self.width = width.max(1);
        self.height = height.max(1);
        self
    }
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl shader::Program<()> for World {
    type State = ();
    type Primitive = Primitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: iced::mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        // The scene is rebuilt when the camera crosses a block or the aspect
        // changes, not per frame; `true` asks it to keep the GPU buffers current.
        let aspect = self.height as f32 / self.width as f32;
        let mut scene = match self.scene.lock() {
            Ok(scene) => scene,
            Err(poisoned) => poisoned.into_inner(),
        };

        scene.update(self.frame.cam_z, aspect, true);

        let half_w = self.width as f32 / 2.0;
        let half_h = self.height as f32 / 2.0;
        let focal = half_w / scene::FOV_HALF_TAN;
        let crust = self.frame.crust;
        let outline = if self.frame.dark {
            [0.0, 0.0, 0.0, 1.0]
        } else {
            [1.0, 1.0, 1.0, 1.0]
        };

        Primitive {
            globals: Globals {
                cam: [scene::CAM_X, scene::CAM_Y, self.frame.cam_z, focal],
                plane: [
                    half_w,
                    half_h,
                    scene::NEAR_PLANE,
                    scene::VIEW_DISTANCE as f32,
                ],
                crust: [crust[0], crust[1], crust[2], 1.0],
                outline,
                opacity: [self.frame.opacity, scene::EDGE_WIDTH_DEVICE_PX, 0.0, 0.0],
            },
            fills: Arc::new(scene.fill_vertices.clone()),
            fill_indices: Arc::new(scene.fill_indices.clone()),
            edges: Arc::new(scene.edge_vertices.clone()),
            size: (self.width, self.height),
        }
    }
}

impl shader::Primitive for Primitive {
    type Pipeline = Pipelines;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &shader::Viewport,
    ) {
        pipeline.upload(device, queue, self);
    }

    fn draw(&self, _pipeline: &Self::Pipeline, _render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        // The two world passes need a depth attachment iced's pass does not have,
        // so they render into this module's own targets in `render`.
        false
    }

    fn render(
        &self,
        pipeline: &Self::Pipeline,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        _clip_bounds: &Rectangle<u32>,
    ) {
        pipeline.render(encoder, target, self.size);
    }
}

/// The GPU state every frame of this program shares.
pub struct Pipelines {
    globals: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    fill: wgpu::RenderPipeline,
    edge: wgpu::RenderPipeline,
    resolve: wgpu::RenderPipeline,
    fills: wgpu::Buffer,
    fill_indices: wgpu::Buffer,
    edges: wgpu::Buffer,
    fill_count: u32,
    edge_count: u32,
    size: (u32, u32),
    color: Option<Target>,
    depth: Option<Target>,
    resolve_bind: Option<wgpu::BindGroup>,
    resolve_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

/// A texture and the view every pass that draws into it binds.
struct Target {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
}

impl Target {
    fn new(
        device: &wgpu::Device,
        size: (u32, u32),
        label: &str,
        format: wgpu::TextureFormat,
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size.0.max(1),
                height: size.1.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { texture, view }
    }
}

impl shader::Pipeline for Pipelines {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("world"),
            source: wgpu::ShaderSource::Wgsl(super::shaders::WORLD.into()),
        });

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("world globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("world globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("world globals"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        let buffers = |label: &str| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: 64,
                usage: wgpu::BufferUsages::VERTEX
                    | wgpu::BufferUsages::INDEX
                    | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("world"),
            bind_group_layouts: &[&layout],
            push_constant_ranges: &[],
        });

        let fill = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("world fill"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("fill_vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: FILL_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &FILL_ATTRIBUTES,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fill_fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            // The world needs the test between its own faces; the composite pass
            // that follows has nothing behind it.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::GreaterEqual,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let edge = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("world edges"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("edge_vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: EDGE_STRIDE,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &EDGE_ATTRIBUTES,
                }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("edge_fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: COLOR_FORMAT,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            // The outlines are drawn over the fills and write no depth of their own.
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        // The composite reads none of the camera block, so its own group 0 is the
        // texture and its sampler; a layout has to have every group it lists bound.
        let resolve_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("world resolve"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        });
        let resolve_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("world resolve"),
                bind_group_layouts: &[&resolve_layout],
                push_constant_ranges: &[],
            });

        let resolve = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("world resolve"),
            layout: Some(&resolve_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("resolve_vertex"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("resolve_fragment"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());

        Self {
            globals,
            bind_group,
            fill,
            edge,
            resolve,
            fills: buffers("world fills"),
            fill_indices: buffers("world fill indices"),
            edges: buffers("world edges"),
            fill_count: 0,
            edge_count: 0,
            size: (1, 1),
            color: None,
            depth: None,
            resolve_bind: None,
            resolve_layout,
            sampler,
        }
    }
}

impl Pipelines {
    /// Uploads one frame: the uniform, the two vertex buffers and the index
    /// buffer, re-creating the targets when the size moved.
    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &Primitive) {
        queue.write_buffer(&self.globals, 0, bytemuck::bytes_of(&frame.globals));

        self.fills = upload(
            device,
            queue,
            &self.fills,
            "world fills",
            bytemuck::cast_slice(&frame.fills),
        );
        self.fill_indices = upload(
            device,
            queue,
            &self.fill_indices,
            "world fill indices",
            bytemuck::cast_slice(&frame.fill_indices),
        );
        self.edges = upload(
            device,
            queue,
            &self.edges,
            "world edges",
            bytemuck::cast_slice(&frame.edges),
        );
        self.fill_count = frame.fill_indices.len() as u32;
        self.edge_count = (frame.edges.len() / (EDGE_STRIDE as usize / 4)) as u32;

        if self.size != frame.size {
            self.size = frame.size;
            self.color = Some(Target::new(
                device,
                frame.size,
                "world colour",
                COLOR_FORMAT,
            ));
            self.depth = Some(Target::new(device, frame.size, "world depth", DEPTH_FORMAT));
            self.resolve_bind = self.color.as_ref().map(|color| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("world resolve"),
                    layout: &self.resolve_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&color.view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                    ],
                })
            });
        }
    }

    /// The world's two passes into its own targets, then the composite into iced's.
    fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
    ) {
        let (Some(color), Some(depth)) = (&self.color, &self.depth) else {
            return;
        };

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("world"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color.view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        if self.fill_count > 0 {
            pass.set_pipeline(&self.fill);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, self.fills.slice(..));
            pass.set_index_buffer(self.fill_indices.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..self.fill_count, 0, 0..1);
        }

        if self.edge_count > 0 {
            pass.set_pipeline(&self.edge);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, self.edges.slice(..));
            pass.draw(0..self.edge_count, 0..1);
        }

        drop(pass);

        // The composite: the offscreen texture over iced's target, in the widget's
        // own rectangle.
        let Some(resolve_bind) = &self.resolve_bind else {
            return;
        };

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("world composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        pass.set_pipeline(&self.resolve);
        pass.set_bind_group(0, resolve_bind, &[]);
        let _ = size;
        pass.draw(0..3, 0..1);
    }
}

/// Writes `data` into `buffer`, replacing it when it has outgrown it.
///
/// A buffer is only re-created when the data outgrows it, so a camera that crosses
/// a block re-uploads into the same allocation and a resize costs one new buffer
/// rather than one per frame.
fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    label: &str,
    data: &[u8],
) -> wgpu::Buffer {
    let target = if data.len() as u64 > buffer.size() {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (data.len() as u64).next_power_of_two().max(64),
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::INDEX
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    } else {
        buffer.clone()
    };

    if !data.is_empty() {
        queue.write_buffer(&target, 0, data);
    }

    target
}
