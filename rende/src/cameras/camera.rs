use glam::{Mat4, Vec3};
use rende_macros::Component;

use crate::{cameras::Projection, ecs::Component, transforms::Transform};

#[derive(Component)]
pub struct Camera {
  pub transform: Transform,
  pub projection: Projection,
}

impl Camera {
  pub fn new(transform: Transform, projection: Projection) -> Self {
    Self {
      transform,
      projection,
    }
  }

  // TODO: cache all matrices
  pub fn projection_matrix(&self) -> Mat4 {
    self.projection.projection_matrix()
  }

  pub fn view_matrix(&self) -> Mat4 {
    Mat4::from_rotation_translation(self.transform.rotation(), self.transform.position()).inverse()
  }

  pub fn projection_view_matrix(&self) -> Mat4 {
    self.projection_matrix() * self.view_matrix()
  }

  pub fn look_at(&mut self, target: Vec3) {
    self.transform.look_at(target);
  }
}
