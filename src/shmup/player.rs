use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	utils::*,
};

const SPAWN_POSITION: Vec2 = vec2(200.0, 150.0);

pub struct Player {
	pub sprite: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,
	pub shot_timer: Timer,
}

impl Player {	
	pub const FULL_MOVESPEED: f32 = 180.0;
	pub const FOCUS_MOVESPEED: f32 = Self::FULL_MOVESPEED * 0.6;
	
	pub const FIRERATE: f32 = 0.15;
	pub const SHOT_DATA: [(f32, f32); 5] = [
		(-0.6 * PI, 1500.0),
		(-0.55 * PI, 1700.0),
		(-0.5 * PI, 1900.0),
		(-0.45 * PI, 1700.0),
		(-0.4 * PI, 1500.0),
	];
	pub const SHOT_DAMAGE: i32 = 1;
	pub const BEAM_WIDTH: f32 = 20.0;
	pub const BEAM_DAMAGE: i32 = 2;
	
	pub fn new(sprite_texture: Texture2D) -> Self {			
		Self {
			sprite: sprite_texture,
			
			body: {
				let size = 10.0;
				let Vec2 { x, y } = SPAWN_POSITION;
				Rect::new(x - size * 0.5, y - size * 0.5, size, size)
			},
			velocity: Vec2::ZERO,
			
			shot_timer: Timer::new(Self::FIRERATE, true),
		}
	}
}