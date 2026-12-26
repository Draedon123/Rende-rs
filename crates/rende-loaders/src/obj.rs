use glam::{Vec2, Vec3};
use rende_rs::rendering::meshes::{MeshBuilder, MeshData};

pub struct ObjLoader<'a> {
  source: &'a str,
  compute_normals: bool,
}

impl<'a> ObjLoader<'a> {
  pub fn new(source: &'a str) -> Self {
    Self {
      source,
      compute_normals: false,
    }
  }

  pub fn use_computed_normals(mut self) -> Self {
    self.compute_normals = true;

    self
  }

  fn compute_normal(triangle: &[Vec3; 3]) -> Vec3 {
    let v1 = &triangle[0];
    let v2 = &triangle[1];
    let v3 = &triangle[2];

    (v2 - v1).cross(v3 - v1).normalize()
  }

  pub fn parse(self) -> anyhow::Result<MeshData> {
    let mut raw_vertex_positions = Vec::<Vec3>::new();
    let mut vertex_positions = Vec::<Vec3>::new();
    let mut raw_vertex_uvs = Vec::<Vec2>::new();
    let mut vertex_uvs = Vec::<Vec2>::new();
    let mut raw_vertex_normals = Vec::<Vec3>::new();
    let mut vertex_normals = Vec::<Vec3>::new();

    // TEMP
    // TODO
    {
      raw_vertex_uvs.push(Vec2::ZERO);
    }

    for (i, line) in self.source.lines().map(|line| line.trim()).enumerate() {
      if line.is_empty() || line.starts_with("#") {
        continue;
      }

      let mut data = line.split(" ");
      let data_type = data
        .next()
        .expect("&str.split should never return an empty iterator");

      match data_type {
        "v" => {
          let unwrap_or_else = || {
            log::warn!("Vertex position on line {} malformed", i + 1);
            0f32
          };

          let x = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);
          let y = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);
          let z = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);

          raw_vertex_positions.push(Vec3::new(x, y, z));
        }
        "vn" => {
          if self.compute_normals {
            continue;
          };

          let unwrap_or_else = || {
            log::warn!("Vertex normal on line {} malformed", i + 1);
            0f32
          };

          let x = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);
          let y = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);
          let z = data
            .next()
            .and_then(|x| x.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);

          raw_vertex_normals.push(Vec3::new(x, y, z));
        }
        "vt" => {
          let unwrap_or_else = || {
            log::warn!("Vertex uv on line {} malformed", i + 1);
            0f32
          };

          let u = data
            .next()
            .and_then(|u| u.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);
          let v = data
            .next()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or_else(unwrap_or_else);

          raw_vertex_uvs.push(Vec2::new(u, v));
        }
        "f" => {
          let unwrap_or_else = || {
            log::warn!("Face on line {} malformed", i + 1);
            0isize
          };

          data
            .map(|vertex| {
              let mut split = vertex.split("/");

              let position_index = split
                .next()
                .and_then(|position| position.parse::<isize>().ok())
                .unwrap_or_else(unwrap_or_else);

              let uv_index = split.next().map(|uv| {
                if uv.is_empty() {
                  0
                } else {
                  uv.parse::<isize>().unwrap_or_else(|_| unwrap_or_else())
                }
              });

              let normal_index = if self.compute_normals {
                None
              } else {
                split.next().map(|normal| {
                  if normal.is_empty() {
                    0
                  } else {
                    normal.parse::<isize>().unwrap_or_else(|_| unwrap_or_else())
                  }
                })
              };

              (position_index, uv_index, normal_index)
            })
            .for_each(|(position, _uv, normal)| {
              let position = if position > 0 {
                // indices start at 1
                position as usize - 1
              } else {
                (raw_vertex_positions.len() as isize + position) as usize
              };

              vertex_positions.push(raw_vertex_positions[position]);

              // if let Some(uv) = uv {
              //   vertex_uvs.push(raw_vertex_uvs[uv - 1]);
              // }

              // TEMP
              // TODO
              {
                vertex_uvs.push(raw_vertex_uvs[0]);
              }

              if !self.compute_normals
                && let Some(normal) = normal
              {
                let normal = if normal > 0 {
                  // indices start at 1
                  normal as usize - 1
                } else {
                  (raw_vertex_normals.len() as isize + normal) as usize
                };

                vertex_normals.push(raw_vertex_normals[normal]);
              }
            });

          if self.compute_normals {
            let normal = Self::compute_normal(vertex_positions.last_chunk().unwrap());

            vertex_normals.push(normal);
            vertex_normals.push(normal);
            vertex_normals.push(normal);
          }
        }
        _ => {
          log::warn!("ObjLoader::parse: unknown data type \"{data_type}\"")
        }
      };
    }

    let mut mesh_builder = MeshBuilder::new().positions(vertex_positions);

    if !vertex_normals.is_empty() {
      mesh_builder = mesh_builder.normals(vertex_normals);
    };

    if !vertex_uvs.is_empty() {
      mesh_builder = mesh_builder.uvs(vertex_uvs);
    };

    mesh_builder.build()
  }
}
