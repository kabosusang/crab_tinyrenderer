use std::intrinsics::write_bytes;

use super::color::*;
use super::error::*;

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
    pub fn new(width:usize, height: usize) -> Result<Self, GraphicError> {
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
    pub fn add_point(&mut self, p1: usize, p2: usize, color: Color) -> Result<(), GraphicError> {
        if !p1.in_range(0, self.width) && !p2.in_range(0, self.height) {
            return Err(GraphicError::CanvasAddPointError { p1, p2 })
        }
		let bytes = p2 * self.height + p1;
        self.buffer[bytes] = color.to_u32();
        Ok(())
    }

	
}
