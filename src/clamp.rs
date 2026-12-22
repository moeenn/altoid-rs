use crate::config;

pub fn clamp<T: PartialOrd>(min: T, max: T, value: T) -> T {
    if value < min {
        return min;
    }
    if value > max {
        return max;
    }
    value
}

pub fn clamp_x(value: f32) -> f32 {
    clamp(0.0, config::WIN_WIDTH as f32, value)
}

pub fn clamp_y(value: f32) -> f32 {
    clamp(0.0, config::WIN_HEIGHT as f32, value)
}
