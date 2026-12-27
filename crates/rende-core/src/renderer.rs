use std::num::NonZeroU64;
use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use glam::Vec3;
use rende_ecs::World;
use rende_utils::KeyboardManager;
use winit::{keyboard::KeyCode, window::Window};

use crate::{
  managers::{AssetHandle, AssetManager, BufferAllocator, render_pipeline::RenderPipelineManager},
  rendering::{
    Texture, TextureBuilder,
    buffer::GpuBuffer,
    materials::Material,
    meshes::{GpuMesh, MeshData, MeshRenderer},
  },
};

pub struct Renderer {
  #[cfg(not(target_arch = "wasm32"))]
  device: Arc<wgpu::Device>,
  #[cfg(target_arch = "wasm32")]
  device: Rc<wgpu::Device>,

  surface: wgpu::Surface<'static>,
  queue: wgpu::Queue,
  config: wgpu::SurfaceConfiguration,
  is_surface_configured: bool,
  render_pipeline_manager: RenderPipelineManager,
  bind_group: wgpu::BindGroup,
  camera_buffer: AssetHandle<GpuBuffer>,
  matrices_buffer: AssetHandle<GpuBuffer>,
  matrices_buffer_stride: u32,
  depth_buffer: wgpu::Texture,

  keyboard_manager: KeyboardManager,
  buffer_allocator: BufferAllocator,
  asset_manager: AssetManager,
  pub world: World,

  last_frame: web_time::Instant,

  pub(crate) window: Arc<Window>,
}

impl Renderer {
  pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
    let size = window.inner_size();

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
      backends: if cfg!(target_arch = "wasm32") {
        wgpu::Backends::GL
      } else {
        wgpu::Backends::PRIMARY
      },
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

    let asset_manager = AssetManager::new(&device);
    let mut buffer_allocator = BufferAllocator::new();
    let render_pipeline_manager = RenderPipelineManager::new(surface_format);

    let world = World::new();

    let camera_buffer = buffer_allocator.create_empty(
      Some("Camera Buffer"),
      &device,
      16 * 4,
      wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
    );

    let matrices_buffer_stride = device
      .limits()
      .min_uniform_buffer_offset_alignment
      .max((16 + 12) * 4) as u64;

