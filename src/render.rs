//! Six Sapphire frame graph passes. Keep the sampled HDR targets and their bind
//! groups together across frames. Multisample attachments and scene depth are transient.
use crate::{
    geo::{Mesh, Vertex},
    ui::Ui,
};
use sapphire_math::{Aabb, Frustum, Mat4, Sphere, Vec3, Vec4};
use sapphire_render::{
    CameraData,
    graph::{FrameGraph, GraphExecutor, PassContext, TextureId},
};
use sapphire_rhi::{
    GpuContext, TransientDesc,
    wgpu::{
        self,
        BindingResource::{Sampler, TextureView},
        util::DeviceExt,
    },
};

const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SHADOW_SIZE: u32 = 2048;
const MAX_LIGHTS: usize = 64;
const GRID: usize = 16;
type Lamp = ([f32; 4], [f32; 4]);

#[derive(Clone, Copy, Default)]
pub struct Params {
    pub terror: f32,
    pub torch: bool,
    pub first_person: bool,
    pub flashes: bool,
}

// Matches Frame in film.wgsl. A lamp is two adjacent vec4s.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Frame {
    vp: [[f32; 4]; 4],
    ivp: [[f32; 4]; 4],
    eye: [f32; 4],
    lens: [f32; 4],
    fx: [f32; 4],
    sky: [f32; 4],
    sunlight: [f32; 4],
    mood: [f32; 4],
    lamp_pos: [f32; 4],
    lamp_dir: [f32; 4],
    light_vp: [[f32; 4]; 4],
    lamps: [[[f32; 4]; 2]; MAX_LIGHTS],
    tiles: [[u32; 4]; GRID * GRID],
}

// Stabilize the orthographic shadow projection on whole shadow texels so the
// edges don't crawl as the camera moves. Depth increases towards the light.
fn light_view(cam: &CameraData, sun: Vec3) -> Mat4 {
    const HALF: f32 = 34.;
    let center = cam.position - cam.view.row(2).truncate() * 14.;
    let x = Vec3::Y.cross(sun).normalize();
    let y = sun.cross(x);
    let texel = 2. * HALF / SHADOW_SIZE as f32;
    let axis = |dir: Vec3| dir.extend(-(dir.dot(center) / texel).round() * texel) / HALF;
    Mat4::from_cols(
        axis(x),
        axis(y),
        sun.extend(160. - sun.dot(center)) / 320.,
        Vec4::W,
    )
    .transpose()
}

// A 16 m street cell uses two 32-bit masks. The shader only visits lamps that
// reach that cell, even when there are hundreds of lights across the district.
fn gather_lights(
    frame: &mut Frame,
    view: &Frustum,
    scratch: &mut Vec<(f32, Lamp)>,
    dynamic: &[Lamp],
    scenery: &[Lamp],
) {
    let eye = Vec4::from_array(frame.eye).truncate();
    scratch.clear();
    for (lights, bonus) in [(dynamic, 6.), (scenery, 0.)] {
        for &(pos, color) in lights {
            let center = Vec4::from_array(pos).truncate();
            if pos[3] > 0. && view.intersects_sphere(&Sphere::new(center, pos[3] + 1.)) {
                let priority = eye.distance(center) - pos[3] - bonus;
                scratch.push((priority, (pos, color)));
            }
        }
    }
    if scratch.len() > MAX_LIGHTS {
        scratch.select_nth_unstable_by(MAX_LIGHTS, |a, b| a.0.total_cmp(&b.0));
        // Ease distant lights out before they drop out of the nearest set.
        let edge = scratch[MAX_LIGHTS].0;
        scratch.truncate(MAX_LIGHTS);
        if edge > 14. {
            for (priority, (_, color)) in scratch.iter_mut() {
                color[3] *= ((edge - *priority) / 7.).clamp(0., 1.);
            }
        }
    }
    frame.lens[2] = scratch.len() as f32;
    let tile = |x: f32| ((x / 16. + 8.) as usize).min(GRID - 1);
    for (i, &(_, (pos, color))) in scratch.iter().enumerate() {
        frame.lamps[i] = [pos, color];
        let [x, _, z, r] = pos;
        for row in tile(z - r)..=tile(z + r) {
            for col in tile(x - r)..=tile(x + r) {
                frame.tiles[row * GRID + col][i / 32] |= 1 << (i % 32);
            }
        }
    }
}

