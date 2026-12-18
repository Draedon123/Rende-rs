use crate::{
  asset_manager::{AssetHandle, AssetManager, SamplerHandle, TextureHandle},
  render_pipeline_manager::{BindGroupLayoutId, ShaderId},
  rendering::{Shader, materials::Material},
};

#[derive(Clone, Copy, Debug)]
pub struct PbrMaterial {
  pub diffuse_texture: AssetHandle<TextureHandle>,
  pub diffuse_sampler: AssetHandle<SamplerHandle>,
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

  fn bind_group(
    &self,
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
    asset_manager: &AssetManager,
  ) -> wgpu::BindGroup {
    let texture = asset_manager.get_texture(&self.diffuse_texture).unwrap();
    let sampler = asset_manager.get_sampler(&self.diffuse_sampler).unwrap();

    let texture_view = texture
      .raw
      .create_view(&wgpu::TextureViewDescriptor::default());

    device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("PBR Material Bind Group"),
      layout: bind_group_layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(&texture_view),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Sampler(sampler),
        },
      ],
    })
  }

  fn bind_group_layout_descriptor(&self) -> wgpu::BindGroupLayoutDescriptor<'_> {
    wgpu::BindGroupLayoutDescriptor {
      label: Some("PBR Material Bind Group Layout"),
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::FRAGMENT,
          ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
          count: None,
        },
      ],
    }
  }

  fn bind_group_id(&self) -> BindGroupLayoutId {
    BindGroupLayoutId("Rende_PBR_Material")
  }
}
