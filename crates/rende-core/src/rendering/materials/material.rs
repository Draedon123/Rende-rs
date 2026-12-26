use std::fmt::Debug;

use crate::{
  managers::{
    Asset, AssetManager,
    render_pipeline::{BindGroupLayoutId, ShaderId},
  },
  rendering::{Texture, materials::shaders::Shader},
};

use crate::managers::AssetHandle;

pub trait Material: 'static + Debug {
  fn shader(&self) -> Shader<'_>;
  fn shader_id(&self) -> ShaderId;
  fn bind_group(
    &self,
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    asset_manager: &AssetManager,
  ) -> Option<wgpu::BindGroup>;
  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor<'_>;
  fn bind_group_id(&self) -> BindGroupLayoutId;
  fn textures_used(&self) -> Vec<AssetHandle<Asset<Texture>>>;
  fn samplers_used(&self) -> Vec<AssetHandle<wgpu::Sampler>>;
}
