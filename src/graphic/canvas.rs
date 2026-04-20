use std::intrinsics::write_bytes;

use super::color::*;
use super::error::*;
use super::vertex::*;


use crate::graphic::line::Line;
use crate::graphic::scene::Scene;
use crate::math;
use crate::math::*;




#[derive(Debug)]
pub struct Canvas {
    buffer: Vec<u32>,
    pub width: usize,
    pub height: usize,
}

impl AsRef<[u32]> for Canvas {
    fn as_ref(&self) -> &[u32] {
        &self.buffer
    }
}

impl AsMut<[u32]> for Canvas {
    fn as_mut(&mut self) -> &mut [u32] {
        &mut self.buffer
    }
}

impl Canvas {
    pub const fn center_origin(canvas: &Canvas, x: isize, y: isize) -> (usize, usize) {
        (
            (x + (canvas.width / 2) as isize) as usize,
            ((canvas.height / 2) as isize - y) as usize,
        )
    }

    pub fn new(width: usize, height: usize) -> Result<Self, GraphicError> {
        if width == 0 || height == 0 {
            return Err(GraphicError::CanvasNewError { width, height });
        }
        let size = (width * height) as usize;
        let buffer = vec![0u32; size];
        Ok(Canvas {
            buffer,
            width,
            height,
        })
    }

    pub fn clear_color(&mut self, color: Color) -> () {
        self.buffer.fill(color.to_u32());
    }

    //画一个点
    pub fn draw_point(&mut self, x: usize, y: usize, color: Color) -> Result<(), GraphicError> {
        if !x.in_range(0, self.width) && !y.in_range(0, self.height) {
            return Err(GraphicError::CanvasAddPointError { p1: x, p2: y });
        }
        let bytes = y * self.width + x;
        self.buffer[bytes] = color.to_u32();
        Ok(())
    }

    //DDA 画线
    pub fn draw_line_dda(
        &mut self,
        p1: (usize, usize),
        p2: (usize, usize),
        color: Color,
    ) -> Result<(), GraphicError> {
        let dda_lines = Line::DDA(p1.0 as f32, p1.1 as f32, p2.0 as f32, p2.1 as f32);

        for point in dda_lines {
            self.draw_point(point.0, point.1, color);
        }

        Ok(())
    }

    //Bresenham
    pub fn draw_line_bresenham(
        &mut self,
        p1: (isize, isize),
        p2: (isize, isize),
        color: Color,
    ) -> Result<(), GraphicError> {
        //坐标转换 从0,0 转换到 w/2 ,h/2
        let point1: (usize, usize) = (
            (p1.0 + (self.width / 2) as isize) as usize,
            ((self.height / 2) as isize - p1.1) as usize,
        );

        let point2: (usize, usize) = (
            (p2.0 + (self.width / 2) as isize) as usize,
            ((self.height / 2) as isize - p2.1) as usize,
        );

        if point1.0 > self.width
            || point1.1 > self.height
            || point2.0 > self.width
            || point2.1 > self.height
        {
            return Err(GraphicError::CanvasAddLine {
                p1: point1,
                p2: point2,
            });
        }

        let add_lines = Line::BresenHam(point1.0, point1.1, point2.0, point2.1);

        for point in add_lines {
            self.draw_point(point.0, point.1, color);
        }

        Ok(())
    }

    //线框三角形
    pub fn draw_wireframe_triangle(
        &mut self,
        p1: (isize, isize),
        p2: (isize, isize),
        p3: (isize, isize),
        color: Option<Color>,
    ) -> Result<(), GraphicError> {
        let color = color.unwrap_or_default();

        self.draw_line_bresenham((p1.0, p1.1), (p2.0, p2.1), color)?;

        self.draw_line_bresenham((p2.0, p2.1), (p3.0, p3.1), color)?;

        self.draw_line_bresenham((p3.0, p3.1), (p1.0, p1.1), color)?;

        Ok(())
    }