struct Scenery {
    buffer: wgpu::Buffer,
    chunks: Vec<(Aabb, std::ops::Range<u32>)>,
    lights: Vec<Lamp>,
}

impl Scenery {
    fn new(gpu: &GpuContext, mesh: &Mesh) -> Self {
        let buffer = gpu
            .device()
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("scenery"),
                contents: bytemuck::cast_slice(&mesh.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        // Buildings and props are authored locally, so contiguous chunks keep
        // draw order and need neither a second vertex copy nor an index buffer.
        let mut chunks = Vec::new();
        let (mut start, mut end) = (0, 0);
        let mut bounds: Option<Aabb> = None;
        for vertices in mesh.vertices.chunks(3 * 128) {
            let part = Aabb::from_points(vertices.iter().map(|v| Vec3::from_array(v.pos))).unwrap();
            let merged = bounds.map_or(part, |b| b.merge(&part));
            if let Some(prev) = bounds
                && merged.half_extents().max_element() > 10.
            {
                chunks.push((prev, start..end));
                start = end;
                bounds = Some(part);
            } else {
                bounds = Some(merged);
            }
            end += vertices.len() as u32;
        }
        if let Some(last) = bounds {
            chunks.push((last, start..end));
        }
        Self {
            buffer,
            chunks,
            lights: mesh.lights.clone(),
        }
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>, view: &Frustum) {
        if self.chunks.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        let mut run = 0..0;
        for (bounds, range) in &self.chunks {
            if view.intersects_aabb(bounds) {
                if run.end != range.start {
                    if !run.is_empty() {
                        pass.draw(run, 0..1);
                    }
                    run = range.clone();
                } else {
                    run.end = range.end;
                }
            }
        }
        if !run.is_empty() {
            pass.draw(run, 0..1);
        }
    }
}

#[derive(Default)]
struct Batch {
    buffer: Option<wgpu::Buffer>,
    len: u32,
}

impl Batch {
    fn upload(&mut self, gpu: &GpuContext, label: &'static str, vertices: &[Vertex]) {
        self.len = vertices.len() as u32;
        if vertices.is_empty() {
            return;
        }
        let bytes = bytemuck::cast_slice(vertices);
        let size = bytes.len() as u64;
        if self.buffer.as_ref().is_none_or(|b| b.size() < size) {
            self.buffer = Some(
                gpu.device().create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: size
                        .next_power_of_two()
                        .min(gpu.device().limits().max_buffer_size),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
            );
        }
        gpu.queue()
            .write_buffer(self.buffer.as_ref().unwrap(), 0, bytes);
    }

    fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.len != 0 {
            pass.set_vertex_buffer(0, self.buffer.as_ref().unwrap().slice(..));
            pass.draw(0..self.len, 0..1);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Shadow,
    Mirror,
    Opaque,
    Transparent,
    Weather,
    Screen,
    Ui,
}

struct Pipelines {
    shadow: wgpu::RenderPipeline,
    reflection: wgpu::RenderPipeline,
    painted: wgpu::RenderPipeline,
    transparent: wgpu::RenderPipeline,
    weather: wgpu::RenderPipeline,
    bloom: wgpu::RenderPipeline,
    fog: wgpu::RenderPipeline,
    samples: u32,
    composite: wgpu::RenderPipeline,
    ui: wgpu::RenderPipeline,
}

impl Pipelines {
    fn new(gpu: &GpuContext, output: wgpu::TextureFormat) -> Self {
        let module = gpu
            .device()
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("film.wgsl"),
                source: wgpu::ShaderSource::Wgsl(include_str!("film.wgsl").into()),
            });
        let vertices = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Unorm8x4, 3 => Float32x4],
        })];
        let hdr = gpu.format_support(HDR);
        let samples = if hdr.multisample_resolve
            && hdr.supports_samples(4)
            && gpu.format_support(DEPTH).supports_samples(4)
            && !crate::has("--supersample")
        {
            4
        } else {
            1
        };
        let make = |vs, fs, format, mode| {
            let depth_stencil = !matches!(mode, Mode::Screen | Mode::Ui);
            let depth_stencil = depth_stencil.then_some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(matches!(
                    mode,
                    Mode::Opaque | Mode::Shadow | Mode::Mirror
                )),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: Default::default(),
                bias: if mode == Mode::Shadow {
                    wgpu::DepthBiasState {
                        constant: -1,
                        slope_scale: -1.25,
                        clamp: 0.,
                    }
                } else {
                    Default::default()
                },
            });
            let blend = match mode {
                Mode::Transparent | Mode::Weather => {
                    Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING)
                }
                Mode::Ui => Some(wgpu::BlendState::ALPHA_BLENDING),
                _ => None,
            };
            // Preserve the depth information stored in scene alpha under particles.
            let write_mask = if matches!(mode, Mode::Transparent | Mode::Weather) {
                wgpu::ColorWrites::COLOR
            } else {
                wgpu::ColorWrites::ALL
            };
            gpu.device()
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(fs),
                    layout: None,
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some(vs),
                        buffers: if matches!(mode, Mode::Screen | Mode::Weather) {
                            &[]
                        } else {
                            &vertices
                        },
                        compilation_options: Default::default(),
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil,
                    multisample: wgpu::MultisampleState {
                        count: if matches!(mode, Mode::Opaque | Mode::Transparent | Mode::Weather) {
                            samples
                        } else {
                            1
                        },
                        ..Default::default()
                    },
                    fragment: (mode != Mode::Shadow).then_some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some(fs),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend,
                            write_mask,
                        })],
                        compilation_options: Default::default(),
                    }),
                    multiview_mask: None,
                    cache: gpu.pipeline_cache(),
                })
        };
        Self {
            shadow: make("shadow_vs", "Shadow", DEPTH, Mode::Shadow),
            reflection: make("reflect_vs", "reflection", HDR, Mode::Mirror),
            painted: make("world", "painted", HDR, Mode::Opaque),
            transparent: make("world", "transparent", HDR, Mode::Transparent),
            weather: make("weather_vs", "weather_fs", HDR, Mode::Weather),
            samples,
            fog: make("screen", "atmosphere", HDR, Mode::Screen),
            bloom: make("screen", "bloom", HDR, Mode::Screen),
            composite: make("screen", "composite", output, Mode::Screen),
            ui: make("ui_vs", "ui_fs", output, Mode::Ui),
        }
    }
}

fn bind<const N: usize>(
    gpu: &GpuContext,
    pipeline: &wgpu::RenderPipeline,
    bindings: [(u32, wgpu::BindingResource<'_>); N],
) -> wgpu::BindGroup {
    gpu.device().create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &bindings.map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource }),
    })
}

fn texture(
    gpu: &GpuContext,
    label: &'static str,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    data: Option<&[u8]>,
) -> wgpu::TextureView {
    let mut desc = wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    };
    let texture = if let Some(bytes) = data {
        gpu.device().create_texture_with_data(
            gpu.queue(),
            &desc,
            wgpu::util::TextureDataOrder::LayerMajor,
            bytes,
        )
    } else {
        desc.usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
        gpu.device().create_texture(&desc)
    };
    texture.create_view(&Default::default())
}

struct Targets {
    size: (u32, u32),
    mirror: wgpu::TextureView,
    scene: wgpu::TextureView,
    glow: wgpu::TextureView,
    mist: wgpu::TextureView,
    fog: wgpu::BindGroup,
    painted: wgpu::BindGroup,
    bloom: wgpu::BindGroup,
    composite: wgpu::BindGroup,
}

