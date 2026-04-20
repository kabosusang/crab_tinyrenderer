//Max
pub fn max<T: PartialOrd>(v1: T, v2: T) -> T {
    if v1 > v2 {
        v1
    } else {
        v2
    }
}

//Range
pub trait InRange {
    fn in_range(&self, min: Self, max: Self) -> bool;
}

impl<T: PartialOrd> InRange for T {
    fn in_range(&self, min: Self, max: Self) -> bool {
        *self >= min && *self <= max
    }
}

//插值
pub fn interpolate_isize(y_start: isize, x_start: isize, y_end: isize, x_end: isize) -> Vec<isize> {
    let mut x_values = Vec::new();

    if y_start == y_end {
        return vec![x_start];
    }

    let steps = (y_end - y_start).abs() as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = x_start as f32 + t * (x_end - x_start) as f32;
        x_values.push(x.round() as isize);
    }

    x_values
}
