pub struct VertexLayout {
  // TODO: hashmap?
  attributes: Vec<VertexAttribute>,
  stride: u64,
}

impl VertexLayout {
  // TODO: enum errors
  fn new(mut attributes: Vec<VertexAttribute>) -> Result<Self, String> {
    Self::validate(&attributes)?;

    attributes.sort_by_key(|attribute| attribute.location);

    let largest_alignment = attributes
      .iter()
      .fold(0u64, |max, current| max.max(current.format.alignment()));
    let last_location = attributes.last().unwrap().location;

    let stride = (last_location as u64).next_multiple_of(largest_alignment);

    Ok(Self { attributes, stride })
  }

  pub fn stride(&self) -> u64 {
    self.stride
  }

  pub fn attribute(&self, semantic: &AttributeSemantic) -> Option<&VertexAttribute> {
    self
      .attributes
      .iter()
      .find(|attribute| attribute.semantic == *semantic)
  }

  pub fn has_attribute(&self, semantic: &AttributeSemantic) -> bool {
    self.attribute(semantic).is_some()
  }

  /// Returns a slice of the attributes, sorted by location
  pub fn attributes(&self) -> &[VertexAttribute] {
    &self.attributes
  }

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

  pub fn add_attribute(&mut self, format: VertexFormat, semantic: AttributeSemantic) {
    self.next_offset = self.next_offset.next_multiple_of(format.alignment());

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

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub struct VertexAttribute {
  pub(crate) semantic: AttributeSemantic,
  pub(crate) format: VertexFormat,
  pub(crate) offset: u64,
  pub(crate) location: u32,
}

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub enum AttributeSemantic {
  Position,
  Normal,
}

// TODO: support every format
#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub enum VertexFormat {
  Float32,
  Float32x2,
  Float32x3,
  Float32x4,

  Uint32,
  Uint32x2,
  Uint32x3,
  Uint32x4,

  Sint32,
  Sint32x2,
  Sint32x3,
  Sint32x4,

  Unorm8x4,
  Snorm8x4,
}

impl VertexFormat {
  pub fn size(&self) -> u64 {
    match self {
      Self::Uint32 | Self::Sint32 | Self::Float32 => 4,
      Self::Uint32x2 | Self::Sint32x2 | Self::Float32x2 => 8,
      Self::Uint32x3 | Self::Sint32x3 | Self::Float32x3 => 12,
      Self::Uint32x4 | Self::Sint32x4 | Self::Float32x4 => 16,
      Self::Unorm8x4 | Self::Snorm8x4 => 4,
    }
  }

  pub fn alignment(&self) -> u64 {
    match self {
      Self::Uint32 | Self::Sint32 | Self::Float32 => 4,
      Self::Uint32x2 | Self::Sint32x2 | Self::Float32x2 => 8,
      Self::Uint32x3 | Self::Sint32x3 | Self::Float32x3 => 16,
      Self::Uint32x4 | Self::Sint32x4 | Self::Float32x4 => 16,
      Self::Unorm8x4 | Self::Snorm8x4 => 4,
    }
  }
}
