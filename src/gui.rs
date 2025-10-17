use crate::egui_shaders;
use crate::vertex::EguiVertex;
use egui_winit::State as EguiWinitState;
use std::collections::HashMap;
use std::sync::Arc;
use vulkano::buffer::{Buffer, BufferCreateInfo, BufferUsage};
use vulkano::command_buffer::{AutoCommandBufferBuilder, CommandBufferUsage, PrimaryAutoCommandBuffer};
use vulkano::descriptor_set::{DescriptorSet, WriteDescriptorSet};
use vulkano::descriptor_set::allocator::StandardDescriptorSetAllocator;
use vulkano::device::{Device, Queue};
use vulkano::format::Format;
use vulkano::image::view::ImageView;
use vulkano::image::{Image, ImageCreateInfo, ImageType, ImageUsage};
use vulkano::memory::allocator::{AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator};
use vulkano::pipeline::graphics::color_blend::{AttachmentBlend, ColorBlendAttachmentState, ColorBlendState};
use vulkano::pipeline::graphics::input_assembly::InputAssemblyState;
use vulkano::pipeline::graphics::multisample::MultisampleState;
use vulkano::pipeline::graphics::rasterization::RasterizationState;
use vulkano::pipeline::graphics::vertex_input::VertexDefinition;
use vulkano::pipeline::graphics::viewport::{Scissor, Viewport, ViewportState};
use vulkano::pipeline::DynamicState;
use vulkano::pipeline::graphics::GraphicsPipelineCreateInfo;
use vulkano::pipeline::layout::PipelineDescriptorSetLayoutCreateInfo;
use vulkano::pipeline::{GraphicsPipeline, Pipeline, PipelineBindPoint, PipelineLayout, PipelineShaderStageCreateInfo};
use vulkano::render_pass::Subpass;
use vulkano::image::sampler::{Sampler, SamplerCreateInfo, Filter, SamplerAddressMode, SamplerMipmapMode};
use winit::event::WindowEvent;
use winit::window::Window;
use vulkano::pipeline::graphics::vertex_input::Vertex;

pub struct GuiRenderer {
    context: egui::Context,
    state: EguiWinitState,
    pipeline: Arc<GraphicsPipeline>,
    sampler: Arc<Sampler>,
    textures: HashMap<egui::TextureId, Arc<ImageView>>,
    device: Arc<Device>,
    queue: Arc<Queue>,
    memory_allocator: Arc<StandardMemoryAllocator>,
    descriptor_set_allocator: Arc<StandardDescriptorSetAllocator>,
    pub vertex_count: u32,
}

impl GuiRenderer {
    pub fn new(
        window: &Window,
        device: Arc<Device>,
        queue: Arc<Queue>,
        memory_allocator: Arc<StandardMemoryAllocator>,
        render_pass: Arc<vulkano::render_pass::RenderPass>,
        swapchain_format: Format,
    ) -> Self {
        let context = egui::Context::default();
        let viewport_id = context.viewport_id();
        
        let state = EguiWinitState::new(
            context.clone(),
            viewport_id,
            window,
            None,
            None,
            None,
        );

        // Create pipeline for egui rendering
        let vs = egui_shaders::load_egui_vertex_shader(device.clone());
        let fs = egui_shaders::load_egui_fragment_shader(device.clone());

        let vs_entry = vs.entry_point("main").unwrap();
        let fs_entry = fs.entry_point("main").unwrap();

        let vertex_input_state = EguiVertex::per_vertex().definition(&vs_entry).unwrap();

        let stages = [
            PipelineShaderStageCreateInfo::new(vs_entry),
            PipelineShaderStageCreateInfo::new(fs_entry),
        ];

        let layout = PipelineLayout::new(
            device.clone(),
            PipelineDescriptorSetLayoutCreateInfo::from_stages(&stages)
                .into_pipeline_layout_create_info(device.clone())
                .unwrap(),
        )
        .unwrap();

        let subpass = Subpass::from(render_pass, 0).unwrap();

        let pipeline = GraphicsPipeline::new(
            device.clone(),
            None,
            GraphicsPipelineCreateInfo {
                stages: stages.into_iter().collect(),
                vertex_input_state: Some(vertex_input_state),
                input_assembly_state: Some(InputAssemblyState::default()),
                viewport_state: Some(ViewportState {
                    viewports: [Viewport {
                        offset: [0.0, 0.0],
                        extent: [1.0, 1.0],
                        depth_range: 0.0..=1.0,
                    }].into_iter().collect(),
                    scissors: [Scissor {
                        offset: [0, 0],
                        extent: [1, 1],
                    }].into_iter().collect(),
                    ..Default::default()
                }),
                rasterization_state: Some(RasterizationState::default()),
                multisample_state: Some(MultisampleState::default()),
                color_blend_state: Some(ColorBlendState::with_attachment_states(
                    subpass.num_color_attachments(),
                    ColorBlendAttachmentState {
                        blend: Some(AttachmentBlend::alpha()),
                        ..Default::default()
                    },
                )),
                dynamic_state: [DynamicState::Viewport, DynamicState::Scissor].into_iter().collect(),
                subpass: Some(subpass.into()),
                ..GraphicsPipelineCreateInfo::layout(layout)
            },
        )
        .unwrap();

        let sampler = Sampler::new(
            device.clone(),
            SamplerCreateInfo {
                mag_filter: Filter::Linear,
                min_filter: Filter::Linear,
                address_mode: [SamplerAddressMode::ClampToEdge; 3],
                mipmap_mode: SamplerMipmapMode::Linear,
                ..Default::default()
            },
        )
        .unwrap();

        let descriptor_set_allocator = Arc::new(StandardDescriptorSetAllocator::new(
            device.clone(),
            Default::default(),
        ));

        Self {
            context,
            state,
            pipeline,
            sampler,
            textures: HashMap::new(),
            device,
            queue,
            memory_allocator,
            descriptor_set_allocator,
            vertex_count: 0,
        }
    }

