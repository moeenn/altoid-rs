use crate::clamp::clamp;
use crate::config;
use raylib::prelude::*;

pub struct Explosion {
    pos: Vector2,
    color: Color,
    radius: i32,
    is_displayed: bool,
}

impl Explosion {
    fn new() -> Self {
        let origin = Vector2 { x: 0.0, y: 0.0 };
        Explosion {
            pos: origin,
            color: config::EXPLOSION_COLOR,
            radius: config::EXPLOSION_MIN_RADIUS,
            is_displayed: false,
        }
    }

    pub fn init_vector(num: usize) -> Vec<Explosion> {
        let mut explosions = vec![];
        explosions.reserve(num);
        for _ in 0..num {
            explosions.push(Self::new());
        }

        explosions
    }

    pub fn add(explosions: &mut [Explosion], pos: &Vector2) {
        for e in explosions.iter_mut() {
            if !e.is_displayed {
                e.pos = Vector2 { x: pos.x, y: pos.y };
                e.radius = config::EXPLOSION_MIN_RADIUS;
                e.color = config::EXPLOSION_COLOR;
                e.is_displayed = true;
                return;
            }
        }
    }

    fn render(&mut self, d: &mut RaylibDrawHandle) {
        if !self.is_displayed {
            return;
        }

        if self.radius == config::EXPLOSION_MAX_RADIUS && self.color.a == 0 {
            self.is_displayed = false;
            return;
        }

        self.radius = clamp(0, config::EXPLOSION_MAX_RADIUS, self.radius + 1);
        self.color.a = if self.color.a >= 5 {
            self.color.a - 5
        } else {
            0
        };

        d.draw_circle(
            self.pos.x as i32,
            self.pos.y as i32,
            self.radius as f32,
            self.color,
        );
    }

    pub fn render_all(d: &mut RaylibDrawHandle, explosions: &mut [Explosion]) {
        for e in explosions {
            e.render(d);
        }
    }
}
