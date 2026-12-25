use std::{
  hash::Hash,
  marker::PhantomData,
  sync::{Arc, mpsc},
};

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
  meshes: AssetManagerSingle<MeshHandle, GpuMesh>,
  textures: AssetManagerSingle<TextureHandle, TextureStatus>,
  materials: AssetManagerSingle<MaterialHandle, Box<dyn Material>>,
  samplers: SamplerManager,
  default_sampler_descriptor: SamplerDescriptorNoLabel,

  tx: mpsc::Sender<(AssetHandle<TextureHandle>, TextureStatus)>,
  rx: mpsc::Receiver<(AssetHandle<TextureHandle>, TextureStatus)>,
}

impl AssetManager {
  pub fn new(device: &wgpu::Device) -> Self {
    let mut samplers = SamplerManager::new();
    let default_sampler_descriptor = TextureSamplerBuilder::new().into();

    samplers
      .get_or_create_sampler_with_descriptor(Some("Default"), device, default_sampler_descriptor)
      .expect("Default sampler should be valid");

    let (tx, rx) = mpsc::channel::<(AssetHandle<TextureHandle>, TextureStatus)>();

    Self {
      meshes: AssetManagerSingle::new(),
      textures: AssetManagerSingle::new(),
      materials: AssetManagerSingle::new(),
      samplers,
      default_sampler_descriptor,
      tx,
      rx,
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
    self.textures.add(TextureStatus::Loaded(texture))
  }

  pub(crate) fn check_loaded_textures(&mut self) {
    while let Ok((handle, result)) = self.rx.try_recv() {
      if let TextureStatus::Failed(error) = &result {
        log::error!("Failed to load texture: {error}");
        self.textures.remove(&handle);
      }

      #[cfg(debug_assertions)]
      if result.is_loading() {
        log::error!("AssetManager::check_loaded_textures: texture should not be in Loading state");
        continue;
      }

      self.textures.set(handle, result);
    }
  }

  pub fn load_texture_from_path(
    &mut self,
    path: String,
    device: Arc<wgpu::Device>,
  ) -> anyhow::Result<AssetHandle<TextureHandle>> {
    let handle = self.textures.add(TextureStatus::Loading);
    let tx = self.tx.clone();

    #[cfg(not(target_arch = "wasm32"))]
    {
      std::thread::Builder::new()
        .name(format!("Texture Loader: {path}"))
        .spawn(move || {
          pollster::block_on(Self::load_texture_from_path_async(
            tx, &path, handle, device,
          ));
        })
        .unwrap();
    }

    #[cfg(target_arch = "wasm32")]
    {
      wasm_bindgen_futures::spawn_local(async move {
        Self::load_texture_from_path_async(tx, &path, handle, device).await;
      });
    }

    Ok(handle)
  }

  async fn load_texture_from_path_async(
    tx: mpsc::Sender<(AssetHandle<TextureHandle>, TextureStatus)>,
    path: &str,
    handle: AssetHandle<TextureHandle>,
    device: Arc<wgpu::Device>,
  ) {
    #[cfg(not(target_arch = "wasm32"))]
    let file_contents = pollster::block_on(rende_fs::read_async(path));
    #[cfg(target_arch = "wasm32")]
    let file_contents = rende_fs::read_async(path).await;

    match file_contents {
      Ok(data) => {
        let texture = TextureBuilder::from_image(&data).and_then(|builder| builder.build(device));

        match texture {
          Ok(texture) => {
            tx.send((handle, TextureStatus::Loaded(texture))).unwrap();
          }
          Err(error) => {
            tx.send((handle, TextureStatus::Failed(anyhow!(error))))
              .unwrap();
          }
        };
      }
      Err(error) => {
        tx.send((handle, TextureStatus::Failed(anyhow!(error))))
          .unwrap();
      }
    };
  }

  pub fn add_material<M: Material>(&mut self, material: M) -> AssetHandle<MaterialHandle> {
    self.materials.add(Box::new(material))
  }

  pub fn get_mesh(&self, handle: &AssetHandle<MeshHandle>) -> Option<&GpuMesh> {
    self.meshes.get(handle)
  }

  pub fn get_texture(&self, handle: &AssetHandle<TextureHandle>) -> Option<&Texture> {
    self
      .textures
      .get(handle)
      .and_then(|texture| texture.inner_texture())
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

  pub fn set(&mut self, handle: AssetHandle<K>, item: V) -> Option<V> {
    self.items.insert(handle, item)
  }

  pub fn get(&self, handle: &AssetHandle<K>) -> Option<&V> {
    self.items.get(handle)
  }

  pub fn remove(&mut self, handle: &AssetHandle<K>) -> Option<V> {
    self.items.remove(handle)
  }

  #[cfg_attr(not(debug_assertions), allow(unused))]
  pub fn iter(&self) -> hashbrown::hash_map::Iter<'_, AssetHandle<K>, V> {
    self.items.iter()
  }
}

impl<K: Hash + Eq + Copy, V> Default for AssetManagerSingle<K, V> {
  fn default() -> Self {
    Self::new()
  }
}

pub enum TextureStatus {
  Loaded(Texture),
  Loading,
  Failed(anyhow::Error),
}

impl TextureStatus {
  pub fn inner_texture(&self) -> Option<&Texture> {
    match self {
      Self::Loaded(texture) => Some(texture),
      Self::Failed(_) | Self::Loading => None,
    }
  }

  #[cfg_attr(not(debug_assertions), allow(unused))]
  pub fn is_loading(&self) -> bool {
    matches!(self, Self::Loading)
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