impl Targets {
    fn new(gpu: &GpuContext, r: &Renderer, size: (u32, u32)) -> Self {
        let scaled = |n| (size.0.div_ceil(n), size.1.div_ceil(n));
        let mirror = texture(gpu, "mirror", scaled(2), HDR, None);
        let scene = texture(gpu, "scene", size, HDR, None);
        let glow = texture(gpu, "glow", scaled(4), HDR, None);
        let mist = texture(gpu, "mist", scaled(3), HDR, None);
        let fog = bind(
            gpu,
            &r.pipelines.fog,
            [
                (0, r.uniform.as_entire_binding()),
                (1, Sampler(&r.sampler)),
                (4, TextureView(&scene)),
                (7, TextureView(&r.shadow_map)),
                (8, Sampler(&r.shadow_sampler)),
            ],
        );
        let painted = bind(
            gpu,
            &r.pipelines.painted,
            [
                (0, r.uniform.as_entire_binding()),
                (1, Sampler(&r.sampler)),
                (2, TextureView(&r.font)),
                (3, TextureView(&mirror)),
                (7, TextureView(&r.shadow_map)),
                (8, Sampler(&r.shadow_sampler)),
            ],
        );
        let bloom = bind(
            gpu,
            &r.pipelines.bloom,
            [(1, Sampler(&r.sampler)), (4, TextureView(&scene))],
        );
        let composite = bind(
            gpu,
            &r.pipelines.composite,
            [
                (0, r.uniform.as_entire_binding()),
                (1, Sampler(&r.sampler)),
                (4, TextureView(&scene)),
                (5, TextureView(&glow)),
                (6, TextureView(&r.art)),
                (9, TextureView(&mist)),
            ],
        );
        Self {
            size,
            mirror,
            scene,
            glow,
            mist,
            fog,
            painted,
            bloom,
            composite,
        }
    }
}

fn attachment(
    graph: &mut FrameGraph<'_>,
    color: TextureId,
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> TextureId {
    let (width, height) = graph.size(color);
    graph.create_texture(
        if format == DEPTH {
            "depth"
        } else {
            "multisampled scene"
        },
        TransientDesc {
            width,
            height,
            format,
            sample_count,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TRANSIENT_ATTACHMENT,
        },
    )
}

fn begin<'a>(
    ctx: &'a mut PassContext<'_>,
    label: &'static str,
    color: TextureId,
    clear: wgpu::Color,
    depth: Option<TextureId>,
    msaa: Option<TextureId>,
) -> wgpu::RenderPass<'a> {
    ctx.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(label),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: ctx.view(msaa.unwrap_or(color)),
            depth_slice: None,
            resolve_target: msaa.map(|_| ctx.view(color)),
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: if msaa.is_some() {
                    wgpu::StoreOp::Discard
                } else {
                    wgpu::StoreOp::Store
                },
            },
        })],
        depth_stencil_attachment: depth.map(|id| wgpu::RenderPassDepthStencilAttachment {
            view: ctx.view(id),
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(0.),
                store: wgpu::StoreOp::Discard,
            }),
            stencil_ops: None,
        }),
        timestamp_writes: ctx.timestamp_writes(),
        ..Default::default()
    })
}

pub struct Renderer {
    executor: GraphExecutor,
    pipelines: Pipelines,
    uniform: wgpu::Buffer,
    sampler: wgpu::Sampler,
    shadow_sampler: wgpu::Sampler,
    shadow_map: wgpu::TextureView,
    shadow: wgpu::BindGroup,
    weather: wgpu::BindGroup,
    font: wgpu::TextureView,
    art: wgpu::TextureView,
    reflection: wgpu::BindGroup,
    transparent: wgpu::BindGroup,
    ui: wgpu::BindGroup,
    targets: Option<Targets>,
    lights: Vec<(f32, Lamp)>,
    world: Scenery,
    opaque: Batch,
    foreground: Batch,
    particles: Batch,
    overlay: Batch,
}

