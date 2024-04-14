use macroquad::prelude::*;

pub struct Star {
	pub body: Rect,
	pub velocity: Vec2,
	pub color: Color,
}

impl Star {
	const COLORS: [Color; 3] = [WHITE, GRAY, DARKGRAY];
	
	pub fn new(start_y: Option<f32>) -> Self {
		let x = rand::gen_range(0.0, 400.0);
		let y = start_y.unwrap_or_else(|| rand::gen_range(0.0, 300.0));
		let size = rand::gen_range(1, 3) as f32;
		let body = Rect::new(x, y, size, size);
		let velocity = vec2(0.0, rand::gen_range(50.0, 150.0));
		let color = Self::COLORS[rand::gen_range(0, Self::COLORS.len())];
		Self { body, velocity, color }
	}	
}