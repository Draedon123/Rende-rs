use std::{hash::Hash, marker::PhantomData};

use crate::{
  managers::{
    BufferAllocator,
    sampler::{SamplerDescriptorNoLabel, SamplerManager},
  },
  rendering::{
    Texture,
    materials::Material,
    meshes::{GpuMesh, MeshData},
    sampler::TextureSamplerBuilder,
  },
};

pub struct AssetManager {
  meshes: AssetManagerSingle<MeshHandle, GpuMesh>,
  textures: AssetManagerSingle<TextureHandle, Texture>,
  materials: AssetManagerSingle<MaterialHandle, Box<dyn Material>>,
  samplers: SamplerManager,
  default_sampler_descriptor: SamplerDescriptorNoLabel,
}

impl AssetManager {
  pub fn new(device: &wgpu::Device) -> Self {
    let mut samplers = SamplerManager::new();
    let default_sampler_descriptor = TextureSamplerBuilder::new().into();

    samplers
      .get_or_create_sampler_with_descriptor(Some("Default"), device, default_sampler_descriptor)
      .expect("Default sampler should be valid");

    Self {
      meshes: AssetManagerSingle::new(),
      textures: AssetManagerSingle::new(),
      materials: AssetManagerSingle::new(),
      samplers,
      default_sampler_descriptor,
    }
  }

  pub fn add_mesh(
    &mut self,
    label: Option<&str>,
    mesh: MeshData,
    device: &wgpu::Device,
    buffer_allocator: &mut BufferAllocator,
  ) -> AssetHandle<MeshHandle> {
    let gpu_mesh = GpuMesh::new(label, mesh, device, buffer_allocator);
    self.meshes.add(gpu_mesh)
  }

  pub fn add_texture(&mut self, texture: Texture) -> AssetHandle<TextureHandle> {
    self.textures.add(texture)
  }

  pub fn add_material<M: Material>(&mut self, material: M) -> AssetHandle<MaterialHandle> {
    self.materials.add(Box::new(material))
  }

  pub fn get_mesh(&self, handle: &AssetHandle<MeshHandle>) -> Option<&GpuMesh> {
    self.meshes.get(handle)
  }

  pub fn get_texture(&self, handle: &AssetHandle<TextureHandle>) -> Option<&Texture> {
    self.textures.get(handle)
  }

  pub fn get_material(&self, handle: &AssetHandle<MaterialHandle>) -> Option<&dyn Material> {
    self.materials.get(handle).map(|material| &**material)
  }

  pub fn get_sampler_by_handle(
    &self,
    handle: &AssetHandle<SamplerHandle>,
  ) -> Option<&wgpu::Sampler> {
    self.samplers.get_sampler_with_handle(handle)
  }

  pub fn default_sampler(&self) -> &wgpu::Sampler {
    self
      .get_sampler_by_descriptor(&self.default_sampler_descriptor)
      .unwrap()
  }

  pub fn default_sampler_handle(&self) -> &AssetHandle<SamplerHandle> {
    self
      .samplers
      .get_handle_with_descriptor(&self.default_sampler_descriptor)
      .unwrap()
  }

  pub fn get_sampler_by_descriptor(
    &self,
    descriptor: &SamplerDescriptorNoLabel,
  ) -> Option<&wgpu::Sampler> {
    self.samplers.get_sampler_with_descriptor(descriptor)
  }

  pub fn get_or_create_sampler_handle_by_descriptor(
    &mut self,
    label: Option<&str>,
    device: &wgpu::Device,
    descriptor: SamplerDescriptorNoLabel,
  ) -> anyhow::Result<AssetHandle<SamplerHandle>> {
    self
      .samplers
      .get_or_create_sampler_with_descriptor(label, device, descriptor)
      .map(|(_, handle)| handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<MeshHandle>) {
    self.meshes.remove(handle);
  }

  pub fn destroy_texture(&mut self, handle: &AssetHandle<TextureHandle>) {
    #[allow(unused_variables)]
    let texture = self.textures.remove(handle);

    #[cfg(debug_assertions)]
    if texture.is_some() {
      self
        .materials
        .iter()
        .for_each(|(material_handle, material)| {
          material.textures_used().iter().for_each(|texture_handle| {
            if texture_handle == handle {
              log::warn!(
                "Material \"{:?}\" had one of its textures, \"{:?}\", destroyed",
                material_handle,
                texture_handle
              );
            }
          });
        });
    }
  }
}

pub struct AssetManagerSingle<K, V> {
  items: naga::FastHashMap<AssetHandle<K>, V>,
  next_id: usize,
}

impl<K: Hash + Eq + Copy, V> AssetManagerSingle<K, V> {
  pub fn new() -> Self {
    Self {
      items: naga::FastHashMap::default(),
      next_id: 0,
    }
  }

  pub fn add(&mut self, item: V) -> AssetHandle<K> {
    let id = self.next_id;
    self.next_id += 1;

    let handle = AssetHandle::<K>::new(id);

    self.items.insert(handle, item);

    handle
  }

  pub fn get(&self, handle: &AssetHandle<K>) -> Option<&V> {
    self.items.get(handle)
  }

  pub fn remove(&mut self, handle: &AssetHandle<K>) -> Option<V> {
    self.items.remove(handle)
  }

  #[allow(dead_code)]
  pub fn iter(&self) -> hashbrown::hash_map::Iter<'_, AssetHandle<K>, V> {
    self.items.iter()
  }
}

impl<K: Hash + Eq + Copy, V> Default for AssetManagerSingle<K, V> {
  fn default() -> Self {
    Self::new()
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct AssetHandle<T> {
  id: usize,
  _marker: PhantomData<T>,
}

impl<T> AssetHandle<T> {
  fn new(id: usize) -> Self {
    Self {
      id,
      _marker: PhantomData,
    }
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct MeshHandle;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct TextureHandle;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct SamplerHandle;

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct MaterialHandle;
