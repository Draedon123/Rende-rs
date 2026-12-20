use glam::{Vec2, Vec3};

use crate::rendering::meshes::{MeshBuilder, MeshData};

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

  pub fn vertex_uvs(&self) -> Vec<Vec2> {
    vec![
      // FRONT
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
      // LEFT
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
      // BACK
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
      // RIGHT
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
      // TOP
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
      // BOTTOM
      Vec2::new(1.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 1.0),
      Vec2::new(0.0, 0.0),
      Vec2::new(0.0, 1.0),
      Vec2::new(1.0, 0.0),
    ]
  }

  pub fn into_builder(self) -> CubeBuilder {
    CubeBuilder::new(self)
  }
}

// TODO: turn into derive macro?
pub struct CubeBuilder {
  cube: Cube,
  mesh_builder: MeshBuilder,
}

impl CubeBuilder {
  pub fn new(cube: Cube) -> Self {
    Self {
      cube,
      mesh_builder: MeshBuilder::new(),
    }
  }

  pub fn with_positions(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.positions(self.cube.vertex_positions());

    self
  }

  pub fn with_normals(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.normals(self.cube.vertex_normals());

    self
  }

  pub fn with_uvs(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.uvs(self.cube.vertex_uvs());

    self
  }

  pub fn build(self) -> MeshData {
    self.mesh_builder.build()
  }
}
