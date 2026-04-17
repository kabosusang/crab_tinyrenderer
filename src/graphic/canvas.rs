use std::intrinsics::write_bytes;

use super::color::*;
use super::error::*;

use crate::graphic::line::Line;
use crate::math;
use crate::math::*;

#[derive(Debug)]
pub struct Canvas {
    buffer: Vec<u32>,
    width: usize,
    height: usize,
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
}
