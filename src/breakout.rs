mod entities;
mod systems;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::{ Backspace },
};
use crate::{
    Context,
};

pub struct Breakout {}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_brick_grid(ctx, 0);        
        entities::spawn_ball(ctx, components::Ball::Main);
        entities::spawn_paddle(ctx);
        
		Self {}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        
        systems::move_paddle(ctx);
        systems::clamp_paddle(ctx);
        systems::update_launch_ball_position(ctx);
        systems::launch_balls(ctx);
        systems::move_balls(ctx);
        systems::bounce_balls_off_walls(ctx);
        
        systems::draw_walls();
        systems::draw_sprites(ctx);
        systems::_draw_colliders(ctx);
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}

mod components {
    use macroquad::prelude::{ Rect, Vec2 };
    pub use crate::{
        common::Position,
        draw::Sprite,
    };
    
    pub struct Brick;
    pub struct Paddle;
    pub struct Collider(pub Rect);
    
    pub enum Ball {
        Main,
        Mini,
        Balloon,
    }
    
    pub enum BallState {
        Launch { angle_degrees: f32 },
        Move { velocity: Vec2 },
    }
}