use wgpu::{BufferUsages, util::DeviceExt};

use crate::rendering::meshes::vertex::VertexLayout;

pub struct Mesh {
  pub vertex_data: Vec<u8>,
  pub vertex_layout: VertexLayout,
  pub index_data: Option<IndexData>,
  pub num_vertices: u32,
}

impl Mesh {
  pub(crate) fn create_gpu_buffer(&self, device: &wgpu::Device) -> wgpu::Buffer {
    // TODO: support indexes
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
      // TODO: support labels
      label: None,
      contents: &self.vertex_data,
      usage: BufferUsages::VERTEX,
    })
  }
}

pub enum IndexData {
  U16(Vec<u16>),
  U32(Vec<u32>),
}
