use super::canvas::Canvas;
use super::vertex::*;


#[derive(Debug)]
pub struct Scene {
    pub viewport_size: f32,      // 改为 f32，便于浮点运算
    pub projection_plan_z: f32,  // 改为 f32
}

impl Default for Scene {
    fn default() -> Self {
        Self {
            viewport_size: 1.0,
            projection_plan_z: 1.0,
        }
    }
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_viewport_size(mut self, size: f32) -> Self {
        self.viewport_size = size;
        self
    }

    pub fn with_projection_plane_z(mut self, z: f32) -> Self {
        self.projection_plan_z = z;
        self
    }

    /// 将投影平面坐标转换为画布像素坐标
    pub fn viewport_to_canvas(&self, p2d: (f32, f32), canvas: &Canvas) -> (isize, isize) {
        (
            (p2d.0 * canvas.width as f32 / self.viewport_size) as isize,
            (p2d.1 * canvas.height as f32 / self.viewport_size) as isize,
        )
    }

    /// 将 3D 顶点投影到 2D 屏幕坐标
    pub fn project_vertex(&self, v: Vertex, canvas: &Canvas) -> (isize, isize) {
        // 透视除法：x' = x * d / z
        let x_proj = v.x * self.projection_plan_z / v.z;
        let y_proj = v.y * self.projection_plan_z / v.z;
        
        self.viewport_to_canvas((x_proj, y_proj), canvas)
    }
}
