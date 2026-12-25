use crate::{
  managers::{AssetHandle, AssetManagerSingle, SamplerHandle},
  rendering::sampler::TextureSamplerBuilder,
};

#[derive(Default)]
pub struct SamplerManager {
  samplers: naga::FastHashMap<SamplerDescriptorNoLabel, wgpu::Sampler>,
  descriptors: AssetManagerSingle<SamplerHandle, SamplerDescriptorNoLabel>,
  sampler_handles: naga::FastHashMap<SamplerDescriptorNoLabel, AssetHandle<SamplerHandle>>,
}

impl SamplerManager {
  pub fn new() -> Self {
    Self {
      samplers: naga::FastHashMap::default(),
      descriptors: AssetManagerSingle::new(),
      sampler_handles: naga::FastHashMap::default(),
    }
  }

  pub fn get_sampler_with_handle(
    &self,
    handle: &AssetHandle<SamplerHandle>,
  ) -> Option<&wgpu::Sampler> {
    let descriptor = self.get_descriptor_with_handle(handle)?;

    self.get_sampler_with_descriptor(descriptor)
  }

  pub fn get_sampler_with_descriptor(
    &self,
    descriptor: &SamplerDescriptorNoLabel,
  ) -> Option<&wgpu::Sampler> {
    self.samplers.get(descriptor)
  }

  pub fn get_handle_with_descriptor(
    &self,
    descriptor: &SamplerDescriptorNoLabel,
  ) -> Option<&AssetHandle<SamplerHandle>> {
    self.sampler_handles.get(descriptor)
  }

  pub fn get_descriptor_with_handle(
    &self,
    handle: &AssetHandle<SamplerHandle>,
  ) -> Option<&SamplerDescriptorNoLabel> {
    self.descriptors.get(handle)
  }

  pub fn get_or_create_sampler_with_descriptor(
    &mut self,
    label: Option<&str>,
    device: &wgpu::Device,
    descriptor: SamplerDescriptorNoLabel,
  ) -> anyhow::Result<(&wgpu::Sampler, AssetHandle<SamplerHandle>)> {
    if self.samplers.contains_key(&descriptor) {
      let sampler = self.samplers.get(&descriptor).unwrap();
      let handle = self.sampler_handles.get(&descriptor).cloned().unwrap();

      return Ok((sampler, handle));
    };

    let sampler = Self::create(label, device, descriptor)?;
    let handle = self.descriptors.add(descriptor);

    self.samplers.insert(descriptor, sampler);
    self.sampler_handles.insert(descriptor, handle);

    let sampler = self.samplers.get(&descriptor).unwrap();

    Ok((sampler, handle))
  }

  fn create(
    label: Option<&str>,
    device: &wgpu::Device,
    descriptor: SamplerDescriptorNoLabel,
  ) -> anyhow::Result<wgpu::Sampler> {
    let descriptor = descriptor.into_wgpu_descriptor(label);

    TextureSamplerBuilder::validate_descriptor(&descriptor)?;

    Ok(device.create_sampler(&descriptor))
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct SamplerDescriptorNoLabel {
  pub address_mode_u: wgpu::AddressMode,
  pub address_mode_v: wgpu::AddressMode,
  pub address_mode_w: wgpu::AddressMode,
  pub mag_filter: wgpu::FilterMode,
  pub min_filter: wgpu::FilterMode,
  pub mipmap_filter: wgpu::MipmapFilterMode,
  /// This is a f32 transmuted to u32, to allow for hashing
  pub lod_min_clamp: u32,
  /// This is a f32 transmuted to u32, to allow for hashing
  pub lod_max_clamp: u32,
  pub compare: Option<wgpu::CompareFunction>,
  pub anisotropy_clamp: u16,
  pub border_color: Option<wgpu::SamplerBorderColor>,
}

impl SamplerDescriptorNoLabel {
  pub fn into_wgpu_descriptor(self, label: Option<&'_ str>) -> wgpu::SamplerDescriptor<'_> {
    let lod_min_clamp = f32::from_bits(self.lod_min_clamp);
    let lod_max_clamp = f32::from_bits(self.lod_max_clamp);

    wgpu::SamplerDescriptor {
      label,
      address_mode_u: self.address_mode_u,
      address_mode_v: self.address_mode_v,
      address_mode_w: self.address_mode_w,
      mag_filter: self.mag_filter,
      min_filter: self.min_filter,
      mipmap_filter: self.mipmap_filter,
      lod_min_clamp,
      lod_max_clamp,
      compare: self.compare,
      anisotropy_clamp: self.anisotropy_clamp,
      border_color: self.border_color,
    }
  }
}

impl<'a> From<TextureSamplerBuilder<'a>> for SamplerDescriptorNoLabel {
  fn from(value: TextureSamplerBuilder<'a>) -> Self {
    let lod_min_clamp = value.descriptor.lod_min_clamp.to_bits();
    let lod_max_clamp = value.descriptor.lod_max_clamp.to_bits();

    SamplerDescriptorNoLabel {
      address_mode_u: value.descriptor.address_mode_u,
      address_mode_v: value.descriptor.address_mode_v,
      address_mode_w: value.descriptor.address_mode_w,
      mag_filter: value.descriptor.mag_filter,
      min_filter: value.descriptor.min_filter,
      mipmap_filter: value.descriptor.mipmap_filter,
      lod_min_clamp,
      lod_max_clamp,
      compare: value.descriptor.compare,
      anisotropy_clamp: value.descriptor.anisotropy_clamp,
      border_color: value.descriptor.border_color,
    }
  }
}
