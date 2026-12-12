use wgpu::{BufferUsages, naga::FastHashMap};

use crate::rendering::buffer::GpuBuffer;

#[derive(Default)]
pub struct BufferAllocator {
  buffers: FastHashMap<BufferHandle, GpuBuffer>,
  next_buffer_id: usize,
}

impl BufferAllocator {
  pub fn new() -> Self {
    BufferAllocator {
      buffers: FastHashMap::default(),
      next_buffer_id: 0,
    }
  }

  pub fn create_empty(
    &mut self,
    device: &wgpu::Device,
    size: u64,
    usage: BufferUsages,
  ) -> BufferHandle {
    let buffer = GpuBuffer::new(device, size, usage);

    self.register_buffer(buffer)
  }

  pub fn create_with_data(
    &mut self,
    device: &wgpu::Device,
    data: &[u8],
    usage: BufferUsages,
  ) -> BufferHandle {
    let buffer = GpuBuffer::with_data(device, data, usage);

    self.register_buffer(buffer)
  }

  fn register_buffer(&mut self, buffer: GpuBuffer) -> BufferHandle {
    let handle = BufferHandle {
      id: BufferId(self.next_buffer_id),
    };

    self.next_buffer_id += 1;
    self.buffers.insert(handle, buffer);

    handle
  }

  pub fn get(&self, handle: &BufferHandle) -> Option<&GpuBuffer> {
    self.buffers.get(handle)
  }

  /// Does not submit queue
  pub fn update(&self, queue: &wgpu::Queue, handle: &BufferHandle, data: &[u8]) {
    let buffer = self.get(handle);

    if let Some(buffer) = buffer {
      queue.write_buffer(&buffer.raw, 0, data);
    }
  }

  pub fn destroy(&mut self, handle: &BufferHandle) {
    self.buffers.remove(handle);
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct BufferHandle {
  pub id: BufferId,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct BufferId(pub usize);
