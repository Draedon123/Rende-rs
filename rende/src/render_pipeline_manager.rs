use std::collections::{HashMap, hash_map::Entry};

use crate::rendering::materials::Material;

#[derive(Default)]
pub struct RenderPipelineManager {
  pipelines: HashMap<RenderPipelineConfig, wgpu::RenderPipeline>,
}

impl RenderPipelineManager {
  pub fn new() -> Self {
    Self {
      pipelines: HashMap::default(),
    }
  }

  pub fn pipeline_config(
    material: &dyn Material,
    device: &wgpu::Device,
  ) -> anyhow::Result<RenderPipelineConfig> {
    let shader = material.shader().compile(device)?;
    let bind_group_layout_descriptor = material.bind_group_layout_descriptor();
    let bind_group_layout = device.create_bind_group_layout(&bind_group_layout_descriptor);

    Ok(RenderPipelineConfig {
      shader,
      bind_group_layout,
    })
  }

  pub fn get_or_create_from_material(
    &mut self,
    material: &dyn Material,
    device: &wgpu::Device,
  ) -> anyhow::Result<&wgpu::RenderPipeline> {
    let config = Self::pipeline_config(material, device)?;

    self.get_or_create_from_config(config, device)
  }

  pub fn get_or_create_from_config(
    &mut self,
    config: RenderPipelineConfig,
    device: &wgpu::Device,
  ) -> anyhow::Result<&wgpu::RenderPipeline> {
    let entry = self.pipelines.entry(config.clone());
    if let Entry::Vacant(entry) = entry {
      let pipeline = Self::create(device, &config)?;

      entry.insert(pipeline);
    }

    Ok(self.pipelines.get(&config).unwrap())
  }

  fn create(
    device: &wgpu::Device,
    config: &RenderPipelineConfig,
  ) -> anyhow::Result<wgpu::RenderPipeline> {
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      // TODO: add label
      label: None,
      bind_group_layouts: &[Some(&config.bind_group_layout)],
      immediate_size: 0,
    });

    Ok(
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        // TODO: add label
        label: None,
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
          module: &config.shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[Some(wgpu::VertexBufferLayout {
            // TODO: use custom-built VertexBufferLayout struct to populate this
            attributes: &[
              wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: 0,
                shader_location: 0,
              },
              wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x3,
                offset: size_of::<f32>() as u64 * 3,
                shader_location: 1,
              },
              wgpu::VertexAttribute {
                format: wgpu::VertexFormat::Float32x2,
                offset: size_of::<f32>() as u64 * 6,
                shader_location: 2,
              },
            ],
            array_stride: size_of::<f32>() as u64 * 8,
            step_mode: wgpu::VertexStepMode::Vertex,
          })],
        },
        fragment: Some(wgpu::FragmentState {
          module: &config.shader,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(wgpu::ColorTargetState {
            // TODO: custom format
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
          })],
        }),
        primitive: wgpu::PrimitiveState {
          topology: wgpu::PrimitiveTopology::TriangleList,
          strip_index_format: None,
          front_face: wgpu::FrontFace::Ccw,
          cull_mode: Some(wgpu::Face::Back),
          unclipped_depth: false,
          polygon_mode: wgpu::PolygonMode::Fill,
          conservative: false,
        },
        depth_stencil: Some(wgpu::DepthStencilState {
          format: wgpu::TextureFormat::Depth32Float,
          depth_write_enabled: Some(true),
          depth_compare: Some(wgpu::CompareFunction::Less),
          stencil: wgpu::StencilState::default(),
          bias: wgpu::DepthBiasState::default(),
        }),
        multisample: wgpu::MultisampleState {
          count: 1,
          mask: !0,
          alpha_to_coverage_enabled: false,
        },
        multiview_mask: None,
        cache: None,
      }),
    )
  }
}

#[derive(Clone, Hash, PartialEq, Eq)]
pub struct RenderPipelineConfig {
  shader: wgpu::ShaderModule,
  bind_group_layout: wgpu::BindGroupLayout,
}
