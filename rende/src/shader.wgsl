struct VertexOutput {
  @builtin(position) position: vec4f,
};

const VERTICES: array<vec2f, 3> = array(
  vec2f(-1.0,  3.0),
  vec2f(-1.0, -1.0),
  vec2f( 3.0, -1.0),
);

@vertex
fn vs_main(@builtin(vertex_index) index: u32) -> VertexOutput {
  var output: VertexOutput;

  output.position = vec4f(VERTICES[index], 0.0, 1.0);

  return output;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4f {
  return vec4f(in.position.x / 1000.0, in.position.y / 1000.0, 0.0, 1.0);
}
