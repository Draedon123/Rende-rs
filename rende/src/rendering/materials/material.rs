use crate::rendering::Shader;

pub trait Material {
  fn shader(&self) -> Shader;
  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor;
}
