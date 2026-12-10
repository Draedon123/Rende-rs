use std::f32::consts::PI;

pub struct PerspectiveCamera {
  pub vertical_fov_deg: f32,
  pub aspect_ratio: f32,
  pub near: f32,
  pub far: f32,

  pub position: glam::Vec3,
  pub forward: glam::Vec3,
  pub up: glam::Vec3,
}

impl PerspectiveCamera {
  pub fn new(
    vertical_fov_deg: f32,
    aspect_ratio: f32,
    near: f32,
    far: f32,
    position: glam::Vec3,
    forward: glam::Vec3,
    up: glam::Vec3,
  ) -> Self {
    Self {
      vertical_fov_deg,
      aspect_ratio,
      near,
      far,

      position,
      forward,
      up,
    }
  }

  pub fn projection_matrix(&self) -> glam::Mat4 {
    // TODO: cache

    if self.far.is_finite() {
      glam::camera::lh::proj::directx::perspective(
        self.vertical_fov_rad(),
        self.aspect_ratio,
        self.near,
        self.far,
      )
    } else {
      glam::camera::lh::proj::directx::perspective_infinite(
        self.vertical_fov_rad(),
        self.aspect_ratio,
        self.near,
      )
    }
  }

  pub fn view_matrix(&self) -> glam::Mat4 {
    // TODO: cache
    glam::camera::lh::view::look_to_mat4(self.position, self.forward, self.up)
  }

  pub fn projection_view_matrix(&self) -> glam::Mat4 {
    self.projection_matrix() * self.view_matrix()
  }

  pub fn look_at(&mut self, target: &glam::Vec3) {
    // TODO: checks for if target is too close to self.position
    self.forward = (target - self.position).normalize();
  }

  fn vertical_fov_rad(&self) -> f32 {
    self.vertical_fov_deg * PI / 180.0
  }
}
