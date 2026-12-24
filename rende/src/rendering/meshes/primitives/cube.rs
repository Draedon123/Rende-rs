use glam::{Vec2, Vec3};

use crate::rendering::meshes::{MeshBuilder, MeshData, primitives::Plane};

pub struct Cube {
  side_length: f32,
  resolution: u32,
}

impl Cube {
  pub fn new(side_length: f32, resolution: u32) -> Self {
    Self {
      side_length,
      resolution,
    }
  }

  fn faces(&self) -> [Plane; 6] {
    [
      Vec3::X,
      Vec3::Y,
      Vec3::Z,
      Vec3::NEG_X,
      Vec3::NEG_Y,
      Vec3::NEG_Z,
    ]
    .map(|normal| self.face(normal))
  }

  fn face(&self, normal: Vec3) -> Plane {
    Plane::new(
      self.side_length,
      self.side_length,
      self.resolution,
      self.resolution,
      normal,
      self.side_length * 0.5,
    )
  }

  pub fn vertex_positions(&self) -> Vec<Vec3> {
    let faces = self.faces();

    let mut positions = Vec::<Vec3>::with_capacity(faces[0].num_vertices() * 6);

    faces
      .iter()
      .for_each(|face| positions.extend_from_slice(&face.vertex_positions()));

    positions
  }

  pub fn vertex_normals(&self) -> Vec<Vec3> {
    let faces = self.faces();

    let mut normals = Vec::<Vec3>::with_capacity(faces[0].num_vertices() * 6);

    faces
      .iter()
      .for_each(|face| normals.extend_from_slice(&face.vertex_normals()));

    normals
  }

  pub fn vertex_uvs(&self) -> Vec<Vec2> {
    let faces = self.faces();

    let mut uvs = Vec::<Vec2>::with_capacity(faces[0].num_vertices() * 6);

    faces
      .iter()
      .for_each(|face| uvs.extend_from_slice(&face.vertex_uvs()));

    uvs
  }

  pub fn into_builder(self) -> CubeBuilder {
    CubeBuilder::new(self)
  }
}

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
    self
      .mesh_builder
      .build()
      .expect("Build cube should be valid")
  }
}
