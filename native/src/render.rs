//! Self-contained wgpu renderer for the native first-person view.
use crate::types::{FrameView, Phase};
use bytemuck::{Pod, Zeroable};
use std::{
    future::Future,
    sync::Arc,
    task::{Context, Poll, Wake, Waker},
};
use wgpu::util::DeviceExt;
use winit::{dpi::PhysicalSize, window::Window};

struct ThreadWake(std::thread::Thread);
impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}
fn block_on<F: Future>(f: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWake(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut f = Box::pin(f);
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    center: [f32; 3],
    half: [f32; 3],
    color: [f32; 4],
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniform {
    vp: [[f32; 4]; 4],
    eye: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct HudRect {
    rect: [f32; 4],
    color: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct TriangleVertex {
    position: [f32; 3],
    color: [f32; 4],
}

const SHADER: &str = r#"
struct U { vp: mat4x4<f32>, eye: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
struct I { @location(0) center: vec3<f32>, @location(1) half: vec3<f32>, @location(2) color: vec4<f32> };
struct O { @builtin(position) p: vec4<f32>, @location(0) normal: vec3<f32>, @location(1) col: vec4<f32>, @location(2) world: vec3<f32> };
struct T { @location(0) position: vec3<f32>, @location(1) color: vec4<f32> };
struct TO { @builtin(position) p: vec4<f32>, @location(0) normal: vec3<f32>, @location(1) col: vec4<f32>, @location(2) world: vec3<f32> };
@vertex fn vs(@builtin(vertex_index) vi: u32, i: I) -> O {
 var pts = array<vec3<f32>,36>(
 vec3(-1.,-1.,1.),vec3(1.,-1.,1.),vec3(1.,1.,1.),vec3(-1.,-1.,1.),vec3(1.,1.,1.),vec3(-1.,1.,1.),
 vec3(1.,-1.,-1.),vec3(-1.,-1.,-1.),vec3(-1.,1.,-1.),vec3(1.,-1.,-1.),vec3(-1.,1.,-1.),vec3(1.,1.,-1.),
 vec3(-1.,-1.,-1.),vec3(-1.,-1.,1.),vec3(-1.,1.,1.),vec3(-1.,-1.,-1.),vec3(-1.,1.,1.),vec3(-1.,1.,-1.),
 vec3(1.,-1.,1.),vec3(1.,-1.,-1.),vec3(1.,1.,-1.),vec3(1.,-1.,1.),vec3(1.,1.,-1.),vec3(1.,1.,1.),
 vec3(-1.,1.,1.),vec3(1.,1.,1.),vec3(1.,1.,-1.),vec3(-1.,1.,1.),vec3(1.,1.,-1.),vec3(-1.,1.,-1.),
 vec3(-1.,-1.,-1.),vec3(1.,-1.,-1.),vec3(1.,-1.,1.),vec3(-1.,-1.,-1.),vec3(1.,-1.,1.),vec3(-1.,-1.,1.));
 var ns = array<vec3<f32>,6>(vec3(0.,0.,1.),vec3(0.,0.,-1.),vec3(-1.,0.,0.),vec3(1.,0.,0.),vec3(0.,1.,0.),vec3(0.,-1.,0.));
 var o: O; let world = i.center + pts[vi] * i.half; o.p = u.vp * vec4(world,1.); o.normal=ns[vi/6u]; o.col=i.color; o.world=world; return o;
}
@vertex fn tv(v: T) -> TO {
 var o: TO; o.p=u.vp*vec4(v.position,1.); o.normal=vec3(0.,1.,0.); o.col=v.color; o.world=v.position; return o;
}
@fragment fn fs(i: O) -> @location(0) vec4<f32> {
 let light=max(dot(normalize(i.normal),normalize(vec3(-0.4,0.8,-0.3))),0.);
 let fog=clamp((distance(i.world,u.eye.xyz)-22.)/55.,0.,0.82);
 let base=i.col.rgb*(0.23+light*0.72)+i.col.rgb*i.col.a;
 return vec4(mix(base,vec3(0.025,0.045,0.075),fog),1.);
}
struct HO { @builtin(position) p: vec4<f32>, @location(0) color: vec4<f32> };
@vertex fn hv(@builtin(vertex_index) n:u32,@location(0) r:vec4<f32>,@location(1) c:vec4<f32>) -> HO {
 var q=array<vec2<f32>,6>(vec2(0.,0.),vec2(1.,0.),vec2(1.,1.),vec2(0.,0.),vec2(1.,1.),vec2(0.,1.));
 var o:HO; o.p=vec4(r.xy+q[n]*r.zw,0.,1.); o.color=c; return o;
}
@fragment fn hf(@location(0) color:vec4<f32>) -> @location(0) vec4<f32> { return color; }
"#;

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: Option<wgpu::Surface<'static>>,
    config: Option<wgpu::SurfaceConfiguration>,
    pipeline: wgpu::RenderPipeline,
    triangle_pipeline: wgpu::RenderPipeline,
    hud_pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
    _depth: wgpu::Texture,
    depth_view: wgpu::TextureView,
    size: PhysicalSize<u32>,
    adapter: String,
    inspector: Option<Vec<String>>,
}
impl Renderer {
    pub fn new(window: Arc<Window>) -> Result<Self, String> {
        let size = window.inner_size();
        let instance = wgpu::Instance::default();
        let surface = instance.create_surface(window).map_err(|e| e.to_string())?;
        Self::init(instance, Some(surface), size)
    }
    pub fn new_headless() -> Result<Self, String> {
        Self::init(wgpu::Instance::default(), None, PhysicalSize::new(640, 360))
    }
    fn init(
        instance: wgpu::Instance,
        surface: Option<wgpu::Surface<'static>>,
        size: PhysicalSize<u32>,
    ) -> Result<Self, String> {
        block_on(async move {
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions {
                    power_preference: wgpu::PowerPreference::HighPerformance,
                    compatible_surface: surface.as_ref(),
                    force_fallback_adapter: false,
                })
                .await
                .ok_or_else(|| "no compatible GPU adapter".to_string())?;
            let adapter_name = adapter.get_info().name;
            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("ozma renderer"),
                        required_features: wgpu::Features::empty(),
                        required_limits: wgpu::Limits::default(),
                        memory_hints: Default::default(),
                    },
                    None,
                )
                .await
                .map_err(|e| e.to_string())?;
            let format = surface
                .as_ref()
                .map(|s| s.get_capabilities(&adapter).formats[0])
                .unwrap_or(wgpu::TextureFormat::Rgba8Unorm);
            let config = surface.as_ref().map(|s| {
                let c = wgpu::SurfaceConfiguration {
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                    format,
                    width: size.width.max(1),
                    height: size.height.max(1),
                    present_mode: wgpu::PresentMode::Fifo,
                    alpha_mode: wgpu::CompositeAlphaMode::Auto,
                    view_formats: vec![],
                    desired_maximum_frame_latency: 2,
                };
                s.configure(&device, &c);
                c
            });
            let uniform = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("camera"),
                size: 80,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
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
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(SHADER.into()),
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[&layout],
                push_constant_ranges: &[],
            });
            let pipeline=device.create_render_pipeline(&wgpu::RenderPipelineDescriptor { label:Some("cube"), layout:Some(&pl), vertex:wgpu::VertexState { module:&module, entry_point:Some("vs"), buffers:&[wgpu::VertexBufferLayout { array_stride:40, step_mode:wgpu::VertexStepMode::Instance, attributes:&wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x4] }], compilation_options:Default::default() }, fragment:Some(wgpu::FragmentState { module:&module, entry_point:Some("fs"), targets:&[Some(wgpu::ColorTargetState { format, blend:None, write_mask:wgpu::ColorWrites::ALL })], compilation_options:Default::default() }), primitive:wgpu::PrimitiveState { cull_mode:None, ..Default::default() }, depth_stencil:Some(wgpu::DepthStencilState { format:wgpu::TextureFormat::Depth32Float, depth_write_enabled:true, depth_compare:wgpu::CompareFunction::Less, stencil:Default::default(), bias:Default::default() }), multisample:Default::default(), multiview:None, cache:None });
            let triangle_pipeline =
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("triangles"),
                    layout: Some(&pl),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("tv"),
                        buffers: &[wgpu::VertexBufferLayout {
                            array_stride: 28,
                            step_mode: wgpu::VertexStepMode::Vertex,
                            attributes: &wgpu::vertex_attr_array![0=>Float32x3,1=>Float32x4],
                        }],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    primitive: wgpu::PrimitiveState {
                        topology: wgpu::PrimitiveTopology::TriangleList,
                        cull_mode: None,
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: wgpu::TextureFormat::Depth32Float,
                        depth_write_enabled: true,
                        depth_compare: wgpu::CompareFunction::Less,
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    multiview: None,
                    cache: None,
                });
            let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("hud"),
                layout: None,
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("hv"),
                    buffers: &[wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![0=>Float32x4,1=>Float32x4],
                    }],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("hf"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: false,
                    depth_compare: wgpu::CompareFunction::Always,
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                multiview: None,
                cache: None,
            });
            let (depth, depth_view) = depth_target(&device, size);
            Ok(Self {
                device,
                queue,
                surface,
                config,
                pipeline,
                triangle_pipeline,
                hud_pipeline,
                bind,
                uniform,
                _depth: depth,
                depth_view,
                size,
                adapter: adapter_name,
                inspector: None,
            })
        })
    }
    pub fn adapter_name(&self) -> String {
        self.adapter.clone()
    }
    /// Show an inspector overlay instead of the gameplay HUD. Pass `None` to restore it.
    pub fn set_inspector(&mut self, lines: Option<Vec<String>>) {
        self.inspector = lines;
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.size = PhysicalSize::new(width, height);
        if let (Some(surface), Some(c)) = (&self.surface, &mut self.config) {
            c.width = width;
            c.height = height;
            surface.configure(&self.device, c);
        }
        let (depth, view) = depth_target(&self.device, self.size);
        self._depth = depth;
        self.depth_view = view;
    }
    pub fn render(&mut self, view: &FrameView) -> Result<(), String> {
        let surface = self
            .surface
            .as_ref()
            .ok_or("render requires a window surface")?;
        let frame = match surface.get_current_texture() {
            Ok(v) => v,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                return Err("surface lost or outdated; recreate renderer".into())
            }
            Err(e) => return Err(e.to_string()),
        };
        let target = frame.texture.create_view(&Default::default());
        self.draw(&target, view);
        frame.present();
        Ok(())
    }
    pub fn render_offscreen(&mut self, view: &FrameView) -> Result<Vec<u8>, String> {
        let (w, h) = (self.size.width.max(1), self.size.height.max(1));
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target = texture.create_view(&Default::default());
        self.draw(&target, view);
        let row = ((w * 4 + 255) / 256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (row * h) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: Default::default(),
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(Some(encoder.finish()));
        let slice = buffer.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(wgpu::MaintainBase::Wait);
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mapped = slice.get_mapped_range();
        let mut out = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            out.extend_from_slice(&mapped[(y * row) as usize..(y * row + w * 4) as usize]);
        }
        drop(mapped);
        buffer.unmap();
        Ok(out)
    }
    /// The actual WGSL uniform matrix, also used by the offline projection gate.
    pub fn view_projection(camera: &crate::types::Camera, aspect: f32) -> [[f32; 4]; 4] {
        let (yaw, pitch) = (camera.yaw, camera.pitch);
        let forward = [
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        ];
        let right = [yaw.cos(), 0.0, -yaw.sin()];
        let up = [
            -yaw.sin() * pitch.sin(),
            pitch.cos(),
            -yaw.cos() * pitch.sin(),
        ];
        let f = 1.0 / (camera.fov_y_deg.to_radians().clamp(0.2, 3.0) * 0.5).tan();
        let (near, far) = (0.05, 180.0);
        let a = far / (far - near);
        let b = -near * far / (far - near);
        let fx = f / aspect;
        let pos = camera.position;
        let dot = |axis: [f32; 3]| axis[0] * pos[0] + axis[1] * pos[1] + axis[2] * pos[2];
        // WGSL mat4x4 is column-major: clip = vp * vec4(world, 1).
        // The camera looks along +Z, so view depth is positive.
        [
            [fx * right[0], f * up[0], a * forward[0], forward[0]],
            [fx * right[1], f * up[1], a * forward[1], forward[1]],
            [fx * right[2], f * up[2], a * forward[2], forward[2]],
            [
                -fx * dot(right),
                -f * dot(up),
                -a * dot(forward) + b,
                -dot(forward),
            ],
        ]
    }

    fn draw(&mut self, target: &wgpu::TextureView, view: &FrameView) {
        let (w, h) = (
            self.size.width.max(1) as f32,
            self.size.height.max(1) as f32,
        );
        // Reserve the inspector column instead of obscuring the aiming axis.
        let inset = if self.inspector.is_some() {
            w * 0.46
        } else {
            0.0
        };
        let vp = Self::view_projection(&view.camera, (w - inset) / h);
        let pos = view.camera.position;
        self.queue.write_buffer(
            &self.uniform,
            0,
            bytemuck::bytes_of(&Uniform {
                vp,
                eye: [pos[0], pos[1], pos[2], 0.0],
            }),
        );
        let instances: Vec<_> = view
            .cubes
            .iter()
            .map(|c| Instance {
                center: c.center,
                half: c.half,
                color: [c.color[0], c.color[1], c.color[2], c.emissive],
            })
            .collect();
        let instance_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&instances),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let triangle_vertices: Vec<_> = view
            .triangles
            .iter()
            .flat_map(|t| {
                t.points.map(|position| TriangleVertex {
                    position,
                    color: [t.color[0], t.color[1], t.color[2], t.emissive],
                })
            })
            .collect();
        let triangle_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("triangle vertices"),
                contents: bytemuck::cast_slice(&triangle_vertices),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let mut hud = Vec::new();
        let mut text = |x: f32, y: f32, s: f32, msg: &str, color: [f32; 4]| {
            draw_text(&mut hud, w, h, x, y, s, msg, color);
        };
        if let Some(lines) = &self.inspector {
            draw_inspector(&mut hud, w, h, lines);
        } else {
            text(
                12.0,
                12.0,
                2.0,
                &view.objective.to_uppercase(),
                [0.3, 0.9, 1.0, 1.0],
            );
            text(
                12.0,
                h - 38.0,
                2.0,
                &format!("HEALTH {}", view.health),
                [0.3, 1.0, 0.45, 1.0],
            );
            text(
                12.0,
                h - 22.0,
                2.0,
                &format!("AMMO {}", view.ammo),
                [0.45, 0.75, 1.0, 1.0],
            );
            text(
                w - 90.0,
                h - 22.0,
                2.0,
                &format!("CELLS {}", view.cells),
                [1.0, 0.8, 0.3, 1.0],
            );
            if !view.message.is_empty() {
                text(
                    12.0,
                    30.0,
                    2.0,
                    &view.message.to_uppercase(),
                    [1.0, 0.85, 0.45, 1.0],
                );
            }
            match view.phase {
                Phase::Won => text(w * 0.5 - 45.0, h * 0.35, 3.0, "WON", [0.4, 1.0, 0.5, 1.0]),
                Phase::Dead => text(w * 0.5 - 45.0, h * 0.35, 3.0, "DEAD", [1.0, 0.25, 0.2, 1.0]),
                Phase::Playing => {}
            }
            let cross = if view.hit_marker > 0.0 {
                [1.0, 0.2, 0.15, 1.0]
            } else {
                [0.9, 0.95, 1.0, 0.9]
            };
            for (x, y, rw, rh, c) in [
                (w * 0.5 - 1.0, h * 0.5 - 9.0, 2.0, 7.0, cross),
                (w * 0.5 - 6.0, h * 0.5 - 1.0, 5.0, 2.0, cross),
                (w * 0.5 + 2.0, h * 0.5 - 1.0, 5.0, 2.0, cross),
                (w * 0.5 - 1.0, h * 0.5 + 2.0, 2.0, 7.0, cross),
            ] {
                push_rect(&mut hud, w, h, x, y, rw, rh, c);
            }
            if view.player_hurt > 0.01 {
                let a = view.player_hurt.clamp(0.0, 1.0) * 0.7;
                for (x, y, rw, rh) in [
                    (0.0, 0.0, w, 3.0),
                    (0.0, h - 3.0, w, 3.0),
                    (0.0, 0.0, 3.0, h),
                    (w - 3.0, 0.0, 3.0, h),
                ] {
                    push_rect(&mut hud, w, h, x, y, rw, rh, [1.0, 0.05, 0.02, a]);
                }
            }
        }
        let hud_buf = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&hud),
                usage: wgpu::BufferUsages::VERTEX,
            });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.025,
                            g: 0.045,
                            b: 0.075,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            if inset > 0.0 {
                p.set_viewport(inset, 0., w - inset, h, 0., 1.);
            }
            if !instances.is_empty() {
                p.set_pipeline(&self.pipeline);
                p.set_bind_group(0, &self.bind, &[]);
                p.set_vertex_buffer(0, instance_buf.slice(..));
                p.draw(0..36, 0..instances.len() as u32);
            }
            if !triangle_vertices.is_empty() {
                p.set_pipeline(&self.triangle_pipeline);
                p.set_bind_group(0, &self.bind, &[]);
                p.set_vertex_buffer(0, triangle_buf.slice(..));
                p.draw(0..triangle_vertices.len() as u32, 0..1);
            }
            if !hud.is_empty() {
                p.set_viewport(0., 0., w, h, 0., 1.);
                p.set_pipeline(&self.hud_pipeline);
                p.set_vertex_buffer(0, hud_buf.slice(..));
                p.draw(0..6, 0..hud.len() as u32);
            }
        }
        self.queue.submit(Some(encoder.finish()));
    }
}

