mod consts;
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
        entities::spawn_ball(ctx, components::BallType::Main);
        entities::spawn_paddle(ctx);
        entities::spawn_walls(ctx);
        
		Self {}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
        systems::update(ctx);        
        systems::draw(ctx);
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}

mod components {
    use macroquad::prelude::{ Rect, Vec2 };
    use hecs::Entity;
    use super::consts::*;
    pub use crate::{
        collision::MAX_SUBSTEP_COUNT,
        common::Position,
        draw::Sprite,
    };
    
    pub struct Paddle;
    pub struct Wall;
    pub struct Collider(pub Rect);
    pub struct Pickup(pub Rect);
    
    #[allow(unused)]
    pub enum BallType {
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
        Move { 
            velocity: Vec2,
            collisions: [Option<Entity>; MAX_SUBSTEP_COUNT],
        },
    }
    
    #[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
    pub enum PowerupType {
        Ball,
        Split,
    }
    
    impl PowerupType {
        pub fn letter(&self) -> &'static str {
            match self {
                &Self::Ball => "B",
                &Self::Split => "S",
            }
        }
    }
    
    impl BallState {
        pub fn to_move(&mut self, ball_type: &BallType) {
            match self {
                &mut Self::Launch { angle_degrees } => {
                    let speed = match ball_type {
                        &BallType::Main => BALL_MOVESPEED_MAIN,
                        &BallType::Mini => BALL_MOVESPEED_MINI,
                        &BallType::Balloon => BALL_MOVESPEED_BALLOON,
                    };
                    let velocity = Vec2::from_angle(angle_degrees.to_radians()) * speed;
                    *self = BallState::Move { velocity, collisions: Default::default() };
                }
                _ => (),
            }
        }
    }
}