mod consts;
mod levels;
mod collision;
mod components;
mod entities;
mod systems;
mod drop_rate;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::Backspace,
};
use hecs::Entity;
use crate::{ 
    Context, 
    physics, 
    utils::{ Timer },
};
use consts::*;
use drop_rate::DropRate;

pub type PhysicsWorld = physics::PhysicsWorld<Entity, collision::CollisionType>;

enum State {
    Play,
    GameOver,
}

pub struct Breakout {
    current_level: usize,
    state: State,
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    lives: i32,
    powerup_display_stack: Vec<Entity>,
    enemy_spawn_timer: Timer,
    drop_rate: DropRate,
}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        let mut physics_world = PhysicsWorld::new();
        let phys = &mut physics_world;
        
        let current_level = match false {
            true => levels::BRICK_GRIDS.len() - 1,
            false => 1,
        };
        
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
            drop_rate: DropRate::default(),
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