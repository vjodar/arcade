use macroquad::prelude::{ Vec2, Rect, get_frame_time };
use hecs::Entity;
pub use crate::{
    draw::Sprite,
    common::{ Position, Velocity },
    utils::{ Timer, TimerResult },
};
pub use super::{
    consts::*,
    grid::GridPosition,
};

pub struct Activator;

#[derive(Debug, Clone, Copy)]
pub struct PieceId(pub usize);
pub struct ConvertTimer(pub Timer);
pub struct Ray(pub Vec2, pub Vec2, pub f32);
pub struct BombExplosion(pub Rect);
pub struct TextBar(pub Rect);

pub struct Text {
    pub text: &'static str,
    pub pos: Vec2,
    pub width: f32,
}

pub struct Score {
    pub text: &'static str,
    pub hang_timer: Timer,
}

#[derive(Debug, Clone, Copy)]
pub struct Move {
    pub target: Vec2,
    pub speed: f32,
}
pub struct Resize {
    pub target: Vec2,
    pub speed: f32,
}

pub struct MissileTargets {
    pub current: Option<Entity>,
    pub rest: Vec<Entity>,
}

pub enum TextBarState {
    Spawn,
    MoveTextToCenter,
    HoldText(Timer),
    MoveTextOffscreen,
    CoverScreen,
}

pub enum BombExplosionState {
    Grow {
        interp_weight: f32, 
    },
    ActivatePieces,
    Despawn,
}

#[derive(Debug, Clone, Copy)]
pub struct BombParticleEmitter {
    emission_timer: Timer,
    t: f32,
}

pub const BOMB_PARTICLE_EMIITER_TIMER: f32 = 0.2 / 60.0;
pub const BOMB_PARTICLE_EMIITER_PERIOD: f32 = 1.0; // 1sec/revolution
pub const BOMB_PARTICLE_EMITTER_RADIUS: f32 = 10.0;

impl BombParticleEmitter {
    pub fn new() -> Self {
        Self {
            emission_timer: Timer::new(BOMB_PARTICLE_EMIITER_TIMER, true),
            t: 0.0,
        }
    }
    
    pub fn update(&mut self) -> Option<Vec2> {
        self.t += get_frame_time() / BOMB_PARTICLE_EMIITER_PERIOD;
        
        match self.emission_timer.update() {
            TimerResult::Elapsed => {
                let theta = std::f32::consts::TAU * self.t;
                let r = BOMB_PARTICLE_EMITTER_RADIUS;
                Some(Vec2::new(theta.cos() * r, theta.sin() * r))
            },
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum SpecialPiece {
    Bomb(BombParticleEmitter),
    Star,
    Adapt(Option<Entity>),
}

#[derive(Debug, Clone, Copy)]
pub enum ActivationBehavior {
    Convert(SpecialPiece),
    Combine(Move),
}

pub enum RayState {
    Shoot(Timer),
    Thin,
}

#[derive(Debug)]
pub enum PieceState {
    Idle,
    Selected,
    Combine,
    DespawnGrow,
    DespawnShrink,
    CheckSwap {
        prev_position: GridPosition,
        swap_partner: Entity,
    },
    CheckFall,
    Swap(GridPosition, Entity),
    SwapBack(GridPosition),
    Fall,
    Activated(Option<ActivationBehavior>),
    Convert(SpecialPiece),
    Transition(Timer, Option<ActivationBehavior>),
}

impl PieceState {
    pub fn to_selected(&mut self) {
        *self = match self {
            Self::Idle => Self::Selected,
            _ => panic!("{self:?}"),
        };
    }
    
    pub fn to_idle(&mut self) {
        *self = match self {
            Self::Selected
            | Self::CheckSwap { .. }
            | Self::CheckFall
            | Self::SwapBack(_)
            | Self::Activated(_)
            | Self::Convert(_) => Self::Idle,
            Self::Idle => return,
            _ => panic!("{self:?}"),
        };
    }
    
    pub fn to_swap(&mut self, target: GridPosition, partner: Entity) -> Move {
        match self {
            Self::Selected | Self::Idle => *self = Self::Swap(target, partner),
            _ => panic!("{self:?}"),
        }
        
        Move { target: target.into(), speed: PIECE_SWAP_SPEED }
    }
    
    pub fn to_swap_back(&mut self) -> Move {
        match self {
            &mut Self::CheckSwap { prev_position, .. } => {
                *self = Self::SwapBack(prev_position);
                Move { target: prev_position.into(), speed: PIECE_SWAP_SPEED }
            },
            _ => panic!("{self:?}"),
        }
    }
    
    pub fn to_check_swap(&mut self, prev_position: GridPosition) {
        *self = match self {
            &mut Self::Swap(_, swap_partner) => Self::CheckSwap { prev_position, swap_partner },
            _ => panic!("{self:?}"),
        };
    }
    
    pub fn to_check_fall(&mut self) {
        *self = match self {
            Self::Fall => Self::CheckFall,
            _ => panic!("{self:?}"),
        };
    }
    
    pub fn to_despawn_grow(&mut self) -> Resize {            
        match self {
            Self::Transition(..) => *self = Self::DespawnGrow,
            _ => println!("{self:?}"),
        }
        
        Resize { target: PIECE_MAX_SCALE, speed: PIECE_RESIZE_RATE }
    }
    
    pub fn to_despawn_shrink(&mut self) -> Resize {
        match self {
            Self::DespawnGrow => *self = Self::DespawnShrink,
            _ => panic!("{self:?}"),
        }
        
        Resize { target: Vec2::ZERO, speed: PIECE_RESIZE_RATE }
    }
    
    pub fn to_combine(&mut self) -> Move {
        match self {
            &mut Self::Transition(_, Some(ActivationBehavior::Combine(movement))) => {
                *self = Self::Combine;
                movement
            },
            _ => panic!("{self:?}"),
        }
    }
    
    pub fn to_fall(&mut self) {
        *self = match self {
            Self::Idle | Self::Selected => Self::Fall,
            Self::Fall => return,
            _ => panic!("{self:?}"),
        };
    }
    
    pub fn to_activated(&mut self, behavior: Option<ActivationBehavior>) -> bool {
        match self {
            Self::DespawnGrow 
            | Self::DespawnShrink 
            | Self::Combine
            | Self::Activated(..)
            | Self::Convert(..) 
            | Self::Transition(..) => false,
            _ =>{
                *self = Self::Activated(behavior);
                true
            },
        }
    }
    
    pub fn to_convert(&mut self) -> ConvertTimer {
        match self {
            &mut Self::Transition(_, Some(ActivationBehavior::Convert(special_piece))) => {
                *self = Self::Convert(special_piece);
                ConvertTimer(Timer::new(PIECE_COMBINE_TIME, true))
            },
            _ => panic!("to_convert() from {self:?}"),
        }
    }
    
    pub fn to_transition(&mut self, transition_delay: f32) {
        *self = match self {
            &mut Self::Activated(special_piece_opt) => {
                Self::Transition(Timer::new(transition_delay, true), special_piece_opt)
            }
            _ => panic!("to_transition() from {self:?}"),
        };
    }
}

impl Move {
    pub fn piece_fall(target: Vec2) -> Self {
        Self { target, speed: PIECE_BASE_FALL_SPEED }
    }
}