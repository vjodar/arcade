use crate::flappy_bird::FRAMERATE;
use macroquad::prelude::*;

pub struct Bird {
	pub collider: Rect,
	color: Color,
	pub is_dead: bool,
	vy: f32,
	gravity: f32,
	terminal_veloctiy: f32,
	jump_velocity: f32,
}

impl Bird {
	pub fn new() -> Self {
		Self {
			collider: Rect::new(20.0, 20.0, 30.0, 30.0),
			color: LIGHTGRAY,
			is_dead: false,
			vy: 0.0,
			gravity: 18.0 * FRAMERATE,
			terminal_veloctiy: 8.0 * FRAMERATE,
			jump_velocity: -6.0 * FRAMERATE,
		}
	}
	
	pub fn update(&mut self) {
		self.apply_gravity();
		
		// Hit bottom of screen, die
		if self.collider.bottom() > screen_height() {
			self.is_dead = true;
			return;
		}
		
		// Hit top of screen
		if self.collider.top() < 0.0 {
			self.collider.y = 0.0;
			self.vy = 0.0;
		}
		
		self.draw();
	}
	
	pub fn draw(&self) {
		draw_rectangle(
			self.collider.x, self.collider.y,
			self.collider.w, self.collider.h,
			self.color
		)
	}
	
	fn apply_gravity(&mut self) {
		let dt = get_frame_time();
		self.vy = {
			let vy = self.vy + self.gravity * dt;
			let max = self.terminal_veloctiy;
			if vy > max { max } else { vy }
		};
		self.collider.y += self.vy * dt;
	}
	
	pub fn jump(&mut self) {
		self.vy = self.jump_velocity;
	}
}