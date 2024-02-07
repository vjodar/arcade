use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, FRAMERATE};
use crate::pong::scoreboard::Scoreboard;

const PLAYER_WIDTH: f32 = 10.0;
const PLAYER_HEIGHT: f32 = 50.0;
const PLAYER_SPAWN_X: f32 = 20.0;
const PLAYER_SPAWN_Y: f32 = (WINDOW_HEIGHT - PLAYER_HEIGHT) * 0.5;
const PLAYER_COLOR: Color = WHITE;
const PLAYER_SPEED: f32 = 4.0 * FRAMERATE;

pub struct Player {
	paddle: Rect,
	scoreboard: Scoreboard,
}

impl Player {
	pub fn new() -> Self {
		let x = PLAYER_SPAWN_X;
		let y = PLAYER_SPAWN_Y;
		let w = PLAYER_WIDTH;
		let h = PLAYER_HEIGHT;
		
		Self {
			paddle: Rect::new(x, y, w, h),
			scoreboard: Scoreboard::new(80.0, 50.0),
		}
	}
	
	pub fn update(&mut self) {
		let dt = get_frame_time();
		
		let mut vy = 0.0;
		if is_key_down(KeyCode::Up) { vy -= PLAYER_SPEED }
		if is_key_down(KeyCode::Down) { vy += PLAYER_SPEED }
		
		self.paddle.y += vy * dt;
		self.paddle.y = f32::clamp(self.paddle.y, 0.0, WINDOW_HEIGHT - self.paddle.h);
	}
	
	pub fn draw(&self) {
		self.scoreboard.draw();
		
		let Rect { x, y, w, h } = self.paddle;
		draw_rectangle(x, y, w, h, PLAYER_COLOR);
	}
	
	pub fn increase_score(&mut self) {
		self.scoreboard.increase();
	}
	
	pub fn score(&self) -> i32 {
		return self.scoreboard.get_score();
	}
	
	pub fn get_paddle(&self) -> Rect {
		return self.paddle;
	}
}