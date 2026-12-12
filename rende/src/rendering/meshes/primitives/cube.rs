use glam::Vec3;

pub struct Cube {
  side_length: f32,
}

impl Cube {
  pub fn new(side_length: f32) -> Self {
    Self { side_length }
  }

  pub fn vertex_positions(&self) -> Vec<Vec3> {
    let x = self.side_length / 2.0;
    vec![
      // FRONT
      Vec3::new(x, x, -x),
      Vec3::new(-x, -x, -x),
      Vec3::new(x, -x, -x),
      Vec3::new(-x, x, -x),
      Vec3::new(-x, -x, -x),
      Vec3::new(x, x, -x),
      // LEFT
      Vec3::new(-x, x, -x),
      Vec3::new(-x, -x, x),
      Vec3::new(-x, -x, -x),
      Vec3::new(-x, x, x),
      Vec3::new(-x, -x, x),
      Vec3::new(-x, x, -x),
      // BACK
      Vec3::new(-x, x, x),
      Vec3::new(x, -x, x),
      Vec3::new(-x, -x, x),
      Vec3::new(x, x, x),
      Vec3::new(x, -x, x),
      Vec3::new(-x, x, x),
      // RIGHT
      Vec3::new(x, x, x),
      Vec3::new(x, -x, -x),
      Vec3::new(x, -x, x),
      Vec3::new(x, x, -x),
      Vec3::new(x, -x, -x),
      Vec3::new(x, x, x),
      // TOP
      Vec3::new(x, x, x),
      Vec3::new(-x, x, -x),
      Vec3::new(x, x, -x),
      Vec3::new(-x, x, x),
      Vec3::new(-x, x, -x),
      Vec3::new(x, x, x),
      // BOTTOM
      Vec3::new(x, -x, -x),
      Vec3::new(-x, -x, x),
      Vec3::new(x, -x, x),
      Vec3::new(-x, -x, -x),
      Vec3::new(-x, -x, x),
      Vec3::new(x, -x, -x),
    ]
  }

  pub fn vertex_normals(&self) -> Vec<Vec3> {
    vec![
      // FRONT
      Vec3::new(0.0, 0.0, -1.0),
      Vec3::new(0.0, 0.0, -1.0),
      Vec3::new(0.0, 0.0, -1.0),
      Vec3::new(0.0, 0.0, -1.0),
      Vec3::new(0.0, 0.0, -1.0),
      Vec3::new(0.0, 0.0, -1.0),
      // LEFT
      Vec3::new(-1.0, 0.0, 0.0),
      Vec3::new(-1.0, 0.0, 0.0),
      Vec3::new(-1.0, 0.0, 0.0),
      Vec3::new(-1.0, 0.0, 0.0),
      Vec3::new(-1.0, 0.0, 0.0),
      Vec3::new(-1.0, 0.0, 0.0),
      // BACK
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 0.0, 1.0),
      // RIGHT
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(1.0, 0.0, 0.0),
      // TOP
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      // BOTTOM
      Vec3::new(0.0, -1.0, 0.0),
      Vec3::new(0.0, -1.0, 0.0),
      Vec3::new(0.0, -1.0, 0.0),
      Vec3::new(0.0, -1.0, 0.0),
      Vec3::new(0.0, -1.0, 0.0),
      Vec3::new(0.0, -1.0, 0.0),
    ]
  }
}
