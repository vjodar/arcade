use macroquad::prelude::{ Rect, Vec2 };
use hecs::Entity;
use super::consts::*;
use crate::{ Context, collision::MAX_SUBSTEP_COUNT };
pub use crate::draw::Sprite;

pub struct Paddle;
pub struct Wall;
pub struct Position(pub Vec2);
pub struct Collider(pub Rect);
pub struct Pickup(pub Rect);

#[allow(unused)]
#[derive(Copy, Clone)]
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

impl BallType {
    pub fn to_spr(&self, ctx: &mut Context) -> Sprite {
        let spr_name = match self {
            &BallType::Main => "breakout_ball_main",
            &BallType::Mini => "breakout_ball_mini",
            &BallType::Balloon => "breakout_ball_balloon",
        };
        
        ctx.assets.get_sprite(spr_name)
    }
}