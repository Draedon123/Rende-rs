use wgpu::util::DeviceExt;

pub struct GpuBuffer {
  pub raw: wgpu::Buffer,
  size: u64,
  usage: wgpu::BufferUsages,
}

impl GpuBuffer {
  pub fn new(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> Self {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      // TODO: labels
      label: None,
      size,
      usage,
      mapped_at_creation: false,
    });

    Self {
      raw: buffer,
      size,
      usage,
    }
  }

  pub fn with_data(device: &wgpu::Device, data: &[u8], usage: wgpu::BufferUsages) -> Self {
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      // TODO: labels
      label: None,
      contents: data,
      usage,
    });

    Self {
      raw: buffer,
      size: data.len() as u64,
      usage,
    }
  }

  pub fn size(&self) -> u64 {
    self.size
  }

  pub fn usage(&self) -> wgpu::BufferUsages {
    self.usage
  }
}
