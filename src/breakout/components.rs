use macroquad::prelude::{ Rect, Vec2, rand::gen_range };
use hecs::Entity;
use super::consts::*;
use crate::{ assets::Assets, collision::MAX_SUBSTEP_COUNT };
pub use crate::draw::Sprite;

pub struct Paddle;
pub struct Wall;
pub struct Position(pub Vec2);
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
    pub fn to_spr(&self, assets: &Assets) -> Sprite {
        let spr_name = match self {
            &Self::Main => "breakout_ball_main",
            &Self::Mini => "breakout_ball_mini",
            &Self::Balloon => "breakout_ball_balloon",
        };
        
        assets.get_sprite(spr_name)
    }
}

impl PowerupType {
    pub fn to_spr(&self, assets: &Assets) -> Sprite {
        let spr_name = match self {
            &Self::Ball => "breakout_powerup_ball",
            &Self::Split => "breakout_powerup_split",
        };
        
        assets.get_sprite(spr_name)
    }
    
    pub fn random() -> Self {
        let powerups = [Self::Ball, Self::Split];
        powerups[gen_range(0, powerups.len())]
    }
}