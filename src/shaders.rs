use std::sync::Arc;
use vulkano::device::Device;
use vulkano::shader::ShaderModule;

pub fn load_vertex_shader(device: Arc<Device>) -> Arc<ShaderModule> {
    mod vs {
        vulkano_shaders::shader! {
            ty: "vertex",
            src: r"
                #version 450
                layout(location = 0) in vec2 position;
                
                void main() {
                    gl_Position = vec4(position, 0.0, 1.0);
                }
            ",
        }
    }
    
    vs::load(device).expect("failed to create vertex shader")
}

pub fn load_fragment_shader(device: Arc<Device>) -> Arc<ShaderModule> {
    mod fs {
        vulkano_shaders::shader! {
            ty: "fragment",
            src: r"
                #version 450
                layout(location = 0) out vec4 f_color;
                
                void main() {
                    f_color = vec4(0.0, 1.0, 0.0, 1.0);
                }
            ",
        }
    }
    
    fs::load(device).expect("failed to create fragment shader")
}