pub mod direction;
mod helpers;
use crate::clamp::{clamp_x, clamp_y};
use crate::random;
use crate::{config, projectile::Projectile};
use direction::{Direction, SpinDirection};
use raylib::prelude::*;

pub struct Entity {
    pub center: Vector2,
    color: Color,
    size: i32,
    target_rotation_degrees: f32,
    current_rotation_degree: f32,
    pub health: i8,
    accel: f32,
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
            target_rotation_degrees: 0.0,
            current_rotation_degree: 0.0,
            health: config::PLAYER_MAX_HEALTH,
            accel: 0.0,
        }
    }

    pub fn new_enemy(player_pos: &Vector2) -> Self {
        let pos = random::position_off_screen();
        let rotation = helpers::angle_in_degrees(&pos, &player_pos);

        Self {
            size: config::ENTITY_SIZE as i32,
            color: config::ENEMY_COLOR,
            center: pos,
            current_rotation_degree: rotation,
            target_rotation_degrees: rotation,
            health: config::PLAYER_MAX_HEALTH,
            accel: 0.0,
        }
    }

    pub fn enemy_reset(&mut self, player_pos: &Vector2) {
        let pos = random::position_off_screen();
        let rotation = helpers::angle_in_degrees(&pos, &player_pos);
        self.center = pos;
        self.current_rotation_degree = rotation;
        self.target_rotation_degrees = rotation;
        self.health = config::PLAYER_MAX_HEALTH;
        self.accel = 0.0;
    }

    pub fn init_enemies(player: &Entity, num: usize) -> Vec<Entity> {
        let mut enemies = vec![];
        enemies.reserve(num);
        for _ in 0..num {
            enemies.push(Self::new_enemy(&player.center));
        }

        enemies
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
        const DIAG_ADJUSTMENT: f32 = 0.001;
        let adj: f32 = speed * DIAG_ADJUSTMENT;

        match dir {
            Direction::North => self.center.y = clamp_y(self.center.y - speed),
            Direction::NorthEast => {
                self.center.x = clamp_x(self.center.x + adj);
                self.center.y = clamp_y(self.center.y - adj);
            }

            Direction::East => {
                self.center.x = clamp_x(self.center.x + speed);
            }

            Direction::SouthEast => {
                self.center.x = clamp_x(self.center.x + adj);
                self.center.y = clamp_y(self.center.y + adj);
            }

            Direction::South => self.center.y = clamp_y(self.center.y + speed),

            Direction::SouthWest => {
                self.center.x = clamp_x(self.center.x - adj);
                self.center.y = clamp_y(self.center.y + adj);
            }

            Direction::West => self.center.x = clamp_x(self.center.x - speed),

            Direction::NorthWest => {
                self.center.x = clamp_x(self.center.x - adj);
                self.center.y = clamp_y(self.center.y - adj);
            }
        }
    }

    pub fn shoot(&self, projectiles: &mut [Projectile]) {
        for p in projectiles.iter_mut() {
            if !p.is_displayed {
                p.reset(self.center, self.current_rotation_degree);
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
            helpers::rotate_point(vec1, self.center, self.current_rotation_degree),
            helpers::rotate_point(vec2, self.center, self.current_rotation_degree),
            helpers::rotate_point(vec3, self.center, self.current_rotation_degree),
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

    fn face_other(&mut self, other: &Entity) {
        self.target_rotation_degrees = helpers::angle_in_degrees(&self.center, &other.center);
        let delta = self.current_rotation_degree - self.target_rotation_degrees;

        let mut update = if delta > 0.0 {
            self.current_rotation_degree - config::ENTITY_SPIN_DRAG
        } else {
            self.current_rotation_degree + config::ENTITY_SPIN_DRAG
        };

        const MAX_ANGLE: f32 = 360.0;
        if update < 0.0 {
            update = MAX_ANGLE + update;
        }
        if update > MAX_ANGLE {
            update = MAX_ANGLE - update;
        }

        self.current_rotation_degree = update;
    }

    fn move_towards(&mut self, other: &Entity) {
        let x_delta = (other.center.x - self.center.x) as i32;
        let y_delta = (other.center.y - self.center.y) as i32;
        let distance = ((x_delta * x_delta) as f32 + (y_delta * y_delta) as f32).sqrt();

        let dir_x = x_delta as f32 / distance;
        let dir_y = y_delta as f32 / distance;

        let x_move = (dir_x * config::ENEMY_MOVE_SPEED * (1.0 + self.accel)) as i32;
        let y_move = (dir_y * config::ENEMY_MOVE_SPEED * (1.0 + self.accel)) as i32;

        const DISTANCE_THRESHOLD: f32 = 5.0;
        if distance < DISTANCE_THRESHOLD {
            self.accel = 0.0;
        } else {
            self.accel += config::ENTITY_ACCELERATION;
            if self.accel > config::ENTITY_MAX_ACCELERATION {
                self.accel = config::ENTITY_MAX_ACCELERATION;
            }
        }

        self.center.x += x_move as f32;
        self.center.y += y_move as f32;
    }

    pub fn render_enemies(d: &mut RaylibDrawHandle, enemies: &mut [Entity], player: &Entity) {
        for e in enemies.iter_mut() {
            e.face_other(player);
            e.move_towards(player);
            e.render(d);
        }
    }

    pub fn reduce_health(&mut self) {
        if self.health > 0 {
            self.health -= 1;
        }
    }

    pub fn is_hit(&self, projectile: &Projectile) -> bool {
        if !projectile.is_displayed {
            return false;
        }

        let dist = self.center.distance(projectile.pos);
        dist <= self.size as f32
    }
}
