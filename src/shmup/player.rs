use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
    FRAMERATE,
    draw::{
        Drawable,
        DrawType,
        DrawOrder,
    },
    context::Context,
    utils::{
        Timer,
    },
    common::{
        Position,
        Velocity,
    },
    shmup::{
        PLAYER_LAYER,
        Hitbox,
        bullet_pattern::BulletPattern,
    },
};

// Components
pub struct FireHoldTimer(pub Timer);
pub enum PlayerState {
	Idle,
	Spreadshot,	
	Beam(Rect),
}

pub struct Player;
impl Player {
    pub const FULL_MOVESPEED: f32 = 1.5 * FRAMERATE;
	pub const BEAM_MOVESPEED: f32 = Self::FULL_MOVESPEED * 0.6;	
	pub const SHOT_DAMAGE: i32 = 0;	
	pub const BEAM_WIDTH: f32 = 10.0;
	pub const BEAM_DAMAGE: i32 = 0;
    
    const HITBOX: Rect = Rect { x: -1.0, y: -5.0, w: 2.0, h: 2.0 };
    const FIRE_HOLD_DURATION: f32 = 0.5;
    
    pub fn new(ctx: &mut Context) -> hecs::Entity {
        let spawn = SCREEN_RECT.center();
        let sprite = ctx.assets.get_sprite("shmup_player");
        let bullet_pattern = BulletPattern::new(0, &ctx.shmup_definitions, &ctx.assets);
        let fire_hold_timer = Timer::new(Self::FIRE_HOLD_DURATION, false);
        
        ctx.world.spawn(
            (
                PlayerState::Idle,
                Drawable::new(
                    DrawType::Sprite(sprite),
                    DrawOrder(PLAYER_LAYER, 0),
                    Vec2::ZERO,
                ),
                Position(spawn),
                Velocity(Vec2::ZERO),
                Hitbox(Self::HITBOX),
                bullet_pattern,
                FireHoldTimer(fire_hold_timer),
            )
        )
    }
}