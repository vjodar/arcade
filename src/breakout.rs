mod consts;
mod components;
mod entities;
mod systems;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::Backspace,
};
use hecs::Entity;
use crate::{ Context, physics, utils::Timer };
use consts::*;

pub type PhysicsWorld = physics::PhysicsWorld<Entity, entities::CollisionType>;

enum State {
    Play,
    GameOver,
}

pub struct Breakout {
    state: State,
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    powerup_display_stack: Vec<Entity>,
    enemy_spawn_timer: Timer,
    time_since_enemy: f32,
    time_since_powerup: f32,
    lives: i32,
}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        let mut physics_world = PhysicsWorld::new();
        let phys = &mut physics_world;
        
        entities::spawn_brick_grid(ctx, phys, 0);        
        entities::spawn_main_ball(ctx, phys);
        entities::spawn_paddle(ctx, phys);
        entities::spawn_walls(ctx, phys);
        entities::spawn_enemy_wall(ctx, phys);
        
		Self { 
            state: State::Play,
            physics_world, 
            ball_speed_modifier: 1.0,
            powerup_display_stack: Vec::new(),
            enemy_spawn_timer: Timer::new(ENEMY_SPAWN_TIMER_INTERVAL, true),
            time_since_enemy: 0.0,
            time_since_powerup: 0.0,
            lives: LIVES_DEFAULT_COUNT,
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