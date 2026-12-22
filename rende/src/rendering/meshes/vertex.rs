use wgpu::VertexFormat;

#[derive(Clone, Hash, PartialEq, Eq)]
pub struct VertexLayout {
  attributes: Vec<wgpu::VertexAttribute>,
  semantics: Vec<AttributeSemantic>,
  stride: u64,
}

impl VertexLayout {
  // TODO: enum errors
  fn new(mut attributes: Vec<VertexAttribute>) -> Result<Self, String> {
    if attributes.is_empty() {
      return Ok(Self {
        attributes: Vec::new(),
        semantics: Vec::new(),
        stride: 0,
      });
    };

    Self::validate(&attributes)?;

    attributes.sort_by_key(|attribute| attribute.location);

    let last_attribute = attributes.last().unwrap();

    let stride = last_attribute.offset + last_attribute.format.size();

    let (semantics, attributes): (Vec<_>, Vec<_>) = attributes
      .into_iter()
      .map(|attribute| (attribute.semantic, wgpu::VertexAttribute::from(attribute)))
      .unzip();

    Ok(Self {
      attributes,
      semantics,
      stride,
    })
  }

  pub fn stride(&self) -> u64 {
    self.stride
  }

  pub fn attribute(&self, semantic: &AttributeSemantic) -> Option<&wgpu::VertexAttribute> {
    self
      .semantics
      .iter()
      .position(|s| s == semantic)
      .and_then(|index| self.attributes.get(index))
  }

  pub fn has_attribute(&self, semantic: &AttributeSemantic) -> bool {
    self.attribute(semantic).is_some()
  }

  /// Returns a slice of the vertex attributes, sorted by location
  pub fn attributes(&self) -> &[wgpu::VertexAttribute] {
    &self.attributes
  }

  pub fn as_wgpu_layout(&self) -> Option<wgpu::VertexBufferLayout<'_>> {
    if self.attributes.is_empty() {
      None
    } else {
      Some(wgpu::VertexBufferLayout {
        attributes: self.attributes(),
        array_stride: self.stride,
        step_mode: wgpu::VertexStepMode::Vertex,
      })
    }
  }

  // TODO
  fn validate(_attributes: &[VertexAttribute]) -> Result<(), String> {
    Ok(())
  }
}

#[derive(Default)]
pub struct VertexLayoutBuilder {
  attributes: Vec<VertexAttribute>,
  next_location: u32,
  next_offset: u64,
}

impl VertexLayoutBuilder {
  pub fn new() -> Self {
    Self {
      attributes: Vec::new(),
      next_location: 0,
      next_offset: 0,
    }
  }

  pub fn position(&mut self, format: VertexFormat) -> &mut Self {
    self.add_attribute(format, AttributeSemantic::Position);

    self
  }

  pub fn normal(&mut self, format: VertexFormat) -> &mut Self {
    self.add_attribute(format, AttributeSemantic::Normal);

    self
  }

  pub fn uv(&mut self, format: VertexFormat) -> &mut Self {
    self.add_attribute(format, AttributeSemantic::UV);

    self
  }

  pub fn add_attribute(&mut self, format: VertexFormat, semantic: AttributeSemantic) {
    self.attributes.push(VertexAttribute {
      semantic,
      format,
      offset: self.next_offset,
      location: self.next_location,
    });

    self.next_location += 1;
    self.next_offset += format.size();
  }

  pub fn into_vertex_layout(self) -> VertexLayout {
    // TODO: validate
    VertexLayout::new(self.attributes).unwrap()
  }
}

impl From<VertexAttribute> for wgpu::VertexAttribute {
  fn from(value: VertexAttribute) -> Self {
    wgpu::VertexAttribute {
      shader_location: value.location,
      format: value.format,
      offset: value.offset,
    }
  }
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub struct VertexAttribute {
  pub(crate) semantic: AttributeSemantic,
  pub(crate) format: VertexFormat,
  pub(crate) offset: u64,
  pub(crate) location: u32,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq, Debug)]
pub enum AttributeSemantic {
  Position,
  Normal,
  UV,
}
