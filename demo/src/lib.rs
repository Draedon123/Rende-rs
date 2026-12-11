use rende_rs::app::App;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
fn start() -> Result<(), wasm_bindgen::JsValue> {
  App::initialise_logging();
  let mut app = App::new();

  configure_app(&mut app);

  app.run_web()
}

pub fn configure_app(_app: &mut App) {}
