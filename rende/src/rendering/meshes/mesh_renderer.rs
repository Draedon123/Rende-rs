use glam::{Mat3, Mat4};

use crate::{
  asset_manager::{AssetHandle, MeshHandle},
  ecs::Component,
  rendering::materials::Material,
  transforms::Transform,
};

pub struct MeshRenderer {
  pub mesh_handle: AssetHandle<MeshHandle>,
  pub material: Box<dyn Material>,
  pub transform: Transform,
}

impl MeshRenderer {
  pub fn new(
    mesh_handle: AssetHandle<MeshHandle>,
    material: Box<dyn Material>,
    transform: Transform,
  ) -> Self {
    Self {
      mesh_handle,
      material,
      transform,
    }
  }

  pub fn new_n(
    mesh_handle: AssetHandle<MeshHandle>,
    materials: impl Iterator<Item = Box<dyn Material>>,
    transforms: impl Iterator<Item = Transform>,
  ) -> Vec<Self> {
    transforms
      .zip(materials)
      .map(|(transform, material)| Self::new(mesh_handle, material, transform))
      .collect()
  }

  pub fn model_matrix(&self) -> Mat4 {
    self.transform.model_matrix()
  }

  pub fn normal_matrix(&self) -> Mat3 {
    self.transform.normal_matrix()
  }
}

impl Component for MeshRenderer {}
