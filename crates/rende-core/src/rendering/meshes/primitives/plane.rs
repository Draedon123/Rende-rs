use glam::{Vec2, Vec3, Vec3Swizzles};

use crate::rendering::meshes::{MeshBuilder, MeshData, mesh::IndexData};

pub struct Plane {
  width: f32,
  height: f32,
  resolution_u: u32,
  resolution_v: u32,
  normal: Vec3,
  offset: f32,
}

impl Plane {
  pub fn new(
    width: f32,
    height: f32,
    resolution_u: u32,
    resolution_v: u32,
    normal: Vec3,
    offset: f32,
  ) -> Self {
    debug_assert!(
      normal.is_normalized(),
      "Plane::new: normal vector must be normalised"
    );

    Self {
      width,
      height,
      resolution_u,
      resolution_v,
      normal,
      offset,
    }
  }

  fn du_and_dv_and_corner(&self) -> (Vec3, Vec3, Vec3) {
    // `u` and `v` span the sides of the plane
    let u = self.normal.yzx() * self.width;
    let v = self.normal.cross(u).normalize() * self.height;

    let corner = self.offset * self.normal - 0.5 * (u + v);

    let du = u / self.resolution_u as f32;
    let dv = v / self.resolution_v as f32;

    (du, dv, corner)
  }

  pub fn vertex_positions(&self, indexed: bool) -> Vec<Vec3> {
    if indexed {
      self.vertex_positions_indexed()
    } else {
      self.vertex_positions_unindexed()
    }
  }

  fn vertex_positions_unindexed(&self) -> Vec<Vec3> {
    let (du, dv, corner) = self.du_and_dv_and_corner();

    let mut positions =
      Vec::<Vec3>::with_capacity(((self.resolution_u + 1) * (self.resolution_v + 1)) as usize);

    for u in 1..=self.resolution_u {
      let u = u as f32;

      for v in 1..=self.resolution_v {
        let v = v as f32;

        let offset_top_right = du * u + dv * v;
        let top_right = corner + offset_top_right;

        let offset_bottom_right = du * u + dv * (v - 1.0);
        let bottom_right = corner + offset_bottom_right;

        let offset_bottom_left = du * (u - 1.0) + dv * (v - 1.0);
        let bottom_left = corner + offset_bottom_left;

        let offset_top_left = du * (u - 1.0) + dv * v;
        let top_left = corner + offset_top_left;

        positions.push(top_right);
        positions.push(bottom_right);
        positions.push(bottom_left);
        positions.push(top_left);
        positions.push(top_right);
        positions.push(bottom_left);
      }
    }

    positions
  }

  fn vertex_positions_indexed(&self) -> Vec<Vec3> {
    let (du, dv, corner) = self.du_and_dv_and_corner();

    let mut positions =
      Vec::<Vec3>::with_capacity(((self.resolution_u + 1) * (self.resolution_v + 1)) as usize);

    for u in 0..=self.resolution_u {
      let u = u as f32;

      for v in 0..=self.resolution_v {
        let v = v as f32;

        let offset = du * u + dv * v;
        let position = corner + offset;

        positions.push(position);
      }
    }

    positions
  }

  pub fn vertex_uvs(&self, indexed: bool) -> Vec<Vec2> {
    if indexed {
      self.vertex_uvs_indexed()
    } else {
      self.vertex_uvs_unindexed()
    }
  }

  fn vertex_uvs_unindexed(&self) -> Vec<Vec2> {
    let mut uvs =
      Vec::<Vec2>::with_capacity(((self.resolution_u + 1) * (self.resolution_v + 1)) as usize);

    let resolution_u_f32 = self.resolution_u as f32;
    let resolution_v_f32 = self.resolution_v as f32;
    for u in 1..=self.resolution_u {
      let u = u as f32;

      for v in 1..=self.resolution_v {
        let v = v as f32;

        let top_right = Vec2::new(u / resolution_u_f32, v / resolution_v_f32);
        let bottom_right = Vec2::new(u / resolution_u_f32, (v - 1.0) / resolution_v_f32);
        let bottom_left = Vec2::new((u - 1.0) / resolution_u_f32, (v - 1.0) / resolution_v_f32);
        let top_left = Vec2::new((u - 1.0) / resolution_u_f32, v / resolution_v_f32);

        uvs.push(top_right);
        uvs.push(bottom_right);
        uvs.push(bottom_left);
        uvs.push(top_left);
        uvs.push(top_right);
        uvs.push(bottom_left);
      }
    }

    uvs
  }

