use std::sync::Arc;
use vulkano::device::Device;
use vulkano::shader::ShaderModule;

pub fn load_egui_vertex_shader(device: Arc<Device>) -> Arc<ShaderModule> {
    mod vs {
        vulkano_shaders::shader! {
            ty: "vertex",
            src: r"
                #version 450

                layout(location = 0) in vec2 position;
                layout(location = 1) in vec2 tex_coords;
                layout(location = 2) in vec4 color;

                layout(location = 0) out vec2 v_tex_coords;
                layout(location = 1) out vec4 v_color;

                layout(push_constant) uniform PushConstants {
                    vec2 screen_size;
                } push_constants;

                void main() {
                    // Convert from egui coordinates to clip space
                    // egui uses (0,0) at top-left, (screen_size) at bottom-right
                    vec2 pos = position / push_constants.screen_size;
                    pos = pos * 2.0 - 1.0;
                    pos.y = -pos.y; // Flip Y axis
                    
                    gl_Position = vec4(pos, 0.0, 1.0);
                    v_tex_coords = tex_coords;
                    v_color = color;
                }
            ",
        }
    }
    
    vs::load(device).expect("failed to create egui vertex shader")
}

pub fn load_egui_fragment_shader(device: Arc<Device>) -> Arc<ShaderModule> {
    mod fs {
        vulkano_shaders::shader! {
            ty: "fragment",
            src: r"
                #version 450

                layout(location = 0) in vec2 v_tex_coords;
                layout(location = 1) in vec4 v_color;

                layout(location = 0) out vec4 f_color;

                layout(set = 0, binding = 0) uniform sampler2D tex;

                void main() {
                    f_color = v_color * texture(tex, v_tex_coords);
                }
            ",
        }
    }
    
    fs::load(device).expect("failed to create egui fragment shader")
}