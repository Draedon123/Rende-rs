use std::{fmt::Debug, hash::Hash, marker::PhantomData, sync::mpsc};

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Arc;

#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use crate::{
  managers::{
    BufferAllocator,
    sampler::{SamplerDescriptorNoLabel, SamplerManager},
  },
  rendering::{
    Texture, TextureBuilder,
    materials::Material,
    meshes::{GpuMesh, MeshData},
    sampler::TextureSamplerBuilder,
  },
};

use anyhow::anyhow;

pub struct AssetManager {
  meshes: AssetManagerSingle<GpuMesh, GpuMesh, MeshData>,
  textures: AssetManagerSingle<Texture>,
  materials: AssetManagerSingle<Box<dyn Material>, dyn Material>,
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
  ) -> AssetHandle<GpuMesh> {
    let gpu_mesh = GpuMesh::new(label, mesh, device, buffer_allocator);
    self.meshes.add_loaded(gpu_mesh)
  }

  #[cfg(target_arch = "wasm32")]
  pub fn load_mesh_with<F, Fut>(&mut self, load: F) -> AssetHandle<GpuMesh>
  where
    F: FnOnce() -> Fut + 'static,
    Fut: Future<Output = anyhow::Result<MeshData>> + 'static,
  {
    self.meshes.load_async(|| async move { load().await })
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub fn load_mesh_with<F, Fut>(&mut self, load: F) -> AssetHandle<GpuMesh>
  where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = anyhow::Result<MeshData>> + Send + 'static,
  {
    self.meshes.load_async(|| async move { load().await })
  }

  pub fn add_texture(&mut self, texture: Texture) -> AssetHandle<Texture> {
    self.textures.add_loaded(texture)
  }

  pub(crate) fn check_loaded_assets(
    &mut self,
    device: &wgpu::Device,
    buffer_allocator: &mut BufferAllocator,
  ) {
    for (handle, texture) in self.textures.get_loaded().collect::<Vec<_>>() {
      self.textures.set(handle, texture);
    }

    for (handle, mesh_data) in self.meshes.get_loaded().collect::<Vec<_>>() {
      match mesh_data {
        Asset::Loaded(data) => {
          let gpu_mesh = GpuMesh::new(None, data, device, buffer_allocator);
          self.meshes.set(handle, Asset::Loaded(gpu_mesh));
        }
        Asset::Failed(error) => {
          log::error!("Failed to load mesh: {error}");
        }
        Asset::Loading => {
          log::error!("Mesh should be loaded");
        }
      }
    }
  }

  pub fn load_texture_from_path(
    &mut self,
    path: String,
    #[cfg(target_arch = "wasm32")] device: Rc<wgpu::Device>,
    #[cfg(not(target_arch = "wasm32"))] device: Arc<wgpu::Device>,
  ) -> AssetHandle<Texture> {
    self
      .textures
      .load_async(|| async move { Self::load_texture_from_path_async(&path, device).await })
  }

  async fn load_texture_from_path_async(
    path: &str,
    #[cfg(target_arch = "wasm32")] device: Rc<wgpu::Device>,
    #[cfg(not(target_arch = "wasm32"))] device: Arc<wgpu::Device>,
  ) -> anyhow::Result<Texture> {
    let file_contents = rende_fs::read_async(path).await;

    match file_contents {
      Ok(data) => {
        let texture = TextureBuilder::from_image(&data).and_then(|builder| builder.build(device));

        match texture {
          Ok(texture) => Ok(texture),
          Err(error) => Err(anyhow!(error)),
        }
      }
      Err(error) => Err(anyhow!(error)),
    }
  }

  pub fn add_material<M: Material>(&mut self, material: M) -> AssetHandle<dyn Material> {
    self.materials.add_loaded(Box::new(material))
  }

  pub fn get_mesh(&self, handle: &AssetHandle<GpuMesh>) -> Option<&GpuMesh> {
    self.meshes.try_get(handle)
  }

  pub fn get_texture(&self, handle: &AssetHandle<Texture>) -> Option<&Texture> {
    self.textures.try_get(handle)
  }

  pub fn get_material(&self, handle: &AssetHandle<dyn Material>) -> Option<&dyn Material> {
    self.materials.try_get(handle).map(|material| &**material)
  }

  pub fn get_sampler_by_handle(
    &self,
    handle: &AssetHandle<wgpu::Sampler>,
  ) -> Option<&wgpu::Sampler> {
    self.samplers.get_sampler_with_handle(handle)
  }

  pub fn default_sampler(&self) -> &wgpu::Sampler {
    self
      .get_sampler_by_descriptor(&self.default_sampler_descriptor)
      .unwrap()
  }

  pub fn default_sampler_handle(&self) -> &AssetHandle<wgpu::Sampler> {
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
  ) -> anyhow::Result<AssetHandle<wgpu::Sampler>> {
    self
      .samplers
      .get_or_create_sampler_with_descriptor(label, device, descriptor)
      .map(|(_, handle)| handle)
  }

  pub fn destroy_mesh(&mut self, handle: &AssetHandle<GpuMesh>) {
    self.meshes.remove(handle);
  }

  pub fn destroy_texture(&mut self, handle: &AssetHandle<Texture>) {
    #[allow(unused_variables)]
    let texture = self.textures.remove(handle);

    #[cfg(debug_assertions)]
    if texture.is_some() {
      self
        .materials
        .iter_loaded()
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

pub struct AssetManagerSingle<V, K: ?Sized = V, A = V> {
  items: naga::FastHashMap<AssetHandle<K>, Asset<V>>,
  next_id: usize,

  tx: mpsc::Sender<(AssetHandle<K>, Asset<A>)>,
  rx: mpsc::Receiver<(AssetHandle<K>, Asset<A>)>,
}

impl<V, K: ?Sized, A> AssetManagerSingle<V, K, A> {
  pub fn new() -> Self {
    let (tx, rx) = mpsc::channel();

    Self {
      items: naga::FastHashMap::default(),
      next_id: 0,
      tx,
      rx,
    }
  }

  pub fn new_unloaded(&mut self) -> AssetHandle<K> {
    self.add(Asset::Loading)
  }

  pub fn add_loaded(&mut self, item: V) -> AssetHandle<K> {
    self.add(Asset::Loaded(item))
  }

  pub fn add(&mut self, item: Asset<V>) -> AssetHandle<K> {
    let handle = self.new_handle();

    self.items.insert(handle, item);

    handle
  }

  fn new_handle(&mut self) -> AssetHandle<K> {
    let id = self.next_id;
    self.next_id += 1;

    AssetHandle::<K>::new(id)
  }

  pub fn set(&mut self, handle: AssetHandle<K>, item: Asset<V>) -> Option<Asset<V>> {
    self.items.insert(handle, item)
  }

  pub fn try_get(&self, handle: &AssetHandle<K>) -> Option<&V> {
    self.get(handle).and_then(|asset| asset.inner())
  }

  pub fn get(&self, handle: &AssetHandle<K>) -> Option<&Asset<V>> {
    self.items.get(handle)
  }

  pub fn remove(&mut self, handle: &AssetHandle<K>) -> Option<Asset<V>> {
    self.items.remove(handle)
  }

  pub fn get_loaded(&self) -> impl Iterator<Item = (AssetHandle<K>, Asset<A>)> + use<'_, V, K, A> {
    self.rx.try_iter()
  }

  #[cfg_attr(not(debug_assertions), allow(unused))]
  pub fn iter(&self) -> impl Iterator<Item = (&AssetHandle<K>, &Asset<V>)> {
    self.items.iter()
  }

  #[cfg_attr(not(debug_assertions), allow(unused))]
  pub fn iter_loaded(&self) -> impl Iterator<Item = (&AssetHandle<K>, &V)> {
    self
      .iter()
      .filter_map(|(handle, asset)| Some((handle, asset.inner()?)))
  }
}

#[cfg(not(target_arch = "wasm32"))]
impl<V: Send + 'static, K: ?Sized + Send + 'static, A: Send + 'static> AssetManagerSingle<V, K, A> {
  pub fn load_async<F, Fut>(&mut self, load: F) -> AssetHandle<K>
  where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = anyhow::Result<A>> + Send + 'static,
  {
    let tx = self.tx.clone();
    let handle = self.new_unloaded();

    std::thread::Builder::new()
      .spawn(move || {
        pollster::block_on(async move {
          let result = load().await;
          tx.send((handle, Asset::from_result(result))).unwrap();
        })
      })
      .unwrap();

    handle
  }
}

#[cfg(target_arch = "wasm32")]
impl<V: 'static, K: ?Sized + 'static, A: 'static> AssetManagerSingle<V, K, A> {
  pub fn load_async<F, Fut>(&mut self, load: F) -> AssetHandle<K>
  where
    F: FnOnce() -> Fut + 'static,
    Fut: Future<Output = anyhow::Result<A>> + 'static,
  {
    let tx = self.tx.clone();
    let handle = self.new_unloaded();

    wasm_bindgen_futures::spawn_local(async move {
      let result = load().await;
      tx.send((handle, Asset::from_result(result))).unwrap();
    });

    handle
  }
}

