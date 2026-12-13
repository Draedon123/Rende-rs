@group(0) @binding(0) var<uniform> projection_view: mat4x4f;
@group(0) @binding(1) var<storage, read> model_matrix: mat4x4f;
@group(0) @binding(2) var<storage, read> normal_matrix: mat3x3f;

struct VertexInput {
  @location(0) position: vec3f,
  @location(1) normal: vec3f,
}

struct VertexOutput {
  @builtin(position) position: vec4f,
  @location(0) normal: vec3f,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var output: VertexOutput;

  output.position = projection_view * model_matrix * vec4f(in.position.xyz, 1.0);
  output.normal = normalize(normal_matrix * in.normal);

  return output;
}

const LIGHT_DIR: vec3f = normalize(vec3f(0.75, 0.5, -1.0));

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
  let intensity = max(0.0, dot(in.normal, LIGHT_DIR));

  return vec4f(vec3f(intensity), 1.0);
}
