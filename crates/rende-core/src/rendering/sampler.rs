use anyhow::{Context, anyhow};

#[derive(Default)]
pub struct TextureSamplerBuilder<'a> {
  pub(crate) descriptor: wgpu::SamplerDescriptor<'a>,
}

impl<'a> TextureSamplerBuilder<'a> {
  pub fn new() -> Self {
    Self {
      descriptor: wgpu::SamplerDescriptor::default(),
    }
  }

  pub fn label(mut self, label: &'a str) -> Self {
    self.descriptor.label = Some(label);

    self
  }

  pub fn address_mode_u(mut self, address_mode: wgpu::AddressMode) -> Self {
    self.descriptor.address_mode_u = address_mode;

    self
  }

  pub fn address_mode_v(mut self, address_mode: wgpu::AddressMode) -> Self {
    self.descriptor.address_mode_v = address_mode;

    self
  }

  pub fn address_mode_w(mut self, address_mode: wgpu::AddressMode) -> Self {
    self.descriptor.address_mode_w = address_mode;

    self
  }

  pub fn mag_filter(mut self, filter: wgpu::FilterMode) -> Self {
    self.descriptor.mag_filter = filter;

    self
  }

  pub fn min_filter(mut self, filter: wgpu::FilterMode) -> Self {
    self.descriptor.min_filter = filter;

    self
  }

  pub fn mipmap_filter(mut self, filter: wgpu::MipmapFilterMode) -> Self {
    self.descriptor.mipmap_filter = filter;

    self
  }

  pub fn lod_min_clamp(mut self, clamp: f32) -> Self {
    self.descriptor.lod_min_clamp = clamp;

    self
  }

  pub fn lod_max_clamp(mut self, clamp: f32) -> Self {
    self.descriptor.lod_max_clamp = clamp;

    self
  }

  pub fn compare(mut self, compare: wgpu::CompareFunction) -> Self {
    self.descriptor.compare = Some(compare);

    self
  }

  pub fn anisotropy_clamp(mut self, clamp: u16) -> Self {
    self.descriptor.anisotropy_clamp = clamp;

    self
  }

  pub fn border_colour(mut self, colour: wgpu::SamplerBorderColor) -> Self {
    self.descriptor.border_color = Some(colour);

    self
  }

  pub fn build(self, device: &wgpu::Device) -> anyhow::Result<wgpu::Sampler> {
    Self::validate_descriptor(&self.descriptor).with_context(|| {
      format!(
        "TextureSamplerBuilder::build validation failed for Texture with label: {:?}",
        self.descriptor.label
      )
    })?;

    Ok(device.create_sampler(&self.descriptor))
  }

  pub fn validate_descriptor(descriptor: &wgpu::SamplerDescriptor) -> anyhow::Result<()> {
    if descriptor.anisotropy_clamp == 0 {
      return Err(anyhow!("Anisotropy clamp must be at least 1"));
    }

    if descriptor.anisotropy_clamp > 1
      && (descriptor.mag_filter != wgpu::FilterMode::Linear
        || descriptor.min_filter != wgpu::FilterMode::Linear
        || descriptor.mipmap_filter != wgpu::MipmapFilterMode::Linear)
    {
      return Err(anyhow!(
        "An anisotropy clamp greater than 1 requires all filter modes to be Linear"
      ));
    }

    Ok(())
  }
}
