@group(0) @binding(0) var<uniform> projection_view: mat4x4f;

struct VertexInput {
  @location(0) position: vec3f,
}

struct VertexOutput {
  @builtin(position) position: vec4f,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
  var output: VertexOutput;

  output.position = projection_view * vec4f(in.position.xy, 2.0, 1.0);

  return output;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
  return vec4f(1.0);
}
