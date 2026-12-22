pub mod direction;

use crate::{config, projectile::Projectile};
use direction::{Direction, SpinDirection};
use raylib::prelude::*;

pub struct Entity {
    center: Vector2,
    color: Color,
    size: i32,
    current_rotation_degree: f32,
    health: i8,
}

impl Entity {
    pub fn new_player() -> Self {
        Self {
            center: Vector2 {
                x: (config::WIN_WIDTH as f32 / 2.0),
                y: (config::WIN_HEIGHT as f32 / 2.0),
            },
            size: config::ENTITY_SIZE as i32,
            color: config::PLAYER_COLOR,
            current_rotation_degree: 0.0,
            health: config::PLAYER_MAX_HEALTH,
        }
    }

    pub fn spin(&mut self, dir: SpinDirection) {
        match dir {
            SpinDirection::Left => self.current_rotation_degree += config::SPIN_SPEED,
            SpinDirection::Right => self.current_rotation_degree -= config::SPIN_SPEED,
        }

        const MAX_ANGLE: f32 = 360.0;
        if self.current_rotation_degree >= MAX_ANGLE {
            self.current_rotation_degree -= MAX_ANGLE;
        }
    }

    pub fn update_pos(&mut self, dir: Direction, speed: f32) {
        const DIAG_ADJUSTMENT: f32 = 0.7;
        let adj: f32 = speed * DIAG_ADJUSTMENT;

        match dir {
            Direction::North => self.center.y = clamp_min(0.0, self.center.y - speed),
            Direction::NorthEast => {
                self.center.x = clamp_max(self.center.x + adj, config::WIN_WIDTH as f32);
                self.center.y = clamp_min(0.0, self.center.y - adj);
            }

            Direction::East => {
                self.center.x = clamp_max(self.center.x + speed, config::WIN_WIDTH as f32);
            }

            Direction::SouthEast => {
                self.center.x = clamp_max(self.center.x + adj, config::WIN_WIDTH as f32);
                self.center.y = clamp_max(self.center.y + adj, config::WIN_HEIGHT as f32);
            }

            Direction::South => {
                self.center.y = clamp_max(self.center.y + speed, config::WIN_HEIGHT as f32);
            }

            Direction::SouthWest => {
                self.center.x = clamp_min(0.0, self.center.x - adj);
                self.center.y = clamp_max(self.center.y + adj, config::WIN_HEIGHT as f32);
            }

            Direction::West => {
                self.center.x = clamp_min(0.0, self.center.x - speed);
            }

            Direction::NorthWest => {
                self.center.x = clamp_min(0.0, self.center.x - adj);
                self.center.y = clamp_min(0.0, self.center.y - adj);
            }
        }
    }

    pub fn shoot(&self, projectiles: &mut [Projectile]) {
        for i in 0..config::MAX_PROJECTILES {
            if !projectiles[i as usize].is_displayed {
                projectiles[i as usize].reset(self.center, self.current_rotation_degree);
                return;
            }
        }
    }

    pub fn render(&self, d: &mut RaylibDrawHandle) {
        if self.health < 0 {
            return;
        }

        const HEAD_ADJUSTMENT: f32 = 4.0;
        let vec1 = Vector2 {
            x: self.center.x,
            y: self.center.y - self.size as f32 - HEAD_ADJUSTMENT,
        };
        let vec2 = Vector2 {
            x: self.center.x - self.size as f32,
            y: self.center.y + self.size as f32,
        };
        let vec3 = Vector2 {
            x: self.center.x + self.size as f32,
            y: self.center.y + self.size as f32,
        };

        d.draw_triangle(
            rotate_point(vec1, self.center, self.current_rotation_degree),
            rotate_point(vec2, self.center, self.current_rotation_degree),
            rotate_point(vec3, self.center, self.current_rotation_degree),
            self.color,
        );

        // draw healthbar.
        d.draw_rectangle(
            self.center.x as i32 + self.size,
            self.center.y as i32 - self.size,
            config::HEALTHBAR_CELL_WIDTH * self.health as i32,
            config::HEALTHBAR_HEIGHT,
            config::HEALTHBAR_COLOR,
        );
    }
}

fn rotate_point(point: Vector2, center: Vector2, angle_deg: f32) -> Vector2 {
    let angle_rad = angle_deg.to_radians();
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();

    let dist_x = point.x - center.x;
    let dist_y = point.y - center.y;

    Vector2 {
        x: center.x + (dist_x * cos_a - dist_y * sin_a),
        y: center.y + (dist_x * sin_a + dist_y * cos_a),
    }
}

fn clamp_min<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn clamp_max<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { a } else { b }
}
