use macroquad::prelude::{ Rect, Vec2 };
use hecs::Entity;
use super::consts::*;
use crate::{ 
    assets::Assets,
    collision::MAX_SUBSTEP_COUNT,
};

pub use crate::{
    draw::Sprite,
    utils::Timer,
};

pub struct Paddle;
pub struct Wall;
pub struct Position(pub Vec2);
pub struct Pickup(pub Rect);
pub struct Duration(pub Timer);
pub struct UiText(pub &'static str);
pub struct UiBar(pub f32);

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
        speed: f32,
        direction: Vec2,
        collisions: [Option<Entity>; MAX_SUBSTEP_COUNT],
    },
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum PowerupType {
    Ball,
    Barrier,
    Death,
    Expand,
    Life,
    Speed,
    Slow,
    Split,
}

pub enum PowerupUiType {
    SpeedUp,
    SlowDown,
}

impl BallState {
    pub fn new_move(angle_degrees: f32, ball_type: &BallType) -> Self {
        let mut state = Self::Launch { angle_degrees };
        state.to_move(ball_type);
        state
    }
    
    pub fn to_move(&mut self, ball_type: &BallType) {
        match self {
            &mut Self::Launch { angle_degrees } => {
                let speed = match ball_type {
                    &BallType::Main => BALL_MOVESPEED_MAIN,
                    &BallType::Mini => BALL_MOVESPEED_MINI,
                    &BallType::Balloon => BALL_MOVESPEED_BALLOON,
                };
                let direction = Vec2::from_angle(angle_degrees.to_radians());
                *self = Self::Move { speed, direction, collisions: Default::default() }
            },
            &mut Self::Move { .. } => (),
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
            &Self::Barrier => "breakout_powerup_barrier",
            &Self::Death => "breakout_powerup_death",
            &Self::Expand => "breakout_powerup_expand",
            &Self::Life => "breakout_powerup_life",
            &Self::Speed => "breakout_powerup_speed",
            &Self::Slow => "breakout_powerup_slow",
            &Self::Split => "breakout_powerup_split",
        };
        
        assets.get_sprite(spr_name)
    }
}

impl PowerupUiType {
    pub fn text(&self) -> &'static str {
        match self {
            &Self::SpeedUp => "Speed Up",
            &Self::SlowDown => "Slow Down",
        }
    }
}