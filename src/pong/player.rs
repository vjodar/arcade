use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, FRAMERATE};

const PLAYER_WIDTH: f32 = 10.0;
const PLAYER_HEIGHT: f32 = 50.0;
const PLAYER_SPAWN_X: f32 = 20.0;
const PLAYER_SPAWN_Y: f32 = (WINDOW_HEIGHT - PLAYER_HEIGHT) * 0.5;
const PLAYER_COLOR: Color = WHITE;
const PLAYER_SPEED: f32 = 4.0 * FRAMERATE;

pub struct Player {
	paddle: Rect,
}

impl Player {
	pub fn new() -> Self {
		let x = PLAYER_SPAWN_X;
		let y = PLAYER_SPAWN_Y;
		let w = PLAYER_WIDTH;
		let h = PLAYER_HEIGHT;
		
		Self {
			paddle: Rect::new(x, y, w, h),
		}
	}
	
	pub fn update(&mut self) {
		let dt = get_frame_time();
		
		let mut vy = 0.0;
		if is_key_down(KeyCode::Up) { vy -= PLAYER_SPEED }
		if is_key_down(KeyCode::Down) { vy += PLAYER_SPEED }
		
		self.paddle.y += vy * dt;
	}
	
	pub fn draw(&self) {			
		let Rect { x, y, w, h } = self.paddle;
		draw_rectangle(x, y, w, h, PLAYER_COLOR);
	}
}