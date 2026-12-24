use glam::{Vec2, Vec3, Vec3Swizzles};

use crate::rendering::meshes::{MeshBuilder, MeshData};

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

  pub fn vertex_positions(&self) -> Vec<Vec3> {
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

  pub fn vertex_uvs(&self) -> Vec<Vec2> {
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

  pub fn vertex_normals(&self) -> Vec<Vec3> {
    std::iter::repeat_n(self.normal, self.num_vertices()).collect()
  }

  pub fn num_vertices(&self) -> usize {
    (6 * self.resolution_u * self.resolution_v) as usize
  }

  pub fn into_builder(self) -> PlaneBuilder {
    PlaneBuilder::new(self)
  }
}

pub struct PlaneBuilder {
  plane: Plane,
  mesh_builder: MeshBuilder,
}

impl PlaneBuilder {
  pub fn new(plane: Plane) -> Self {
    Self {
      plane,
      mesh_builder: MeshBuilder::new(),
    }
  }

  pub fn with_positions(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.positions(self.plane.vertex_positions());

    self
  }

  pub fn with_normals(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.normals(self.plane.vertex_normals());

    self
  }

  pub fn with_uvs(mut self) -> Self {
    self.mesh_builder = self.mesh_builder.uvs(self.plane.vertex_uvs());

    self
  }

  pub fn build(self) -> MeshData {
    self
      .mesh_builder
      .build()
      .expect("Build plane should be valid")
  }
}
