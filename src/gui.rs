use egui_winit::State as EguiWinitState;
use winit::event::WindowEvent;
use winit::window::Window;

/// Simplified GUI that just manages egui state
/// Rendering will be done manually in the renderer
pub struct GuiState {
    pub context: egui::Context,
    pub state: EguiWinitState,
    pub vertex_count: u32,
}

impl GuiState {
    pub fn new(window: &Window) -> Self {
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

        Self {
            context,
            state,
            vertex_count: 0,
        }
    }

    pub fn handle_event(&mut self, window: &Window, event: &WindowEvent) -> egui_winit::EventResponse {
        self.state.on_window_event(window, event)
    }

    pub fn begin_frame(&mut self, window: &Window) -> egui::RawInput {
        self.state.take_egui_input(window)
    }

    pub fn end_frame(&mut self, window: &Window) -> egui::FullOutput {
        let raw_input = self.begin_frame(window);
        
        self.context.run(raw_input, |ctx| {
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
                    
                    ui.separator();
                    
                    ui.label("Manual egui integration - rendering pending!");
                });
        })
    }

    pub fn update_vertex_count(&mut self, count: u32) {
        self.vertex_count = count;
    }
}