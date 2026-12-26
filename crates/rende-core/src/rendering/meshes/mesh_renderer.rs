use glam::{Mat3, Mat4};
use rende_ecs::Component;
use rende_macros::Component;
use rende_maths::Transform;

use crate::{
  managers::AssetHandle,
  rendering::{materials::Material, meshes::GpuMesh},
};

#[derive(Component)]
pub struct MeshRenderer {
  pub label: Option<String>,
  pub mesh_handle: AssetHandle<GpuMesh>,
  pub material: AssetHandle<dyn Material>,
  pub transform: Transform,
}

impl MeshRenderer {
  pub fn new(
    label: Option<String>,
    mesh_handle: AssetHandle<GpuMesh>,
    material: AssetHandle<dyn Material>,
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
