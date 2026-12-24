use glam::{Mat3, Mat4};
use rende_ecs::Component;
use rende_macros::Component;
use rende_maths::Transform;

use crate::asset_manager::{AssetHandle, MaterialHandle, MeshHandle};

#[derive(Component)]
pub struct MeshRenderer {
  pub label: Option<String>,
  pub mesh_handle: AssetHandle<MeshHandle>,
  pub material: AssetHandle<MaterialHandle>,
  pub transform: Transform,
}

impl MeshRenderer {
  pub fn new(
    label: Option<String>,
    mesh_handle: AssetHandle<MeshHandle>,
    material: AssetHandle<MaterialHandle>,
    transform: Transform,
  ) -> Self {
    Self {
      label,
      mesh_handle,
      material,
      transform,
    }
  }

  pub fn model_matrix(&self) -> Mat4 {
    self.transform.model_matrix()
  }

  pub fn normal_matrix(&self) -> Mat3 {
    self.transform.normal_matrix()
  }
}
