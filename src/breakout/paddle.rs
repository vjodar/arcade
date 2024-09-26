use macroquad::prelude::*;
use crate::{FRAMERATE, WINDOW_WIDTH, SCREEN_RECT};
	
const PADDLE_WIDTH: f32 = 25.;
const PADDLE_HEIGHT: f32 = 5.;
const BASE_SPEED: f32 = 3. * FRAMERATE;
const EXPAND_AMOUNT: f32 = 5.;
const SPEED_INCREMENT: f32 = 0.25 * FRAMERATE;

pub struct Paddle {
	collider: Rect,
	speed: f32,
}

impl Paddle {
	pub fn new() -> Self {
        let x = SCREEN_RECT.center().x - PADDLE_WIDTH * 0.5;
        let y = SCREEN_RECT.bottom() * 0.95 - PADDLE_HEIGHT * 0.5;
		Self {
			collider: Rect::new(x, y, PADDLE_WIDTH, PADDLE_HEIGHT),
			speed: BASE_SPEED,
		}
	}
	
	pub fn update(&mut self) {
		self.update_pos();
	}
	
	pub fn draw(&mut self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, WHITE, None);
	}
	
	pub fn collider(&self) -> &Rect {
		&self.collider
	}
	
	pub fn expand(&mut self) {
		let amount = EXPAND_AMOUNT;
		self.collider.w = f32::min(self.collider.w + amount, WINDOW_WIDTH);
		self.collider.x -= amount * 0.5;
		self.clamp_to_window();
		self.speed += SPEED_INCREMENT;
	}
	
	fn update_pos(&mut self) {
		let mut vx = 0.;
		if is_key_down(KeyCode::Left) { vx -= self.speed; }
		if is_key_down(KeyCode::Right) { vx += self.speed; }
		self.collider.x += vx * get_frame_time();
		self.clamp_to_window();
	}
	
	fn clamp_to_window(&mut self) {
		self.collider.x = self.collider.x.clamp(0., WINDOW_WIDTH - self.collider.w);
	}
}