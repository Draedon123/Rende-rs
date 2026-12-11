use std::{num::NonZeroU64, sync::Arc};

use glam::Vec3;
use wgpu::util::DeviceExt;
use winit::{
  application::ApplicationHandler,
  event::*,
  event_loop::EventLoop,
  keyboard::{KeyCode, PhysicalKey},
  window::Window,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use winit::platform::web::EventLoopExtWebSys;

use crate::{
  cameras::{self, Camera},
  ecs::{Entity, World},
  keyboard_manager::KeyboardManager,
  primitives::Cube,
  transforms::Transform,
};

pub struct State {
  surface: wgpu::Surface<'static>,
  device: wgpu::Device,
  queue: wgpu::Queue,
  config: wgpu::SurfaceConfiguration,
  is_surface_configured: bool,
  render_pipeline: wgpu::RenderPipeline,
  bind_group: wgpu::BindGroup,
  vertex_buffer: wgpu::Buffer,
  camera_buffer: wgpu::Buffer,
  num_vertices: u32,

  keyboard_manager: KeyboardManager,
  world: World,
  camera: Entity,

  last_frame: web_time::Instant,

  window: Arc<Window>,
}

impl State {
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

    let cube_mesh = Cube::default();

    let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      label: Some("Vertex Buffer"),
      contents: bytemuck::cast_slice(&cube_mesh.vertices),
      usage: wgpu::BufferUsages::VERTEX,
    });

    let mut world = World::new();
    let camera = world.spawn();

    world.insert(
      &camera,
      Camera::new(
        Transform::new(
          Vec3::new(0.0, 0.0, -3.0),
          Default::default(),
          Default::default(),
        ),
        cameras::Projection::Perspective {
          vertical_fov_deg: 60.0,
          aspect_ratio: size.width as f32 / size.height as f32,
          near: 1e-2,
          far: f32::INFINITY,
        },
      ),
    );

    let camera_buffer = device.create_buffer(&wgpu::wgt::BufferDescriptor {
      label: Some("Camera Buffer"),
      size: size_of::<f32>() as u64 * 16,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
      mapped_at_creation: false,
    });

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: Some("Shader"),
      source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
    });

    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("Bind Group Layout 1"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::VERTEX,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Uniform,
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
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
      depth_stencil: None,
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
      entries: &[wgpu::BindGroupEntry {
        binding: 0,
        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
          buffer: &camera_buffer,
          offset: 0,
          size: NonZeroU64::new(16 * 4),
        }),
      }],
    });

    Ok(Self {
      surface,
      device,
      queue,
      config,
      is_surface_configured: false,
      render_pipeline,
      bind_group,
      vertex_buffer,
      camera_buffer,
      num_vertices: cube_mesh.vertices.len() as u32 / 6,
      keyboard_manager: KeyboardManager::new(),
      world,
      camera,
      last_frame: web_time::Instant::now(),
      window,
    })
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
  }

  fn update(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
    let camera = self.world.get_mut::<Camera>(&self.camera);
    let now = web_time::Instant::now();
    let dt_s = (now - self.last_frame).as_secs_f32();

    if let Some(camera) = camera {
      #[allow(irrefutable_let_patterns)]
      if let cameras::Projection::Perspective { aspect_ratio, .. } = &mut camera.projection {
        *aspect_ratio = self.config.width as f32 / self.config.height as f32;

        let queue = self.device.queue();

        // TODO: update only when camera is dirty
        queue.write_buffer(
          &self.camera_buffer,
          0,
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

    let mut encoder = self
      .device
      .create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("Render Encoder"),
      });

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
      depth_stencil_attachment: None,
      occlusion_query_set: None,
      timestamp_writes: None,
      multiview_mask: None,
    });

    render_pass.set_pipeline(&self.render_pipeline);
    render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
    render_pass.set_bind_group(0, Some(&self.bind_group), &[]);
    render_pass.draw(0..self.num_vertices, 0..1);

    drop(render_pass);

    self.queue.submit([encoder.finish()]);
    self.queue.present(surface_texture);

    Ok(())
  }

  fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
    self.keyboard_manager.set_is_pressed(code, is_pressed);
  }
}

