use crate::{
  BufferAllocator, buffer_allocator::BufferHandle, rendering::meshes::vertex::VertexLayout,
};

#[derive(Debug, PartialEq, Eq)]
pub struct MeshData {
  pub vertex_data: Vec<u8>,
  pub vertex_layout: VertexLayout,
  pub index_data: Option<IndexData>,
  pub num_vertices: u32,
}

pub struct GpuMesh {
  pub data: MeshData,
  pub buffer_handle: BufferHandle,
}

impl GpuMesh {
  pub fn new(
    label: Option<&str>,
    data: MeshData,
    device: &wgpu::Device,
    buffer_allocator: &mut BufferAllocator,
  ) -> Self {
    let buffer_handle = buffer_allocator.create_with_data(
      label,
      device,
      &data.vertex_data,
      wgpu::BufferUsages::VERTEX,
    );

    Self {
      data,
      buffer_handle,
    }
  }
}

#[derive(Debug, PartialEq, Eq)]
pub enum IndexData {
  U16(Vec<u16>),
  U32(Vec<u32>),
}
