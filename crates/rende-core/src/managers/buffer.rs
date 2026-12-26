use wgpu::BufferUsages;

use crate::{
  managers::{AssetHandle, AssetManagerSingle},
  rendering::buffer::GpuBuffer,
};

#[derive(Default)]
pub struct BufferAllocator {
  buffers: AssetManagerSingle<GpuBuffer>,
}

impl BufferAllocator {
  pub fn new() -> Self {
    BufferAllocator {
      buffers: AssetManagerSingle::new(),
    }
  }

  pub fn create_empty(
    &mut self,
    label: Option<&str>,
    device: &wgpu::Device,
    size: u64,
    usage: BufferUsages,
  ) -> AssetHandle<GpuBuffer> {
    let buffer = GpuBuffer::new(label, device, size, usage);

    self.buffers.add_loaded(buffer)
  }

  pub fn create_with_data(
    &mut self,
    label: Option<&str>,
    device: &wgpu::Device,
    data: &[u8],
    usage: BufferUsages,
  ) -> AssetHandle<GpuBuffer> {
    let buffer = GpuBuffer::with_data(label, device, data, usage);

    self.buffers.add_loaded(buffer)
  }

  pub fn get(&self, handle: &AssetHandle<GpuBuffer>) -> Option<&GpuBuffer> {
    self.buffers.try_get(handle)
  }

  /// Does not submit queue
  pub fn update(&self, queue: &wgpu::Queue, handle: &AssetHandle<GpuBuffer>, data: &[u8]) {
    let buffer = self.get(handle);

    if let Some(buffer) = buffer {
      queue.write_buffer(&buffer.raw, 0, data);
    }
  }

  pub fn destroy(&mut self, handle: &AssetHandle<GpuBuffer>) {
    self.buffers.remove(handle);
  }
}