    //绘制填充三角形 /Scanline Triangle
    pub fn draw_filled_triangle(
        &mut self,
        p0: (isize, isize),
        p1: (isize, isize),
        p2: (isize, isize),
        color: Option<Color>,
    ) -> Result<(), GraphicError> {
        let color = color.unwrap_or_default();

        // 确保顶点按 Y 排序
        let mut points = [p0, p1, p2];
        points.sort_by_key(|p| p.1);

        let (v0, v1, v2) = (points[0], points[1], points[2]);

        let mut x01 = math::interpolate_isize(v0.1, v0.0, v1.1, v1.0);
        let x12 = math::interpolate_isize(v1.1, v1.0, v2.1, v2.0);
        let x02 = math::interpolate_isize(v0.1, v0.0, v2.1, v2.0);

        // 3. 拼合短边
        x01.pop(); // 去掉重复的点
        let x012: Vec<isize> = x01.into_iter().chain(x12.into_iter()).collect();

        // 4. 确定左右边界
        let m = x012.len() / 2;
        let (x_left, x_right) = if x02[m] < x012[m] {
            (x02, x012)
        } else {
            (x012, x02)
        };

        // 5. 绘制水平线
        for (i, y) in (v0.1..=v2.1).enumerate() {
            let start_x = x_left[i].min(x_right[i]);
            let end_x = x_left[i].max(x_right[i]);

            for x in start_x..=end_x {
                //坐标转换 从0,0 转换到 w/2 ,h/2
                let point1: (usize, usize) = (
                    (x + (self.width / 2) as isize) as usize,
                    ((self.height / 2) as isize - y) as usize,
                );

                self.draw_point(point1.0, point1.1, color)?;
            }
        }

        Ok(())
    }

    pub fn draw_cube_wireframe(&mut self,scene : &Scene) -> Result<(), GraphicError> {
        // 顶点定义
        let va = Vertex {
            x: -2.0,
            y: -0.5,
            z: 5.0,
        };
        let vb = Vertex {
            x: -2.0,
            y: 0.5,
            z: 5.0,
        };
        let vc = Vertex {
            x: -1.0,
            y: 0.5,
            z: 5.0,
        };
        let vd = Vertex {
            x: -1.0,
            y: -0.5,
            z: 5.0,
        };

        let vab = Vertex {
            x: -2.0,
            y: -0.5,
            z: 6.0,
        };
        let vbb = Vertex {
            x: -2.0,
            y: 0.5,
            z: 6.0,
        };
        let vcb = Vertex {
            x: -1.0,
            y: 0.5,
            z: 6.0,
        };
        let vdb = Vertex {
            x: -1.0,
            y: -0.5,
            z: 6.0,
        };

        // 绘制前面
        self.draw_3d_line(scene,va, vb, Color::BLUE)?;
        self.draw_3d_line(scene,vb, vc, Color::BLUE)?;
        self.draw_3d_line(scene,vc, vd, Color::BLUE)?;
        self.draw_3d_line(scene,vd, va, Color::BLUE)?;

        // 绘制后面
        self.draw_3d_line(scene,vab, vbb, Color::RED)?;
        self.draw_3d_line(scene,vbb, vcb, Color::RED)?;
        self.draw_3d_line(scene,vcb, vdb, Color::RED)?;
        self.draw_3d_line(scene,vdb, vab, Color::RED)?;

        // 连接线
        self.draw_3d_line(scene,va, vab, Color::GREEN)?;
        self.draw_3d_line(scene,vb, vbb, Color::GREEN)?;
        self.draw_3d_line(scene,vc, vcb, Color::GREEN)?;
        self.draw_3d_line(scene,vd, vdb, Color::GREEN)?;

        Ok(())
    }

    fn draw_3d_line(&mut self,scene : &Scene, v1: Vertex, v2: Vertex, color: Color) -> Result<(), GraphicError> {
        let p1 = scene.project_vertex(v1,self);
        let p2 = scene.project_vertex(v2,self);

        self.draw_line_bresenham(
            (p1.0 as isize, p1.1 as isize),
            (p2.0 as isize, p2.1 as isize),
            color,
        )
    }
}
