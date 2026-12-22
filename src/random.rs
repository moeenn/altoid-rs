use crate::config;
use raylib::prelude::*;

pub fn position_off_screen(rl: &RaylibHandle) -> Vector2 {
    const PADDING: i32 = 20;
    const MAX_W: i32 = config::WIN_WIDTH + PADDING;
    const MAX_H: i32 = config::WIN_HEIGHT + PADDING;
    let rand_side = rl.get_random_value(0..=3); // 0 = top, clock-wise,

    let x_pos;
    let y_pos;

    match rand_side {
        0 => {
            // TOP
            x_pos = rl.get_random_value(-PADDING..=MAX_W);
            y_pos = -PADDING;
        }

        1 => {
            // RIGHT.
            y_pos = rl.get_random_value(-PADDING..=MAX_H);
            x_pos = MAX_W;
        }

        2 => {
            // BOTTOM.
            x_pos = rl.get_random_value(-PADDING..=MAX_W);
            y_pos = MAX_H;
        }

        3 => {
            // LEFT.
            y_pos = rl.get_random_value(-PADDING..=MAX_H);
            x_pos = -PADDING;
        }

        _ => {
            x_pos = 0;
            y_pos = 0;
        }
    }

    Vector2 {
        x: x_pos as f32,
        y: y_pos as f32,
    }
}
