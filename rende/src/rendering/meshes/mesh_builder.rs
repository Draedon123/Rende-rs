use glam::Vec3;

use crate::rendering::meshes::{
  Mesh,
  vertex::{VertexFormat, VertexLayoutBuilder},
};

#[derive(Default)]
pub struct MeshBuilder {
  positions: Option<Vec<Vec3>>,
  normals: Option<Vec<Vec3>>,
}

impl MeshBuilder {
  pub fn new() -> Self {
    Self {
      positions: None,
      normals: None,
    }
  }

  pub fn positions(&mut self, data: Vec<Vec3>) -> &mut Self {
    self.positions = Some(data);

    self
  }

  pub fn normals(&mut self, data: Vec<Vec3>) -> &mut Self {
    self.normals = Some(data);

    self
  }

  fn write_f32(dest: &mut Vec<u8>, src: f32) {
    dest.extend_from_slice(&src.to_le_bytes());
  }

  fn write_vec3(dest: &mut Vec<u8>, src: &Vec3) {
    for value in src.to_array() {
      Self::write_f32(dest, value);
    }
  }

  pub fn into_mesh(self) -> Mesh {
    let mut vertex_layout_builder = VertexLayoutBuilder::new();
    let positions = self.positions.unwrap();
    let num_vertices = positions.len();

    // TODO: allow any format
    vertex_layout_builder.position(VertexFormat::Float32x3);

    if self.normals.is_some() {
      vertex_layout_builder.normal(VertexFormat::Float32x3);
    }

    let vertex_layout = vertex_layout_builder.into_vertex_layout();
    let mut vertex_data = Vec::<u8>::new();

    for i in 0..num_vertices {
      // TODO: validation/bounds checking
      Self::write_vec3(&mut vertex_data, &positions[i]);

      if let Some(normals) = &self.normals {
        Self::write_vec3(&mut vertex_data, &normals[i]);
      }
    }

    Mesh {
      vertex_data,
      vertex_layout,
      // TODO
      index_data: None,
      num_vertices: num_vertices as u32,
    }
  }
}
