use crate::{
  render_pipeline_manager::{BindGroupLayoutId, ShaderId},
  rendering::Shader,
};

pub trait Material {
  fn shader(&self) -> Shader<'_>;
  fn shader_id(&self) -> ShaderId;
  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor<'_>;
  fn bind_group_id(&self) -> BindGroupLayoutId;
}
