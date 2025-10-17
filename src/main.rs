mod vertex;
mod mesh;
mod camera;
mod shaders;
mod egui_shaders;
mod gui;
mod renderer;
mod app;

use app::App;
use winit::event_loop::EventLoop;

fn main() {
    let event_loop = EventLoop::new().unwrap();
    let mut app = App::new(&event_loop);
    event_loop.run_app(&mut app).unwrap();
}