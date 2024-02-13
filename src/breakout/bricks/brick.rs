use macroquad::prelude::*;

pub const BRICK_WIDTH: f32 = 34.;
pub const BRICK_HEIGHT: f32 = 12.;

pub struct Brick {
	collider: Rect,
	health: u8,
	color: Color,
}

impl Brick {
	pub fn new(x: f32, y: f32) -> Self {
		let collider = Rect::new(x, y, BRICK_WIDTH, BRICK_HEIGHT);
		let health = 2;
		let color = WHITE;
		
		Self { collider, health, color }
	}
	
	pub fn update(&mut self) {
		
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, self.color);
	}
	
	pub fn collider(&self) -> &Rect {
		&self.collider
	}
	
	pub fn take_damage(&mut self) -> bool {
		self.health -= 1;
		self.color = match self.health {
			2 => WHITE,
			1 => GRAY,
			_ => BLACK,
		};
		
		return self.health > 0;
	}
}