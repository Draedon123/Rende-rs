use glam::{Quat, Vec3};
use rende_rs::{
  State,
  app::App,
  cameras::{Camera, Projection},
  ecs::{self, Component},
  rendering::{
    TextureBuilder,
    materials::{Material, PbrMaterial},
    meshes::{MeshRenderer, primitives},
    sampler::TextureSamplerBuilder,
  },
  transforms::Transform,
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
fn start() -> Result<(), wasm_bindgen::JsValue> {
  std::panic::set_hook(Box::new(|info| {
    let message = info.to_string();

    web_sys::console::error_1(&message.clone().into());

    web_sys::window()
      .unwrap()
      .alert_with_message(&format!("An error occurred: {}", message))
      .unwrap();
  }));

  App::initialise_logging();
  let mut app = App::new();

  configure_app(&mut app);

  app.run_web()
}

struct SpinningCube(Vec3, f32);
impl Component for SpinningCube {}

struct BobbingCube(f32, f32);
impl Component for BobbingCube {}

pub fn configure_app(app: &mut App) {
  app
    .on_start(initialise_scene)
    .on_update(update_spinning_cubes)
    .on_update(update_bobbing_cubes);
}

fn initialise_scene(state: &mut State) {
  initialise_camera(&mut state.world);

  let cube_mesh_data = primitives::Cube::new(1.0)
    .into_builder()
    .positions()
    .normals()
    .uvs()
    .build();

  let cube_mesh_handle = state.add_mesh(cube_mesh_data);
  let pavement_texture = state
    .add_texture(TextureBuilder::from_image(include_bytes!("assets/pavement.jpg")).unwrap())
    .unwrap();
  let pavement_sampler = state.add_sampler(TextureSamplerBuilder::new()).unwrap();

  let mut cube_mesh_renderers = MeshRenderer::new_n(
    cube_mesh_handle,
    std::iter::repeat_with(|| {
      Box::new(PbrMaterial {
        diffuse_texture: pavement_texture,
        diffuse_sampler: pavement_sampler,
      }) as Box<dyn Material>
    })
    .take(4),
    vec![
      Transform::new_with_position(Vec3::new(-1.5, 0.0, -1.5)),
      Transform::new_with_position(Vec3::new(1.5, 0.0, 1.5)),
      Transform::new_with_position(Vec3::new(-1.5, 0.0, 1.5)),
      Transform::new_with_position(Vec3::new(1.5, 0.0, -1.5)),
    ]
    .into_iter(),
  )
  .into_iter();

  let cube_1 = state
    .world
    .spawn_with(SpinningCube(Vec3::ONE.normalize(), 1.0));
  let cube_2 = state
    .world
    .spawn_with(SpinningCube(Vec3::new(-0.1, -0.2, -0.3).normalize(), 1.5));
  let cube_3 = state.world.spawn_with(BobbingCube(1.0, 0.0));
  let cube_4 = state.world.spawn_with(BobbingCube(1.5, 0.0));

  state
    .world
    .insert(&cube_1, cube_mesh_renderers.next().unwrap());
  state
    .world
    .insert(&cube_2, cube_mesh_renderers.next().unwrap());
  state
    .world
    .insert(&cube_3, cube_mesh_renderers.next().unwrap());
  state
    .world
    .insert(&cube_4, cube_mesh_renderers.next().unwrap());
}

fn initialise_camera(world: &mut ecs::World) {
  world.spawn_with(Camera::new(
    Transform::new_with_position(Vec3::new(0.0, 0.0, -5.0)),
    Projection::Perspective {
      vertical_fov_deg: 60.0,
      // will be automatically set by the engine
      aspect_ratio: 1.0,
      near: 1e-2,
      far: f32::INFINITY,
    },
  ));
}

fn update_spinning_cubes(state: &mut State, dt_s: f32) {
  let spinning_cubes = state.world.query::<(&SpinningCube, &mut MeshRenderer)>();

  for (_, (rotation, mesh)) in spinning_cubes {
    let rotation = Quat::from_axis_angle(rotation.0, rotation.1 * dt_s);
    mesh.transform.rotate(rotation);
  }
}

fn update_bobbing_cubes(state: &mut State, dt_s: f32) {
  let bobbing_cubes = state.world.query::<(&mut BobbingCube, &mut MeshRenderer)>();

  for (_, (bob, mesh)) in bobbing_cubes {
    let bob_speed = bob.0;
    let bob_time = bob.1;

    mesh.transform.set_y((bob_time * bob_speed).sin());

    bob.1 += dt_s;
  }
}
