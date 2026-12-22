use glam::{Vec2, Vec3};
use wgpu::VertexFormat;

use crate::rendering::meshes::{MeshData, vertex::VertexLayoutBuilder};

#[derive(Default)]
pub struct MeshBuilder {
  positions: Option<Vec<Vec3>>,
  normals: Option<Vec<Vec3>>,
  uvs: Option<Vec<Vec2>>,
}

impl MeshBuilder {
  pub fn new() -> Self {
    Self {
      positions: None,
      normals: None,
      uvs: None,
    }
  }

  pub fn positions(mut self, data: Vec<Vec3>) -> Self {
    self.positions = Some(data);

    self
  }

  pub fn normals(mut self, data: Vec<Vec3>) -> Self {
    self.normals = Some(data);

    self
  }

  pub fn uvs(mut self, data: Vec<Vec2>) -> Self {
    self.uvs = Some(data);

    self
  }

  fn write_f32(dest: &mut Vec<u8>, src: f32) {
    dest.extend_from_slice(&src.to_le_bytes());
  }

  fn write_vec2(dest: &mut Vec<u8>, src: &Vec2) {
    for value in src.to_array() {
      Self::write_f32(dest, value);
    }
  }

  fn write_vec3(dest: &mut Vec<u8>, src: &Vec3) {
    for value in src.to_array() {
      Self::write_f32(dest, value);
    }
  }

  pub fn build(self) -> MeshData {
    let mut vertex_layout_builder = VertexLayoutBuilder::new();
    let positions = self.positions.unwrap();
    let num_vertices = positions.len();

    let mut bytes_per_vertex = VertexFormat::Float32x3.size();
    // TODO: allow any format
    vertex_layout_builder.position(VertexFormat::Float32x3);

    if self.normals.is_some() {
      bytes_per_vertex += VertexFormat::Float32x3.size();
      vertex_layout_builder.normal(VertexFormat::Float32x3);
    }

    if self.uvs.is_some() {
      bytes_per_vertex += VertexFormat::Float32x2.size();
      vertex_layout_builder.uv(VertexFormat::Float32x2);
    }

    let vertex_layout = vertex_layout_builder
      .into_vertex_layout()
      .expect("Constructed vertex layout should be valid");
    let mut vertex_data = Vec::<u8>::with_capacity(num_vertices * bytes_per_vertex as usize);

    for i in 0..num_vertices {
      // TODO: validation/bounds checking
      Self::write_vec3(&mut vertex_data, &positions[i]);

      if let Some(normals) = &self.normals {
        Self::write_vec3(&mut vertex_data, &normals[i]);
      }

      if let Some(uvs) = &self.uvs {
        Self::write_vec2(&mut vertex_data, &uvs[i]);
      }
    }

    MeshData {
      vertex_data,
      vertex_layout,
      // TODO
      index_data: None,
      num_vertices: num_vertices as u32,
    }
  }
}
