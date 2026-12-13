pub mod primitives;
pub mod vertex;

pub use mesh::GpuMesh;
pub use mesh::MeshData;
pub use mesh_builder::MeshBuilder;

mod mesh;
mod mesh_builder;
