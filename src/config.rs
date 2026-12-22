use raylib::ffi::Color;

// Window.
pub const WIN_WIDTH: i32 = 1_000;
pub const WIN_HEIGHT: i32 = 800;
pub const WIN_TITLE: &str = "Game";
pub const WIN_FPS: u32 = 60;
pub const WIN_BG: Color = Color::new(10, 10, 30, 255);

// Entity.
pub const ENTITY_SIZE: f32 = 10.0;
pub const SPIN_SPEED: f32 = 5.0;

// Player.
pub const PLAYER_COLOR: Color = Color::GREEN;
pub const PLAYER_MAX_HEALTH: i8 = 5;
pub const PLAYER_MOVE_SPEED: f32 = 5.0;

// Enemies.
pub const ENEMY_COLOR: Color = Color::ORANGE;
pub const EMENY_MOVE_SPEED: f32 = 1.5;
pub const MAX_ENEMIES: i32 = 5;

// Health-bar.
pub const HEALTHBAR_HEIGHT: i32 = 2;
pub const HEALTHBAR_CELL_WIDTH: i32 = 5;
pub const HEALTHBAR_COLOR: Color = Color::BLUE;

// Projectiles.
pub const PROJECTILE_SIZE: f32 = 2.0;
pub const PROJECTILE_SPEED: f32 = 7.5;
pub const PROJECTILE_COLOR: Color = Color::RED;
pub const MAX_PROJECTILES: i32 = 40;
pub const PROJECTILE_MAX_ACCELERATION: f32 = 2.0;
pub const PROJECTILE_DECELERATION: f32 = 0.09;