    pub fn handle_event(&mut self, window: &Window, event: &WindowEvent) -> egui_winit::EventResponse {
        self.state.on_window_event(window, event)
    }

    pub fn render(
        &mut self,
        window: &Window,
        builder: &mut AutoCommandBufferBuilder<PrimaryAutoCommandBuffer>,
        viewport: &Viewport,
    ) {
        let raw_input = self.state.take_egui_input(window);
        
        let full_output = self.context.run(raw_input, |ctx| {
            egui::Window::new("Polygon Modeler")
                .default_width(250.0)
                .show(ctx, |ui| {
                    ui.heading("Mesh Info");
                    ui.label(format!("Vertices: {}", self.vertex_count));
                    
                    ui.separator();
                    
                    ui.heading("Tools");
                    if ui.button("Extrude").clicked() {
                        println!("Extrude clicked!");
                    }
                    
                    if ui.button("Subdivide").clicked() {
                        println!("Subdivide clicked!");
                    }
                    
                    ui.separator();
                    
                    ui.heading("View");
                    ui.label("Camera controls coming soon...");
                });
        });

        self.state.handle_platform_output(window, full_output.platform_output);

        // Handle texture updates
        for (id, image_delta) in &full_output.textures_delta.set {
            self.update_texture(*id, image_delta);
        }

        // Render egui meshes
        let clipped_primitives = self.context.tessellate(full_output.shapes, full_output.pixels_per_point);
        
        if !clipped_primitives.is_empty() {
            for egui::ClippedPrimitive { clip_rect, primitive } in clipped_primitives {
                match primitive {
                    egui::epaint::Primitive::Mesh(mesh) => {
                        self.render_mesh(builder, viewport, &mesh, &clip_rect);
                    }
                    _ => {
                        // Handle other primitive types if needed
                    }
                }
            }
        }

        // Free textures
        for id in &full_output.textures_delta.free {
            self.textures.remove(id);
        }
    }

    fn update_texture(&mut self, id: egui::TextureId, delta: &egui::epaint::ImageDelta) {
        let data = match &delta.image {
            egui::ImageData::Color(image) => {
                let pixels: Vec<u8> = image.pixels.iter()
                    .flat_map(|color| {
                        [
                            (color.r() as f32 * 255.0) as u8,
                            (color.g() as f32 * 255.0) as u8,
                            (color.b() as f32 * 255.0) as u8,
                            (color.a() as f32 * 255.0) as u8,
                        ]
                    })
                    .collect();
                (pixels, [image.width() as u32, image.height() as u32])
            }
            egui::ImageData::Font(image) => {
                let pixels: Vec<u8> = image.pixels.iter()
                    .flat_map(|alpha| [255, 255, 255, (alpha * 255.0) as u8])
                    .collect();
                (pixels, [image.width() as u32, image.height() as u32])
            }
        };

        let (pixels, size) = data;

        // Create image
        let image = Image::new(
            self.memory_allocator.clone(),
            ImageCreateInfo {
                image_type: ImageType::Dim2d,
                format: Format::R8G8B8A8_UNORM,
                extent: [size[0], size[1], 1],
                usage: ImageUsage::TRANSFER_DST | ImageUsage::SAMPLED,
                ..Default::default()
            },
            AllocationCreateInfo {
                memory_type_filter: MemoryTypeFilter::PREFER_DEVICE,
                ..Default::default()
            },
        )
        .unwrap();

        // TODO: Upload pixels to image (requires a staging buffer and command buffer)
        // For now, we'll just create the image. Full implementation needs:
        // 1. Create staging buffer with pixel data
        // 2. Use command buffer to copy from staging to image
        // 3. Handle image layout transitions

        let image_view = ImageView::new_default(image).unwrap();
        self.textures.insert(id, image_view);
    }

