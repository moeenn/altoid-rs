use raylib::prelude::*;

use crate::config;

pub struct Projectile {
    pos: Vector2,
    direction: Vector2,
    pub is_displayed: bool,
    accel: f32,
}

impl Projectile {
    fn new() -> Self {
        let pos = Vector2 { x: 0.0, y: 0.0 };
        Projectile {
            pos: pos,
            direction: pos,
            is_displayed: false,
            accel: 0.0,
        }
    }

    pub fn init_vector(num: usize) -> Vec<Projectile> {
        let mut projectiles = vec![];
        projectiles.reserve(num);
        for _ in 0..num {
            projectiles.push(Self::new());
        }
        projectiles
    }

    pub fn reset(&mut self, pos: Vector2, angle_deg: f32) {
        const ROTATION_ADJ: f32 = 90.0;
        let radians = (angle_deg - ROTATION_ADJ).to_radians();

        self.pos = pos;
        self.direction = Vector2 {
            x: radians.cos(),
            y: radians.sin(),
        };

        self.is_displayed = true;
        self.accel = config::PROJECTILE_MAX_ACCELERATION;
    }

    pub fn update_pos(&mut self) {
        if !self.is_displayed {
            return;
        }

        self.pos.x += self.direction.x * (config::PROJECTILE_SPEED + (1.0 + self.accel));
        self.pos.y += self.direction.y * (config::PROJECTILE_SPEED * (1.0 + self.accel));

        self.accel -= config::PROJECTILE_DECELERATION;
        if self.accel < 0.0 {
            self.accel = 0.0;
        }

        if self.pos.x <= 0.0
            || self.pos.x >= config::WIN_WIDTH as f32
            || self.pos.y <= 0.0
            || self.pos.y >= config::WIN_HEIGHT as f32
        {
            self.is_displayed = false;
        }
    }

    pub fn hide(&mut self) {
        let origin = Vector2 { x: 0.0, y: 0.0 };
        self.is_displayed = false;
        self.pos = origin;
        self.direction = origin;
    }

    pub fn render(&self, d: &mut RaylibDrawHandle) {
        if !self.is_displayed {
            return;
        }
        d.draw_circle(
            self.pos.x as i32,
            self.pos.y as i32,
            config::PROJECTILE_SIZE,
            config::PROJECTILE_COLOR,
        );
    }

    pub fn render_all(d: &mut RaylibDrawHandle, projectiles: &mut [Projectile]) {
        for i in 0..config::MAX_PROJECTILES {
            projectiles[i as usize].update_pos();
            projectiles[i as usize].render(d);
        }
    }
}
