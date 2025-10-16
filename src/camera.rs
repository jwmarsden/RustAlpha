/// Camera struct for view and projection transformations
pub struct Camera {
    pub position: [f32; 2],
    pub zoom: f32,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            position: [0.0, 0.0],
            zoom: 1.0,
        }
    }

    /// Get view matrix (2D for now)
    pub fn view_matrix(&self) -> [[f32; 4]; 4] {
        // Simple 2D translation matrix
        [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [-self.position[0], -self.position[1], 0.0, 1.0],
        ]
    }

    /// Get orthographic projection matrix
    pub fn projection_matrix(&self, aspect_ratio: f32) -> [[f32; 4]; 4] {
        let width = self.zoom * aspect_ratio;
        let height = self.zoom;
        
        // Orthographic projection
        [
            [1.0 / width, 0.0, 0.0, 0.0],
            [0.0, 1.0 / height, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }

    /// Pan the camera
    pub fn pan(&mut self, delta: [f32; 2]) {
        self.position[0] += delta[0];
        self.position[1] += delta[1];
    }

    /// Zoom in/out
    pub fn set_zoom(&mut self, zoom: f32) {
        self.zoom = zoom.max(0.1); // Prevent zoom from going too small
    }
}

impl Default for Camera {
    fn default() -> Self {
        Self::new()
    }
}