use macroquad::prelude::*;

const SPAWN_POSITION: Vec2 = vec2(200.0, 150.0);
const SPEED: f32 = 60.0 * 2.0;

pub struct Player {
	pub sprite: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,
	pub speed: f32,
}

impl Player {
	pub fn new(sprite_texture: Texture2D) -> Self {			
		Self {
			sprite: sprite_texture,
			body: {
				let size = 10.0;
				let Vec2 { x, y } = SPAWN_POSITION;
				Rect::new(x - size * 0.5, y - size * 0.5, size, size)
			},
			velocity: Vec2::ZERO,
			speed: SPEED,
		}
	}
}