use std::marker::PhantomData;

use wgpu::naga::FastHashMap;

use crate::rendering::meshes::Mesh;

#[derive(Default)]
pub struct AssetManager {
  meshes: FastHashMap<AssetHandle<MeshHandle>, Mesh>,

  next_mesh_id: usize,
}

impl AssetManager {
  pub fn new() -> Self {
    Self {
      meshes: FastHashMap::default(),
      next_mesh_id: 0,
    }
  }

  pub fn add_mesh(&mut self, mesh: Mesh) -> AssetHandle<MeshHandle> {
    let mesh_id = self.next_mesh_id;
    self.next_mesh_id += 1;

    let handle = AssetHandle::<MeshHandle>::new(mesh_id);
    self.meshes.insert(handle, mesh);

    handle
  }

  pub fn get_mesh(&self, handle: &AssetHandle<MeshHandle>) -> Option<&Mesh> {
    self.meshes.get(handle)
  }

  pub fn get_mesh_mut(&mut self, handle: &AssetHandle<MeshHandle>) -> Option<&mut Mesh> {
    self.meshes.get_mut(handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<MeshHandle>) {
    self.meshes.remove(handle);
  }

  pub fn all_meshes(&self) -> impl Iterator<Item = &Mesh> {
    self.meshes.values()
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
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

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct MeshHandle;
