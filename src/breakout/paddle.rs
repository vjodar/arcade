use macroquad::prelude::*;
use crate::{FRAMERATE, WINDOW_WIDTH};
	
const PADDLE_WIDTH: f32 = 50.;
const PADDLE_HEIGHT: f32 = 10.;
const SPAWN_X: f32 = 200. - PADDLE_WIDTH * 0.5;
const SPAWN_Y: f32 = 270. - PADDLE_HEIGHT * 0.5;
const PADDLE_SPEED: f32 = 6. * FRAMERATE;

pub struct Paddle {
	collider: Rect,
}

impl Paddle {
	pub fn new() -> Self {
		Self {
			collider: Rect::new(SPAWN_X, SPAWN_Y, PADDLE_WIDTH, PADDLE_HEIGHT),
		}
	}
	
	pub fn update(&mut self) {
		self.update_pos();
	}
	
	pub fn draw(&mut self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, WHITE);
	}
	
	pub fn collider(&self) -> &Rect {
		&self.collider
	}
	
	fn update_pos(&mut self) {
		let mut vx = 0.;
		if is_key_down(KeyCode::Left) { vx -= PADDLE_SPEED; }
		if is_key_down(KeyCode::Right) { vx += PADDLE_SPEED; }
		self.collider.x += vx * get_frame_time();
		
		let (x, min, max) = (self.collider.x, 0., WINDOW_WIDTH - PADDLE_WIDTH);
		self.collider.x = x.clamp(min, max);
	}
}