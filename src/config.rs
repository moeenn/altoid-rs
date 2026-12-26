use raylib::ffi::Color;

// Window.
pub const WIN_WIDTH: i32 = 1_000;
pub const WIN_HEIGHT: i32 = 800;
pub const WIN_TITLE: &str = "Game";
pub const WIN_FPS: u32 = 60;
pub const WIN_BG: Color = Color::new(10, 10, 30, 255);

// Score.
pub const SCORE_POS_X: i32 = 10;
pub const SCORE_POS_Y: i32 = 10;
pub const SCORE_FONT_SIZE: i32 = 20;
pub const SCORE_FONT_COLOR: Color = Color::WHITE;

// Entity.
pub const ENTITY_SIZE: f32 = 10.0;
pub const SPIN_SPEED: f32 = 5.0;
pub const ENTITY_SPIN_DRAG: f32 = 3.0;
pub const ENTITY_ACCELERATION: f32 = 0.005;
pub const ENTITY_MAX_ACCELERATION: f32 = 2.58;

// Player.
pub const PLAYER_COLOR: Color = Color::GREEN;
pub const PLAYER_MAX_HEALTH: i8 = 5;
pub const PLAYER_MOVE_SPEED: f32 = 5.0;

// Enemies.
pub const ENEMY_COLOR: Color = Color::ORANGE;
pub const ENEMY_MOVE_SPEED: f32 = 1.5;
pub const ENEMY_MAX_HEALTH: i8 = 2;
pub const MAX_ENEMIES: usize = 5;

// Health-bar.
pub const HEALTHBAR_HEIGHT: i32 = 2;
pub const HEALTHBAR_CELL_WIDTH: i32 = 5;
pub const HEALTHBAR_COLOR: Color = Color::BLUE;

// Projectiles.
pub const PROJECTILE_SIZE: f32 = 2.0;
pub const PROJECTILE_SPEED: f32 = 7.5;
pub const PROJECTILE_COLOR: Color = Color::RED;
pub const MAX_PROJECTILES: usize = 40;
pub const PROJECTILE_MAX_ACCELERATION: f32 = 2.0;
pub const PROJECTILE_DECELERATION: f32 = 0.09;

// Explosions.
pub const EXPLOSION_MIN_RADIUS: i32 = 5;
pub const EXPLOSION_MAX_RADIUS: i32 = 60;
pub const EXPLOSION_COLOR: Color = Color::new(255, 40, 0, 255);
pub const MAX_EXPLOSIONS: usize = MAX_ENEMIES + 1;
