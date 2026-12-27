use glam::{Quat, Vec3};
use rende_rs::{
  Renderer,
  app::App,
  cameras::{Camera, Projection},
  ecs::{Component, World},
  macros::Component,
  maths::Transform,
  rendering::{
    TextureBuilder,
    materials::PbrMaterial,
    meshes::{
      MeshRenderer, WindingDirection,
      primitives::{self, Plane},
    },
  },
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

#[derive(Component)]
struct SpinningCube(Vec3, f32);

#[derive(Component)]
struct BobbingSphere(f32, f32);

#[derive(Component)]
struct Dragon;

pub fn configure_app(app: &mut App) {
  app
    .on_start(initialise_scene)
    .on_update(update_spinning_cubes)
    .on_update(update_bobbing_spheres)
    .on_update(update_dragon);
}

fn initialise_scene(renderer: &mut Renderer) {
  initialise_camera(&mut renderer.world);

  let cube_mesh = renderer.add_mesh(
    Some("Cube Mesh"),
    primitives::Cube::new(1.0, 10)
      .into_builder()
      .with_positions()
      .with_normals()
      .with_uvs()
      .with_indexed_vertices()
      .build(),
  );

  let sphere_mesh = renderer.add_mesh(
    Some("Sphere Mesh"),
    primitives::Sphere::new(1.0, 10)
      .into_builder()
      .with_positions()
      .with_normals()
      .with_uvs_equirectangular()
      .with_indexed_vertices()
      .build(),
  );

  let pavement_texture = renderer.add_texture_by_path("./assets/pavement.jpg");
  let pavement_material = renderer.add_material(
    PbrMaterial::builder()
      .diffuse_texture(pavement_texture)
      .build()
      .unwrap(),
  );

  let spinning_cubes = [
    (
      SpinningCube(Vec3::ONE.normalize(), 1.0),
      MeshRenderer::new(
        Some(String::from("Spinning Cube 1")),
        cube_mesh,
        pavement_material,
        Transform::from_xyz(-3.0, 0.0, -3.0),
      ),
    ),
    (
      SpinningCube(Vec3::new(-0.1, -0.2, -0.3).normalize(), 1.5),
      MeshRenderer::new(
        Some(String::from("Spinning Cube 2")),
        cube_mesh,
        pavement_material,
        Transform::from_xyz(3.0, 0.0, 3.0),
      ),
    ),
  ];

  let bobbing_spheres = [
    (
      BobbingSphere(1.0, 0.0),
      MeshRenderer::new(
        Some(String::from("Bobbing Sphere 1")),
        sphere_mesh,
        pavement_material,
        Transform::from_xyz(-3.0, 0.0, 3.0),
      ),
    ),
    (
      BobbingSphere(1.5, 0.0),
      MeshRenderer::new(
        Some(String::from("Bobbing Sphere 2")),
        sphere_mesh,
        pavement_material,
        Transform::from_xyz(3.0, 0.0, -3.0),
      ),
    ),
  ];

  renderer.world.spawn_batch(spinning_cubes.into_iter());
  renderer.world.spawn_batch(bobbing_spheres.into_iter());

  let floor_texture = renderer
    .add_unbuilt_texture(TextureBuilder::from_rgb(127, 127, 127).label("Floor Texture"))
    .unwrap();
  let floor_material = renderer.add_material(
    PbrMaterial::builder()
      .diffuse_texture(floor_texture)
      .build()
      .unwrap(),
  );

  let floor_top = renderer.add_mesh(
    Some("Floor Plane Mesh (Top)"),
    Plane::new(10.0, 10.0, 10, 10, Vec3::Y, 0.0)
      .into_builder()
      .with_positions()
      .with_uvs()
      .with_normals()
      .with_indexed_vertices()
      .build(),
  );

  let floor_bottom = renderer.add_mesh(
    Some("Floor Plane Mesh (Bottom)"),
    Plane::new(10.0, 10.0, 10, 10, Vec3::NEG_Y, 0.0)
      .into_builder()
      .with_positions()
      .with_uvs()
      .with_normals()
      .with_indexed_vertices()
      .build(),
  );

  let floor_transform = Transform::from_position(Vec3::new(0.0, -2.0, 0.0));

  renderer.world.spawn_with(MeshRenderer::new(
    Some(String::from("Floor Plane (Top)")),
    floor_top,
    floor_material,
    floor_transform.clone(),
  ));

  renderer.world.spawn_with(MeshRenderer::new(
    Some(String::from("Floor Plane (Bottom)")),
    floor_bottom,
    floor_material,
    floor_transform,
  ));

  let dragon_mesh = renderer.load_mesh_with(|| async move {
    log::info!("Loading");
    let file_contents = rende_rs::fs::read_to_string_async("./assets/stanford_dragon.obj").await?;
    log::info!("Loaded");

    rende_loaders::ObjLoader::new(&file_contents)
      .use_computed_normals()
      .parse()
  });

  let dragon_texture = renderer
    .add_unbuilt_texture(TextureBuilder::from_rgb(255, 255, 255))
    .unwrap();
  let dragon_material = renderer.add_material(
    PbrMaterial::builder()
      .diffuse_texture(dragon_texture)
      .build()
      .unwrap(),
  );

  renderer.world.spawn_with((
    Dragon,
    MeshRenderer::new(
      Some(String::from("Stanford Dragon")),
      dragon_mesh,
      dragon_material,
      Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::splat(0.02)),
    )
    .with_winding_direction(WindingDirection::Cw),
  ));
}

fn initialise_camera(world: &mut World) {
  world.spawn_with(Camera::new(
    Transform::from_position(Vec3::new(0.0, 0.0, -10.0)),
    Projection::Perspective {
      vertical_fov_deg: 60.0,
      // will be automatically set by the engine
      aspect_ratio: 1.0,
      near: 1e-2,
      far: f32::INFINITY,
    },
  ));
}

fn update_spinning_cubes(renderer: &mut Renderer, dt_s: f32) {
  let spinning_cubes = renderer.world.query::<(&SpinningCube, &mut MeshRenderer)>();

  for (_, (rotation, mesh)) in spinning_cubes {
    let rotation = Quat::from_axis_angle(rotation.0, rotation.1 * dt_s);
    mesh.transform.rotate(rotation);
  }
}

fn update_bobbing_spheres(renderer: &mut Renderer, dt_s: f32) {
  let spheres = renderer
    .world
    .query::<(&mut BobbingSphere, &mut MeshRenderer)>();

  for (_, (bob, mesh)) in spheres {
    let bob_speed = bob.0;
    let bob_time = bob.1;

    mesh.transform.set_y((bob_time * bob_speed).sin());

    bob.1 += dt_s;
  }
}

fn update_dragon(renderer: &mut Renderer, dt_s: f32) {
  let dragon = renderer
    .world
    .query_single::<(&Dragon, &mut MeshRenderer)>();

  if let Some((_, (_, dragon))) = dragon {
    dragon
      .transform
      .rotate(Quat::from_axis_angle(Vec3::Y, dt_s));
  }
}