impl Renderer {
    pub fn new(gpu: &GpuContext, format: wgpu::TextureFormat, world: &Mesh) -> Self {
        let pipelines = Pipelines::new(gpu, format);
        let uniform = gpu.device().create_buffer(&wgpu::BufferDescriptor {
            label: Some("Frame"),
            size: size_of::<Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = gpu.device().create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let shadow_sampler = gpu.device().create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Linear,
            mag_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::GreaterEqual),
            ..Default::default()
        });
        let shadow_map = texture(gpu, "shadow", (SHADOW_SIZE, SHADOW_SIZE), DEPTH, None);
        let shadow = bind(gpu, &pipelines.shadow, [(0, uniform.as_entire_binding())]);
        let weather = bind(gpu, &pipelines.weather, [(0, uniform.as_entire_binding())]);
        let glyphs = image::open(crate::asset("fonts/type.png"))
            .expect("font atlas")
            .into_luma8();
        let font = texture(
            gpu,
            "glyphs",
            glyphs.dimensions(),
            wgpu::TextureFormat::R8Unorm,
            Some(&glyphs),
        );
        let title = image::open(crate::asset("art/title.png"))
            .expect("title art")
            .into_rgba8();
        let art = texture(
            gpu,
            "title",
            title.dimensions(),
            wgpu::TextureFormat::Rgba8UnormSrgb,
            Some(&title),
        );
        let reflection = bind(
            gpu,
            &pipelines.reflection,
            [
                (0, uniform.as_entire_binding()),
                (1, Sampler(&sampler)),
                (2, TextureView(&font)),
            ],
        );
        let transparent = bind(
            gpu,
            &pipelines.transparent,
            [(0, uniform.as_entire_binding())],
        );
        let ui = bind(
            gpu,
            &pipelines.ui,
            [(1, Sampler(&sampler)), (2, TextureView(&font))],
        );
        Self {
            executor: GraphExecutor::new().with_max_encoders(1),
            pipelines,
            uniform,
            sampler,
            shadow_map,
            shadow_sampler,
            shadow,
            weather,
            font,
            art,
            reflection,
            transparent,
            ui,
            targets: None,
            lights: Vec::with_capacity(world.lights.len() + 64),
            world: Scenery::new(gpu, world),
            opaque: Batch::default(),
            foreground: Batch::default(),
            particles: Batch::default(),
            overlay: Batch::default(),
        }
    }

    pub fn replace_world(&mut self, gpu: &GpuContext, world: &Mesh) {
        self.world = Scenery::new(gpu, world);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &GpuContext,
        output: &wgpu::TextureView,
        width: u32,
        height: u32,
        mesh: &Mesh,
        ui: &Ui,
        cam: &CameraData,
        time: f32,
        focus: f32,
        fx: [f32; 4],
        sky: [f32; 4],
        district: u8,
        params: Params,
    ) {
        if width == 0 || height == 0 {
            return;
        }
        let scale = if crate::has("--supersample") {
            2.
        } else {
            1_f32.min(1920. / width as f32).min(1080. / height as f32)
        };
        let scaled = |n: u32| ((n as f32 * scale).round() as u32).max(1);
        let size = (scaled(width), scaled(height));
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(Targets::new(gpu, self, size));
        }

        let vp = cam.proj * cam.view;
        let view = Frustum::from_view_proj(&vp);
        let sun = match district {
            1 => Vec3::new(0.55, 0.48, -0.76),
            2 => Vec3::new(-0.43, 0.56, -0.9),
            3 => Vec3::new(0.38, 0.92, -0.65),
            4 => Vec3::new(-0.28, 0.39, -0.84),
            5 => Vec3::new(0.42, 0.31, -0.98),
            _ => Vec3::new(-0.53, 0.71, -0.44),
        }
        .normalize();
        let light_vp = light_view(cam, sun);
        // Track the shoulder and converge on a target fifteen metres out.
        let forward = -cam.view.row(2).truncate();
        let right = cam.view.row(0).truncate();
        let up = cam.view.row(1).truncate();
        let lamp_pos = if params.first_person {
            cam.position - right * 0.13 - up * 0.10 + forward * 0.16
        } else {
            cam.position + forward * 1.84 - right * 0.36 - up * 0.23
        };
        let target = cam.position + forward * 15. + right * (0.082 * (time * 1.76).sin())
            - up * (0.23 + 0.066 * (time * 2.2).sin());
        let lamp_dir = (target - lamp_pos).normalize();
        let terror = params.terror.clamp(0., 1.);
        // A short mains failure with a slow recovery, no high-frequency flashes.
        let phase = (time * 0.117 + 0.57).fract();
        let dropout = if params.flashes {
            terror * terror * (1. - ((phase - 0.74) / 0.086).abs()).clamp(0., 1.)
        } else {
            0.
        };
        let mut frame = Frame {
            vp: vp.to_cols_array_2d(),
            ivp: vp.inverse().to_cols_array_2d(),
            eye: cam.position.extend(time).to_array(),
            lens: [size.0 as f32, size.1 as f32, 0., focus],
            fx,
            sky,
            mood: [terror, dropout, params.flashes as u8 as f32, 0.],
            lamp_pos: lamp_pos.extend(params.torch as u8 as f32).to_array(),
            lamp_dir: lamp_dir.extend(0.).to_array(),
            sunlight: sun.extend(district as f32).to_array(),
            light_vp: light_vp.to_cols_array_2d(),
            lamps: [[[0.; 4]; 2]; MAX_LIGHTS],
            tiles: [[0; 4]; GRID * GRID],
        };
        gather_lights(
            &mut frame,
            &view,
            &mut self.lights,
            &mesh.lights,
            &self.world.lights,
        );
        gpu.queue()
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&frame));
        let title = fx[3] > 0.5;
        if !title {
            self.opaque.upload(gpu, "actors", &mesh.vertices);
            self.foreground
                .upload(gpu, "first-person arms", &mesh.foreground);
            self.particles.upload(gpu, "effects", &mesh.trans);
        }
        self.overlay.upload(gpu, "UI", &ui.vertices);

        let mut graph = FrameGraph::new();
        let p = &self.pipelines;
        let targets = self.targets.as_ref().unwrap();
        let scene = graph.import_texture("scene", &targets.scene);
        let mist = graph.import_texture("mist", &targets.mist);
        let glow = graph.import_texture("glow", &targets.glow);
        let out = graph.import_texture("output", output);
        if !title {
            let shadow_map = graph.import_texture("shadow", &self.shadow_map);
            let shadow_view = Frustum::from_view_proj(&light_vp);
            let mirrored_view =
                Frustum::from_view_proj(&(vp * Mat4::from_scale(Vec3::new(1., -1., 1.))));
            let mirror = graph.import_texture("mirror", &targets.mirror);
            let mirror_z = attachment(&mut graph, mirror, DEPTH, 1);
            let scene_z = attachment(&mut graph, scene, DEPTH, p.samples);
            let msaa = (p.samples > 1).then(|| attachment(&mut graph, scene, HDR, p.samples));
            let world = &self.world;
            let opaque = &self.opaque;
            let foreground = &self.foreground;
            let particles = &self.particles;
            let reflection = &self.reflection;
            let transparent = &self.transparent;
            let shadow = &self.shadow;
            let weather = &self.weather;
            graph
                .add_pass("Sun shadows")
                .write(shadow_map)
                .record(move |ctx| {
                    let mut pass = ctx.encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("Sun shadows"),
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: ctx.view(shadow_map),
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(0.),
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }),
                        timestamp_writes: ctx.timestamp_writes(),
                        ..Default::default()
                    });
                    pass.set_pipeline(&p.shadow);
                    pass.set_bind_group(0, shadow, &[]);
                    world.draw(&mut pass, &shadow_view);
                    opaque.draw(&mut pass);
                });
            graph
                .add_pass("Reflection")
                .write(mirror)
                .write(mirror_z)
                .record(move |ctx| {
                    let clear = wgpu::Color {
                        r: 0.018,
                        g: 0.038,
                        b: 0.085,
                        a: 0.,
                    };
                    let mut pass = begin(ctx, "Reflection", mirror, clear, Some(mirror_z), None);
                    pass.set_pipeline(&p.reflection);
                    pass.set_bind_group(0, reflection, &[]);
                    world.draw(&mut pass, &mirrored_view);
                    opaque.draw(&mut pass);
                });
            let pass = graph
                .add_pass("Scene")
                .read(mirror)
                .read(shadow_map)
                .write(scene)
                .write(scene_z);
            let pass = if let Some(id) = msaa {
                pass.write(id)
            } else {
                pass
            };
            pass.record(move |ctx| {
                let mut pass = begin(
                    ctx,
                    "Scene",
                    scene,
                    wgpu::Color::TRANSPARENT,
                    Some(scene_z),
                    msaa,
                );
                pass.set_pipeline(&p.painted);
                pass.set_bind_group(0, &targets.painted, &[]);
                world.draw(&mut pass, &view);
                opaque.draw(&mut pass);
                pass.set_pipeline(&p.transparent);
                pass.set_bind_group(0, transparent, &[]);
                particles.draw(&mut pass);
                let count = match district {
                    2 => 1500,
                    3 => 8400,
                    4 => 3600,
                    5 => 900,
                    _ => 0,
                };
                if count > 0 {
                    pass.set_pipeline(&p.weather);
                    pass.set_bind_group(0, weather, &[]);
                    pass.draw(0..6, 0..count);
                }
                // Reversed Z. A narrow reserved range retains hand/weapon
                // self-occlusion while keeping nearby walls behind the gun.
                if foreground.len != 0 {
                    pass.set_pipeline(&p.painted);
                    pass.set_bind_group(0, &targets.painted, &[]);
                    pass.set_viewport(0., 0., size.0 as f32, size.1 as f32, 0.96, 1.);
                    foreground.draw(&mut pass);
                }
            });
            graph
                .add_pass("Volumetric light")
                .read(scene)
                .read(shadow_map)
                .write(mist)
                .record(move |ctx| {
                    let mut pass = begin(
                        ctx,
                        "Volumetric light",
                        mist,
                        wgpu::Color::TRANSPARENT,
                        None,
                        None,
                    );
                    pass.set_pipeline(&p.fog);
                    pass.set_bind_group(0, &targets.fog, &[]);
                    pass.draw(0..3, 0..1);
                });
            graph
                .add_pass("Bloom")
                .read(scene)
                .write(glow)
                .record(move |ctx| {
                    let mut pass = begin(ctx, "Bloom", glow, wgpu::Color::BLACK, None, None);
                    pass.set_pipeline(&p.bloom);
                    pass.set_bind_group(0, &targets.bloom, &[]);
                    pass.draw(0..3, 0..1);
                });
        }
        let glyphs = &self.ui;
        let overlay = &self.overlay;
        graph
            .add_pass("Composite")
            .read(scene)
            .read(glow)
            .read(mist)
            .write(out)
            .record(move |ctx| {
                let mut pass = begin(ctx, "Composite", out, wgpu::Color::BLACK, None, None);
                pass.set_pipeline(&p.composite);
                pass.set_bind_group(0, &targets.composite, &[]);
                pass.draw(0..3, 0..1);
                pass.set_pipeline(&p.ui);
                pass.set_bind_group(0, glyphs, &[]);
                overlay.draw(&mut pass);
            });
        self.executor.execute(gpu, graph).expect("valid film graph");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytemuck::Zeroable;

    fn camera() -> CameraData {
        CameraData::look_at(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y, 1., 1.7, 0.05)
    }

    #[test]
    fn light_masks_span_words_and_keep_nearby_sources() {
        let cam = camera();
        let frustum = Frustum::from_view_proj(&(cam.proj * cam.view));
        let near = ([0., 0., -10., 1.], [1.; 4]);
        let far = ([0., 0., -100., 1.], [1.; 4]);
        let mut frame = Frame::zeroed();
        gather_lights(
            &mut frame,
            &frustum,
            &mut Vec::new(),
            &[far],
            &[near; MAX_LIGHTS],
        );
        assert_eq!(frame.lens[2], 64.);
        assert!(frame.lamps.iter().all(|l| l[0] == near.0));
        // A lamp on the zero meridian illuminates cells on both sides.
        for x in 7..=8 {
            assert_eq!(frame.tiles[7 * GRID + x], [u32::MAX, u32::MAX, 0, 0]);
        }
        assert_eq!(frame.tiles[8 * GRID + 8], [0; 4]);
    }

    #[test]
    fn shadow_projection_covers_subject_and_increases_depth_toward_light() {
        let sun = Vec3::new(0.55, 0.48, -0.76).normalize();
        let matrix = light_view(&camera(), sun);
        let subject = Vec3::NEG_Z * 3.;
        assert!(Frustum::from_view_proj(&matrix).contains_point(subject));
        let delta = matrix.transform_vector3(sun);
        assert!(delta.x.abs() < 0.0001 && delta.y.abs() < 0.0001 && delta.z > 0.);
    }
}
