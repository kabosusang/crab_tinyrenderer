use std::fmt::{self, write};

#[derive(Debug)]
pub enum GraphicError {
    CanvasNewError { width: u32, height: u32 },
    CanvasAddPointError { p1: u32, p2: u32 },
}

impl std::fmt::Display for GraphicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphicError::CanvasNewError { width, height } => {
                write!(f, "CanvasNewError WxH Invalis: {}x{}", width, height)
            }
            GraphicError::CanvasAddPointError { p1, p2 } => {
                write!(f, "CanvasNewError Point Invalid : {},{} ", p1, p2)
            }
        }
    }
}

impl std::error::Error for GraphicError {}
