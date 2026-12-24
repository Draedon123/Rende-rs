use crate::{
  asset_manager::AssetManager,
  render_pipeline_manager::{BindGroupLayoutId, ShaderId},
  rendering::materials::shaders::Shader,
};

#[cfg(debug_assertions)]
use crate::asset_manager::{AssetHandle, TextureHandle};

pub trait Material: 'static {
  fn shader(&self) -> Shader<'_>;
  fn shader_id(&self) -> ShaderId;
  fn bind_group(
    &self,
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    asset_manager: &AssetManager,
  ) -> wgpu::BindGroup;
  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor<'_>;
  fn bind_group_id(&self) -> BindGroupLayoutId;
  /// Used only for warnings in debug builds
  #[cfg(debug_assertions)]
  fn textures_used(&self) -> Vec<AssetHandle<TextureHandle>> {
    Vec::new()
  }
}
