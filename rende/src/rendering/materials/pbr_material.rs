use crate::{
  asset_manager::{AssetHandle, TextureHandle},
  render_pipeline_manager::{BindGroupLayoutId, ShaderId},
  rendering::{Shader, materials::Material},
};

#[derive(Clone, Copy, Debug)]
pub struct PbrMaterial {
  pub diffuse: AssetHandle<TextureHandle>,
}

impl Material for PbrMaterial {
  fn shader(&self) -> Shader<'_> {
    Shader::new(
      Some("PBR Material Shader"),
      include_str!("shaders/pbr_material.wgsl"),
    )
  }

  fn shader_id(&self) -> ShaderId {
    ShaderId("Rende_PBR_Material")
  }

  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor<'_> {
    wgpu::BindGroupLayoutDescriptor {
      label: Some("PBR Material Bind Group Layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: true,
            min_binding_size: None,
          },
          count: None,
        },
      ],
    }
  }

  fn bind_group_id(&self) -> BindGroupLayoutId {
    BindGroupLayoutId("Rende_PBR_Material")
  }
}
