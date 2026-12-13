use std::sync::Arc;

use winit::{
  application::ApplicationHandler,
  event::*,
  event_loop::{ActiveEventLoop, EventLoop},
  keyboard::PhysicalKey,
  window::Window,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
use winit::platform::web::EventLoopExtWebSys;

use crate::State;

type OnStartCallback = Box<dyn Fn(&mut State)>;
type OnUpdateCallback = Box<dyn Fn(&mut State, f32)>;

pub struct App {
  #[cfg(target_arch = "wasm32")]
  proxy: Option<winit::event_loop::EventLoopProxy<State>>,
  #[cfg(target_arch = "wasm32")]
  event_loop: Option<EventLoop<State>>,
  state: Option<State>,

  on_start: Option<OnStartCallback>,
  on_update: Vec<OnUpdateCallback>,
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

      on_start: None,
      on_update: Vec::new(),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub fn new() -> Self {
    Self {
      state: None,
      on_start: None,
      on_update: Vec::new(),
    }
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

  pub fn on_start<F: Fn(&mut State) + 'static>(&mut self, callback: F) -> &mut Self {
    self.on_start = Some(Box::new(callback));

    self
  }

  pub fn on_update<F: Fn(&mut State, f32) + 'static>(&mut self, callback: F) -> &mut Self {
    self.on_update.push(Box::new(callback));

    self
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
      let mut state = tokio::runtime::Runtime::new()
        .unwrap()
        .block_on(async { State::new(window).await.unwrap() });

      if let Some(callback) = &self.on_start {
        callback.as_ref()(&mut state);
      }

      self.state = Some(state);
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

    if let Some(callback) = &self.on_start {
      callback.as_ref()(&mut event);
    };

    self.state = Some(event);
  }

  fn window_event(
    &mut self,
    event_loop: &ActiveEventLoop,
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
        let dt_s = state.update(event_loop);

        for callback in &self.on_update {
          callback.as_ref()(state, dt_s);
        }

        if let Err(error) = state.render() {
          log::error!("{error}");
          event_loop.exit();
        }

        state.window.request_redraw();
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

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
  }
}
