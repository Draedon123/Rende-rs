use std::ops::Deref;

use crate::{
  managers::{AssetHandle, BufferAllocator},
  rendering::{buffer::GpuBuffer, meshes::vertex::VertexLayout},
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
  pub vertex_buffer_handle: AssetHandle<GpuBuffer>,
  pub index_buffer_handle: Option<(AssetHandle<GpuBuffer>, wgpu::IndexFormat)>,
}

impl GpuMesh {
  pub fn new(
    label: Option<&str>,
    data: MeshData,
    device: impl Deref<Target = wgpu::Device>,
    buffer_allocator: &mut BufferAllocator,
  ) -> Self {
    // TODO: different labels for vertex and index buffers
    let vertex_buffer_handle = buffer_allocator.create_with_data(
      label,
      device.deref(),
      &data.vertex_data,
      wgpu::BufferUsages::VERTEX,
    );

    let index_buffer_handle = data.index_data.as_ref().map(|indices| {
      (
        buffer_allocator.create_with_data(
          label,
          device.deref(),
          indices.as_u8_slice(),
          wgpu::BufferUsages::INDEX,
        ),
        indices.as_wgpu_index_format(),
      )
    });

    Self {
      data,
      vertex_buffer_handle,
      index_buffer_handle,
    }
  }
}

#[derive(Debug, PartialEq, Eq)]
pub enum IndexData {
  U16(Vec<u16>),
  U32(Vec<u32>),
}

impl IndexData {
  pub fn with_capacity(capacity: usize) -> Self {
    if capacity <= u16::MAX as usize {
      IndexData::U16(Vec::with_capacity(capacity))
    } else {
      IndexData::U32(Vec::with_capacity(capacity))
    }
  }

  pub fn as_u8_slice(&self) -> &[u8] {
    match self {
      IndexData::U16(data) => bytemuck::cast_slice(data),
      IndexData::U32(data) => bytemuck::cast_slice(data),
    }
  }

  pub fn into_u16_indices(self) -> Vec<u16> {
    match self {
      Self::U16(data) => data,
      Self::U32(data) => data.into_iter().map(|index| index as u16).collect(),
    }
  }

  pub fn into_u32_indices(self) -> Vec<u32> {
    match self {
      Self::U32(data) => data,
      Self::U16(data) => data.into_iter().map(|index| index as u32).collect(),
    }
  }

  /// Places the indices in `next` after the indices in `self`, without adjusting index offsets
  pub fn chain(self, next: IndexData, minimum_capacity: usize) -> IndexData {
    let num_indices = (self.num_indices() + next.num_indices()).max(minimum_capacity);

    if num_indices <= u16::BITS as usize {
      let mut new_indices = self.into_u16_indices();
      new_indices.extend_from_slice(&next.into_u16_indices());

      IndexData::U16(new_indices)
    } else {
      let mut new_indices = self.into_u32_indices();
      new_indices.extend_from_slice(&next.into_u32_indices());

      IndexData::U32(new_indices)
    }
  }

  pub fn as_wgpu_index_format(&self) -> wgpu::IndexFormat {
    match self {
      IndexData::U16(_) => wgpu::IndexFormat::Uint16,
      IndexData::U32(_) => wgpu::IndexFormat::Uint32,
    }
  }

  pub fn num_indices(&self) -> usize {
    match self {
      IndexData::U16(data) => data.len(),
      IndexData::U32(data) => data.len(),
    }
  }
}
