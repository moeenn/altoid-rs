use raylib::prelude::*;

use crate::config;

pub struct Score {
    n: i32,
    as_str: String,
}

impl Score {
    pub fn new() -> Self {
        Self {
            n: 0,
            as_str: String::new(),
        }
    }

    pub fn increment(&mut self) {
        self.n += 1;
    }

    pub fn render(&mut self, d: &mut RaylibDrawHandle) {
        self.as_str = self.n.to_string();
        d.draw_text(
            &self.as_str,
            config::SCORE_POS_X,
            config::SCORE_POS_Y,
            config::SCORE_FONT_SIZE,
            config::SCORE_FONT_COLOR,
        );
    }
}
