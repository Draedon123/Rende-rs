use glam::{Mat3, Mat4};
use rende_macros::Component;

use crate::{
  asset_manager::{AssetHandle, MaterialHandle, MeshHandle},
  ecs::Component,
  transforms::Transform,
};

#[derive(Component)]
pub struct MeshRenderer {
  pub mesh_handle: AssetHandle<MeshHandle>,
  pub material: AssetHandle<MaterialHandle>,
  pub transform: Transform,
}

impl MeshRenderer {
  pub fn new(
    mesh_handle: AssetHandle<MeshHandle>,
    material: AssetHandle<MaterialHandle>,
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
    materials: impl Iterator<Item = AssetHandle<MaterialHandle>>,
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
