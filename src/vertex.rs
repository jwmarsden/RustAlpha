use vulkano::buffer::BufferContents;
use vulkano::pipeline::graphics::vertex_input::Vertex;

#[derive(BufferContents, Vertex, Clone, Copy)]
#[repr(C)]
pub struct MyVertex {
    #[format(R32G32_SFLOAT)]
    pub position: [f32; 2],
}

impl MyVertex {
    pub fn new(x: f32, y: f32) -> Self {
        Self { position: [x, y] }
    }
}

/// Vertex type for egui rendering
#[derive(BufferContents, Vertex, Clone, Copy, Debug)]
#[repr(C)]
pub struct EguiVertex {
    #[format(R32G32_SFLOAT)]
    pub position: [f32; 2],
    #[format(R32G32_SFLOAT)]
    pub tex_coords: [f32; 2],
    #[format(R8G8B8A8_UNORM)]
    pub color: [u8; 4],
}

impl From<egui::epaint::Vertex> for EguiVertex {
    fn from(v: egui::epaint::Vertex) -> Self {
        Self {
            position: [v.pos.x, v.pos.y],
            tex_coords: [v.uv.x, v.uv.y],
            color: [
                (v.color.r() as f32 * 255.0) as u8,
                (v.color.g() as f32 * 255.0) as u8,
                (v.color.b() as f32 * 255.0) as u8,
                (v.color.a() as f32 * 255.0) as u8,
            ],
        }
    }
}