  fn vertex_uvs_indexed(&self) -> Vec<Vec2> {
    let mut uvs =
      Vec::<Vec2>::with_capacity(((self.resolution_u + 1) * (self.resolution_v + 1)) as usize);

    let resolution_u_f32 = self.resolution_u as f32;
    let resolution_v_f32 = self.resolution_v as f32;
    for u in 0..=self.resolution_u {
      let u = u as f32;

      for v in 0..=self.resolution_v {
        let v = v as f32;

        let uv = Vec2::new(u / resolution_u_f32, v / resolution_v_f32);
        uvs.push(uv);
      }
    }

    uvs
  }

  pub fn vertex_normals(&self, indexed: bool) -> Vec<Vec3> {
    if indexed {
      self.vertex_normals_indexed()
    } else {
      self.vertex_normals_unindexed()
    }
  }

  fn vertex_normals_unindexed(&self) -> Vec<Vec3> {
    std::iter::repeat_n(self.normal, self.num_vertices_unindexed()).collect()
  }

  fn vertex_normals_indexed(&self) -> Vec<Vec3> {
    std::iter::repeat_n(self.normal, self.num_vertices_indexed()).collect()
  }

  pub fn indices(&self, index_offset: u32) -> IndexData {
    let num_indices = self.num_indices();

    if num_indices <= u16::MAX as usize {
      let mut indices = Vec::<u16>::with_capacity(self.num_indices());
      self.append_indices_u16(&mut indices, index_offset as u16);

      IndexData::U16(indices)
    } else {
      let mut indices = Vec::<u32>::with_capacity(self.num_indices());
      self.append_indices_u32(&mut indices, index_offset);

      IndexData::U32(indices)
    }
  }

  // TODO: macro
  fn append_indices_u16(&self, indices: &mut Vec<u16>, offset: u16) {
    let resolution_u = self.resolution_u as u16;

    for u in 0..resolution_u {
      for v in 0..self.resolution_v as u16 {
        let current_index = offset + u + v * (resolution_u + 1);

        indices.push(current_index + resolution_u + 2);
        indices.push(current_index);
        indices.push(current_index + 1);
        indices.push(current_index + resolution_u + 1);
        indices.push(current_index);
        indices.push(current_index + resolution_u + 2);
      }
    }
  }

  fn append_indices_u32(&self, indices: &mut Vec<u32>, offset: u32) {
    let resolution_u = self.resolution_u;

    for u in 0..resolution_u {
      for v in 0..self.resolution_v {
        let current_index = offset + u + v * (resolution_u + 1);

        indices.push(current_index + resolution_u + 2);
        indices.push(current_index);
        indices.push(current_index + 1);
        indices.push(current_index + resolution_u + 1);
        indices.push(current_index);
        indices.push(current_index + resolution_u + 2);
      }
    }
  }

  pub fn num_vertices(&self, indexed: bool) -> usize {
    if indexed {
      self.num_vertices_indexed()
    } else {
      self.num_vertices_unindexed()
    }
  }

  fn num_vertices_unindexed(&self) -> usize {
    (6 * self.resolution_u * self.resolution_v) as usize
  }

  fn num_vertices_indexed(&self) -> usize {
    ((self.resolution_u + 1) * (self.resolution_v + 1)) as usize
  }

  pub fn num_indices(&self) -> usize {
    self.num_vertices_unindexed()
  }

  pub fn into_builder(self) -> PlaneBuilder {
    PlaneBuilder::new(self)
  }
}

pub struct PlaneBuilder {
  plane: Plane,

  positions: bool,
  uvs: bool,
  normals: bool,

  indexed: bool,
}

impl PlaneBuilder {
  pub fn new(plane: Plane) -> Self {
    Self {
      plane,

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
      mesh_builder = mesh_builder.positions(self.plane.vertex_positions(self.indexed));
    }

    if self.uvs {
      mesh_builder = mesh_builder.uvs(self.plane.vertex_uvs(self.indexed));
    }

    if self.normals {
      mesh_builder = mesh_builder.normals(self.plane.vertex_normals(self.indexed));
    }

    if self.indexed {
      mesh_builder = mesh_builder.indices(self.plane.indices(0));
    }

    mesh_builder.build().expect("Built plane should be valid")
  }
}
