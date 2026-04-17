use std::fmt::{self, write};

#[derive(Debug)]
pub enum GraphicError {
    CanvasNewError {
        width: usize,
        height: usize,
    },
    CanvasAddPointError {
        p1: usize,
        p2: usize,
    },
    CanvasAddLine {
        p1: (usize, usize),
        p2: (usize, usize),
    },
}

impl std::fmt::Display for GraphicError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GraphicError::CanvasNewError { width, height } => {
                write!(f, "CanvasNewError WxH Invalid: {}x{}", width, height)
            }
            GraphicError::CanvasAddPointError { p1, p2 } => {
                write!(f, "CanvasNewError Point Invalid : {},{} ", p1, p2)
            }
            GraphicError::CanvasAddLine { p1, p2 } => {
                write!(
                    f,
                    "CanvasNewError DrawLine Invalid : {}x{},{}x{} ",
                    p1.0, p1.1, p2.0, p2.1
                )
            }
        }
    }
}

impl std::error::Error for GraphicError {}
