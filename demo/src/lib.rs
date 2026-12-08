#[cfg(target_arch = "wasm32")]
use rende_rs::app::App;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
fn start() -> Result<(), wasm_bindgen::JsValue> {
  App::run_web()
}
