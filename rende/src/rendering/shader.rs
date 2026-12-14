use anyhow::Context;

pub struct Shader<'a, 'b> {
  label: Option<&'a str>,
  source: &'a str,
  device: &'b wgpu::Device,
}

impl<'a, 'b> Shader<'a, 'b> {
  /// Only accepts WGSL source
  pub fn new(device: &'b wgpu::Device, label: Option<&'a str>, source: &'a str) -> Self {
    Self {
      label,
      source,
      device,
    }
  }

  pub fn compile(self) -> anyhow::Result<wgpu::ShaderModule> {
    let module = naga::front::wgsl::parse_str(self.source)
      .with_context(|| format!("Failed to parse shader with label: {:?}", self.label))?;

    let mut validator = naga::valid::Validator::new(
      naga::valid::ValidationFlags::default(),
      naga::valid::Capabilities::default(),
    );

    validator
      .validate(&module)
      .with_context(|| format!("Failed to validate shader with label: {:?}", self.label))?;

    let shader = self
      .device
      .create_shader_module(wgpu::ShaderModuleDescriptor {
        label: self.label,
        source: wgpu::ShaderSource::Wgsl(self.source.into()),
      });

    Ok(shader)
  }
}