impl<T> Default for AssetManagerSingle<T> {
  fn default() -> Self {
    Self::new()
  }
}

#[derive(Debug)]
pub enum Asset<T> {
  Loaded(T),
  Loading,
  Failed(anyhow::Error),
}

impl<T> Asset<T> {
  pub fn inner(&self) -> Option<&T> {
    match self {
      Self::Loaded(asset) => Some(asset),
      Self::Failed(_) | Self::Loading => None,
    }
  }

  pub fn from_result(item: anyhow::Result<T>) -> Self {
    match item {
      Ok(item) => Self::Loaded(item),
      Err(error) => Self::Failed(error),
    }
  }
}

pub struct AssetHandle<T: ?Sized> {
  id: usize,
  _marker: PhantomData<T>,
}

impl<T: ?Sized> Debug for AssetHandle<T> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("AssetHandle")
      .field("id", &self.id)
      .field("_marker", &self._marker)
      .finish()
  }
}

impl<T: ?Sized> Hash for AssetHandle<T> {
  fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
    self.id.hash(state)
  }
}

impl<T: ?Sized> PartialEq for AssetHandle<T> {
  fn eq(&self, other: &Self) -> bool {
    self.id == other.id
  }
}

impl<T: ?Sized> Eq for AssetHandle<T> {}

impl<T: ?Sized> Clone for AssetHandle<T> {
  fn clone(&self) -> Self {
    *self
  }
}

impl<T: ?Sized> Copy for AssetHandle<T> {}

impl<T: ?Sized> AssetHandle<T> {
  fn new(id: usize) -> Self {
    Self {
      id,
      _marker: PhantomData,
    }
  }
}
