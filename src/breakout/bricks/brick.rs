use macroquad::prelude::*;
use crate::{
	utils::rng_check,
	breakout::{
		powerup::Powerup,
	},
};

pub const BRICK_WIDTH: f32 = 16.;
pub const BRICK_HEIGHT: f32 = 6.;

pub struct Brick {
	collider: Rect,
	health: i32,
	color: Color,
}

impl Brick {
	pub fn new(x: f32, y: f32) -> Self {
		let collider = Rect::new(x, y, BRICK_WIDTH, BRICK_HEIGHT);
		let health = 2;
		let color = WHITE;
		
		Self { collider, health, color }
	}
	
	pub fn update(&mut self, powerups: &mut Vec<Powerup>) -> bool {
		if self.health > 0 {
			return true;
		}
		
		if rng_check(50) {
			let Vec2 { x, y } = self.collider.center();
			powerups.push(Powerup::new(x, y));
		}
		
		return false;
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, self.color, None);
	}
	
	pub fn collider(&self) -> &Rect {
		&self.collider
	}
	
	pub fn take_damage(&mut self, amount: i32) {
		self.health -= amount;
		self.color = match self.health {
			2 => WHITE,
			1 => GRAY,
			_ => BLACK,
		};
	}
}