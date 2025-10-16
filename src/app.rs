use crate::renderer::Renderer;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

pub struct App {
    renderer: Renderer,
    window: Option<Arc<Window>>,
}

impl App {
    pub fn new(event_loop: &EventLoop<()>) -> Self {
        let renderer = Renderer::new(event_loop);
        
        Self {
            renderer,
            window: None,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes())
                .unwrap(),
        );
        self.renderer.create_swapchain(window.clone());
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        // Let GUI handle event first
        if let Some(window) = &self.window {
            let response = self.renderer.handle_gui_event(window, &event);
            
            // If GUI consumed the event, don't process it further
            if response.consumed {
                return;
            }
        }
        
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            }
            WindowEvent::Resized(_) => {
                self.renderer.mark_swapchain_dirty();
            }
            WindowEvent::RedrawRequested => {
                if let Some(window) = &self.window {
                    self.renderer.render(window);
                    window.request_redraw();
                }
            }
            _ => (),
        }
    }
}