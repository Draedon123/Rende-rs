use std::{num::NonZeroU64, sync::Arc};

use glam::Vec3;
use winit::{keyboard::KeyCode, window::Window};

use crate::{
  BufferAllocator,
  asset_manager::{AssetHandle, AssetManager, MeshHandle},
  buffer_allocator::BufferHandle,
  cameras,
  ecs::World,
  keyboard_manager::KeyboardManager,
  rendering::meshes::{MeshData, MeshRenderer},
};

pub struct State {
  surface: wgpu::Surface<'static>,
  device: wgpu::Device,
  queue: wgpu::Queue,
  config: wgpu::SurfaceConfiguration,
  is_surface_configured: bool,
  render_pipeline: wgpu::RenderPipeline,
  bind_group: wgpu::BindGroup,
  camera_buffer: BufferHandle,
  model_matrix_buffer: BufferHandle,
  normal_matrix_buffer: BufferHandle,
  model_matrix_buffer_stride: u32,
  normal_matrix_buffer_stride: u32,
  depth_buffer: wgpu::Texture,

  keyboard_manager: KeyboardManager,
  buffer_allocator: BufferAllocator,
  asset_manager: AssetManager,
  pub world: World,

  last_frame: web_time::Instant,

  pub(crate) window: Arc<Window>,
}

