use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
    TEXTURE_SCALE,
	utils::*,
    context::Context,
};

const SPAWN_POSITION: Vec2 = vec2(200.0, 250.0);

pub enum FiringMode {
	Spreadshot,	
	Beam(Rect),
}

pub struct Player {
	pub texture: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,
	pub firing_mode: FiringMode,
	pub shot_timer: Timer,
}

impl Player {	
	pub const FULL_MOVESPEED: f32 = 180.0;
	pub const FOCUS_MOVESPEED: f32 = Self::FULL_MOVESPEED * 0.6;
	
	pub const FIRERATE: f32 = 0.15;
	pub const SHOT_DATA: [(f32, f32); 4] = [
		(-0.60 * PI, 1000.0),
		(-0.52 * PI, 1200.0),
		(-0.48 * PI, 1200.0),
		(-0.40 * PI, 1000.0),
	];
	pub const SHOT_DAMAGE: i32 = 1;	
	pub const BEAM_WIDTH: f32 = 20.0;
	pub const BEAM_DAMAGE: i32 = 2;
	
	pub fn new(ctx: &Context) -> Self {
        let texture = ctx.assets.get_texture("shmup_player");
        let Vec2 { x, y } = SPAWN_POSITION;
        let [w, h] = (texture.size() * TEXTURE_SCALE).to_array();
        let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
        
		Self {
			texture,
            body,
			velocity: Vec2::ZERO,
			
			firing_mode: FiringMode::Spreadshot,
			shot_timer: Timer::new(Self::FIRERATE, true),
		}
	}
}