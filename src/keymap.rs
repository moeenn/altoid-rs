use raylib::RaylibHandle;

use crate::config;
use crate::entity::Entity;
use crate::entity::direction::{Direction, SpinDirection};
use crate::projectile::Projectile;
use raylib::ffi::KeyboardKey;

pub fn enable(r: &RaylibHandle, player: &mut Entity, projectiles: &mut [Projectile]) {
    if r.is_key_down(KeyboardKey::KEY_D) {
        player.spin(SpinDirection::Left);
    }
    if r.is_key_down(KeyboardKey::KEY_A) {
        player.spin(SpinDirection::Right);
    }

    if r.is_key_down(KeyboardKey::KEY_UP) && r.is_key_down(KeyboardKey::KEY_RIGHT) {
        player.update_pos(Direction::NorthEast, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_DOWN) && r.is_key_down(KeyboardKey::KEY_RIGHT) {
        player.update_pos(Direction::SouthEast, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_DOWN) && r.is_key_down(KeyboardKey::KEY_LEFT) {
        player.update_pos(Direction::SouthWest, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_UP) && r.is_key_down(KeyboardKey::KEY_LEFT) {
        player.update_pos(Direction::NorthWest, config::PLAYER_MOVE_SPEED);
    }

    if r.is_key_down(KeyboardKey::KEY_LEFT) {
        player.update_pos(Direction::West, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_RIGHT) {
        player.update_pos(Direction::East, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_UP) {
        player.update_pos(Direction::North, config::PLAYER_MOVE_SPEED);
    }
    if r.is_key_down(KeyboardKey::KEY_DOWN) {
        player.update_pos(Direction::South, config::PLAYER_MOVE_SPEED);
    }

    if r.is_key_down(KeyboardKey::KEY_SPACE) {
        player.shoot(projectiles);
    }
}