impl State {
  pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
    let size = window.inner_size();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
      backends: wgpu::Backends::PRIMARY,
      flags: Default::default(),
      memory_budget_thresholds: Default::default(),
      backend_options: Default::default(),
      display: None,
    });

    let surface = instance.create_surface(window.clone()).unwrap();
    let adapter = instance
      .request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        force_fallback_adapter: false,
        compatible_surface: Some(&surface),
        apply_limit_buckets: true,
      })
      .await?;

    let (device, queue) = adapter
      .request_device(&wgpu::DeviceDescriptor {
        label: None,
        required_features: wgpu::Features::empty(),
        required_limits: if cfg!(target_arch = "wasm32") {
          wgpu::Limits::downlevel_webgl2_defaults()
        } else {
          wgpu::Limits::defaults()
        },
        default_queue: wgpu::QueueDescriptor::default(),
        experimental_features: wgpu::ExperimentalFeatures::default(),
        memory_hints: wgpu::MemoryHints::default(),
        trace: wgpu::Trace::Off,
      })
      .await?;

    let surface_capabilities = surface.get_capabilities(&adapter);
    let surface_format = surface_capabilities
      .formats
      .iter()
      .find(|format| format.has_srgb_suffix())
      .copied()
      .unwrap_or(surface_capabilities.formats[0]);

    let config = wgpu::SurfaceConfiguration {
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
      format: surface_format,
      width: size.width,
      height: size.width,
      present_mode: surface_capabilities.present_modes[0],
      alpha_mode: surface_capabilities.alpha_modes[0],
      view_formats: vec![],
      desired_maximum_frame_latency: 2,
      color_space: wgpu::SurfaceColorSpace::Auto,
    };

    let asset_manager = AssetManager::new();
    let mut buffer_allocator = BufferAllocator::new();

    let world = World::new();

    let camera_buffer = buffer_allocator.create_empty(
      &device,
      16 * 4,
      wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
    );

    let model_matrix_buffer_stride = device
      .limits()
      .min_storage_buffer_offset_alignment
      .max(16 * 4);

    let normal_matrix_buffer_stride = device
      .limits()
      .min_storage_buffer_offset_alignment
      .max(12 * 4);

    // TODO: dynamically expanding buffers
    const MAX_OBJECTS: u64 = 4;
    let model_matrix_buffer = buffer_allocator.create_empty(
      &device,
      MAX_OBJECTS * model_matrix_buffer_stride as u64,
      wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
    );
    let normal_matrix_buffer = buffer_allocator.create_empty(
      &device,
      MAX_OBJECTS * normal_matrix_buffer_stride as u64,
      wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
    );

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("Shader"),
      source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });

    let depth_buffer = Self::create_depth_buffer(&device, size.width.max(1), size.height.max(1));

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("Bind Group Layout 1"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: true,
            min_binding_size: None,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 2,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: true,
            min_binding_size: None,
          },
          count: None,
        },
      ],
    });

    let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
      label: Some("Render Pipeline"),
      layout: Some(
        &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
          label: Some("Render Pipeline Layout"),
          bind_group_layouts: &[Some(&bind_group_layout)],
          immediate_size: 0,
        }),
      ),
      vertex: wgpu::VertexState {
        module: &shader,
        entry_point: Some("vs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        buffers: &[Some(wgpu::VertexBufferLayout {
          attributes: &[
            wgpu::VertexAttribute {
              format: wgpu::VertexFormat::Float32x3,
              offset: 0,
              shader_location: 0,
            },
            wgpu::VertexAttribute {
              format: wgpu::VertexFormat::Float32x3,
              offset: size_of::<f32>() as u64 * 3,
              shader_location: 1,
            },
          ],
          array_stride: size_of::<f32>() as u64 * 6,
          step_mode: wgpu::VertexStepMode::Vertex,
        })],
      },
      fragment: Some(wgpu::FragmentState {
        module: &shader,
        entry_point: Some("fs_main"),
        compilation_options: wgpu::PipelineCompilationOptions::default(),
        targets: &[Some(wgpu::ColorTargetState {
          format: config.format,
          blend: Some(wgpu::BlendState::REPLACE),
          write_mask: wgpu::ColorWrites::ALL,
        })],
      }),
      primitive: wgpu::PrimitiveState {
        topology: wgpu::PrimitiveTopology::TriangleList,
        strip_index_format: None,
        front_face: wgpu::FrontFace::Ccw,
        cull_mode: Some(wgpu::Face::Back),
        unclipped_depth: false,
        polygon_mode: wgpu::PolygonMode::Fill,
        conservative: false,
      },
      depth_stencil: Some(wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth32Float,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: wgpu::StencilState::default(),
        bias: wgpu::DepthBiasState::default(),
      }),
      multisample: wgpu::MultisampleState {
        count: 1,
        mask: !0,
        alpha_to_coverage_enabled: false,
      },
      multiview_mask: None,
      cache: None,
    });

    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("Bind Group 1"),
      layout: &bind_group_layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &buffer_allocator.get(&camera_buffer).unwrap().raw,
            offset: 0,
            size: NonZeroU64::new(16 * 4),
          }),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &buffer_allocator.get(&model_matrix_buffer).unwrap().raw,
            offset: 0,
            size: NonZeroU64::new(16 * 4),
          }),
        },
        wgpu::BindGroupEntry {
          binding: 2,
          resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer: &buffer_allocator.get(&normal_matrix_buffer).unwrap().raw,
            offset: 0,
            size: NonZeroU64::new(16 * 4),
          }),
        },
      ],
    });

    Ok(Self {
      surface,
      device,
      queue,
      config,
      is_surface_configured: false,
      render_pipeline,
      bind_group,
      camera_buffer,
      model_matrix_buffer,
      normal_matrix_buffer,
      model_matrix_buffer_stride,
      normal_matrix_buffer_stride,
      depth_buffer,
      keyboard_manager: KeyboardManager::new(),
      buffer_allocator,
      asset_manager,
      world,
      last_frame: web_time::Instant::now(),
      window,
    })
  }

  fn create_depth_buffer(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
      label: Some("Depth Buffer"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      dimension: wgpu::TextureDimension::D2,
      format: wgpu::TextureFormat::Depth32Float,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      mip_level_count: 1,
      sample_count: 1,
      texture_binding_view_dimension: None,
    })
  }

  pub fn add_mesh(&mut self, mesh: MeshData) -> AssetHandle<MeshHandle> {
    self
      .asset_manager
      .add_mesh(mesh, &self.device, &mut self.buffer_allocator)
  }

  pub fn resize(&mut self, width: u32, height: u32) {
    if width == 0 || height == 0 {
      return;
    }

    let max_texture_dimension = self.device.limits().max_texture_dimension_2d;

    self.config.width = width.min(max_texture_dimension);
    self.config.height = height.min(max_texture_dimension);

    self.surface.configure(&self.device, &self.config);
    self.is_surface_configured = true;

    self.depth_buffer =
      Self::create_depth_buffer(&self.device, self.config.width, self.config.height);
  }

  // TODO: don't return delta time
  pub fn update(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) -> f32 {
    let mut cameras = self.world.query::<&mut cameras::Camera>();
    let camera = cameras.first_mut();
    let now = web_time::Instant::now();
    let dt_s = (now - self.last_frame).as_secs_f32();

    if let Some((_, camera)) = camera {
      #[allow(irrefutable_let_patterns)]
      if let cameras::Projection::Perspective { aspect_ratio, .. } = &mut camera.projection {
        *aspect_ratio = self.config.width as f32 / self.config.height as f32;

        let queue = self.device.queue();

        // TODO: update only when camera is dirty
        self.buffer_allocator.update(
          &queue,
          &self.camera_buffer,
          bytemuck::cast_slice(&camera.projection_view_matrix().to_cols_array()),
        );

        queue.submit([]);
      }

      let speed: f32 = 5.0 * dt_s;
      let forward = camera.transform.rotation.mul_vec3(Vec3::Z).normalize();
      if self.keyboard_manager.pressed(&KeyCode::KeyW)
        || self.keyboard_manager.pressed(&KeyCode::ArrowUp)
      {
        let delta = speed * forward;

        camera.transform.position += delta;
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyS)
        || self.keyboard_manager.pressed(&KeyCode::ArrowDown)
      {
        let delta = -speed * forward;

        camera.transform.position += delta;
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyD)
        || self.keyboard_manager.pressed(&KeyCode::ArrowRight)
      {
        let delta = -speed * forward.cross(Vec3::Y).normalize();

        camera.transform.position += delta;
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyA)
        || self.keyboard_manager.pressed(&KeyCode::ArrowLeft)
      {
        let delta = speed * forward.cross(Vec3::Y).normalize();

        camera.transform.position += delta;
      }

      if self.keyboard_manager.pressed(&KeyCode::Space) {
        let delta = speed * Vec3::Y;

        camera.transform.position += delta;
      }

      if self.keyboard_manager.pressed(&KeyCode::ShiftLeft) {
        let delta = -speed * Vec3::Y;

        camera.transform.position += delta;
      }

      camera.look_at(Vec3::ZERO);
    }

    if self.keyboard_manager.pressed(&KeyCode::Escape) {
      event_loop.exit();
    }

    self.last_frame = now;

    dt_s
  }

  pub fn render(&mut self) -> anyhow::Result<()> {
    self.window.request_redraw();

    if !self.is_surface_configured {
      return Ok(());
    }

    let surface_texture = match self.surface.get_current_texture() {
      wgpu::CurrentSurfaceTexture::Success(texture)
      | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
      wgpu::CurrentSurfaceTexture::Timeout
      | wgpu::CurrentSurfaceTexture::Occluded
      | wgpu::CurrentSurfaceTexture::Validation => return Ok(()),
      wgpu::CurrentSurfaceTexture::Outdated => {
        self.surface.configure(&self.device, &self.config);
        return Ok(());
      }
      wgpu::CurrentSurfaceTexture::Lost => {
        anyhow::bail!("Device lost");
      }
    };

    let view = surface_texture
      .texture
      .create_view(&wgpu::TextureViewDescriptor::default());

    let meshes = self.world.query::<&MeshRenderer>();
    let mut encoder = self
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Render Encoder"),
      });

    let model_matrix_buffer = self
      .buffer_allocator
      .get(&self.model_matrix_buffer)
      .unwrap();

    let normal_matrix_buffer = self
      .buffer_allocator
      .get(&self.normal_matrix_buffer)
      .unwrap();

    let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      label: Some("Render Pass"),
      color_attachments: &[Some(wgpu::RenderPassColorAttachment {
        view: &view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
          load: wgpu::LoadOp::Clear(wgpu::Color {
            r: 0.1,
            g: 0.2,
            b: 0.3,
            a: 1.0,
          }),
          store: wgpu::StoreOp::Store,
        },
      })],
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &self
          .depth_buffer
          .create_view(&wgpu::TextureViewDescriptor::default()),
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(1.0),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    });

    render_pass.set_pipeline(&self.render_pipeline);

    for (i, (_, mesh_renderer)) in meshes.iter().enumerate() {
      self.queue.write_buffer(
        &model_matrix_buffer.raw,
        self.model_matrix_buffer_stride as u64 * i as u64,
        bytemuck::cast_slice(&mesh_renderer.model_matrix().to_cols_array()),
      );

      let normal_matrix = mesh_renderer.normal_matrix();
      let normal_matrix_columns = [
        normal_matrix.x_axis.extend(0.0),
        normal_matrix.y_axis.extend(0.0),
        normal_matrix.z_axis.extend(0.0),
      ];
      self.queue.write_buffer(
        &normal_matrix_buffer.raw,
        self.normal_matrix_buffer_stride as u64 * i as u64,
        bytemuck::cast_slice(&normal_matrix_columns),
      );

      render_pass.set_bind_group(
        0,
        Some(&self.bind_group),
        &[
          self.model_matrix_buffer_stride * i as u32,
          self.normal_matrix_buffer_stride * i as u32,
        ],
      );

      let mesh = self
        .asset_manager
        .get_mesh(&mesh_renderer.mesh_handle)
        .unwrap();
      let vertex_buffer = self.buffer_allocator.get(&mesh.buffer_handle).unwrap();

      render_pass.set_vertex_buffer(0, vertex_buffer.raw.slice(..));
      render_pass.draw(0..mesh.data.num_vertices, 0..1);
    }

    drop(render_pass);

    self.queue.submit([encoder.finish()]);
    self.window.pre_present_notify();
    self.queue.present(surface_texture);

    Ok(())
  }

  pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
    self.keyboard_manager.set_is_pressed(code, is_pressed);
  }
}
