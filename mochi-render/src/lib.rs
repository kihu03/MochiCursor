//! Offscreen rendering of Mochi.

mod mesh;
mod sheets;
use bytemuck::{Pod, Zeroable};
use glam::{Mat3, Mat4, Vec3};
use mesh::{Mesh, Vertex};
use mochi_core::{Coat, Pet, Pose, Rig};
pub use sheets::{laser, render_sheet};
use std::{borrow::Cow, error::Error};
use wgpu::{self as gpu, util::DeviceExt};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
pub const SPAN: f32 = 1.93;
const DEPTH: gpu::TextureFormat = gpu::TextureFormat::Depth24Plus;
const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Bgra8Unorm;
const COLORS: [[u32; 4]; 6] = [
    [0xffebd0, 0xf4c798, 0xfff9ed, 0x60b7ca],
    [0xffb161, 0xdd6d37, 0xfff6e6, 0x8fc9a7],
    [0xffab5b, 0x514350, 0xfff6e9, 0xdfa049],
    [0xa3aabe, 0x6b738f, 0xfff8f2, 0x83d3e5],
    [0x403c50, 0x292736, 0x655b6a, 0xffc058],
    [0xef873e, 0xbb4e24, 0xfff9eb, 0xc87938],
];
fn color(c: u32) -> [f32; 4] {
    [
        (c >> 16) as f32 / 255.,
        (c >> 8 & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
        1.,
    ]
}
#[derive(Clone, Copy)]
pub struct Style {
    pub coat: Coat,
    pub outline: bool,
    pub dark: bool,
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    camera: [[f32; 4]; 4],
    pieces: [[[f32; 4]; 4]; 15],
    meta: [[f32; 4]; 15],
    block: [[f32; 4]; 10],
    colors: [[f32; 4]; 4],
    face: [f32; 4],
    params: [f32; 4],
    ground: [[f32; 4]; 10],
    shadow_color: [f32; 4],
    mood: [f32; 4],
    marks: [[f32; 4]; 12],
    looks: [[f32; 4]; 12],
}
impl Scene {
    fn new(mesh: &mut Mesh, pose: Pose, style: Style, span: f32, cy: f32, side: u32) -> Self {
        let r = Rig::new(pose);
        let coat = match pose.pet {
            Pet::Cat => style.coat as usize,
            Pet::Corgi => 5,
        };
        let mut s = Scene::zeroed();
        s.camera = Mat4::from_mat3(pose.view()).to_cols_array_2d();
        s.params = [
            span,
            cy,
            coat as f32,
            if style.outline { 0.03 / span } else { 0. },
        ];
        s.colors = COLORS[coat].map(color);
        s.face = r.face.into();
        s.mood = r.mood.into();
        let middle = pose.project(Vec3::Y * cy);
        for (i, m) in pose.marks().take(s.marks.len()).enumerate() {
            let at = m.at - middle;
            s.marks[i] = [at.x, -at.y, m.size, side as f32 * 0.5];
            s.looks[i] = [m.sign as u8 as f32, m.alpha, m.angle, f32::from(m.behind)];
        }
        s.shadow_color = if style.dark {
            [0.046, 0.022, 0.085, 0.]
        } else {
            [0.344, 0.182, 0.276, 0.]
        };
        let mut part = |index: usize, p: mochi_core::Part, id: f32, side: f32, pad: f32| {
            s.pieces[index] = Mat4::from_mat3_translation(p.axes, p.center).to_cols_array_2d();
            s.meta[index] = [id, side, pad, 0.];
        };
        part(0, r.body, 1., 0., 0.);
        part(1, r.head, 0., 0., 0.);
        part(2, r.ears[0], 5., -1., 0.);
        part(3, r.ears[1], 5., 1., 0.);
        part(4, r.nose, 6., 0., 0.);
        if let Some(tongue) = r.tongue {
            part(14, tongue, 7., 0., 0.);
        }
        for i in 0..4 {
            part(5 + i, r.legs[i], 2., 0., f32::from(i >= 2));
            part(9 + i, r.paws[i], 3., 0., if i < 2 { r.reach } else { 0. });
        }
        let tail = if pose.pet == Pet::Corgi {
            let p = r.knots;
            let lift = p[6] - p[0];
            let up = r.body.axes.x_axis.cross(lift).normalize();
            let right = lift.normalize().cross(up);
            let width = 0.235 * r.tail_width;
            let axes = Mat3::from_cols(right * width, lift, up * width);
            s.pieces[13] = Mat4::from_mat3_translation(axes, p[0]).to_cols_array_2d();
            [p[1], p[2], p[3], p[4]]
        } else {
            s.pieces[13] = Mat4::IDENTITY.to_cols_array_2d();
            mesh.update_cat_tail(&r)
        };
        s.meta[13][0] = 4.;
        let mut shadow = |i: usize, center: Vec3, obstacle: f32, radius: f32, strength: f32| {
            s.block[i] = center.extend(obstacle).into();
            let v = pose.view() * center.with_y(-cy);
            s.ground[i] = [
                v.x + 0.014,
                v.y - 0.006,
                radius * radius,
                // Nothing touches the floor while Mochi hangs from the dot.
                strength * (1. - 0.9 * pose.hang) * if style.dark { 1.46 } else { 1. },
            ];
        };
        let fade = |y: f32, a: f32, b: f32| {
            let t = ((y - a) / (b - a)).clamp(0., 1.);
            1. - t * t * (3. - 2. * t)
        };
        shadow(
            0,
            r.head.center,
            0.612,
            0.49,
            0.194 + 0.079 * pose.loaf - 0.124 * r.leap,
        );
        shadow(1, r.body.center, 0.587, 0.632, 0.274 - 0.159 * r.leap);
        for (i, p) in tail.into_iter().enumerate() {
            let paw = r.paws[i];
            shadow(
                i + 2,
                paw.center,
                paw.axes.x_axis.length() * 0.91,
                0.167,
                0.46 * fade(paw.center.y, 0.142, 0.322),
            );
            shadow(i + 6, p, 0.138, 0.204, 0.231 * fade(p.y, 0.14, 0.4));
        }
        s
    }
}

fn pipeline(
    device: &gpu::Device,
    name: &str,
    vs: &str,
    fs: &str,
    fur: bool,
) -> gpu::RenderPipeline {
    let shader = |source: &str, stage| {
        let code = if source.starts_with("#version") {
            source.to_owned()
        } else {
            format!("{}\n{}", include_str!("scene.glsl"), source)
        };
        device.create_shader_module(gpu::ShaderModuleDescriptor {
            label: Some(name),
            source: gpu::ShaderSource::Glsl {
                shader: Cow::Owned(code),
                stage,
                defines: &[],
            },
        })
    };
    let vertex = shader(vs, gpu::naga::ShaderStage::Vertex);
    let fragment = shader(fs, gpu::naga::ShaderStage::Fragment);
    let layout = [Some(gpu::VertexBufferLayout {
        array_stride: size_of::<Vertex>() as u64,
        step_mode: gpu::VertexStepMode::Vertex,
        attributes: &gpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x2],
    })];
    device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
        label: Some(name),
        layout: None,
        vertex: gpu::VertexState {
            module: &vertex,
            entry_point: None,
            compilation_options: Default::default(),
            buffers: if fur { &layout } else { &[] },
        },
        primitive: Default::default(),
        depth_stencil: fur.then_some(gpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(true),
            depth_compare: Some(gpu::CompareFunction::Less),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: gpu::MultisampleState {
            count: if fur { 4 } else { 1 },
            ..Default::default()
        },
        fragment: Some(gpu::FragmentState {
            module: &fragment,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(gpu::ColorTargetState {
                format: FORMAT,
                blend: None,
                write_mask: gpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}
pub struct Renderer {
    device: gpu::Device,
    queue: gpu::Queue,
    mesh: Mesh,
    vertices: gpu::Buffer,
    indices: gpu::Buffer,
    uniform: gpu::Buffer,
    fur: gpu::RenderPipeline,
    finish: gpu::RenderPipeline,
    group: gpu::BindGroup,
    targets: Option<Targets>,
    pub adapter: String,
}
struct Targets {
    size: gpu::Extent3d,
    ms: gpu::TextureView,
    depth: gpu::TextureView,
    atlas: gpu::TextureView,
    output: gpu::Texture,
    view: gpu::TextureView,
    staging: gpu::Buffer,
    post: gpu::BindGroup,
    pitch: u32,
}
impl Renderer {
    pub fn new() -> Result<Self> {
        let instance =
            gpu::Instance::new(gpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter = pollster::block_on(instance.request_adapter(&gpu::RequestAdapterOptions {
            power_preference: gpu::PowerPreference::LowPower,
            ..Default::default()
        }))?;
        let info = adapter.get_info();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&gpu::DeviceDescriptor::default()))?;
        let mesh = Mesh::new();
        let buffer = |contents: &[u8], usage| {
            device.create_buffer_init(&gpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        let vertices = buffer(
            bytemuck::cast_slice(&mesh.vertices),
            gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        );
        let indices = buffer(
            bytemuck::cast_slice(&mesh.indices),
            gpu::BufferUsages::INDEX,
        );
        let uniform = buffer(
            bytemuck::bytes_of(&Scene::zeroed()),
            gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
        );
        let fur = pipeline(
            &device,
            "Mochi",
            include_str!("fur.vert"),
            include_str!("fur.frag"),
            true,
        );
        let finish = pipeline(
            &device,
            "Shadow",
            include_str!("finish.vert"),
            include_str!("finish.frag"),
            false,
        );
        let group = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &fur.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Ok(Self {
            device,
            queue,
            mesh,
            vertices,
            indices,
            uniform,
            fur,
            finish,
            group,
            targets: None,
            adapter: format!("{} ({:?})", info.name, info.backend),
        })
    }
    fn resize(&self, side: u32) -> Targets {
        let size = gpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        };
        let texture = |format, sample_count, usage| {
            self.device.create_texture(&gpu::TextureDescriptor {
                label: None,
                size,
                mip_level_count: 1,
                sample_count,
                dimension: gpu::TextureDimension::D2,
                format,
                usage: gpu::TextureUsages::RENDER_ATTACHMENT | usage,
                texture_binding_view_dimension: None,
                view_formats: &[],
            })
        };
        let ms = texture(FORMAT, 4, gpu::TextureUsages::empty()).create_view(&Default::default());
        let depth = texture(DEPTH, 4, gpu::TextureUsages::empty()).create_view(&Default::default());
        let atlas = texture(FORMAT, 1, gpu::TextureUsages::TEXTURE_BINDING)
            .create_view(&Default::default());
        let output = texture(FORMAT, 1, gpu::TextureUsages::COPY_SRC);
        let view = output.create_view(&Default::default());
        let sampler = self.device.create_sampler(&gpu::SamplerDescriptor {
            min_filter: gpu::FilterMode::Linear,
            mag_filter: gpu::FilterMode::Linear,
            ..Default::default()
        });
        let post = self.device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &self.finish.get_bind_group_layout(0),
            entries: &[
                gpu::BindGroupEntry {
                    binding: 0,
                    resource: self.uniform.as_entire_binding(),
                },
                gpu::BindGroupEntry {
                    binding: 1,
                    resource: gpu::BindingResource::TextureView(&atlas),
                },
                gpu::BindGroupEntry {
                    binding: 2,
                    resource: gpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let pitch = (4 * side).next_multiple_of(gpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let staging = self.device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: u64::from(pitch) * u64::from(side),
            usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        Targets {
            ms,
            depth,
            atlas,
            output,
            view,
            post,
            staging,
            pitch,
            size,
        }
    }

    /// BGRA, premultiplied alpha, top row first. Destination may be a native window bitmap.
    pub fn draw(
        &mut self,
        pose: Pose,
        style: Style,
        span: f32,
        cy: f32,
        side: u32,
        dest: &mut [u8],
    ) -> Result<()> {
        if self.targets.as_ref().is_none_or(|t| t.size.width != side) {
            self.targets = Some(self.resize(side));
        }
        let target = self.targets.as_ref().unwrap();
        let scene = Scene::new(&mut self.mesh, pose, style, span, cy, side);
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&scene));
        if pose.pet == Pet::Cat {
            let tail = self.mesh.cat_tail.clone();
            self.queue.write_buffer(
                &self.vertices,
                (tail.start * size_of::<Vertex>()) as u64,
                bytemuck::cast_slice(&self.mesh.vertices[tail]),
            );
        }
        let mut commands = self.device.create_command_encoder(&Default::default());
        for fur in [true, false] {
            let mut pass = commands.begin_render_pass(&gpu::RenderPassDescriptor {
                color_attachments: &[Some(gpu::RenderPassColorAttachment {
                    view: if fur { &target.ms } else { &target.view },
                    depth_slice: None,
                    resolve_target: fur.then_some(&target.atlas),
                    ops: gpu::Operations {
                        load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
                        store: if fur {
                            gpu::StoreOp::Discard
                        } else {
                            gpu::StoreOp::Store
                        },
                    },
                })],
                depth_stencil_attachment: fur.then_some(gpu::RenderPassDepthStencilAttachment {
                    view: &target.depth,
                    depth_ops: Some(gpu::Operations {
                        load: gpu::LoadOp::Clear(1.),
                        store: gpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                ..Default::default()
            });
            if fur {
                pass.set_pipeline(&self.fur);
                pass.set_bind_group(0, &self.group, &[]);
                pass.set_vertex_buffer(0, self.vertices.slice(..));
                pass.set_index_buffer(self.indices.slice(..), gpu::IndexFormat::Uint32);
                for (indices, parts) in self.mesh.batches(pose.pet) {
                    pass.draw_indexed(indices.clone(), 0, parts.clone());
                }
            } else {
                pass.set_pipeline(&self.finish);
                pass.set_bind_group(0, &target.post, &[]);
                pass.draw(0..3, 0..1);
            }
        }
        commands.copy_texture_to_buffer(
            target.output.as_image_copy(),
            gpu::TexelCopyBufferInfo {
                buffer: &target.staging,
                layout: gpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(target.pitch),
                    rows_per_image: None,
                },
            },
            target.size,
        );
        let index = self.queue.submit([commands.finish()]);
        let buf = target.staging.slice(..);
        let (tx, rx) = std::sync::mpsc::sync_channel(1);
        buf.map_async(gpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(gpu::PollType::Wait {
            submission_index: index,
            timeout: Some(std::time::Duration::from_secs(3)),
        })?;
        rx.recv()??;
        {
            let data = buf.get_mapped_range()?;
            let row = side as usize * 4;
            for (src, dst) in data
                .chunks_exact(target.pitch as usize)
                .zip(dest.chunks_exact_mut(row))
            {
                dst.copy_from_slice(&src[..row]);
            }
        }
        target.staging.unmap();
        Ok(())
    }
}
