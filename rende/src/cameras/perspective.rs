use std::f32::consts::PI;

pub struct PerspectiveCamera {
  pub vertical_fov_deg: f32,
  pub aspect_ratio: f32,
  pub near: f32,
  pub far: f32,

  pub position: glam::Vec3,
  pub target: glam::Vec3,
  pub up: glam::Vec3,
}

impl PerspectiveCamera {
  pub fn new(
    vertical_fov_deg: f32,
    aspect_ratio: f32,
    near: f32,
    far: f32,
    position: glam::Vec3,
    target: glam::Vec3,
    up: glam::Vec3,
  ) -> Self {
    Self {
      vertical_fov_deg,
      aspect_ratio,
      near,
      far,

      position,
      target,
      up,
    }
  }

  pub fn projection_matrix(&self) -> glam::Mat4 {
    // TODO: cache
    glam::camera::lh::proj::directx::perspective(
      self.vertical_fov_rad(),
      self.aspect_ratio,
      self.near,
      self.far,
    )
  }

  pub fn view_matrix(&self) -> glam::Mat4 {
    // TODO: cache
    glam::camera::lh::view::look_at_mat4(self.position, self.target, self.up)
  }

  pub fn projection_view_matrix(&self) -> glam::Mat4 {
    self.projection_matrix() * self.view_matrix()
  }

  fn vertical_fov_rad(&self) -> f32 {
    self.vertical_fov_deg * PI / 180.0
  }
}
