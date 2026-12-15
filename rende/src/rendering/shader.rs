use anyhow::Context;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
pub struct Shader<'a> {
  label: Option<&'a str>,
  source: &'a str,
}

impl<'a> Shader<'a> {
  /// Only accepts WGSL source
  pub fn new(label: Option<&'a str>, source: &'a str) -> Self {
    Self { label, source }
  }

  pub fn compile(self, device: &wgpu::Device) -> anyhow::Result<wgpu::ShaderModule> {
    let module = naga::front::wgsl::parse_str(self.source)
      .with_context(|| format!("Failed to parse shader with label: {:?}", self.label))?;

    let mut validator = naga::valid::Validator::new(
      naga::valid::ValidationFlags::default(),
      naga::valid::Capabilities::default(),
    );

    validator
      .validate(&module)
      .with_context(|| format!("Failed to validate shader with label: {:?}", self.label))?;

    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
      label: self.label,
      source: wgpu::ShaderSource::Wgsl(self.source.into()),
    });

    Ok(shader)
  }
}
