use std::marker::PhantomData;

use crate::{
  BufferAllocator,
  rendering::{
    Texture,
    meshes::{GpuMesh, MeshData},
  },
};

#[derive(Default)]
pub struct AssetManager {
  meshes: naga::FastHashMap<AssetHandle<MeshHandle>, GpuMesh>,
  textures: naga::FastHashMap<AssetHandle<TextureHandle>, Texture>,

  next_mesh_id: usize,
  next_texture_id: usize,
}

impl AssetManager {
  pub fn new() -> Self {
    Self {
      meshes: naga::FastHashMap::default(),
      textures: naga::FastHashMap::default(),
      next_mesh_id: 0,
      next_texture_id: 0,
    }
  }

  pub fn add_mesh(
    &mut self,
    mesh: MeshData,
    device: &wgpu::Device,
    buffer_allocator: &mut BufferAllocator,
  ) -> AssetHandle<MeshHandle> {
    let mesh_id = self.next_mesh_id;
    self.next_mesh_id += 1;

    let gpu_mesh = GpuMesh::new(mesh, device, buffer_allocator);

    let handle = AssetHandle::<MeshHandle>::new(mesh_id);
    self.meshes.insert(handle, gpu_mesh);

    handle
  }

  pub fn add_texture(&mut self, texture: Texture) -> AssetHandle<TextureHandle> {
    let texture_id = self.next_texture_id;
    self.next_texture_id += 1;

    let handle = AssetHandle::<TextureHandle>::new(texture_id);
    self.textures.insert(handle, texture);

    handle
  }

  pub fn get_mesh(&self, handle: &AssetHandle<MeshHandle>) -> Option<&GpuMesh> {
    self.meshes.get(handle)
  }

  pub fn get_texture(&self, handle: &AssetHandle<TextureHandle>) -> Option<&Texture> {
    self.textures.get(handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<MeshHandle>) {
    self.meshes.remove(handle);
  }

  pub fn destroy_texture(&mut self, handle: &AssetHandle<TextureHandle>) {
    self.textures.remove(handle);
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
