use glam::{Mat3, Mat4};

use crate::{
  asset_manager::{AssetHandle, MeshHandle},
  ecs::Component,
  transforms::Transform,
};

#[derive(Clone, Copy, Debug)]
pub struct MeshRenderer {
  pub mesh_handle: AssetHandle<MeshHandle>,
  pub transform: Transform,
}

impl MeshRenderer {
  pub fn new(mesh_handle: AssetHandle<MeshHandle>, transform: Transform) -> Self {
    Self {
      mesh_handle,
      transform,
    }
  }

  pub fn new_n(mesh_handle: AssetHandle<MeshHandle>, transforms: Vec<Transform>) -> Vec<Self> {
    transforms
      .into_iter()
      .map(|transform| Self::new(mesh_handle, transform))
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
