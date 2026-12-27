use hashbrown::hash_map::Entry;
use naga::FastHashMap;

use crate::{
  managers::{AssetHandle, AssetManager},
  rendering::{
    Texture,
    materials::Material,
    meshes::{GpuMesh, MeshRenderer, WindingDirection, vertex::VertexLayout},
  },
};

pub struct RenderPipelineManager {
  pipelines: FastHashMap<RenderPipelineConfig, wgpu::RenderPipeline>,
  shaders: FastHashMap<ShaderId, wgpu::ShaderModule>,
  bind_groups: FastHashMap<RenderPipelineConfig, (wgpu::BindGroupLayout, wgpu::BindGroup)>,
  texture_format: wgpu::TextureFormat,
}

impl RenderPipelineManager {
  pub fn new(texture_format: wgpu::TextureFormat) -> Self {
    Self {
      pipelines: FastHashMap::default(),
      shaders: FastHashMap::default(),
      bind_groups: FastHashMap::default(),
      texture_format,
    }
  }

  pub fn pipeline_config(
    mesh_renderer: &MeshRenderer,
    mesh: &GpuMesh,
    material: &dyn Material,
  ) -> anyhow::Result<RenderPipelineConfig> {
    let shader_id = material.shader_id();
    let bind_group_id = material.bind_group_id();

    Ok(RenderPipelineConfig {
      shader: shader_id,
      bind_group_layout: bind_group_id,
      // TODO: don't clone every time
      vertex_layout: mesh.data.vertex_layout.clone(),
      textures: material.textures_used(),
      samplers: material.samplers_used(),
      winding_direction: mesh_renderer.winding_direction,
    })
  }

  pub fn get_or_create_from_material(
    &mut self,
    material: &dyn Material,
    mesh_renderer: &MeshRenderer,
    mesh: &GpuMesh,
    device: &wgpu::Device,
    asset_manager: &AssetManager,
  ) -> anyhow::Result<Option<(&wgpu::RenderPipeline, &wgpu::BindGroup)>> {
    let config = Self::pipeline_config(mesh_renderer, mesh, material)?;

    let shader_entry = self.shaders.entry(config.shader);
    if let Entry::Vacant(entry) = shader_entry {
      entry.insert(material.shader().compile(device)?);
    }

    if !self.bind_groups.contains_key(&config) {
      let layout = device.create_bind_group_layout(&material.bind_group_layout_descriptor());
      let bind_group = material.bind_group(device, &layout, asset_manager);

      match bind_group {
        Some(bind_group) => self
          .bind_groups
          .insert(config.clone(), (layout, bind_group)),
        None => return Ok(None),
      };
    };

    self.get_or_create_from_config(config, device).map(Some)
  }

  pub fn get_or_create_from_config(
    &mut self,
    config: RenderPipelineConfig,
    device: &wgpu::Device,
  ) -> anyhow::Result<(&wgpu::RenderPipeline, &wgpu::BindGroup)> {
    if !self.pipelines.contains_key(&config) {
      let pipeline = self.create(device, &config)?;

      self.pipelines.insert(config.clone(), pipeline);
    }

    let pipeline = self.pipelines.get(&config).unwrap();
    let bind_group = &self.bind_groups.get(&config).unwrap().1;

    Ok((pipeline, bind_group))
  }

  fn create(
    &self,
    device: &wgpu::Device,
    config: &RenderPipelineConfig,
  ) -> anyhow::Result<wgpu::RenderPipeline> {
    let shader = self.shaders.get(&config.shader).ok_or(anyhow::anyhow!(
      "Shader with ID \"{}\" not found",
      config.shader.0
    ))?;

    let bind_group_layout_0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: None,
      entries: &[
        wgpu::BindGroupLayoutEntry {
          binding: 0,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
          },
          count: None,
        },
        wgpu::BindGroupLayoutEntry {
          binding: 1,
          visibility: wgpu::ShaderStages::VERTEX,
          ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: true,
            min_binding_size: None,
          },
          count: None,
        },
      ],
    });

    let (bind_group_layout_1, _) = self.bind_groups.get(config).ok_or(anyhow::anyhow!(
      "Bind group layout with ID \"{}\" not found",
      config.bind_group_layout.0
    ))?;

    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
      label: Some(config.bind_group_layout.0),
      bind_group_layouts: &[Some(&bind_group_layout_0), Some(bind_group_layout_1)],
      immediate_size: 0,
    });

    Ok(
      device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        // TODO: add label
        label: None,
        layout: Some(&pipeline_layout),
        vertex: wgpu::VertexState {
          module: shader,
          entry_point: Some("vs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          buffers: &[config.vertex_layout.as_wgpu_layout()],
        },
        fragment: Some(wgpu::FragmentState {
          module: shader,
          entry_point: Some("fs_main"),
          compilation_options: wgpu::PipelineCompilationOptions::default(),
          targets: &[Some(wgpu::ColorTargetState {
            format: self.texture_format,
            blend: Some(wgpu::BlendState::REPLACE),
            write_mask: wgpu::ColorWrites::ALL,
          })],
        }),
        primitive: wgpu::PrimitiveState {
          topology: wgpu::PrimitiveTopology::TriangleList,
          strip_index_format: None,
          front_face: config.winding_direction.into(),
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
  shader: ShaderId,
  bind_group_layout: BindGroupLayoutId,
  vertex_layout: VertexLayout,
  textures: Vec<AssetHandle<Texture>>,
  samplers: Vec<AssetHandle<wgpu::Sampler>>,
  winding_direction: WindingDirection,
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct ShaderId(pub &'static str);
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct BindGroupLayoutId(pub &'static str);
