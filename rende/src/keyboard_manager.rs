use std::collections::HashSet;

use winit::keyboard::KeyCode;

#[derive(Default)]
pub struct KeyboardManager {
  pressed_keys: HashSet<KeyCode>,
}

impl KeyboardManager {
  pub fn new() -> Self {
    Self {
      pressed_keys: HashSet::new(),
    }
  }

  pub fn pressed(&self, key: &KeyCode) -> bool {
    self.pressed_keys.contains(key)
  }

  pub fn add_pressed(&mut self, key: KeyCode) {
    self.pressed_keys.insert(key);
  }

  pub fn remove_pressed(&mut self, key: &KeyCode) {
    self.pressed_keys.remove(key);
  }

  pub fn set_is_pressed(&mut self, key: KeyCode, pressed: bool) {
    if pressed {
      self.add_pressed(key);
    } else {
      self.remove_pressed(&key);
    }
  }
}
