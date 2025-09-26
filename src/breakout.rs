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
use levels::Levels;

pub type PhysicsWorld = physics::PhysicsWorld<Entity, collision::CollisionType>;

enum State {
    Play,
    GameOver,
}

pub struct Breakout {
    levels: Levels,
    state: State,
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    powerup_display_stack: Vec<Entity>,
    enemy_spawn_timer: Timer,
    drop_rate: DropRate,
}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        let mut physics_world = PhysicsWorld::new();
        let phys = &mut physics_world;        
        let mut levels = {
            Levels::new()
                .shuffle(10)
                // .nth(25)
                // .last()
        };
        
        entities::spawn_brick_grid(ctx, phys, levels.next().unwrap());
        entities::spawn_main_ball(ctx, phys);
        entities::spawn_paddle(ctx, phys);
        entities::spawn_walls(ctx, phys);
        entities::spawn_enemy_wall(ctx, phys);
        entities::spawn_balloon_floor(ctx, phys);
        entities::spawn_lives_counter(ctx);
        entities::spawn_score_counter(ctx);
        
		Self { 
            levels,
            state: State::Play,
            physics_world, 
            ball_speed_modifier: 1.0,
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