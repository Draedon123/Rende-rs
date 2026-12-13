pub mod primitives;
pub mod vertex;

pub use mesh::GpuMesh;
pub use mesh::MeshData;
pub use mesh_builder::MeshBuilder;
pub use mesh_renderer::MeshRenderer;

mod mesh;
mod mesh_builder;

mod mesh_renderer;
