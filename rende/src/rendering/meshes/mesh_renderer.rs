use glam::Mat4;

use crate::{
  asset_manager::{AssetHandle, MeshHandle},
  ecs::Component,
  transforms::Transform,
};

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

  pub fn model_matrix(&self) -> Mat4 {
    self.transform.model_matrix()
  }
}

impl Component for MeshRenderer {}
