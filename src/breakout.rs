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
        // let brick_damages = systems::move_balls_resolve_collisions(ctx);
        // systems::damage_bricks(ctx, brick_damages);
        systems::physics(ctx);
        // systems::bounce_balls_off_walls(ctx);
        systems::despawn_bricks(ctx);
        
        systems::draw_walls(ctx);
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
    
    pub struct Wall;
    pub struct Paddle;
    pub struct Collider(pub Rect);
    
    pub struct Physics {
        pub next_pos: Vec2,
        pub has_collided: bool,
    }
    
    pub enum Ball {
        Main,
        Mini,
        Balloon,
    }
    
    pub enum Brick {
        Breakable(i32),
        Unbreakable,
    }
    
    pub enum BallState {
        Launch { angle_degrees: f32 },
        Move { velocity: Vec2 },
    }
}