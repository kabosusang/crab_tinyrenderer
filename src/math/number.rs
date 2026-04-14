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
