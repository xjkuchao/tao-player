use super::BG_PRIMARY;
use crate::app::Message;
use crate::player::DecodedFrame;
use iced::wgpu;
use iced::widget::shader::{self};
use iced::widget::svg;
use iced::{mouse, Background, Element, Fill, Rectangle};
use std::sync::Arc;

/// 视频渲染 Program, 持有当前帧数据
pub struct VideoProgram {
    pub frame: Option<Arc<DecodedFrame>>,
}

/// 记录上次上传到 GPU 的帧分辨率
#[derive(Default)]
pub struct VideoState;

/// 携带帧数据的 Primitive, 每帧创建
#[derive(Debug)]
pub struct VideoFramePrimitive {
    frame: Arc<DecodedFrame>,
}

/// 持有 wgpu 渲染管线资源, 全局只创建一次
pub struct VideoFramePipeline {
    render_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    tex_y: Option<wgpu::Texture>,
    tex_u: Option<wgpu::Texture>,
    tex_v: Option<wgpu::Texture>,
    bind_group: Option<wgpu::BindGroup>,
    current_size: (u32, u32),
}

impl shader::Pipeline for VideoFramePipeline {
    fn new(device: &wgpu::Device, _queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("yuv_to_rgb"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/yuv_to_rgb.wgsl").into()),
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("video_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("video_bind_group_layout"),
            entries: &[
                tex_binding_entry(0),
                tex_binding_entry(1),
                tex_binding_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("video_pipeline_layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("video_pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            render_pipeline,
            bind_group_layout,
            sampler,
            tex_y: None,
            tex_u: None,
            tex_v: None,
            bind_group: None,
            current_size: (0, 0),
        }
    }
}

fn tex_binding_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn create_r8_texture(device: &wgpu::Device, label: &str, width: u32, height: u32) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

fn upload_plane(
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    data: &[u8],
    linesize: usize,
    width: u32,
    height: u32,
) {
    if data.is_empty() || width == 0 || height == 0 {
        return;
    }

    // 如果 linesize == width, 可以直接上传整块; 否则逐行拷贝
    if linesize == width as usize {
        let needed = (width * height) as usize;
        let actual = data.len().min(needed);
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &data[..actual],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    } else {
        // linesize > width: 逐行上传, 跳过行尾 padding
        let mut packed = Vec::with_capacity((width * height) as usize);
        for row in 0..height as usize {
            let start = row * linesize;
            let end = start + width as usize;
            if end <= data.len() {
                packed.extend_from_slice(&data[start..end]);
            }
        }
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &packed,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(width),
                rows_per_image: Some(height),
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
    }
}

impl shader::Primitive for VideoFramePrimitive {
    type Pipeline = VideoFramePipeline;

    fn prepare(
        &self,
        pipeline: &mut Self::Pipeline,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _bounds: &Rectangle,
        _viewport: &shader::Viewport,
    ) {
        let f = &self.frame;
        let w = f.width;
        let h = f.height;
        let uv_w = w / 2;
        let uv_h = h / 2;

        // 分辨率变化时重建纹理
        if (w, h) != pipeline.current_size {
            let tex_y = create_r8_texture(device, "tex_y", w, h);
            let tex_u = create_r8_texture(device, "tex_u", uv_w, uv_h);
            let tex_v = create_r8_texture(device, "tex_v", uv_w, uv_h);

            let view_y = tex_y.create_view(&Default::default());
            let view_u = tex_u.create_view(&Default::default());
            let view_v = tex_v.create_view(&Default::default());

            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("video_bind_group"),
                layout: &pipeline.bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view_y),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&view_u),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(&view_v),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&pipeline.sampler),
                    },
                ],
            });

            pipeline.tex_y = Some(tex_y);
            pipeline.tex_u = Some(tex_u);
            pipeline.tex_v = Some(tex_v);
            pipeline.bind_group = Some(bind_group);
            pipeline.current_size = (w, h);
        }

        // 上传 YUV 平面数据
        if let Some(tex) = &pipeline.tex_y {
            upload_plane(queue, tex, &f.y_data, f.y_linesize, w, h);
        }
        if let Some(tex) = &pipeline.tex_u {
            upload_plane(queue, tex, &f.u_data, f.u_linesize, uv_w, uv_h);
        }
        if let Some(tex) = &pipeline.tex_v {
            upload_plane(queue, tex, &f.v_data, f.v_linesize, uv_w, uv_h);
        }
    }

    fn draw(&self, pipeline: &Self::Pipeline, render_pass: &mut wgpu::RenderPass<'_>) -> bool {
        if let Some(bind_group) = &pipeline.bind_group {
            render_pass.set_pipeline(&pipeline.render_pipeline);
            render_pass.set_bind_group(0, bind_group, &[]);
            render_pass.draw(0..3, 0..1);
            true
        } else {
            false
        }
    }
}

impl shader::Program<Message> for VideoProgram {
    type State = VideoState;
    type Primitive = VideoFramePrimitive;

    fn draw(
        &self,
        _state: &Self::State,
        _cursor: mouse::Cursor,
        _bounds: Rectangle,
    ) -> Self::Primitive {
        VideoFramePrimitive {
            frame: self.frame.clone().unwrap_or_else(|| {
                Arc::new(DecodedFrame {
                    y_data: Arc::new(vec![16; 8 * 8]),
                    u_data: Arc::new(vec![128; 4 * 4]),
                    v_data: Arc::new(vec![128; 4 * 4]),
                    y_linesize: 8,
                    u_linesize: 4,
                    v_linesize: 4,
                    width: 8,
                    height: 8,
                    pts: 0.0,
                })
            }),
        }
    }
}

/// 视频区域: 有帧时渲染 shader, 无帧时显示占位符
pub fn view(frame: &Option<Arc<DecodedFrame>>) -> Element<'static, Message> {
    if frame.is_some() {
        let program = VideoProgram {
            frame: frame.clone(),
        };
        iced::widget::shader(program)
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        placeholder()
    }
}

fn placeholder() -> Element<'static, Message> {
    let logo_handle = svg::Handle::from_memory(include_bytes!("../../assets/logo_transparent.svg"));
    let logo = svg(logo_handle)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .content_fit(iced::ContentFit::Contain);

    iced::widget::container(
        iced::widget::container(logo)
            .max_width(320)
            .max_height(320)
            .center(Fill),
    )
    .width(Fill)
    .height(Fill)
    .center(Fill)
    .padding(iced::Padding {
        top: 46.0,
        right: 40.0,
        bottom: 130.0,
        left: 40.0,
    })
    .style(|_theme| iced::widget::container::Style {
        background: Some(Background::Color(BG_PRIMARY)),
        ..Default::default()
    })
    .into()
}
