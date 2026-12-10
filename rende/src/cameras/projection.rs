use std::f32::consts::PI;

pub enum Projection {
  Perspective {
    vertical_fov_deg: f32,
    aspect_ratio: f32,
    near: f32,
    far: f32,
  },
}

impl Projection {
  pub fn projection_matrix(&self) -> glam::Mat4 {
    // TODO: cache
    match self {
      Self::Perspective {
        vertical_fov_deg,
        aspect_ratio,
        near,
        far,
      } => {
        let vertical_fov_rad = vertical_fov_deg * PI / 180.0;
        if far.is_finite() {
          glam::camera::lh::proj::directx::perspective(vertical_fov_rad, *aspect_ratio, *near, *far)
        } else {
          glam::camera::lh::proj::directx::perspective_infinite(
            vertical_fov_rad,
            *aspect_ratio,
            *near,
          )
        }
      }
    }
  }
}