fn push_rect(
    out: &mut Vec<HudRect>,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    rw: f32,
    rh: f32,
    color: [f32; 4],
) {
    out.push(HudRect {
        rect: [
            x / w * 2.0 - 1.0,
            1.0 - y / h * 2.0,
            rw / w * 2.0,
            -rh / h * 2.0,
        ],
        color,
    });
}
fn draw_inspector(out: &mut Vec<HudRect>, w: f32, h: f32, lines: &[String]) {
    let s = (w / 1280.0).min(h / 720.0).clamp(0.45, 2.0);
    let margin = 18.0 * s;
    let panel_w = (w * 0.43).max(310.0 * s).min(w - margin * 2.0);
    let left = margin;
    let top = margin;
    let bottom = h - margin;
    let bg = [0.025, 0.055, 0.105, 0.97];
    push_rect(out, w, h, left, top, panel_w, bottom - top, bg);
    push_rect(
        out,
        w,
        h,
        left,
        top,
        3.0 * s,
        bottom - top,
        [0.0, 0.72, 0.88, 1.0],
    );
    let pad = 22.0 * s;
    let tx = left + pad;
    let title_y = top + 18.0 * s;
    let scale = 2.0 * s;
    text_at(
        out,
        w,
        h,
        tx,
        title_y,
        scale,
        lines.get(0).map(String::as_str).unwrap_or("INSPECTOR"),
        [0.92, 0.98, 1.0, 1.0],
    );
    push_rect(
        out,
        w,
        h,
        tx,
        title_y + 20.0 * s,
        panel_w - pad * 2.0,
        1.0 * s,
        [0.10, 0.35, 0.48, 1.0],
    );
    text_at(
        out,
        w,
        h,
        tx,
        title_y + 31.0 * s,
        1.5 * s,
        lines.get(1).map(String::as_str).unwrap_or("DETAILS"),
        [0.30, 0.83, 0.95, 1.0],
    );
    let row_y = title_y + 53.0 * s;
    let row_h = 22.0 * s;
    for i in 0..10 {
        let y = row_y + i as f32 * row_h;
        let line = lines.get(i + 2).map(String::as_str).unwrap_or("");
        let selected = line.starts_with('>');
        if selected {
            push_rect(
                out,
                w,
                h,
                left + 8.0 * s,
                y - 2.0 * s,
                panel_w - 16.0 * s,
                row_h,
                [0.02, 0.23, 0.32, 0.96],
            );
            push_rect(
                out,
                w,
                h,
                left + 8.0 * s,
                y - 2.0 * s,
                3.0 * s,
                row_h,
                [0.05, 0.88, 1.0, 1.0],
            );
        }
        text_at(
            out,
            w,
            h,
            tx + 4.0 * s,
            y,
            1.5 * s,
            line,
            if selected {
                [0.94, 1.0, 1.0, 1.0]
            } else {
                [0.70, 0.80, 0.88, 1.0]
            },
        );
    }
    let diag_y = row_y + 10.0 * row_h + 5.0 * s;
    push_rect(
        out,
        w,
        h,
        tx,
        diag_y,
        panel_w - pad * 2.0,
        1.0 * s,
        [0.10, 0.35, 0.48, 1.0],
    );
    text_at(
        out,
        w,
        h,
        tx,
        diag_y + 8.0 * s,
        1.25 * s,
        lines.get(12).map(String::as_str).unwrap_or("STATUS: READY"),
        [1.0, 0.68, 0.28, 1.0],
    );
    for (i, line) in lines.iter().skip(15).enumerate() {
        draw_text(
            out,
            w,
            h,
            tx,
            diag_y + (46. + i as f32 * 23.) * s,
            1.5 * s,
            line,
            [0.55, 0.82, 0.92, 1.],
        );
    }
    let fy = bottom - 42.0 * s;
    text_at(
        out,
        w,
        h,
        tx,
        fy,
        1.25 * s,
        lines.get(13).map(String::as_str).unwrap_or(""),
        [0.87, 0.92, 0.96, 1.0],
    );
    text_at(
        out,
        w,
        h,
        tx,
        fy + 14.0 * s,
        1.25 * s,
        lines.get(14).map(String::as_str).unwrap_or(""),
        [0.62, 0.75, 0.84, 1.0],
    );
}
fn text_at(out: &mut Vec<HudRect>, w: f32, h: f32, x: f32, y: f32, s: f32, msg: &str, c: [f32; 4]) {
    draw_text(out, w, h, x, y, s, msg, c);
}
fn draw_text(
    out: &mut Vec<HudRect>,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    scale: f32,
    text: &str,
    color: [f32; 4],
) {
    let mut px = x;
    for ch in text.chars().take(80) {
        if ch == '\n' {
            continue;
        }
        let rows = glyph(ch.to_ascii_uppercase());
        for (ry, row) in rows.iter().enumerate() {
            for rx in 0..5 {
                if row & (1 << (4 - rx)) != 0 {
                    push_rect(
                        out,
                        w,
                        h,
                        px + rx as f32 * scale,
                        y + ry as f32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
        px += 6.0 * scale;
    }
}
fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '.' => [0, 0, 0, 0, 0, 12, 12],
        ',' => [0, 0, 0, 0, 4, 4, 8],
        ':' => [0, 12, 12, 0, 12, 12, 0],
        ';' => [0, 12, 12, 0, 4, 4, 8],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '/' => [1, 2, 2, 4, 8, 8, 16],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '(' => [2, 4, 8, 8, 8, 4, 2],
        ')' => [8, 4, 2, 2, 2, 4, 8],
        '[' => [14, 8, 8, 8, 8, 8, 14],
        ']' => [14, 2, 2, 2, 2, 2, 14],
        '%' => [17, 2, 4, 8, 17, 0, 0],
        '#' => [10, 31, 10, 10, 31, 10, 0],
        '\'' => [4, 4, 8, 0, 0, 0, 0],
        '"' => [10, 10, 20, 0, 0, 0, 0],
        '=' => [0, 31, 0, 31, 0, 0, 0],
        '>' => [16, 8, 4, 2, 4, 8, 16],
        '<' => [1, 2, 4, 8, 4, 2, 1],
        '|' => [4, 4, 4, 4, 4, 4, 4],
        '*' => [0, 21, 14, 31, 14, 21, 0],
        '@' => [14, 17, 23, 21, 23, 16, 14],
        '$' => [4, 15, 20, 14, 5, 30, 4],
        '&' => [12, 18, 20, 8, 21, 18, 13],
        '~' => [0, 0, 9, 22, 0, 0, 0],
        '^' => [4, 10, 17, 0, 0, 0, 0],
        ' ' => [0; 7],
        _ => [31, 17, 21, 21, 21, 17, 31],
    }
}
fn depth_target(
    device: &wgpu::Device,
    size: PhysicalSize<u32>,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: wgpu::Extent3d {
            width: size.width.max(1),
            height: size.height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}
