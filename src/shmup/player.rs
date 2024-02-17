use macroquad::prelude::*;

pub struct Player {
	hitbox: Rect,
}

impl Player {
	pub fn new() -> Self {
		return Self {
			hitbox: Rect::new(0.0, 0.0, 10.0, 10.0),
		}
	}
	
	pub fn update(&mut self) {
		
	}
	
	pub fn draw(&self) {
		
	}
}