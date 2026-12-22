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
        Explosion::render_all(&mut d, &mut explosions);
        Entity::render_enemies(&mut d, &mut enemies, &player);

        for e_idx in 0..enemies.len() {
            for p_idx in 0..projectiles.len() {
                if enemies[e_idx].is_hit(&projectiles[p_idx]) {
                    enemies[e_idx].reduce_health();
                    projectiles[p_idx].hide();

                    if enemies[e_idx].health <= 0 {
                        Explosion::add(&mut explosions, &enemies[e_idx].center);

                        // TOOD: implement.
                        // enemies[e_idx] = Entity::new_enemy(&rl, &player.center);
                    }
                }
            }
        }

        Projectile::render_all(&mut d, &mut projectiles);
    }
}
