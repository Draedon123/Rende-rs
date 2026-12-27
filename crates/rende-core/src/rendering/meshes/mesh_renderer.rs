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
  pub winding_direction: WindingDirection,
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
      winding_direction: WindingDirection::Ccw,
    }
  }

  pub fn with_winding_direction(mut self, direction: WindingDirection) -> Self {
    self.winding_direction = direction;

    self
  }

  pub fn model_matrix(&self) -> Mat4 {
    self.transform.model_matrix()
  }

  pub fn normal_matrix(&self) -> Mat3 {
    self.transform.normal_matrix()
  }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum WindingDirection {
  Cw,
  Ccw,
}

impl From<WindingDirection> for wgpu::FrontFace {
  fn from(value: WindingDirection) -> Self {
    match value {
      WindingDirection::Ccw => wgpu::FrontFace::Ccw,
      WindingDirection::Cw => wgpu::FrontFace::Cw,
    }
  }
}
