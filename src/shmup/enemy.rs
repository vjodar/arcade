use macroquad::prelude::*;

pub struct Enemy {
	pub sprite: Texture2D,	
	pub body: Rect,
	pub velocity: Vec2,	
	pub health: i32,
}

impl Enemy {
	pub fn new(sprite: Texture2D, position: Vec2) -> Self {
		let Vec2 { x, y } = position;
		
		Self {
			sprite,
			
			body: Rect::new(x, y, 20.0, 20.0),
			velocity: vec2(0.0, 0.0),
			
			health: 5,
		}
	}
}