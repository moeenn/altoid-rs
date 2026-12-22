mod clamp;
mod config;
mod entity;
mod explosion;
mod keymap;
mod projectile;
mod random;
mod score;

use crate::{explosion::Explosion, projectile::Projectile, score::Score};
use entity::Entity;
use raylib::prelude::*;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(config::WIN_WIDTH, config::WIN_HEIGHT)
        .title(config::WIN_TITLE)
        .build();

    rl.set_target_fps(config::WIN_FPS);

    let mut score = Score::new();
    let mut player = Entity::new_player();
    let mut enemies = Entity::init_enemies(&player, config::MAX_ENEMIES);
    let mut projectiles = Projectile::init_vector(config::MAX_PROJECTILES);
    let mut explosions = Explosion::init_vector(config::MAX_EXPLOSIONS);

    while !rl.window_should_close() {
        keymap::enable(&rl, &mut player, &mut projectiles);
        let mut d = rl.begin_drawing(&thread);

        d.clear_background(config::WIN_BG);
        score.render(&mut d);
        player.render(&mut d);
        Entity::render_enemies(&mut d, &mut enemies, &player);
        Explosion::render_all(&mut d, &mut explosions);

        for enemy in enemies.iter_mut() {
            for projectile in projectiles.iter_mut() {
                if enemy.is_hit(&projectile) {
                    enemy.reduce_health();
                    projectile.hide();

                    if enemy.health == 0 {
                        score.increment();
                        Explosion::add(&mut explosions, &enemy.center);
                        enemy.enemy_reset(&player.center);
                    }
                }
            }
        }

        Projectile::render_all(&mut d, &mut projectiles);
    }
}
