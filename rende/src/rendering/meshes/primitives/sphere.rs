use std::{cell::OnceCell, f32};

use glam::{Vec2, Vec3};

use crate::rendering::meshes::{MeshBuilder, MeshData, mesh::IndexData, primitives::Cube};

pub struct Sphere {
  radius: f32,
  resolution: u32,
  normals_cache: OnceCell<Vec<Vec3>>,
}

impl Sphere {
  pub fn new(radius: f32, resolution: u32) -> Self {
    Self {
      radius,
      resolution,
      normals_cache: OnceCell::new(),
    }
  }

  fn cube(&self) -> Cube {
    Cube::new(self.radius * 2.0, self.resolution)
  }

  pub fn vertex_positions(&self, indexed: bool) -> Vec<Vec3> {
    self
      .vertex_normals(indexed)
      .into_iter()
      .map(|normal| normal * self.radius)
      .collect()
  }

  pub fn vertex_normals(&self, indexed: bool) -> Vec<Vec3> {
    self
      .normals_cache
      .get_or_init(|| self.calculate_vertex_normals(indexed))
      .clone()
  }

  fn calculate_vertex_normals(&self, indexed: bool) -> Vec<Vec3> {
    self
      .cube()
      .vertex_positions(indexed)
      .into_iter()
      .map(|position| {
        let p = position.normalize();

        // https://mathproofs.blogspot.com/2005/07/mapping-cube-to-sphere.html
        // uniformly distribute points across sphere's surface
        let x =
          p.x * (1.0 - 0.5 * p.y * p.y - 0.5 * p.z * p.z + (p.y * p.y * p.z * p.z) / 3.0).sqrt();
        let y =
          p.y * (1.0 - 0.5 * p.z * p.z - 0.5 * p.x * p.x + (p.z * p.z * p.x * p.x) / 3.0).sqrt();
        let z =
          p.z * (1.0 - 0.5 * p.x * p.x - 0.5 * p.y * p.y + (p.x * p.x * p.y * p.y) / 3.0).sqrt();

        Vec3::new(x, y, z).normalize()
      })
      .collect()
  }

  pub fn vertex_uvs_equirectangular(&self, indexed: bool) -> Vec<Vec2> {
    // https://comp.anu.edu.au/courses/comp4610/assets/notes/slides_week_7.pdf#page=14
    self
      .vertex_normals(indexed)
      .into_iter()
      .map(|normal| {
        let longitude = f32::atan2(normal.x, normal.z);
        let latitude = normal.y.asin();

        let u = (longitude + f32::consts::PI) / (f32::consts::TAU);
        let v = (latitude + f32::consts::FRAC_PI_2) / f32::consts::PI;

        Vec2::new(u, v)
      })
      .collect()
  }

  pub fn indices(&self) -> IndexData {
    self.cube().indices()
  }

  pub fn into_builder(self) -> SphereBuilder {
    SphereBuilder::new(self)
  }
}

pub struct SphereBuilder {
  sphere: Sphere,

  positions: bool,
  uvs: bool,
  normals: bool,

  indexed: bool,
}

impl SphereBuilder {
  pub fn new(sphere: Sphere) -> Self {
    Self {
      sphere,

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

  pub fn with_uvs_equirectangular(mut self) -> Self {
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
      mesh_builder = mesh_builder.positions(self.sphere.vertex_positions(self.indexed));
    }

    if self.uvs {
      mesh_builder = mesh_builder.uvs(self.sphere.vertex_uvs_equirectangular(self.indexed));
    }

    if self.normals {
      mesh_builder = mesh_builder.normals(self.sphere.vertex_normals(self.indexed));
    }

    if self.indexed {
      mesh_builder = mesh_builder.indices(self.sphere.indices());
    }

    mesh_builder.build().expect("Built plane should be valid")
  }
}
