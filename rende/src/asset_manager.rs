use std::{hash::Hash, marker::PhantomData};

use crate::{
  BufferAllocator,
  rendering::{
    Texture,
    materials::Material,
    meshes::{GpuMesh, MeshData},
  },
};

pub struct AssetManager {
  meshes: AssetManagerSingle<MeshHandle, GpuMesh>,
  textures: AssetManagerSingle<TextureHandle, Texture>,
  materials: AssetManagerSingle<MaterialHandle, Box<dyn Material>>,
  samplers: AssetManagerSingle<SamplerHandle, wgpu::Sampler>,
}

impl AssetManager {
  pub fn new() -> Self {
    Self {
      meshes: AssetManagerSingle::new(),
      textures: AssetManagerSingle::new(),
      materials: AssetManagerSingle::new(),
      samplers: AssetManagerSingle::new(),
    }
  }

  pub fn add_mesh(
    &mut self,
    mesh: MeshData,
    device: &wgpu::Device,
    buffer_allocator: &mut BufferAllocator,
  ) -> AssetHandle<MeshHandle> {
    let gpu_mesh = GpuMesh::new(mesh, device, buffer_allocator);
    self.meshes.add(gpu_mesh)
  }

  pub fn add_texture(&mut self, texture: Texture) -> AssetHandle<TextureHandle> {
    self.textures.add(texture)
  }

  pub fn add_material<M: Material>(&mut self, material: M) -> AssetHandle<MaterialHandle> {
    self.materials.add(Box::new(material))
  }

  pub fn add_sampler(&mut self, sampler: wgpu::Sampler) -> AssetHandle<SamplerHandle> {
    self.samplers.add(sampler)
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

  pub fn get_sampler(&self, handle: &AssetHandle<SamplerHandle>) -> Option<&wgpu::Sampler> {
    self.samplers.get(handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<MeshHandle>) {
    self.meshes.remove(handle);
  }

  // TODO: some check/warning about materials using destroyed/missing textures
  pub fn destroy_texture(&mut self, handle: &AssetHandle<TextureHandle>) {
    self.textures.remove(handle);
  }

  pub fn destroy_sampler(&mut self, handle: &AssetHandle<SamplerHandle>) {
    self.samplers.remove(handle);
  }
}

impl Default for AssetManager {
  fn default() -> Self {
    Self::new()
  }
}

#[derive(Default)]
struct AssetManagerSingle<K, V> {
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

  pub fn remove(&mut self, handle: &AssetHandle<K>) {
    self.items.remove(handle);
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
