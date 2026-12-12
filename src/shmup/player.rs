use macroquad::prelude::*;
use crate::{
    FRAMERATE, context::Context, utils::{BlinkTimer, Timer, TimerBuilder}
};
use super::{
    PLAY_AREA,
    DrawLayers,
    bullet_pattern::BulletPattern,
    components::{Position, Velocity, Hitbox, Lives, Score},
};

// Components
pub struct Beam(pub Rect, pub Timer);
pub struct FireHoldTimer {
    pub hold_timer: Timer,
    pub bullet_sfx_timer: Timer,
    pub beam_sfx_timer: Timer,
}
pub enum PlayerState {
	Idle,
	Spreadshot,	
	Beam,
    Dead(Timer, Vec2),
    Spawn(Vec2),
}

pub struct Player;
impl Player {
	pub const BEAM_MOVESPEED: f32 = FRAMERATE;	
    pub const FULL_MOVESPEED: f32 = 2.0 * Self::BEAM_MOVESPEED;
	pub const BEAM_DAMAGE: f32 = 1.0;
	pub const SHOT_DAMAGE: f32 = 0.04 * Self::BEAM_DAMAGE;
	pub const BEAM_WIDTH: f32 = 10.0;
    pub const DEAD_TIMER: Timer = TimerBuilder::new(0.5).build();
    pub const RESPAWN_BLINK_TIMER: BlinkTimer = BlinkTimer::new(TimerBuilder::new(0.1).build(), 10);    
    const SPAWN_POS_X: f32 = PLAY_AREA.x + PLAY_AREA.w * 0.5;
    pub const SPAWN_POS_Y: f32 = PLAY_AREA.y + PLAY_AREA.w * 1.1;
    const SPAWN_POS: Vec2 = vec2(Self::SPAWN_POS_X, Self::SPAWN_POS_Y);
    const START_POS_X: f32 = Self::SPAWN_POS_X;
    pub const START_POS_Y: f32 = PLAY_AREA.y + PLAY_AREA.h * 0.75;
    const START_POS: Vec2 = vec2(Self::START_POS_X, Self::START_POS_Y);
    const HITBOX: Rect = Rect { x: -1.0, y: -5.0, w: 2.0, h: 2.0 };
    const FIRE_HOLD_TIMER: Timer = TimerBuilder::new(0.5).elapse().stopped().build();
    const BULLET_SFX_TIMER: Timer = TimerBuilder::new(0.08).elapse().build();
    const BEAM_SFX_TIMER: Timer = TimerBuilder::new(0.65).elapse().build();
    const BEAM_PARTICLE_EMISSION_TIMER: Timer = TimerBuilder::new(0.05).elapse().build();
    const STARTING_LIVES: i8 = 3;
    
    pub fn new(ctx: &mut Context) -> hecs::Entity {
        let sprite = ctx.assets.get_sprite("shmup_player");
        let bullet_pattern = BulletPattern::new(0, &ctx.shmup_definitions, &ctx.assets);
        
        ctx.world.spawn(
            (
                PlayerState::Spawn(Self::START_POS),
                sprite,
                DrawLayers::Player.order(0),
                Position(Self::SPAWN_POS),
                Velocity(Vec2::ZERO),
                Hitbox(Self::HITBOX),
                bullet_pattern,
                FireHoldTimer {
                    hold_timer: Self::FIRE_HOLD_TIMER,
                    bullet_sfx_timer: Self::BULLET_SFX_TIMER,
                    beam_sfx_timer: Self::BEAM_SFX_TIMER,
                },
                Beam(Rect::default(), Self::BEAM_PARTICLE_EMISSION_TIMER),
                BlinkTimer::default(),
                Lives::new(Self::STARTING_LIVES),
                Score::new(),
            )
        )
    }
}