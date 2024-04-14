use macroquad::prelude::*;
use crate::sprite::*;

const SPAWN_POSITION: Vec2 = vec2(200.0, 150.0);
const SPEED: f32 = 60.0 * 2.0;

pub struct Player {
	pub body: Rect,
	pub velocity: Vec2,
	pub speed: f32,
	pub sprite: Sprite,
}

impl Player {
	pub fn new() -> Self {			
		Self {
			body: {
				let size = 10.0;
				let Vec2 { x, y } = SPAWN_POSITION;
				Rect::new(x - size * 0.5, y - size * 0.5, size, size)
			},
			velocity: Vec2::ZERO,
			speed: SPEED,
			sprite: Sprite::definitions().remove("shmup_player").unwrap(),
		}
	}
}