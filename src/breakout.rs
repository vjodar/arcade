mod consts;
mod components;
mod entities;
mod systems;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::Backspace,
};
use hecs::Entity;
use crate::{ Context, physics };

pub type PhysicsWorld = physics::PhysicsWorld<Entity, entities::CollisionType>;

pub struct Breakout {
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    powerup_display_stack: Vec<Entity>,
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
            physics_world, 
            ball_speed_modifier: 1.0,
            powerup_display_stack: Vec::new(),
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