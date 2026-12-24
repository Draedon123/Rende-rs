use std::cell::Cell;

use glam::{Mat4, Vec3};
use rende_ecs::Component;
use rende_macros::Component;
use rende_maths::Transform;

use crate::Projection;

#[derive(Component)]
pub struct Camera {
  transform: Transform,
  projection: Projection,

  projection_matrix: Cell<Mat4>,
  view_matrix: Cell<Mat4>,

  projection_dirty: Cell<bool>,
  view_dirty: Cell<bool>,
}

impl Camera {
  pub fn new(transform: Transform, projection: Projection) -> Self {
    Self {
      transform,
      projection,
      projection_matrix: Cell::new(Mat4::IDENTITY),
      view_matrix: Cell::new(Mat4::IDENTITY),
      projection_dirty: Cell::new(true),
      view_dirty: Cell::new(true),
    }
  }

  pub fn transform(&self) -> &Transform {
    &self.transform
  }

  pub fn transform_mut(&mut self) -> &mut Transform {
    self.view_dirty.set(true);
    &mut self.transform
  }

  pub fn projection(&self) -> &Projection {
    &self.projection
  }

  pub fn projection_mut(&mut self) -> &mut Projection {
    self.projection_dirty.set(true);
    &mut self.projection
  }

  /// Returns a copy of the projection matrix
  pub fn projection_matrix(&self) -> Mat4 {
    self.update_projection_matrix_if_dirty();
    self.projection_matrix.get()
  }

  fn update_projection_matrix_if_dirty(&self) {
    if !self.projection_dirty.get() {
      return;
    }

    self
      .projection_matrix
      .set(self.projection.calculate_projection_matrix());
  }

  /// Returns a copy of the view matrix
  pub fn view_matrix(&self) -> Mat4 {
    self.update_view_matrix_if_dirty();
    self.view_matrix.get()
  }

  fn update_view_matrix_if_dirty(&self) {
    if !self.view_dirty.get() {
      return;
    }

    self.view_matrix.set(self.calculate_view_matrix());
  }

  fn calculate_view_matrix(&self) -> Mat4 {
    Mat4::from_rotation_translation(self.transform.rotation(), self.transform.position()).inverse()
  }

  pub fn projection_view_matrix(&self) -> Mat4 {
    self.projection_matrix() * self.view_matrix()
  }

  pub fn look_at(&mut self, target: Vec3) {
    self.transform.look_at(target);
    self.view_dirty.set(true);
  }
}
