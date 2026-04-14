use std::intrinsics::write_bytes;

use super::color::*;
use super::error::*;

use crate::math::*;

#[derive(Debug)]
pub struct Canvas {
    buffer: Vec<u32>,
    width: u32,
    height: u32,
}

impl Canvas {
    fn new(width: u32, height: u32) -> Result<Self, GraphicError> {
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

    fn clear_color(&mut self, color: Color) -> () {
        self.buffer.fill(color.to_u32());
    }
    fn add_point(&mut self, p1: u32, p2: u32, color: Color) -> Result<(), GraphicError> {
        if !p1.in_range(0, self.width) && !p2.in_range(0, self.height) {
            return Err(GraphicError::CanvasAddPointError { p1, p2 })
        }
		let bytes = (p2 * self.height + p1) as usize;
        self.buffer[bytes] = color.to_u32();
        Ok(())
    }
}
