use crate::math::{self, *};

pub struct Line {}

impl Line {
    // DDA
    pub fn DDA(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<(usize, usize)> {
        let mut points = Vec::new();

        let mut x = x0;
        let mut y = y0;

        //计算增量
        let dx = x1 - x0;
        let dy = y1 - y0;

        //确定步长 选择dx或者dy中较大的绝对值
        let steps = math::max(dx.abs(), dy.abs()) as i32;

        if steps == 0 {
            points.push((x0.round() as usize, y0.round() as usize));
            return points;
        }

        //计算单位增量
        let x_inc: f32 = (dx / steps as f32);
        let y_inc: f32 = (dy / steps as f32);

        for _ in 0..=steps {
            points.push((x.round() as usize, y.round() as usize));
            x += x_inc;
            y += y_inc;
        }

        points
    }

    pub fn BresenHam(x0: usize, y0: usize, x1: usize, y1: usize) -> Vec<(usize, usize)> {
        let mut points = Vec::new();

        let mut x = x0 as isize;
        let mut y = y0 as isize;
        let x1_signed = x1 as isize;
        let y1_signed = y1 as isize;

        // 计算水平和垂直距离（绝对值）
        let dx = (x1_signed - x).abs();
        let dy = (y1_signed - y).abs();

        // 确定前进方向
        let sx = if x < x1_signed { 1 } else { -1 };
        let sy = if y < y1_signed { 1 } else { -1 };

        // 初始误差
        let mut err = if dx > dy { dx / 2 } else { -dy / 2 };

        loop {
            points.push((x as usize, y as usize));

            // 到达终点
            if x == x1_signed && y == y1_signed {
                break;
            }

            // 保存旧误差
            let e2 = err;

            if e2 > -dx {
                err -= dy;
                x += sx;
            }
            if e2 < dy {
                err += dx;
                y += sy;
            }
        }

        points
    }
}
