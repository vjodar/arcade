use macroquad::prelude::*;

pub const BRICK_WIDTH: f32 = 40.;
pub const BRICK_HEIGHT: f32 = 10.;

pub struct Brick {
	collider: Rect,
	is_active: bool,
}

impl Brick {
	pub fn new(x: f32, y: f32) -> Self {
		let collider = Rect::new(x, y, BRICK_WIDTH, BRICK_HEIGHT);
		let is_active = true;
		
		Self { collider, is_active }
	}
	
	pub fn update(&mut self) {
		
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		if self.is_active {
			draw_rectangle(x, y, w, h, GRAY);
		}
	}
	
	pub fn collider(&self) -> &Rect {
		&self.collider
	}
	
	pub fn is_active(&self) -> bool {
		self.is_active
	}
	
	pub fn take_damage(&mut self) {
		self.is_active = false;
	}
}