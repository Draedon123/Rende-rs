use glam::Vec3;
use rende_rs::{
  app::App,
  cameras::{self, Camera},
  ecs,
  rendering::meshes::{MeshBuilder, MeshRenderer, primitives},
  transforms::Transform,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
fn start() -> Result<(), wasm_bindgen::JsValue> {
  App::initialise_logging();
  let mut app = App::new();

  configure_app(&mut app);

  app.run_web()
}

pub fn configure_app(app: &mut App) {
  app.on_start(|state| {
    initialise_camera(&mut state.world);

    let raw_cube = primitives::Cube::new(1.0);
    let cube_mesh_data = MeshBuilder::new()
      .positions(raw_cube.vertex_positions())
      .normals(raw_cube.vertex_normals())
      .build();

    let cube_mesh_handle = state.add_mesh(cube_mesh_data);
    let cube_mesh_renderer_1 = MeshRenderer::new(
      cube_mesh_handle,
      Transform::new(Vec3::new(-1.5, 0.0, 0.0), Default::default(), Vec3::ONE),
    );
    let cube_mesh_renderer_2 = MeshRenderer::new(
      cube_mesh_handle,
      Transform::new(Vec3::new(1.5, 0.0, 0.0), Default::default(), Vec3::ONE),
    );
    let cube_1 = state.world.spawn();
    let cube_2 = state.world.spawn();

    state.world.insert(&cube_1, cube_mesh_renderer_1);
    state.world.insert(&cube_2, cube_mesh_renderer_2);
  });
}

fn initialise_camera(world: &mut ecs::World) {
  let camera = world.spawn();

  world.insert(
    &camera,
    Camera::new(
      Transform::new(
        Vec3::new(0.0, 0.0, -3.0),
        Default::default(),
        Default::default(),
      ),
      cameras::Projection::Perspective {
        vertical_fov_deg: 60.0,
        // will be automatically set by the engine
        aspect_ratio: 1.0,
        near: 1e-2,
        far: f32::INFINITY,
      },
    ),
  );
}
