use macroquad::prelude::*;

pub struct Enemy {
	pub body: Rect,
	pub velocity: Vec2,
}

impl Enemy {
	pub fn new(position: Vec2) -> Self {
		let Vec2 { x, y } = position;
		
		Self {
			body: Rect::new(x, y, 20.0, 20.0),
			velocity: vec2(0.0, 0.0),
		}
	}
}