mod clamp;
mod config;
mod entity;
mod explosion;
mod keymap;
mod projectile;
mod random;

use crate::{explosion::Explosion, projectile::Projectile};
use entity::Entity;
use raylib::prelude::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(config::WIN_WIDTH, config::WIN_HEIGHT)
        .title(config::WIN_TITLE)
        .build();

    rl.set_target_fps(config::WIN_FPS);

    let mut player = Entity::new_player();
    let mut enemies = Entity::init_enemies(&mut rl, &player, config::MAX_ENEMIES as usize);
    let mut projectiles = Projectile::init_vector(config::MAX_PROJECTILES as usize);
    let mut explosions = Explosion::init_vector(config::MAX_EXPLOSIONS as usize);

    while !rl.window_should_close() {
        keymap::enable(&rl, &mut player, &mut projectiles);
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(config::WIN_BG);
        player.render(&mut d);
        Projectile::render_all(&mut d, &mut projectiles);
        Explosion::render_all(&mut d, &mut explosions);
        Entity::render_enemies(&mut d, &mut enemies, &player);
    }
}