    // TODO: dynamically expanding buffers/swapping between multiple buffers
    let max_objects: u64 = device.limits().max_uniform_buffer_binding_size / matrices_buffer_stride;
    let matrices_buffer = buffer_allocator.create_empty(
      Some("Matrices Buffer"),
      &device,
      max_objects * matrices_buffer_stride,
      wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
    );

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
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: true,
            min_binding_size: None,
          },
          count: None,
        },
      ],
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
            buffer: &buffer_allocator.get(&matrices_buffer).unwrap().raw,
            offset: 0,
            size: NonZeroU64::new((16 + 12) * 4),
          }),
        },
      ],
    });

    Ok(Self {
      device: device.into(),
      surface,
      queue,
      config,
      is_surface_configured: false,
      bind_group,
      camera_buffer,
      matrices_buffer,
      matrices_buffer_stride: matrices_buffer_stride as u32,
      depth_buffer,
      keyboard_manager: KeyboardManager::new(),
      buffer_allocator,
      asset_manager,
      render_pipeline_manager,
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

  pub fn add_mesh(&mut self, label: Option<&str>, mesh: MeshData) -> AssetHandle<GpuMesh> {
    self
      .asset_manager
      .add_mesh(label, mesh, &self.device, &mut self.buffer_allocator)
  }

  #[cfg(target_arch = "wasm32")]
  pub fn load_mesh_with<F, Fut>(&mut self, load: F) -> AssetHandle<GpuMesh>
  where
    F: FnOnce() -> Fut + 'static,
    Fut: Future<Output = anyhow::Result<MeshData>> + 'static,
  {
    self.asset_manager.load_mesh_with(load)
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub fn load_mesh_with<F, Fut>(&mut self, load: F) -> AssetHandle<GpuMesh>
  where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = anyhow::Result<MeshData>> + Send + 'static,
  {
    self.asset_manager.load_mesh_with(load)
  }

  pub fn add_unbuilt_texture(
    &mut self,
    builder: TextureBuilder,
  ) -> anyhow::Result<AssetHandle<Texture>> {
    Ok(
      self
        .asset_manager
        .add_texture(builder.build(self.device.clone())?),
    )
  }

  pub fn add_texture(&mut self, texture: Texture) -> AssetHandle<Texture> {
    self.asset_manager.add_texture(texture)
  }

  pub fn add_texture_by_path(&mut self, path: &str) -> AssetHandle<Texture> {
    self
      .asset_manager
      .load_texture_from_path(String::from(path), self.device.clone())
  }

  pub fn add_material<M: Material>(&mut self, material: M) -> AssetHandle<dyn Material> {
    self.asset_manager.add_material(material)
  }

  pub fn resize(&mut self, mut width: u32, mut height: u32) {
    if width == 0 || height == 0 {
      return;
    }

    let max_texture_dimension = self.device.limits().max_texture_dimension_2d;

    if width > max_texture_dimension || height > max_texture_dimension {
      let scale_factor = max_texture_dimension as f32 / width.max(height) as f32;
      let desired_width = width as f32;
      let desired_height = height as f32;

      width = (desired_width * scale_factor) as u32;
      height = (desired_height * scale_factor) as u32;

      log::warn!(
        "Window size clamped from {}px x {}px to {}px x {}px",
        desired_width,
        desired_height,
        width,
        height
      );
    }

    self.config.width = width.min(max_texture_dimension);
    self.config.height = height.min(max_texture_dimension);

    self.surface.configure(&self.device, &self.config);
    self.is_surface_configured = true;

    self.depth_buffer =
      Self::create_depth_buffer(&self.device, self.config.width, self.config.height);
  }

  pub fn update(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) -> f32 {
    self
      .asset_manager
      .check_loaded_assets(&self.device, &mut self.buffer_allocator);

    let now = web_time::Instant::now();
    let dt_s = (now - self.last_frame).as_secs_f32();

    self.try_update_camera(dt_s);

    if self.keyboard_manager.pressed(&KeyCode::Escape) {
      event_loop.exit();
    }

    self.last_frame = now;

    dt_s
  }

  fn try_update_camera(&mut self, dt_s: f32) {
    let camera = self.world.query_single::<&mut rende_cameras::Camera>();

    if let Some((_, camera)) = camera {
      #[allow(irrefutable_let_patterns)]
      if let rende_cameras::Projection::Perspective { aspect_ratio, .. } = camera.projection_mut() {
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
      let forward = camera.transform().forward();
      if self.keyboard_manager.pressed(&KeyCode::KeyW)
        || self.keyboard_manager.pressed(&KeyCode::ArrowUp)
      {
        let delta = speed * forward;

        camera.transform_mut().translate(delta);
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyS)
        || self.keyboard_manager.pressed(&KeyCode::ArrowDown)
      {
        let delta = -speed * forward;

        camera.transform_mut().translate(delta);
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyD)
        || self.keyboard_manager.pressed(&KeyCode::ArrowRight)
      {
        let delta = -speed * forward.cross(Vec3::Y).normalize();

        camera.transform_mut().translate(delta);
      }

      if self.keyboard_manager.pressed(&KeyCode::KeyA)
        || self.keyboard_manager.pressed(&KeyCode::ArrowLeft)
      {
        let delta = speed * forward.cross(Vec3::Y).normalize();

        camera.transform_mut().translate(delta);
      }

      if self.keyboard_manager.pressed(&KeyCode::Space) {
        let delta = speed * Vec3::Y;

        camera.transform_mut().translate(delta);
      }

      if self.keyboard_manager.pressed(&KeyCode::ShiftLeft) {
        let delta = -speed * Vec3::Y;

        camera.transform_mut().translate(delta);
      }

      camera.look_at(Vec3::ZERO);
    };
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

    let matrices_buffer = self.buffer_allocator.get(&self.matrices_buffer).unwrap();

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

    for (i, (_, mesh_renderer)) in meshes.enumerate() {
      let Some(material) = self.asset_manager.get_material(&mesh_renderer.material) else {
        continue;
      };

      let Some(mesh) = self.asset_manager.get_mesh(&mesh_renderer.mesh_handle) else {
        log::warn!(
          "Mesh \"{:?}\" not found for mesh renderer with label \"{:?}\"",
          mesh_renderer.mesh_handle,
          mesh_renderer.label
        );
        continue;
      };

      let (render_pipeline, bind_group) = match self
        .render_pipeline_manager
        .get_or_create_from_material(
          material,
          // TODO: don't clone every time
          mesh.data.vertex_layout.clone(),
          &self.device,
          &self.asset_manager,
        ) {
        Ok(Some(data)) => data,
        Ok(None) => continue,
        Err(error) => {
          log::error!(
            "Error while rendering mesh renderer with label \"{:?}\": Failed to get render pipeline and bind groups: {error}",
            mesh_renderer.label
          );
          continue;
        }
      };

      render_pass.set_pipeline(render_pipeline);

      let model_matrix = mesh_renderer.model_matrix().to_cols_array();
      let normal_matrix = mesh_renderer.normal_matrix();
      let normal_matrix_columns = [
        normal_matrix.x_axis.extend(0.0),
        normal_matrix.y_axis.extend(0.0),
        normal_matrix.z_axis.extend(0.0),
      ];

      let mut matrix_data = Vec::<u8>::with_capacity(16 + 12);
      matrix_data.extend_from_slice(bytemuck::cast_slice(&model_matrix));
      matrix_data.extend_from_slice(bytemuck::cast_slice(&normal_matrix_columns));

      self.queue.write_buffer(
        &matrices_buffer.raw,
        self.matrices_buffer_stride as u64 * i as u64,
        &matrix_data,
      );

      render_pass.set_bind_group(
        0,
        Some(&self.bind_group),
        &[self.matrices_buffer_stride * i as u32],
      );

      render_pass.set_bind_group(1, bind_group, &[]);

      let mesh = self
        .asset_manager
        .get_mesh(&mesh_renderer.mesh_handle)
        .unwrap();
      let vertex_buffer = self
        .buffer_allocator
        .get(&mesh.vertex_buffer_handle)
        .unwrap();

      render_pass.set_vertex_buffer(0, vertex_buffer.raw.slice(..));

      if let Some((handle, format)) = &mesh.index_buffer_handle
        && let Some(buffer) = self.buffer_allocator.get(handle)
      {
        render_pass.set_index_buffer(buffer.raw.slice(..), *format);
        render_pass.draw_indexed(0..mesh.data.num_vertices, 0, 0..1);
      } else {
        render_pass.draw(0..mesh.data.num_vertices, 0..1);
      }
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
