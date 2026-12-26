use std::ops::Deref;

use anyhow::{Context, anyhow};

#[derive(Debug)]
pub struct Texture {
  pub raw: wgpu::Texture,
}

// TODO: mips, multisampling, texture arrays
impl Texture {
  pub fn new(
    device: impl Deref<Target = wgpu::Device>,
    descriptor: wgpu::TextureDescriptor,
  ) -> Self {
    let raw = device.create_texture(&descriptor);

    Self { raw }
  }

  pub fn multisampled(&self) -> bool {
    self.raw.sample_count() > 1
  }

  pub fn write(&self, device: &wgpu::Device, contents: &[u8]) {
    device.queue().write_texture(
      wgpu::TexelCopyTextureInfo {
        texture: &self.raw,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      contents,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        // TODO: depends on format
        bytes_per_row: Some(4 * self.width()),
        rows_per_image: Some(self.height()),
      },
      self.raw.size(),
    );
  }

  pub fn width(&self) -> u32 {
    self.raw.width()
  }

  pub fn height(&self) -> u32 {
    self.raw.height()
  }
}

pub struct TextureBuilder<'a> {
  label: Option<&'a str>,
  width: u32,
  height: u32,
  layers: u32,
  mips: u32,
  samples: u32,
  dimensions: u8,
  format: Option<wgpu::TextureFormat>,
  usages: wgpu::TextureUsages,
  texture_binding_view_dimension: Option<wgpu::TextureViewDimension>,
  data: Vec<u8>,
  // TODO: view formats
}

impl<'a> TextureBuilder<'a> {
  pub fn new() -> Self {
    Self {
      label: None,
      width: 0,
      height: 0,
      layers: 1,
      mips: 1,
      samples: 1,
      dimensions: 2,
      format: None,
      usages: wgpu::TextureUsages::empty(),
      texture_binding_view_dimension: None,
      data: Vec::new(),
    }
  }

  pub fn label(mut self, label: &'a str) -> Self {
    self.label = Some(label);

    self
  }

  pub fn width(mut self, width: u32) -> Self {
    self.width = width;

    self
  }

  pub fn height(mut self, height: u32) -> Self {
    self.height = height;

    self
  }

  pub fn layers(mut self, layers: u32) -> Self {
    self.layers = layers;

    self
  }

  pub fn mips(mut self, mips: u32) -> Self {
    self.mips = mips;

    self
  }

  pub fn samples(mut self, samples: u32) -> Self {
    self.samples = samples;

    self
  }

  pub fn dimensions(mut self, dimensions: u8) -> Self {
    self.dimensions = dimensions;

    self
  }

  pub fn format(mut self, format: wgpu::TextureFormat) -> Self {
    self.format = Some(format);

    self
  }

  pub fn usages(mut self, usages: wgpu::TextureUsages) -> Self {
    self.usages = usages;

    self
  }

  pub fn texture_binding_view_dimension(
    mut self,
    texture_binding_view_dimension: wgpu::TextureViewDimension,
  ) -> Self {
    self.texture_binding_view_dimension = Some(texture_binding_view_dimension);

    self
  }

  pub fn data(mut self, data: Vec<u8>) -> Self {
    self.data = data;

    self
  }

  pub fn build(self, device: impl Deref<Target = wgpu::Device>) -> anyhow::Result<Texture> {
    self.validate().with_context(|| {
      format!(
        "TextureBuilder::build validation failed for Texture with label: {:?}",
        self.label
      )
    })?;

    let descriptor = wgpu::TextureDescriptor {
      label: self.label,
      size: wgpu::Extent3d {
        width: self.width,
        height: self.height,
        depth_or_array_layers: self.layers,
      },
      mip_level_count: self.mips,
      sample_count: self.samples,
      dimension: if self.dimensions == 1 {
        wgpu::TextureDimension::D1
      } else if self.dimensions == 2 {
        wgpu::TextureDimension::D2
      } else {
        wgpu::TextureDimension::D3
      },
      format: self.format.unwrap(),
      usage: self.usages,
      view_formats: &[],
      texture_binding_view_dimension: self.texture_binding_view_dimension,
    };

    let texture = Texture::new(device.deref(), descriptor);

    texture.write(device.deref(), &self.data);

    Ok(texture)
  }

  pub fn validate(&self) -> anyhow::Result<()> {
    if self.width == 0 || self.height == 0 || self.layers == 0 {
      return Err(anyhow!(
        "Texture dimensions must be greater than 0. Current dimensions are {}x{}x{}",
        self.width,
        self.height,
        self.layers
      ));
    };

    if self.mips == 0 {
      return Err(anyhow!("Mip count must be at least 1"));
    };

    if self.samples == 0 {
      return Err(anyhow!("Sample count must be at least 1"));
    };

    if self.dimensions == 0 || self.dimensions > 3 {
      return Err(anyhow!("Texture dimension must be 1, 2, or 3"));
    };

    if self.format.is_none() {
      return Err(anyhow!("Texture format must be set"));
    };

    if self.usages.is_empty() {
      return Err(anyhow!("No texture usages set"));
    }

    Ok(())
  }

  pub fn from_image(raw: &[u8]) -> anyhow::Result<Self> {
    let image = image::ImageReader::new(std::io::Cursor::new(raw))
      .with_guessed_format()?
      .decode()?
      .to_rgba8();

    Ok(
      Self::new()
        .width(image.width())
        .height(image.height())
        // TODO: customisable formats and usages
        .format(wgpu::TextureFormat::Rgba8UnormSrgb)
        .usages(wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST)
        .data(image.into_raw()),
    )
  }

  /// Creates a 1x1 texture from the provided `rbg` values. `r`, `g`, and `b` should be in the
  /// range [0, 255]
  pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
    let data: Vec<u8> = vec![r, g, b, 255];

    Self::new()
      .width(1)
      .height(1)
      // TODO: customisable formats and usages
      .format(wgpu::TextureFormat::Rgba8UnormSrgb)
      .usages(wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST)
      .data(data)
  }
}

impl<'a> Default for TextureBuilder<'a> {
  fn default() -> Self {
    Self::new()
  }
}
