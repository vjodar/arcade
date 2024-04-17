use macroquad::prelude::*;

pub struct Star {
	pub sprite: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,
}

impl Star {	
	pub fn new(sprite: Texture2D, start_y: Option<f32>) -> Self {
		let x = rand::gen_range(0.0, 400.0);
		let y = start_y.unwrap_or_else(|| rand::gen_range(0.0, 300.0));
		let body = Rect::new(x, y, 3.0, 3.0);
		let velocity = vec2(0.0, rand::gen_range(50.0, 200.0));
		Self { sprite, body, velocity }
	}	
}