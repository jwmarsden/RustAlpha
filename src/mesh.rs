use crate::vertex::MyVertex;
use std::sync::Arc;
use vulkano::buffer::{Buffer, BufferCreateInfo, BufferUsage, Subbuffer};
use vulkano::memory::allocator::{AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator};

pub struct Mesh {
    pub vertices: Vec<MyVertex>,
    pub vertex_buffer: Option<Subbuffer<[MyVertex]>>,
}

impl Mesh {
    pub fn new(vertices: Vec<MyVertex>) -> Self {
        Self {
            vertices,
            vertex_buffer: None,
        }
    }

    /// Create a simple triangle mesh
    pub fn triangle() -> Self {
        let vertices = vec![
            MyVertex::new(-0.5, -0.5),
            MyVertex::new(0.0, 0.5),
            MyVertex::new(0.5, -0.25),
        ];
        Self::new(vertices)
    }

    /// Upload mesh data to GPU
    pub fn upload_to_gpu(&mut self, allocator: Arc<StandardMemoryAllocator>) {
        let buffer = Buffer::from_iter(
            allocator,
            BufferCreateInfo {
                usage: BufferUsage::VERTEX_BUFFER,
                ..Default::default()
            },
            AllocationCreateInfo {
                memory_type_filter: MemoryTypeFilter::PREFER_DEVICE
                    | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
                ..Default::default()
            },
            self.vertices.iter().copied(),
        )
        .unwrap();
        
        self.vertex_buffer = Some(buffer);
    }

    pub fn vertex_buffer(&self) -> &Subbuffer<[MyVertex]> {
        self.vertex_buffer.as_ref().expect("mesh not uploaded to GPU")
    }

    pub fn vertex_count(&self) -> u32 {
        self.vertices.len() as u32
    }
}