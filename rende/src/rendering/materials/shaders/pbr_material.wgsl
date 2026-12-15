struct Matrices {
  model: mat4x4f,
  normal: mat3x3f,
};

@group(0) @binding(0) var<uniform> projection_view: mat4x4f;
@group(0) @binding(1) var<storage, read> matrices: Matrices;

@group(1) @binding(0) var texture: texture_2d<f32>;
@group(1) @binding(1) var texture_sampler: sampler;

struct VertexInput {
  @location(0) position: vec3f,
  @location(1) normal: vec3f,
  // TODO: pack into 4th component of position and normal?
  @location(2) uvs: vec2f,
};

struct VertexOutput {
  @builtin(position) position: vec4f,
  @location(0) normal: vec3f,
  @location(1) uv: vec2f,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var output: VertexOutput;

  output.position = projection_view * matrices.model * vec4f(in.position.xyz, 1.0);
  output.normal = normalize(matrices.normal * in.normal);
  output.uv = in.uvs;

  return output;
}

const LIGHT_DIR: vec3f = normalize(vec3f(0.75, 0.5, -1.0));

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
  let intensity = max(0.0, dot(in.normal, LIGHT_DIR));
  let colour = textureSample(texture, texture_sampler, in.uv);

  return intensity * colour;
}
