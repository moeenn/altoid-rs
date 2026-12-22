use raylib::ffi::{Color, Vector2};

pub struct Explosion {
    pos: Vector2,
    color: Color,
    radius: i32,
    is_displayed: bool,
}
