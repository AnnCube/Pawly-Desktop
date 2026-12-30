use std::sync::Mutex;
use wgpu::*;

// Palette order matches the coat array in cat.wgsl. Alpha zero inherits the pattern.
pub const COAT_KEYS: [&str; 21] = [
    "head",
    "forehead",
    "leftFace",
    "rightFace",
    "muzzle",
    "leftEar",
    "rightEar",
    "neck",
    "chest",
    "back",
    "belly",
    "leftForeleg",
    "rightForeleg",
    "leftHindleg",
    "rightHindleg",
    "leftForepaw",
    "rightForepaw",
    "leftHindpaw",
    "rightHindpaw",
    "tail",
    "tailTip",
];
pub type CoatPalette = [[f32; 4]; COAT_KEYS.len()];
const SCENE_BYTES: usize = (20 + COAT_KEYS.len()) * 16;

struct Renderer {
    device: Device,
    queue: Queue,
    pipeline: RenderPipeline,
    uniforms: Buffer,
    shapes: Buffer,
    bindings: BindGroup,
    targets: Vec<Target>,
    software: bool,
}

struct Target {
    size: Extent3d,
    stride: u32,
    texture: Texture,
    view: TextureView,
    readback: Buffer,
}

impl Target {
    fn new(device: &Device, size: Extent3d) -> Self {
        let texture = device.create_texture(&TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Bgra8Unorm,
            usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let stride = (size.width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
        let readback = device.create_buffer(&BufferDescriptor {
            label: None,
            size: stride as u64 * size.height as u64,
            usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            size,
            stride,
            texture,
            view,
            readback,
        }
    }
}
impl Renderer {
    async fn new() -> Result<Self, String> {
        let instance = Instance::default();
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                power_preference: PowerPreference::LowPower,
                ..Default::default()
            })
            .await
            .ok_or("No wgpu adapter")?;
        let info = adapter.get_info();
        eprintln!("Pawly: {} {:?}", info.name, info.backend);
        let (device, queue) = adapter
            .request_device(
                &DeviceDescriptor {
                    required_limits: Limits::downlevel_defaults(),
                    ..Default::default()
                },
                None,
            )
            .await
            .map_err(|e| e.to_string())?;
        device.push_error_scope(ErrorFilter::Validation);
        let shader = device.create_shader_module(include_wgsl!("cat.wgsl"));
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &shader,
                entry_point: "vs",
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: "fs",
                targets: &[Some(TextureFormat::Bgra8Unorm.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        });
        if let Some(e) = device.pop_error_scope().await {
            return Err(e.to_string());
        }
        let uniform = |size| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let uniforms = uniform(SCENE_BYTES as u64);
        let shapes = uniform(192 * 80);
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: shapes.as_entire_binding(),
                },
            ],
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            uniforms,
            shapes,
            bindings,
            targets: Vec::new(),
            software: info.device_type == DeviceType::Cpu,
        })
    }
    fn draw(
        &mut self,
        width: u32,
        height: u32,
        u: &[u8],
        pr: &[u8],
        output: &mut [u8],
    ) -> Result<(), String> {
        let size = Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let t = if let Some(index) = self.targets.iter().position(|t| t.size == size) {
            self.targets.remove(index)
        } else {
            Target::new(&self.device, size)
        };
        self.queue.write_buffer(&self.uniforms, 0, u);
        self.queue.write_buffer(&self.shapes, 0, pr);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &t.view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color::TRANSPARENT),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            t.texture.as_image_copy(),
            ImageCopyBuffer {
                buffer: &t.readback,
                layout: ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(t.stride),
                    rows_per_image: None,
                },
            },
            size,
        );
        self.queue.submit([encoder.finish()]);
        let slice = t.readback.slice(..);
        let (tx, rx) = std::sync::mpsc::channel();
        slice.map_async(MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        self.device.poll(Maintain::Wait);
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        {
            let pixels = slice.get_mapped_range();
            for (dst, src) in output
                .chunks_exact_mut(width as usize * 4)
                .zip(pixels.chunks_exact(t.stride as usize))
            {
                dst.copy_from_slice(&src[..dst.len()]);
            }
        }
        t.readback.unmap();
        if self.targets.len() >= 6 {
            self.targets.remove(0);
        }
        self.targets.push(t);
        Ok(())
    }
}
static GPU: Mutex<Option<Renderer>> = Mutex::new(None);
pub fn render_scene(
    w: u32,
    h: u32,
    u: &[[f32; 4]; 20],
    parts: &[crate::rig::Capsule],
    out: &mut [u8],
) -> i32 {
    render_with_coat(w, h, u, &CoatPalette::default(), parts, out)
}

pub fn render_with_coat(
    w: u32,
    h: u32,
    u: &[[f32; 4]; 20],
    coat: &CoatPalette,
    parts: &[crate::rig::Capsule],
    out: &mut [u8],
) -> i32 {
    if parts.is_empty() || parts.len() > 192 || w as u64 * h as u64 > out.len() as u64 / 4 {
        return -1;
    }
    let mut uniforms = [[0.; 4]; 20 + COAT_KEYS.len()];
    uniforms[..20].copy_from_slice(u);
    uniforms[20..].copy_from_slice(coat);
    uniforms[0][2] = parts.len() as f32;
    unsafe {
        render_raw(
            w,
            h,
            uniforms.as_ptr().cast(),
            parts.as_ptr().cast(),
            parts.len() as u32,
            out.as_mut_ptr(),
        )
    }
}
unsafe fn render_raw(w: u32, h: u32, u: *const u8, p: *const u8, n: u32, out: *mut u8) -> i32 {
    if w == 0
        || h == 0
        || w > 8192
        || h > 8192
        || n == 0
        || n > 192
        || u.is_null()
        || p.is_null()
        || out.is_null()
    {
        return -1;
    }
    std::panic::catch_unwind(|| {
        let mut slot = GPU.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = pollster::block_on(Renderer::new()).ok();
        }
        let Some(gpu) = slot.as_mut() else { return -2 };
        let r = gpu.draw(
            w,
            h,
            std::slice::from_raw_parts(u, SCENE_BYTES),
            std::slice::from_raw_parts(p, n as usize * 80),
            std::slice::from_raw_parts_mut(out, (w * h * 4) as usize),
        );
        if r.is_err() {
            *slot = None;
            return -3;
        }
        gpu.software as i32
    })
    .unwrap_or(-4)
}
#[test]
fn shader_pipeline() {
    let _gpu = pollster::block_on(Renderer::new()).unwrap();
}
