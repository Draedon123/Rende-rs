use glam::Mat4;

use crate::{cameras::Projection, ecs::Component, transforms::Transform};

pub struct Camera {
  pub transform: Transform,
  pub projection: Projection,
}

impl Component for Camera {}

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
    self.transform.model_matrix_unscaled().inverse()
  }

  pub fn projection_view_matrix(&self) -> Mat4 {
    self.projection_matrix() * self.view_matrix()
  }
}