pub struct App {
  #[cfg(target_arch = "wasm32")]
  proxy: Option<winit::event_loop::EventLoopProxy<State>>,
  #[cfg(target_arch = "wasm32")]
  event_loop: Option<EventLoop<State>>,
  state: Option<State>,
}

impl App {
  #[cfg(target_arch = "wasm32")]
  pub fn new() -> Self {
    let event_loop = EventLoop::with_user_event().build().unwrap_throw();
    let proxy = Some(event_loop.create_proxy());

    Self {
      state: None,
      proxy,
      event_loop: Some(event_loop),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub fn new() -> Self {
    Self { state: None }
  }

  pub fn initialise_logging() {
    #[cfg(not(target_arch = "wasm32"))]
    {
      env_logger::init();
      log::info!("Env logger initialised");
    }

    #[cfg(target_arch = "wasm32")]
    {
      console_log::init_with_level(log::Level::Info).unwrap_throw();
      log::info!("Console log initialised");
    }
  }

  #[allow(unused_mut)]
  pub fn run(mut self) -> anyhow::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    {
      let event_loop = EventLoop::with_user_event().build()?;
      event_loop.run_app(&mut self)?;
    }

    #[cfg(target_arch = "wasm32")]
    {
      let event_loop = self.event_loop.take().unwrap_throw();
      event_loop.spawn_app(self);
    }

    Ok(())
  }

  #[cfg(target_arch = "wasm32")]
  pub fn run_web(self) -> Result<(), wasm_bindgen::JsValue> {
    console_error_panic_hook::set_once();
    self.run().unwrap_throw();

    Ok(())
  }
}

impl Default for App {
  fn default() -> Self {
    Self::new()
  }
}

impl ApplicationHandler<State> for App {
  fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
    #[allow(unused_mut)]
    let mut window_attributes = Window::default_attributes();

    #[cfg(target_arch = "wasm32")]
    {
      use wasm_bindgen::JsCast;
      use winit::platform::web::WindowAttributesExtWebSys;

      const CANVAS_ID: &str = "canvas";

      let window = wgpu::web_sys::window().unwrap_throw();
      let document = window.document().unwrap_throw();
      let canvas = document
        .get_element_by_id(CANVAS_ID)
        .expect_throw(&format!("Could not find canvas with id \"{CANVAS_ID}\""))
        .unchecked_into();

      window_attributes = window_attributes.with_canvas(Some(canvas));
    }

    let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

    #[cfg(not(target_arch = "wasm32"))]
    {
      self.state = Some(
        tokio::runtime::Runtime::new()
          .unwrap()
          .block_on(async { State::new(window).await.unwrap() }),
      )
    }

    #[cfg(target_arch = "wasm32")]
    {
      if let Some(proxy) = self.proxy.take() {
        wasm_bindgen_futures::spawn_local(async move {
          assert!(
            proxy
              .send_event(State::new(window).await.expect("Canvas creation failed"))
              .is_ok()
          );
        })
      }
    }
  }

  #[allow(unused_mut)]
  fn user_event(&mut self, _event_loop: &winit::event_loop::ActiveEventLoop, mut event: State) {
    #[cfg(target_arch = "wasm32")]
    {
      event.window.request_redraw();
      event.resize(
        event.window.inner_size().width,
        event.window.inner_size().height,
      )
    }

    self.state = Some(event);
  }

  fn window_event(
    &mut self,
    event_loop: &winit::event_loop::ActiveEventLoop,
    _window_id: winit::window::WindowId,
    event: WindowEvent,
  ) {
    let state = match &mut self.state {
      Some(canvas) => canvas,
      None => return,
    };

    match event {
      WindowEvent::CloseRequested => event_loop.exit(),
      WindowEvent::Resized(size) => state.resize(size.width, size.height),
      WindowEvent::RedrawRequested => {
        state.update(event_loop);

        if let Err(error) = state.render() {
          log::error!("{error}");
          event_loop.exit();
        }
      }
      WindowEvent::KeyboardInput {
        event:
          KeyEvent {
            physical_key: PhysicalKey::Code(code),
            state: key_state,
            ..
          },
        ..
      } => {
        state.handle_key(code, key_state.is_pressed());
      }
      _ => {}
    }
  }
}
