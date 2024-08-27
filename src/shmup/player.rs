use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
    assets::Sprite,
    context::Context,
    utils::{
        Timer,
    },
    shmup::{
        Position,
        Velocity,
        Hitbox,
        bullet_pattern::BulletPattern,
    },
};

// Components
pub struct BeamDamageTimer(pub Timer);
pub enum PlayerState {
	Idle,
	Spreadshot,	
	Beam(Rect),
}

// Entity
pub type PlayerBundle = (
    PlayerState,
    Sprite,
    Position,
    Velocity,
    Hitbox,
    BulletPattern,
    BeamDamageTimer,
);

pub struct Player;
impl Player {
    pub const FULL_MOVESPEED: f32 = 180.0;
	pub const BEAM_MOVESPEED: f32 = Self::FULL_MOVESPEED * 0.6;	
	pub const SHOT_DAMAGE: i32 = 1;	
	pub const BEAM_WIDTH: f32 = 20.0;
	pub const BEAM_DAMAGE: i32 = 2;
    
    const HITBOX: Rect = Rect { x: -2.0, y: -11.0, w: 4.0, h: 4.0 };
    const BEAM_DAMAGE_RATE: f32 = 0.25;
    
    pub fn new(ctx: &Context) -> PlayerBundle {
        let spawn = SCREEN_RECT.center();
        let sprite = ctx.assets.get_sprite("shmup_player");
        let bullet_pattern = BulletPattern::new(0, ctx);
        let beam_damage_timer = Timer::new(Self::BEAM_DAMAGE_RATE, true);
        
        (
            PlayerState::Idle,
            sprite,
            Position(spawn),
            Velocity(Vec2::ZERO),
            Hitbox(Self::HITBOX),
            bullet_pattern,
            BeamDamageTimer(beam_damage_timer),
        )
    }
}