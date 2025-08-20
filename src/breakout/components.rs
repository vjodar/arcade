use macroquad::prelude::{ Rect, Vec2, rand::gen_range };
use hecs::Entity;
use super::consts::*;
use crate::{ 
    assets::Assets,
    collision::MAX_SUBSTEP_COUNT,
};

pub use crate::{
    utils::{ rng_check, Timer },
    draw::Sprite,
};

pub struct Paddle;
pub struct Wall;
pub struct UiText;
pub struct Barrier;
pub struct BalloonFloor;
pub struct EnemyWall;
pub struct DespawnOnDeath;
pub struct DespawnOnLevelComplete;
pub struct Position(pub Vec2);
pub struct Pickup(pub Rect);
pub struct UiBar(pub f32);
pub struct StateChangeTimer(pub Timer);
pub struct HeldItemSprite(pub Sprite);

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

pub enum SpeedModState {
    Enter,
    Hold,
    Exit,
}

pub struct SpeedMod {
    pub target: f32,
    pub state: SpeedModState,
}

pub enum ExpandState {
    Grow,
    Hold,
    Shrink,
}

pub enum EnemyState {
    Enter { move_target: Vec2 },
    Float { move_direction: Vec2 },
    Idle,
    Dead,
}

pub enum HeldItem {
    Balloon,
    Powerup(PowerupType),
}

impl HeldItem {
    pub fn to_spr(&self, assets: &Assets) -> HeldItemSprite {
        let spr = match self {
            Self::Balloon => assets.get_sprite("breakout_enemy_balloon"),
            Self::Powerup(p) => p.to_spr(assets),
        };
        
        HeldItemSprite(spr)
    }
    
    pub fn rnd(ball_based: bool) -> Self {
        match ball_based {
            true => {
                let options = [
                    Self::Balloon,
                    Self::Powerup(PowerupType::Ball),
                    Self::Powerup(PowerupType::Split),
                ];                
                let i = gen_range(0, options.len());
                options.into_iter().nth(i).unwrap()
            },
            false => {
                let options = [
                    Self::Powerup(PowerupType::Barrier),
                    Self::Powerup(PowerupType::Death),
                    Self::Powerup(PowerupType::Expand),
                    Self::Powerup(PowerupType::Life),
                    Self::Powerup(PowerupType::Speed),
                    Self::Powerup(PowerupType::Slow),
                ];                
                let i = gen_range(0, options.len());
                options.into_iter().nth(i).unwrap()
            },
        }
    }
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
    
    pub fn to_text(&self) -> &'static str {
        match self {
            &Self::Speed => "Speed Up",
            &Self::Slow => "Slow Down",
            &Self::Barrier => "Barrier",
            &Self::Expand => "Expand",
            _ => panic!(),
        }
    }
}

impl SpeedMod {
    pub fn increment(&self, ball_spd_mod: &mut f32, dt: f32) {
        let delta = self.target - *ball_spd_mod;
        let inc = delta.signum() * SPEED_MOD_INC * dt;
        *ball_spd_mod += match delta < 0.0 {
            true => delta.max(inc),
            false => delta.min(inc),
        };
    }
}

impl Default for UiBar {
    fn default() -> Self {
        Self(1.0)
    }
}

impl EnemyState {
    pub fn to_float_state(&mut self) {
        let move_direction = Vec2::from_angle(gen_range(0.0, std::f32::consts::TAU)); 
        *self = Self::Float { move_direction };
    }
    
    pub fn to_idle_state(&mut self) {
        *self = Self::Idle;
    }
    
    pub fn to_rnd_state(&mut self) {
        match rng_check(ENEMY_STATE_CHANGE_FLOAT_CHANCE) {
            true => self.to_float_state(),
            false => self.to_idle_state(),
        }
    }
}