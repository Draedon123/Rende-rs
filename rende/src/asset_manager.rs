use std::marker::PhantomData;

use wgpu::naga::FastHashMap;

use crate::{
  BufferAllocator,
  rendering::meshes::{GpuMesh, MeshData},
};

#[derive(Default)]
pub struct AssetManager {
  meshes: FastHashMap<AssetHandle<MeshHandle>, GpuMesh>,

  next_mesh_id: usize,
}

impl AssetManager {
  pub fn new() -> Self {
    Self {
      meshes: FastHashMap::default(),
      next_mesh_id: 0,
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

  pub fn get_mesh(&self, handle: &AssetHandle<MeshHandle>) -> Option<&GpuMesh> {
    self.meshes.get(handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<MeshHandle>) {
    self.meshes.remove(handle);
  }

  pub fn all_meshes(&self) -> impl Iterator<Item = &GpuMesh> {
    self.meshes.values()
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
