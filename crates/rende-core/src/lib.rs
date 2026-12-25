pub mod app;
pub mod rendering;

pub use rende_cameras as cameras;
pub use rende_ecs as ecs;
pub use rende_fs as fs;
pub use rende_macros as macros;
pub use rende_maths as maths;

pub use renderer::Renderer;

use buffer_allocator::BufferAllocator;

mod asset_manager;
mod buffer_allocator;
mod render_pipeline_manager;
mod renderer;
