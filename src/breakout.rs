mod consts;
mod levels;
mod collision;
mod components;
mod entities;
mod systems;
mod droprate;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::Backspace,
};
use hecs::Entity;
use crate::{ 
    Context, 
    physics, 
    get_frame_time,
    utils::{ Timer, rng_check },
};
use consts::*;

pub type PhysicsWorld = physics::PhysicsWorld<Entity, collision::CollisionType>;

enum State {
    Play,
    GameOver,
}

pub struct TimeBasedChance {
    current: f32,
    max: f32,
}

impl TimeBasedChance {
    pub fn new(max: f32) -> Self {
        Self { current: f32::default(), max }
    }
    
    pub fn update(&mut self) {
        self.current += get_frame_time();
    }
    
    pub fn reset(&mut self) {
        self.current = f32::default();
    }
    
    pub fn roll(&mut self) -> bool {
        let success = rng_check(self.current / self.max);
        if success { self.reset() }
        
        success
    }
}

pub struct Breakout {
    current_level: usize,
    state: State,
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    lives: i32,
    powerup_display_stack: Vec<Entity>,
    enemy_spawn_timer: Timer,
    dt_enemy: TimeBasedChance,
    dt_powerup: TimeBasedChance,
    dt_ball_based: TimeBasedChance,
}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        let mut physics_world = PhysicsWorld::new();
        let phys = &mut physics_world;
        let current_level = 1;
        
        entities::spawn_brick_grid(ctx, phys, current_level);
        entities::spawn_main_ball(ctx, phys);
        entities::spawn_paddle(ctx, phys);
        entities::spawn_walls(ctx, phys);
        entities::spawn_enemy_wall(ctx, phys);
        entities::spawn_balloon_floor(ctx, phys);
        
		Self { 
            current_level,
            state: State::Play,
            physics_world, 
            ball_speed_modifier: 1.0,
            lives: LIVES_DEFAULT_COUNT,
            powerup_display_stack: Vec::new(),
            enemy_spawn_timer: Timer::new(ENEMY_SPAWN_TIMER_INTERVAL, true),
            dt_enemy: TimeBasedChance::new(ENEMY_SPAWN_PERIOD_MAX),
            dt_powerup: TimeBasedChance::new(POWERUP_PERIOD_MAX),
            dt_ball_based: TimeBasedChance::new(BALL_BASED_POWERUP_PERIOD_MAX),
        }
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
        systems::update(self, ctx);        
        systems::draw(self, ctx);
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}