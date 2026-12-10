use glam::{Mat4, Quat, Vec3};

use crate::ecs::Component;

pub struct Transform {
  pub position: Vec3,
  pub rotation: Quat,
  pub scale: Vec3,
}

impl Component for Transform {}

impl Transform {
  pub fn new(position: Vec3, rotation: Quat, scale: Vec3) -> Self {
    Self {
      position,
      rotation,
      scale,
    }
  }

  pub fn model_matrix(&self) -> Mat4 {
    Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
  }

  pub fn model_matrix_unscaled(&self) -> Mat4 {
    Mat4::from_rotation_translation(self.rotation, self.position)
  }

  pub fn look_at(&mut self, target: Vec3) {
    self.rotation = glam::camera::lh::view::look_at_quat(self.position, target, Vec3::Y).inverse();
  }
}

impl Default for Transform {
  fn default() -> Self {
    let position = Vec3::ZERO;
    let rotation = Quat::IDENTITY;
    let scale = Vec3::ONE;

    Self::new(position, rotation, scale)
  }
}
