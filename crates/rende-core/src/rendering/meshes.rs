pub mod primitives;
pub(crate) mod vertex;

pub(crate) use mesh::GpuMesh;
pub use mesh::MeshData;
pub use mesh_builder::MeshBuilder;
pub use mesh_renderer::{MeshRenderer, WindingDirection};

mod mesh;
mod mesh_builder;
mod mesh_renderer;
