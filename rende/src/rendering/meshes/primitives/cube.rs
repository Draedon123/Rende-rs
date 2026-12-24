use glam::{Vec2, Vec3};

use crate::rendering::meshes::{MeshBuilder, MeshData, mesh::IndexData, primitives::Plane};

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

  pub fn vertex_positions(&self, indexed: bool) -> Vec<Vec3> {
    let faces = self.faces();

    let mut positions = Vec::<Vec3>::with_capacity(faces[0].num_vertices(indexed) * 6);

    faces
      .iter()
      .for_each(|face| positions.extend_from_slice(&face.vertex_positions(indexed)));

    positions
  }

  pub fn vertex_normals(&self, indexed: bool) -> Vec<Vec3> {
    let faces = self.faces();

    let mut normals = Vec::<Vec3>::with_capacity(faces[0].num_vertices(indexed) * 6);

    faces
      .iter()
      .for_each(|face| normals.extend_from_slice(&face.vertex_normals(indexed)));

    normals
  }

  pub fn vertex_uvs(&self, indexed: bool) -> Vec<Vec2> {
    let faces = self.faces();

    let mut uvs = Vec::<Vec2>::with_capacity(faces[0].num_vertices(indexed) * 6);

    faces
      .iter()
      .for_each(|face| uvs.extend_from_slice(&face.vertex_uvs(indexed)));

    uvs
  }

  pub fn indices(&self) -> IndexData {
    let faces = self.faces();
    let num_indices = 6 * faces[0].num_indices();
    let mut index_data = IndexData::with_capacity(num_indices);

    for (i, face) in faces.iter().enumerate() {
      index_data = index_data.chain(
        face.indices(i as u32 * (self.resolution + 1) * (self.resolution + 1)),
        num_indices,
      );
    }

    index_data
  }

  pub fn into_builder(self) -> CubeBuilder {
    CubeBuilder::new(self)
  }
}

pub struct CubeBuilder {
  cube: Cube,

  positions: bool,
  uvs: bool,
  normals: bool,

  indexed: bool,
}

// TODO: reduce repetition with other mesh builders
impl CubeBuilder {
  pub fn new(cube: Cube) -> Self {
    Self {
      cube,

      positions: false,
      uvs: false,
      normals: false,

      indexed: false,
    }
  }

  pub fn with_positions(mut self) -> Self {
    self.positions = true;

    self
  }

  pub fn with_normals(mut self) -> Self {
    self.normals = true;

    self
  }

  pub fn with_uvs(mut self) -> Self {
    self.uvs = true;

    self
  }

  pub fn with_indexed_vertices(mut self) -> Self {
    self.indexed = true;

    self
  }

  pub fn build(self) -> MeshData {
    let mut mesh_builder = MeshBuilder::new();

    if self.positions {
      mesh_builder = mesh_builder.positions(self.cube.vertex_positions(self.indexed));
    }

    if self.uvs {
      mesh_builder = mesh_builder.uvs(self.cube.vertex_uvs(self.indexed));
    }

    if self.normals {
      mesh_builder = mesh_builder.normals(self.cube.vertex_normals(self.indexed));
    }

    if self.indexed {
      mesh_builder = mesh_builder.indices(self.cube.indices());
    }

    mesh_builder.build().expect("Built cube should be valid")
  }
}
