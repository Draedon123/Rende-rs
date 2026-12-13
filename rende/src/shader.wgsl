struct Matrices {
  model: mat4x4f,
  normal: mat3x3f,
};

@group(0) @binding(0) var<uniform> projection_view: mat4x4f;
@group(0) @binding(1) var<storage, read> matrices: Matrices;

struct VertexInput {
  @location(0) position: vec3f,
  @location(1) normal: vec3f,
};

struct VertexOutput {
  @builtin(position) position: vec4f,
  @location(0) normal: vec3f,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var output: VertexOutput;

  output.position = projection_view * matrices.model * vec4f(in.position.xyz, 1.0);
  output.normal = normalize(matrices.normal * in.normal);

  return output;
}

const LIGHT_DIR: vec3f = normalize(vec3f(0.75, 0.5, -1.0));

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
  let intensity = max(0.0, dot(in.normal, LIGHT_DIR));

  return vec4f(vec3f(intensity), 1.0);
}
