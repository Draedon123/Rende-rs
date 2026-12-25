use anyhow::anyhow;

use crate::{
  managers::render_pipeline::{BindGroupLayoutId, ShaderId},
  managers::{AssetHandle, AssetManager, SamplerHandle, TextureHandle},
  rendering::materials::{Material, shaders::Shader},
};

#[derive(Clone, Copy, Debug)]
pub struct PbrMaterial {
  pub diffuse_texture: AssetHandle<TextureHandle>,
  pub diffuse_sampler: Option<AssetHandle<SamplerHandle>>,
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
  ) -> Option<wgpu::BindGroup> {
    let diffuse_texture = asset_manager.get_texture(&self.diffuse_texture)?;

    let diffuse_sampler_handle = self
      .diffuse_sampler
      .unwrap_or_else(|| *asset_manager.default_sampler_handle());

    let diffuse_sampler = asset_manager
      .get_sampler_by_handle(&diffuse_sampler_handle)
      .unwrap();

    let texture_view = diffuse_texture
      .raw
      .create_view(&wgpu::TextureViewDescriptor::default());

    Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
      label: Some("PBR Material Bind Group"),
      layout: bind_group_layout,
      entries: &[
        wgpu::BindGroupEntry {
          binding: 0,
          resource: wgpu::BindingResource::TextureView(&texture_view),
        },
        wgpu::BindGroupEntry {
          binding: 1,
          resource: wgpu::BindingResource::Sampler(diffuse_sampler),
        },
      ],
    }))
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

  fn textures_used(&self) -> Vec<AssetHandle<TextureHandle>> {
    vec![self.diffuse_texture]
  }

  fn samplers_used(&self) -> Vec<AssetHandle<SamplerHandle>> {
    match self.diffuse_sampler {
      Some(sampler) => vec![sampler],
      None => Vec::new(),
    }
  }
}

impl PbrMaterial {
  pub fn builder() -> PbrMaterialBuilder {
    PbrMaterialBuilder::new()
  }
}

pub struct PbrMaterialBuilder {
  diffuse_texture: Option<AssetHandle<TextureHandle>>,
  diffuse_sampler: Option<AssetHandle<SamplerHandle>>,
}

impl PbrMaterialBuilder {
  pub fn new() -> Self {
    Self {
      diffuse_texture: None,
      diffuse_sampler: None,
    }
  }

  pub fn diffuse_texture(mut self, texture: AssetHandle<TextureHandle>) -> Self {
    self.diffuse_texture = Some(texture);

    self
  }

  pub fn diffuse_sampler(mut self, sampler: AssetHandle<SamplerHandle>) -> Self {
    self.diffuse_sampler = Some(sampler);

    self
  }

  pub fn build(self) -> anyhow::Result<PbrMaterial> {
    // TODO: default (black?) texture
    let diffuse_texture = self.diffuse_texture.ok_or(anyhow!(
      "PbrMaterialBuilder::build: missing diffuse texture"
    ))?;

    let diffuse_sampler = self.diffuse_sampler;

    Ok(PbrMaterial {
      diffuse_texture,
      diffuse_sampler,
    })
  }
}

impl Default for PbrMaterialBuilder {
  fn default() -> Self {
    Self::new()
  }
}
