use macroquad::prelude::*;
use crate::{
	utils::{ Timer, rect_centered },
    context::Context,
    assets::Sprite,
    shmup_construction_kit::bullet_pattern::BulletPattern,
};

const SPAWN_POSITION: Vec2 = vec2(200.0, 250.0);
const HITBOX: Rect = Rect { x: 0.0, y: -9.0, w: 4.0, h: 4.0 };
const BEAM_DAMAGE_RATE: f32 = 0.25;

pub enum FiringMode {
	Spreadshot,	
	Beam(Rect),
}

pub struct Player {
	pub sprite: Sprite,
	pub body: Rect,
	pub velocity: Vec2,
	pub firing_mode: FiringMode,
    pub hitbox: Rect,
    pub bullet_pattern: BulletPattern,
    pub beam_damage_timer: Timer,
}

impl Player {	
	pub const FULL_MOVESPEED: f32 = 180.0;
	pub const FOCUS_MOVESPEED: f32 = Self::FULL_MOVESPEED * 0.6;
	
	pub const SHOT_DAMAGE: i32 = 1;	
	pub const BEAM_WIDTH: f32 = 20.0;
	pub const BEAM_DAMAGE: i32 = 2;
	
	pub fn new(ctx: &Context) -> Self {
        let sprite = ctx.assets.get_sprite("shmup_player");
        let body = rect_centered(SPAWN_POSITION, sprite.size(), None);
        let hitbox = rect_centered(SPAWN_POSITION, HITBOX.size(), Some(HITBOX.point()));
        let bullet_pattern = BulletPattern::new(0, ctx);
        let beam_damage_timer = Timer::new(BEAM_DAMAGE_RATE, true);
        
		Self {
			sprite,
            body,
			velocity: Vec2::ZERO,			
			firing_mode: FiringMode::Spreadshot,
            hitbox,
            bullet_pattern,
            beam_damage_timer,
		}
	}
}