    fn render_mesh(
        &mut self,
        builder: &mut AutoCommandBufferBuilder<PrimaryAutoCommandBuffer>,
        viewport: &Viewport,
        mesh: &egui::epaint::Mesh,
        clip_rect: &egui::Rect,
    ) {
        if mesh.vertices.is_empty() || mesh.indices.is_empty() {
            return;
        }

        // Get texture first - if it fails, return early
        let texture_view = match self.textures.get(&mesh.texture_id) {
            Some(tex) => tex.clone(),
            None => {
                // Create a default white texture if not found
                let white_image = Image::new(
                    self.memory_allocator.clone(),
                    ImageCreateInfo {
                        image_type: ImageType::Dim2d,
                        format: Format::R8G8B8A8_UNORM,
                        extent: [1, 1, 1],
                        usage: ImageUsage::SAMPLED | ImageUsage::TRANSFER_DST,
                        ..Default::default()
                    },
                    AllocationCreateInfo {
                        memory_type_filter: MemoryTypeFilter::PREFER_DEVICE,
                        ..Default::default()
                    },
                )
                .unwrap();
                ImageView::new_default(white_image).unwrap()
            }
        };

        // Convert vertices
        let vertices: Vec<EguiVertex> = mesh.vertices.iter()
            .map(|v| EguiVertex::from(*v))
            .collect();

        // Create vertex buffer
        let vertex_buffer = Buffer::from_iter(
            self.memory_allocator.clone(),
            BufferCreateInfo {
                usage: BufferUsage::VERTEX_BUFFER,
                ..Default::default()
            },
            AllocationCreateInfo {
                memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
                    | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
                ..Default::default()
            },
            vertices,
        )
        .unwrap();

        // Create index buffer
        let index_buffer = Buffer::from_iter(
            self.memory_allocator.clone(),
            BufferCreateInfo {
                usage: BufferUsage::INDEX_BUFFER,
                ..Default::default()
            },
            AllocationCreateInfo {
                memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
                    | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
                ..Default::default()
            },
            mesh.indices.iter().copied(),
        )
        .unwrap();

        // Create descriptor set
        let layout = self.pipeline.layout().set_layouts().get(0).unwrap();
        let descriptor_set = DescriptorSet::new(
            self.descriptor_set_allocator.clone(),
            layout.clone(),
            [WriteDescriptorSet::image_view_sampler(
                0,
                texture_view,
                self.sampler.clone(),
            )],
            [],
        )
        .unwrap();

        // Calculate scissor
        let scissor = Scissor {
            offset: [clip_rect.min.x.max(0.0) as u32, clip_rect.min.y.max(0.0) as u32],
            extent: [
                (clip_rect.max.x - clip_rect.min.x).max(0.0) as u32,
                (clip_rect.max.y - clip_rect.min.y).max(0.0) as u32,
            ],
        };

        // Push constants (screen size)
        let push_constants = [viewport.extent[0], viewport.extent[1]];

        builder
            .bind_pipeline_graphics(self.pipeline.clone())
            .unwrap()
            .set_viewport(0, [viewport.clone()].into_iter().collect())
            .unwrap()
            .set_scissor(0, [scissor].into_iter().collect())
            .unwrap()
            .bind_descriptor_sets(
                PipelineBindPoint::Graphics,
                self.pipeline.layout().clone(),
                0,
                descriptor_set,
            )
            .unwrap()
            .push_constants(self.pipeline.layout().clone(), 0, push_constants)
            .unwrap()
            .bind_vertex_buffers(0, vertex_buffer)
            .unwrap()
            .bind_index_buffer(index_buffer)
            .unwrap();

        unsafe {
            // Temporarily disabled to debug render pass issue
            // builder.draw_indexed(mesh.indices.len() as u32, 1, 0, 0, 0).unwrap();
            println!("Would draw {} indices", mesh.indices.len());
        }
    }

    pub fn update_vertex_count(&mut self, count: u32) {
        self.vertex_count = count;
    }
}