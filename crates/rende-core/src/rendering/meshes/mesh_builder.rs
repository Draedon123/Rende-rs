use anyhow::anyhow;
use glam::{Vec2, Vec3};
use wgpu::VertexFormat;

use crate::rendering::meshes::{MeshData, mesh::IndexData, vertex::VertexLayoutBuilder};

#[derive(Default)]
pub struct MeshBuilder {
  positions: Option<Vec<Vec3>>,
  normals: Option<Vec<Vec3>>,
  uvs: Option<Vec<Vec2>>,
  indices: Option<IndexData>,
}

impl MeshBuilder {
  pub fn new() -> Self {
    Self {
      positions: None,
      normals: None,
      uvs: None,
      indices: None,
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

  pub fn indices(mut self, indices: IndexData) -> Self {
    self.indices = Some(indices);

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

  pub fn build(self) -> anyhow::Result<MeshData> {
    let mut vertex_layout_builder = VertexLayoutBuilder::new();
    let positions = self
      .positions
      .ok_or(anyhow!("Meshes should have vertex positions"))?;
    let num_vertices = positions.len();

    let mut bytes_per_vertex = VertexFormat::Float32x3.size();
    // TODO: allow any format
    vertex_layout_builder.position(VertexFormat::Float32x3);

    if let Some(normals) = &self.normals {
      if normals.len() != num_vertices {
        return Err(anyhow!(
          "Number of normals provided ({}) did not match vertex count ({})",
          normals.len(),
          num_vertices
        ));
      };

      bytes_per_vertex += VertexFormat::Float32x3.size();
      vertex_layout_builder.normal(VertexFormat::Float32x3);
    }

    if let Some(uvs) = &self.uvs {
      if uvs.len() != num_vertices {
        return Err(anyhow!(
          "Number of uvs provided ({}) did not match vertex count ({})",
          uvs.len(),
          num_vertices
        ));
      };

      bytes_per_vertex += VertexFormat::Float32x2.size();
      vertex_layout_builder.uv(VertexFormat::Float32x2);
    }

    let vertex_layout = vertex_layout_builder
      .into_vertex_layout()
      .expect("Constructed vertex layout should be valid");
    let mut vertex_data = Vec::<u8>::with_capacity(num_vertices * bytes_per_vertex as usize);

    for i in 0..num_vertices {
      Self::write_vec3(&mut vertex_data, &positions[i]);

      if let Some(normals) = &self.normals {
        Self::write_vec3(&mut vertex_data, &normals[i]);
      }

      if let Some(uvs) = &self.uvs {
        Self::write_vec2(&mut vertex_data, &uvs[i]);
      }
    }

    Ok(MeshData {
      vertex_data,
      vertex_layout,
      num_vertices: self
        .indices
        .as_ref()
        .map(|indices| indices.num_indices())
        .unwrap_or(num_vertices) as u32,
      index_data: self.indices,
    })
  }
}

#[cfg(test)]
mod tests {
  use crate::rendering::meshes::vertex::AttributeSemantic;

  use super::*;

  #[test]
  fn minimal_mesh() {
    let mesh = MeshBuilder::new()
      .positions(Vec::new())
      .build()
      .expect("Empty mesh should be valid");

    let mut vertex_layout_builder = VertexLayoutBuilder::new();
    vertex_layout_builder.add_attribute(wgpu::VertexFormat::Float32x3, AttributeSemantic::Position);

    assert_eq!(
      mesh,
      MeshData {
        vertex_data: Vec::new(),
        vertex_layout: vertex_layout_builder
          .into_vertex_layout()
          .expect("Vertex layout should be valid"),
        index_data: None,
        num_vertices: 0
      }
    );
  }

  #[test]
  fn empty_mesh() {
    let mesh = MeshBuilder::new().build();

    assert!(mesh.is_err());
  }
}
