use macroquad::prelude::{ Rect, Vec2, rand::gen_range };
use hecs::Entity;
use super::consts::*;
use crate::{ 
    assets::Assets,
    collision::MAX_SUBSTEP_COUNT, 
    particles::emitters::EmitterName,
};

pub use crate::{
    utils::{ rng_check, Timer },
    draw::{ Sprite, TextBox },
};

pub struct Paddle;
pub struct Wall;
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
pub struct Lives(pub i32);
pub struct Score(pub i32);
pub struct ShrinkingBrick(pub Rect);
#[derive(Default)]
pub struct DespawnQueue(pub bool, pub DespawnActivity);

#[derive(Default, Copy, Clone)]
pub enum DespawnActivity {
    #[default]
    Nothing,
    Ball,
    Brick,
    Enemy,
    Paddle,
}

impl DespawnQueue {
    pub fn new(activity: DespawnActivity) -> Self {
        Self(false, activity)
    }
    
    pub fn on(&mut self) {
        self.0 = true;
    }
}

pub struct EmissionTimer {
    pub timer: Timer,
    pub emitter_name: EmitterName,
}

pub enum Blink {
    Inactive,
    Active(Timer),
}

#[derive(Copy, Clone)]
pub enum ExplosionSize {
    Small,
    Big,
}

impl ExplosionSize {
    pub fn get_rect(&self, pos: Vec2) -> Rect {
        let rect = match self {
            Self::Small => EXPLOSION_RECT_SMALL,
            Self::Big => EXPLOSION_RECT_BIG,
        };
        
        rect.offset(pos)
    }
    
    pub fn get_emitter_name(&self) -> EmitterName {
        match self {
            Self::Small => EmitterName::BreakoutBombSmall,
            Self::Big => EmitterName::BreakoutBombBig,
        }
    }
}

pub enum Bomb {
    Inactive,
    Active {
        countdown: f32,
        pause_timer: Timer,
    },
    Explode(ExplosionSize),
}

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
    Slow,
    Speed,
    Split,
    Brick,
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

impl Blink {
    pub fn activate(&mut self) {
        *self = Self::Active(Timer::new(BLINK_DURATION, true));
    }
}

impl Bomb {
    pub fn light(&mut self) {
        let countdown = BOMB_FUSE_DURATION;
        let pause_timer = Self::pause_timer(BOMB_FUSE_DURATION);
        *self = Self::Active { countdown, pause_timer };
    }
    
    pub fn reset_pause_timer(&mut self) {
        let Self::Active { countdown, pause_timer } = self else { panic!() };
        *pause_timer = Self::pause_timer(*countdown);
    }
    
    fn pause_timer(countdown: f32) -> Timer {
        Timer::new(BOMB_PAUSE_DURATION * (countdown / BOMB_FUSE_DURATION), true)
    }
}

impl HeldItem {
    pub fn to_spr(&self, assets: &Assets) -> HeldItemSprite {
        let spr = match self {
            Self::Balloon => assets.get_sprite("breakout_enemy_balloon"),
            Self::Powerup(p) => p.to_spr(assets),
        };
        
        HeldItemSprite(spr)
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
            &Self::Slow => "breakout_powerup_slow",
            &Self::Speed => "breakout_powerup_speed",
            &Self::Split => "breakout_powerup_split",
            &Self::Brick => "breakout_powerup_brick",
        };
        
        assets.get_sprite(spr_name)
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